//! Started by the File Explorer menu entry, and runs in the background for the
//! hotkey. It is a separate program because the `copy-for-ai` command would open
//! a console window.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    windows_app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The right-click menu and hotkey are only available on Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
mod windows_app {
    use anyhow::Result;
    use copy_for_ai::app_id::{APP_ID, APP_NAME};
    use copy_for_ai::clipboard::{copy_files, CopiedFiles};
    use copy_for_ai::explorer_selection::{is_server_argument, receive_files};
    use copy_for_ai::hotkey;
    use copy_for_ai_core::{OutputFormat, OutputStyle};
    use std::path::PathBuf;
    use tauri_winrt_notification::Toast;
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    pub fn run() {
        if let Err(error) = run_command() {
            show_error(&format!("{error:#}"));
            std::process::exit(1);
        }
    }

    fn run_command() -> Result<()> {
        let arguments: Vec<_> = std::env::args_os().skip(1).collect();
        let text = |index: usize| arguments.get(index).and_then(|value| value.to_str());

        if text(0) == Some(hotkey::ARGUMENT) {
            return hotkey::run(text(1).unwrap_or_default().parse()?, copy_selection);
        }

        if arguments.len() == 1 && text(0).is_some_and(is_server_argument) {
            return match receive_files()? {
                Some(files) => copy(&files),
                // File Explorer did not send any files.
                None => Ok(()),
            };
        }

        copy(&arguments.iter().map(PathBuf::from).collect::<Vec<_>>())
    }

    /// Handles the hotkey, which must keep working after an error.
    fn copy_selection(files: Result<Vec<PathBuf>>) {
        let result = files.and_then(|files| {
            if files.is_empty() {
                show_notification("Nothing copied", "Select one or more files first.", None);
                return Ok(());
            }

            copy(&files)
        });

        if let Err(error) = result {
            show_error(&format!("{error:#}"));
        }
    }

    fn copy(files: &[PathBuf]) -> Result<()> {
        let copied = copy_files(files, OutputFormat::Markdown, OutputStyle::Clean)?;
        let summary = format!("{} (~{} tokens)", copied.description(), copied.token_count);

        show_notification("Copied for AI", &summary, describe_problems(&copied));
        Ok(())
    }

    fn show_notification(title: &str, text: &str, details: Option<String>) {
        let mut toast = Toast::new(APP_ID).title(title).text1(text).sound(None);

        if let Some(details) = details {
            toast = toast.text2(&details);
        }

        // Notifications can be turned off, so this is not an error.
        let _ = toast.show();
    }

    fn describe_problems(copied: &CopiedFiles) -> Option<String> {
        let mut problems = Vec::new();

        if !copied.skipped.is_empty() {
            let names: Vec<_> = copied
                .skipped
                .iter()
                .map(|file| file.file_name.as_str())
                .collect();
            problems.push(format!("Skipped: {}.", names.join(", ")));
        }

        for warning in &copied.warnings {
            problems.push(format!("Warning: {warning}."));
        }

        (!problems.is_empty()).then(|| problems.join("\n"))
    }

    /// Uses a message box because notifications can be turned off or missed.
    fn show_error(message: &str) {
        // SAFETY: both strings are null-terminated and outlive the call.
        unsafe {
            MessageBoxW(
                None,
                &HSTRING::from(message),
                &HSTRING::from(APP_NAME),
                MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
            );
        }
    }
}
