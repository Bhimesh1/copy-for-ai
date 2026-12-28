//! The keyboard shortcut that copies the files selected in File Explorer.
//!
//! `copy-for-ai-menu --hotkey` runs in the background and waits for it. The
//! shortcut is only taken while File Explorer is active, so other programs can
//! keep using the same keys.

use crate::app_id;
use crate::explorer_menu;
use crate::explorer_selection::ComApartment;
use crate::explorer_window::{is_explorer, selected_files};
use crate::helper::find_helper;
use anyhow::{bail, Context, Result};
use std::cell::{Cell, OnceCell};
use std::fmt;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use std::sync::mpsc::{channel, Sender};
use std::time::{Duration, Instant};
use windows::core::{w, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, LRESULT, WAIT_OBJECT_0, WPARAM};
use windows::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    RegisterHotKey, UnregisterHotKey, HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    MOD_SHIFT, MOD_WIN,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DispatchMessageW, FindWindowExW, GetForegroundWindow,
    GetMessageW, GetWindowThreadProcessId, PostMessageW, PostQuitMessage, RegisterClassW,
    EVENT_SYSTEM_FOREGROUND, HWND_MESSAGE, MSG, SW_SHOWNORMAL, WINDOW_EX_STYLE, WINDOW_STYLE,
    WINEVENT_OUTOFCONTEXT, WM_CLOSE, WM_DESTROY, WM_HOTKEY, WNDCLASSW,
};
use windows_registry::CURRENT_USER;

/// Starts the background program: `copy-for-ai-menu --hotkey Ctrl+Alt+C`.
pub const ARGUMENT: &str = "--hotkey";

/// Programs listed here start when the user signs in.
const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "CopyForAI";
const CLASSES_KEY: &str = r"Software\Classes";

const WINDOW_CLASS: PCWSTR = w!("CopyForAIHotkey");
const HOTKEY_ID: i32 = 1;
const START_STOP_TIMEOUT: Duration = Duration::from_secs(10);

/// A keyboard shortcut, such as `Ctrl+Alt+C`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    modifiers: HOT_KEY_MODIFIERS,
    /// A Windows virtual-key code.
    key: u32,
}

const F1: u32 = 0x70;

impl FromStr for Hotkey {
    type Err = anyhow::Error;

    fn from_str(text: &str) -> Result<Self> {
        let mut parts: Vec<_> = text
            .split('+')
            .map(|part| part.trim().to_ascii_lowercase())
            .collect();
        let key = parts.pop().unwrap_or_default();
        let mut modifiers = HOT_KEY_MODIFIERS(0);

        for part in &parts {
            modifiers |= match part.as_str() {
                "ctrl" | "control" => MOD_CONTROL,
                "alt" => MOD_ALT,
                "shift" => MOD_SHIFT,
                "win" => MOD_WIN,
                _ => bail!("Unknown key \"{part}\" in the shortcut \"{text}\". Use Ctrl, Alt, Shift, or Win, then a letter, a number, or F1 to F12"),
            };
        }

        let key = match key.as_bytes() {
            // Virtual-key codes of letters and digits are their ASCII codes.
            [character] if character.is_ascii_alphanumeric() => {
                u32::from(character.to_ascii_uppercase())
            }
            [b'f', number @ ..] => std::str::from_utf8(number)
                .ok()
                .and_then(|number| number.parse::<u32>().ok())
                .filter(|number| (1..=12).contains(number))
                .map(|number| F1 + number - 1)
                .unwrap_or_default(),
            _ => 0,
        };

        if key == 0 {
            bail!("The shortcut \"{text}\" must end with a letter, a number, or F1 to F12");
        }

        if !modifiers.contains(MOD_CONTROL)
            && !modifiers.contains(MOD_ALT)
            && !modifiers.contains(MOD_WIN)
        {
            bail!("The shortcut \"{text}\" must include Ctrl, Alt, or Win");
        }

        Ok(Self { modifiers, key })
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (modifier, name) in [
            (MOD_WIN, "Win"),
            (MOD_CONTROL, "Ctrl"),
            (MOD_ALT, "Alt"),
            (MOD_SHIFT, "Shift"),
        ] {
            if self.modifiers.contains(modifier) {
                write!(formatter, "{name}+")?;
            }
        }

        match char::from_u32(self.key) {
            Some(character) if character.is_ascii_alphanumeric() && self.key < F1 => {
                write!(formatter, "{character}")
            }
            _ => write!(formatter, "F{}", self.key - F1 + 1),
        }
    }
}

impl Hotkey {
    fn register(&self, window: Option<HWND>) -> windows::core::Result<()> {
        // SAFETY: has no preconditions.
        unsafe { RegisterHotKey(window, HOTKEY_ID, self.modifiers | MOD_NOREPEAT, self.key) }
    }

