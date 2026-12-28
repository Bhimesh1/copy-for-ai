//! Receives the files selected in File Explorer.
//!
//! A plain command line in the registry would start the program once per file.
//! Instead, Explorer starts it once as a COM server (`DelegateExecute`) and
//! hands over the whole selection.

use anyhow::{Context, Result};
use std::cell::RefCell;
use std::ffi::{c_void, OsString};
use std::os::windows::ffi::OsStringExt;
use std::path::PathBuf;
use std::rc::Rc;
use windows::core::{implement, IUnknown, Interface, Ref, BOOL, GUID, HSTRING, PCWSTR};
use windows::Win32::Foundation::{CLASS_E_NOAGGREGATION, E_NOTIMPL, POINT};
use windows::Win32::System::Com::{
    CoInitializeEx, CoRegisterClassObject, CoRevokeClassObject, CoTaskMemFree, CoUninitialize,
    IClassFactory, IClassFactory_Impl, CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED,
    COINIT_DISABLE_OLE1DDE, REGCLS_SINGLEUSE,
};
use windows::Win32::UI::Shell::{
    IExecuteCommand, IExecuteCommand_Impl, IObjectWithSelection, IObjectWithSelection_Impl,
    IShellItem, IShellItemArray, StrCmpLogicalW, SIGDN, SIGDN_FILESYSPATH, SIGDN_NORMALDISPLAY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, KillTimer, PostQuitMessage, SetTimer, TranslateMessage, MSG,
    WM_TIMER,
};

/// Identifies this COM server. Never change it: installed menu entries use it.
pub const CLASS_ID: GUID = GUID::from_u128(0xC68EDFF8_B139_433C_A2F6_FA8E4C02BBD1);

/// Windows starts COM servers with this argument.
const SERVER_ARGUMENT: &str = "-Embedding";

/// Explorer sends the files right after starting the program. If it never
/// does, stop instead of staying in the background forever.
const TIMEOUT_MS: u32 = 60_000;

type SelectedFiles = Rc<RefCell<Option<Result<Vec<PathBuf>>>>>;

/// Whether Explorer started this program to send it the selected files.
pub fn is_server_argument(argument: &str) -> bool {
    argument.eq_ignore_ascii_case(SERVER_ARGUMENT)
}

/// Waits for Explorer to send the selected files, sorted by name.
///
/// Returns `None` if nothing was sent in time.
pub fn receive_files() -> Result<Option<Vec<PathBuf>>> {
    receive_files_as(&CLASS_ID, TIMEOUT_MS)
}

fn receive_files_as(class_id: &GUID, timeout_ms: u32) -> Result<Option<Vec<PathBuf>>> {
    let _com = ComApartment::enter()?;
    let received = SelectedFiles::default();
    let factory: IClassFactory = CommandFactory {
        received: received.clone(),
    }
    .into();

    // SAFETY: COM is initialized on this thread, and the registration is
    // removed before the thread leaves COM.
    unsafe {
        let registration =
            CoRegisterClassObject(class_id, &factory, CLSCTX_LOCAL_SERVER, REGCLS_SINGLEUSE)
                .context("Failed to connect to File Explorer")?;
        wait_for_quit(timeout_ms);
        let _ = CoRevokeClassObject(registration);
    }

    let files = received.borrow_mut().take();
    let Some(files) = files else {
        return Ok(None);
    };

    let mut files = files?;
    sort_by_name(&mut files);

    Ok(Some(files))
}

/// Sorts like File Explorer does, with "2.txt" before "10.txt".
///
/// Explorer itself starts with the file that was clicked, which looks random.
pub(crate) fn sort_by_name(files: &mut [PathBuf]) {
    files.sort_by(|a, b| {
        let (a, b) = (HSTRING::from(a.as_path()), HSTRING::from(b.as_path()));
        // SAFETY: both strings are null-terminated and outlive the call.
        unsafe { StrCmpLogicalW(&a, &b) }.cmp(&0)
    });
}

