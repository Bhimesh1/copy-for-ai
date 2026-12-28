//! Started by the File Explorer menu entry. It is a separate program because
//! the `copy-for-ai` command would open a console window.

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
fn main() {
    windows_app::run();
}

#[cfg(not(windows))]
fn main() {
    eprintln!("The right-click menu is only available on Windows.");
    std::process::exit(1);
}

#[cfg(windows)]
mod windows_app {
    use anyhow::{Context, Result};
    use copy_for_ai::clipboard::{copy_file, CopiedFile};
    use copy_for_ai::explorer_menu::APP_ID;
    use copy_for_ai_core::{OutputFormat, OutputStyle};
    use std::path::PathBuf;
    use tauri_winrt_notification::Toast;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    pub fn run() {
        match copy_selected_file() {
            Ok(copied) => show_success(&copied),
            Err(error) => {
                show_error(&format!("{error:#}"));
                std::process::exit(1);
            }
        }
    }

    fn copy_selected_file() -> Result<CopiedFile> {
        let path = std::env::args_os()
            .nth(1)
            .map(PathBuf::from)
            .context("No file was selected")?;

        copy_file(&path, OutputFormat::Markdown, OutputStyle::Clean)
    }

    fn show_success(copied: &CopiedFile) {
        let mut toast = Toast::new(APP_ID)
            .title("Copied for AI")
            .text1(&format!(
                "{} (~{} tokens)",
                copied.file_name, copied.token_count
            ))
            .sound(None);

        if let Some(warning) = &copied.warning {
            toast = toast.text2(&format!("Warning: {warning}."));
        }

        // The file is already copied, so a failed notification is not an error.
        let _ = toast.show();
    }

    /// Uses a message box because notifications can be turned off or missed.
    fn show_error(message: &str) {
        let text = to_wide(message);
        let title = to_wide("Copy for AI");

        // SAFETY: both strings are null-terminated and outlive the call.
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
            );
        }
    }

    fn to_wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(Some(0)).collect()
    }
}