    /// Fails if Windows or another program already uses this shortcut.
    fn check_available(&self) -> Result<()> {
        self.register(None).with_context(|| {
            format!("The shortcut {self} is already used by another program. Choose another one with `copy-for-ai hotkey install --keys`")
        })?;
        // SAFETY: registered on this thread just above.
        let _ = unsafe { UnregisterHotKey(None, HOTKEY_ID) };
        Ok(())
    }
}

/// Starts the shortcut now and whenever the user signs in. Replaces the
/// previous shortcut.
pub fn install(hotkey: Hotkey) -> Result<()> {
    let helper = find_helper()?;
    hotkey.check_available()?;

    install_in(RUN_KEY, &helper, hotkey)?;
    app_id::register(CLASSES_KEY).context("Failed to set up notifications")?;

    stop_program()?;
    start_program(&helper, hotkey)
}

/// Stops the shortcut. Returns false if it was not installed.
pub fn remove() -> Result<bool> {
    let removed = remove_from(RUN_KEY)?;
    let stopped = stop_program()?;

    if !explorer_menu::is_installed() {
        app_id::unregister(CLASSES_KEY).context("Failed to remove the notification settings")?;
    }

    Ok(removed || stopped)
}

pub(crate) fn is_installed() -> bool {
    is_installed_in(RUN_KEY)
}

fn is_installed_in(run_key: &str) -> bool {
    CURRENT_USER
        .open(run_key)
        .and_then(|key| key.get_string(RUN_VALUE))
        .is_ok()
}

fn install_in(run_key: &str, helper: &Path, hotkey: Hotkey) -> Result<()> {
    let helper = helper
        .to_str()
        .context("The program's folder name contains unsupported characters")?;

    CURRENT_USER
        .create(run_key)
        .and_then(|key| key.set_string(RUN_VALUE, format!(r#""{helper}" {ARGUMENT} {hotkey}"#)))
        .context("Failed to start the shortcut when you sign in")
}

fn remove_from(run_key: &str) -> Result<bool> {
    if !is_installed_in(run_key) {
        return Ok(false);
    }

    // Other programs use this key too, so only remove our value.
    CURRENT_USER
        .create(run_key)
        .and_then(|key| key.remove_value(RUN_VALUE))
        .context("Failed to remove the shortcut")?;

    Ok(true)
}

fn start_program(helper: &Path, hotkey: Hotkey) -> Result<()> {
    // Unlike `std::process::Command`, this does not pass on open files, which
    // could make a script that reads our output wait forever.
    // SAFETY: all strings are null-terminated and outlive the call.
    let result = unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from(helper),
            &HSTRING::from(format!("{ARGUMENT} {hotkey}")),
            &HSTRING::from(helper.parent().unwrap_or(helper)),
            SW_SHOWNORMAL,
        )
    };

    // Values up to 32 are error codes.
    if result.0 as usize <= 32 || !wait_until(|| running_program().is_some()) {
        bail!("Failed to start {}", helper.display());
    }

    Ok(())
}

/// Returns false if the program was not running.
fn stop_program() -> Result<bool> {
    const ERROR: &str =
        "Failed to stop the running shortcut. Sign out and in again, then try once more";

    let Some(window) = running_program() else {
        return Ok(false);
    };

    // SAFETY: the process handle is closed before returning.
    unsafe {
        let mut process_id = 0;
        GetWindowThreadProcessId(window, Some(&mut process_id));
        let process = OpenProcess(PROCESS_SYNCHRONIZE, false, process_id).context(ERROR)?;
        let closing = PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0));
        let result = WaitForSingleObject(process, START_STOP_TIMEOUT.as_millis() as u32);
        let _ = CloseHandle(process);

        closing.context(ERROR)?;
        if result != WAIT_OBJECT_0 {
            bail!(ERROR);
        }
    }

    Ok(true)
}

fn running_program() -> Option<HWND> {
    // SAFETY: has no preconditions.
    unsafe { FindWindowExW(Some(HWND_MESSAGE), None, WINDOW_CLASS, None) }.ok()
}

fn wait_until(condition: impl Fn() -> bool) -> bool {
    let deadline = Instant::now() + START_STOP_TIMEOUT;

    while !condition() {
        if Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(20));
    }

    true
}

struct Listener {
    window: HWND,
    hotkey: Hotkey,
    registered: Cell<bool>,
    selections: Sender<Result<Vec<PathBuf>>>,
}

thread_local! {
    /// Windows calls the functions below without a way to pass this along.
    static LISTENER: OnceCell<Listener> = const { OnceCell::new() };
}