/// Handles COM calls until the command has run or the time is up.
unsafe fn wait_for_quit(timeout_ms: u32) {
    let timer = SetTimer(None, 0, timeout_ms, None);
    let mut message = MSG::default();

    // GetMessageW returns 0 for quit and -1 for errors.
    while GetMessageW(&mut message, None, 0, 0).0 > 0 {
        let timed_out =
            message.hwnd.is_invalid() && message.message == WM_TIMER && message.wParam.0 == timer;
        if timed_out {
            break;
        }

        let _ = TranslateMessage(&message);
        DispatchMessageW(&message);
    }

    let _ = KillTimer(None, timer);
}

/// Lets the current thread use COM until it is dropped.
pub(crate) struct ComApartment;

impl ComApartment {
    pub(crate) fn enter() -> Result<Self> {
        // SAFETY: balanced by CoUninitialize when the value is dropped.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) }
            .ok()
            .context("Failed to start the Windows component system")?;
        Ok(Self)
    }
}

impl Drop for ComApartment {
    fn drop(&mut self) {
        // SAFETY: only created after CoInitializeEx succeeded on this thread.
        unsafe { CoUninitialize() }
    }
}

// Objects are agile by default, which lets other threads call them directly.
// These use `Rc` and must only be called on the thread that created them.
#[implement(IClassFactory, Agile = false)]
struct CommandFactory {
    received: SelectedFiles,
}

impl IClassFactory_Impl for CommandFactory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        interface_id: *const GUID,
        object: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        if !outer.is_null() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }

        let command: IUnknown = MenuCommand {
            selection: RefCell::new(None),
            received: self.received.clone(),
        }
        .into();

        // SAFETY: COM passes valid pointers for both arguments.
        unsafe { command.query(interface_id, object) }.ok()
    }

    fn LockServer(&self, _lock: BOOL) -> windows::core::Result<()> {
        Ok(())
    }
}

/// Explorer calls `SetSelection` and then `Execute`.
#[implement(IExecuteCommand, IObjectWithSelection, Agile = false)]
struct MenuCommand {
    selection: RefCell<Option<IShellItemArray>>,
    received: SelectedFiles,
}

impl IObjectWithSelection_Impl for MenuCommand_Impl {
    fn SetSelection(&self, items: Ref<IShellItemArray>) -> windows::core::Result<()> {
        *self.selection.borrow_mut() = items.cloned();
        Ok(())
    }

    fn GetSelection(
        &self,
        _interface_id: *const GUID,
        object: *mut *mut c_void,
    ) -> windows::core::Result<()> {
        // SAFETY: COM requires the output to be cleared on failure.
        unsafe {
            if !object.is_null() {
                *object = std::ptr::null_mut();
            }
        }
        Err(E_NOTIMPL.into())
    }
}

impl IExecuteCommand_Impl for MenuCommand_Impl {
    /// Only collects the paths, so that Explorer does not wait for the files
    /// to be converted.
    fn Execute(&self) -> windows::core::Result<()> {
        let selection = self.selection.borrow_mut().take();
        let files = match selection {
            Some(items) => file_paths(&items).context("Failed to read the selected files"),
            None => Ok(Vec::new()),
        };

        *self.received.borrow_mut() = Some(files);
        // SAFETY: has no preconditions. This is the thread in `wait_for_quit`,
        // because the object is not agile.
        unsafe { PostQuitMessage(0) };
        Ok(())
    }

    fn SetKeyState(&self, _key_state: u32) -> windows::core::Result<()> {
        Ok(())
    }

    fn SetParameters(&self, _parameters: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }

    fn SetPosition(&self, _point: &POINT) -> windows::core::Result<()> {
        Ok(())
    }

    fn SetShowWindow(&self, _show: i32) -> windows::core::Result<()> {
        Ok(())
    }

    fn SetNoShowUI(&self, _no_ui: BOOL) -> windows::core::Result<()> {
        Ok(())
    }

