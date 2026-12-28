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
    use anyhow::Result;
    use copy_for_ai::clipboard::{copy_files, CopiedFiles};
    use copy_for_ai::explorer_menu::APP_ID;
    use copy_for_ai::explorer_selection::{is_server_argument, receive_files};
    use copy_for_ai_core::{OutputFormat, OutputStyle};
    use std::path::PathBuf;
    use tauri_winrt_notification::Toast;
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    pub fn run() {
        match copy_selected_files() {
            Ok(Some(copied)) => show_success(&copied),
            Ok(None) => {}
            Err(error) => {
                show_error(&format!("{error:#}"));
                std::process::exit(1);
            }
        }
    }

    /// Returns `None` if File Explorer did not send any files.
    fn copy_selected_files() -> Result<Option<CopiedFiles>> {
        let mut paths: Vec<PathBuf> = std::env::args_os().skip(1).map(PathBuf::from).collect();

        if let [argument] = paths.as_slice() {
            if argument.to_str().is_some_and(is_server_argument) {
                match receive_files()? {
                    Some(files) => paths = files,
                    None => return Ok(None),
                }
            }
        }

        copy_files(&paths, OutputFormat::Markdown, OutputStyle::Clean).map(Some)
    }

    fn show_success(copied: &CopiedFiles) {
        let mut toast = Toast::new(APP_ID)
            .title("Copied for AI")
            .text1(&format!(
                "{} (~{} tokens)",
                copied.description(),
                copied.token_count
            ))
            .sound(None);

        if let Some(problems) = describe_problems(copied) {
            toast = toast.text2(&problems);
        }

        // The files are already copied, so a failed notification is not an error.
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
                &HSTRING::from("Copy for AI"),
                MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
            );
        }
    }
}