/// Waits for the shortcut until the program is asked to stop.
///
/// `on_press` gets the selected files. It runs on its own thread, so that
/// converting large files does not hold up File Explorer.
pub fn run(hotkey: Hotkey, on_press: impl Fn(Result<Vec<PathBuf>>) + Send + 'static) -> Result<()> {
    if running_program().is_some() {
        return Ok(());
    }

    let _com = ComApartment::enter()?;
    hotkey.check_available()?;

    let (selections, receiver) = channel();
    std::thread::spawn(move || receiver.into_iter().for_each(on_press));

    let window = create_window().context("Failed to start the shortcut")?;
    LISTENER.with(|listener| {
        let _ = listener.set(Listener {
            window,
            hotkey,
            registered: Cell::new(false),
            selections,
        });
    });

    // SAFETY: the callback stays valid, and messages are handled on this thread.
    unsafe {
        let hook = SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(on_window_activated),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        );
        if hook.is_invalid() {
            bail!("Failed to watch for File Explorer windows");
        }

        with_listener(|listener| listener.update(GetForegroundWindow()));

        let mut message = MSG::default();
        while GetMessageW(&mut message, None, 0, 0).0 > 0 {
            DispatchMessageW(&message);
        }

        let _ = UnhookWinEvent(hook);
    }

    Ok(())
}

fn create_window() -> windows::core::Result<HWND> {
    let class = WNDCLASSW {
        lpfnWndProc: Some(handle_message),
        lpszClassName: WINDOW_CLASS,
        ..Default::default()
    };

    // SAFETY: the class name is static, and the window has no parameters.
    unsafe {
        RegisterClassW(&class);
        // An invisible window that only receives messages.
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            WINDOW_CLASS,
            None,
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            Some(HWND_MESSAGE),
            None,
            None,
            None,
        )
    }
}

fn with_listener(action: impl FnOnce(&Listener)) {
    LISTENER.with(|listener| {
        if let Some(listener) = listener.get() {
            action(listener);
        }
    });
}

impl Listener {
    /// Takes the shortcut if File Explorer is active, and frees it otherwise.
    fn update(&self, active_window: HWND) {
        let wanted = is_explorer(active_window);

        if wanted && !self.registered.get() {
            // If this fails, another program has taken the keys. Try again the
            // next time File Explorer is activated.
            self.registered
                .set(self.hotkey.register(Some(self.window)).is_ok());
        } else if !wanted && self.registered.get() {
            // SAFETY: registered for this window on this thread.
            let _ = unsafe { UnregisterHotKey(Some(self.window), HOTKEY_ID) };
            self.registered.set(false);
        }
    }

    fn send_selection(&self) {
        // SAFETY: has no preconditions.
        let window = unsafe { GetForegroundWindow() };

        if is_explorer(window) {
            let _ = self.selections.send(selected_files(window));
        }
    }
}

unsafe extern "system" fn on_window_activated(
    _hook: HWINEVENTHOOK,
    _event: u32,
    window: HWND,
    _object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    with_listener(|listener| listener.update(window));
}

unsafe extern "system" fn handle_message(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_HOTKEY => with_listener(Listener::send_selection),
        WM_DESTROY => PostQuitMessage(0),
        // WM_CLOSE destroys the window.
        _ => return DefWindowProcW(window, message, wparam, lparam),
    }

    LRESULT(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_shows_shortcuts() {
        for (text, shown) in [
            ("ctrl+alt+c", "Ctrl+Alt+C"),
            ("Shift + Control + 1", "Ctrl+Shift+1"),
            ("win+f12", "Win+F12"),
            ("ALT+F", "Alt+F"),
            ("ctrl+f1", "Ctrl+F1"),
        ] {
            let hotkey: Hotkey = text.parse().unwrap();
            assert_eq!(hotkey.to_string(), shown);
            assert_eq!(shown.parse::<Hotkey>().unwrap(), hotkey);
        }
    }

    #[test]
    fn rejects_shortcuts_that_cannot_work() {
        for text in [
            "", "c", "shift+c", "f5", "ctrl", "ctrl+", "ctrl+alt", "ctrl+f13", "ctrl+f0", "ctrl+é",
            "hyper+c",
        ] {
            assert!(text.parse::<Hotkey>().is_err(), "{text}");
        }
    }

    #[test]
    fn install_and_remove_keep_other_programs() {
        let run_key = format!(r"Software\CopyForAI-Test-{}-run", std::process::id());
        let key = CURRENT_USER.create(&run_key).unwrap();
        key.set_string("Other", "other.exe").unwrap();
        let hotkey = "ctrl+alt+c".parse().unwrap();

        install_in(&run_key, Path::new(r"C:\My Tools\helper.exe"), hotkey).unwrap();
        let command = key.get_string(RUN_VALUE);
        let removed = remove_from(&run_key);
        let removed_again = remove_from(&run_key);
        let other = key.get_string("Other");
        let _ = CURRENT_USER.remove_tree(&run_key);

        assert_eq!(
            command.unwrap(),
            r#""C:\My Tools\helper.exe" --hotkey Ctrl+Alt+C"#
        );
        assert!(removed.unwrap());
        assert!(!removed_again.unwrap());
        assert_eq!(other.unwrap(), "other.exe");
    }
}