    fn SetDirectory(&self, _directory: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
}

pub(crate) fn file_paths(items: &IShellItemArray) -> windows::core::Result<Vec<PathBuf>> {
    // SAFETY: plain COM calls on a valid object.
    unsafe {
        (0..items.GetCount()?)
            .map(|index| {
                let item = items.GetItemAt(index)?;
                // Items that are not on disk have no path. Their name is used
                // instead, so they are reported as skipped.
                item_name(&item, SIGDN_FILESYSPATH)
                    .or_else(|_| item_name(&item, SIGDN_NORMALDISPLAY))
            })
            .collect()
    }
}

unsafe fn item_name(item: &IShellItem, kind: SIGDN) -> windows::core::Result<PathBuf> {
    let name = item.GetDisplayName(kind)?;
    let path = OsString::from_wide(name.as_wide()).into();
    CoTaskMemFree(Some(name.as_ptr().cast()));
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::Path;
    use std::time::{Duration, Instant};
    use tempfile::TempDir;
    use windows::Win32::System::Com::CoCreateInstance;
    use windows::Win32::UI::Shell::{
        Common::ITEMIDLIST, ILCreateFromPathW, ILFree, SHCreateShellItemArrayFromIDLists,
    };

    /// Does what Explorer does when the menu entry is clicked.
    unsafe fn send_files(class_id: &GUID, paths: &[PathBuf]) -> windows::core::Result<()> {
        let ids: Vec<*const ITEMIDLIST> = paths
            .iter()
            .map(|path| ILCreateFromPathW(&HSTRING::from(path.as_path())).cast_const())
            .collect();
        let items = SHCreateShellItemArrayFromIDLists(&ids);
        ids.iter().for_each(|id| ILFree(Some(*id)));
        let items = items?;

        // The server may still be starting.
        let deadline = Instant::now() + Duration::from_secs(10);
        let command: IExecuteCommand = loop {
            match CoCreateInstance(class_id, None, CLSCTX_LOCAL_SERVER) {
                Err(_) if Instant::now() < deadline => {
                    std::thread::sleep(Duration::from_millis(20))
                }
                result => break result?,
            }
        };

        command
            .cast::<IObjectWithSelection>()?
            .SetSelection(&items)?;
        command.Execute()
    }

    #[test]
    fn receives_all_selected_files_sorted_by_name() {
        // Not the real class, so that an installed menu entry is never started.
        let class_id = GUID::from_u128(0xd1b3c3fe3c524d11966f739454ae6d0f);
        let directory = TempDir::new().unwrap();
        // More than 15, which is the limit for entries without COM.
        let expected: Vec<PathBuf> = (1..=20)
            .map(|number| directory.path().join(format!("Datei {number} नम.txt")))
            .collect();
        for path in &expected {
            fs::write(path, "text").unwrap();
        }

        let server = std::thread::spawn(move || receive_files_as(&class_id, 20_000));
        let _com = ComApartment::enter().unwrap();
        let mut selection = expected.clone();
        selection.rotate_left(7);
        unsafe { send_files(&class_id, &selection) }.unwrap();

        let sent = Instant::now();
        let received = server.join().unwrap().unwrap().unwrap();
        // The server must not keep waiting once it has the files.
        assert!(sent.elapsed() < Duration::from_secs(5));
        let names = |paths: &[PathBuf]| -> Vec<_> {
            paths
                .iter()
                .map(|path| Path::new(path).file_name().unwrap().to_owned())
                .collect()
        };
        assert_eq!(names(&received), names(&expected));
        assert!(received.iter().all(|path| path.is_file()));
    }

    #[test]
    fn stops_waiting_if_no_files_are_sent() {
        let class_id = GUID::from_u128(0xa091608c0ca3404c9760b9c1b7052f8f);

        assert!(receive_files_as(&class_id, 50).unwrap().is_none());
    }

    #[test]
    fn recognizes_the_server_argument() {
        assert!(is_server_argument("-Embedding"));
        assert!(!is_server_argument(r"C:\notes.txt"));
    }
}
