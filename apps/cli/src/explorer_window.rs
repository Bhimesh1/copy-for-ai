//! Finds out which files are selected in the active File Explorer window.

use crate::explorer_selection::{file_paths, sort_by_name};
use anyhow::{Context, Result};
use std::path::PathBuf;
use windows::core::{w, Interface};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CoCreateInstance, IDispatch, IServiceProvider, CLSCTX_LOCAL_SERVER,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IFolderView, IShellBrowser, IShellItemArray, IShellWindows, SID_STopLevelBrowser, ShellWindows,
    CSIDL_DESKTOP, SVGIO_SELECTION, SWC_DESKTOP, SWFO_NEEDDISPATCH,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowExW, GetClassNameW};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExplorerWindow {
    Folder,
    Desktop,
}

/// Whether this is a File Explorer window or the desktop.
pub fn is_explorer(window: HWND) -> bool {
    explorer_window(window).is_some()
}

/// Returns the files selected in a File Explorer window, sorted by name.
///
/// COM must be initialized on this thread.
pub fn selected_files(window: HWND) -> Result<Vec<PathBuf>> {
    // SAFETY: plain COM calls. An invalid window is not found.
    unsafe {
        let browser = match explorer_window(window) {
            Some(ExplorerWindow::Folder) => folder_browser(window),
            Some(ExplorerWindow::Desktop) => desktop_browser().map(Some),
            None => Ok(None),
        };

        let Some(browser) = browser.context("Failed to connect to File Explorer")? else {
            return Ok(Vec::new());
        };

        let mut files = files_in(&browser).context("Failed to read the selected files")?;
        sort_by_name(&mut files);
        Ok(files)
    }
}

fn explorer_window(window: HWND) -> Option<ExplorerWindow> {
    let mut class_name = [0; 64];
    // SAFETY: the buffer is valid, and an invalid window gives a length of 0.
    let length = unsafe { GetClassNameW(window, &mut class_name) };

    explorer_window_from_class(&String::from_utf16_lossy(
        &class_name[..length.max(0) as usize],
    ))
}

fn explorer_window_from_class(class_name: &str) -> Option<ExplorerWindow> {
    match class_name {
        "CabinetWClass" => Some(ExplorerWindow::Folder),
        "Progman" | "WorkerW" => Some(ExplorerWindow::Desktop),
        _ => None,
    }
}

unsafe fn folder_browser(window: HWND) -> windows::core::Result<Option<IShellBrowser>> {
    // On Windows 11, every tab is listed separately with the same main window.
    // The first tab window is the active one.
    let active_tab = FindWindowExW(Some(window), None, w!("ShellTabWindowClass"), None).ok();
    let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;

    for index in 0..windows.Count()? {
        // Windows can close at any time, so skip the ones that do not answer.
        let Ok(browser) = windows
            .Item(&VARIANT::from(index))
            .and_then(|item| top_level_browser(&item))
        else {
            continue;
        };
        let Ok(browser_window) = browser.GetWindow() else {
            continue;
        };

        if browser_window == window || Some(browser_window) == active_tab {
            return Ok(Some(browser));
        }
    }

    Ok(None)
}

unsafe fn desktop_browser() -> windows::core::Result<IShellBrowser> {
    let windows: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
    let mut window = 0;
    let desktop = windows.FindWindowSW(
        &VARIANT::from(CSIDL_DESKTOP as i32),
        &VARIANT::default(),
        SWC_DESKTOP,
        &mut window,
        SWFO_NEEDDISPATCH,
    )?;

    top_level_browser(&desktop)
}

unsafe fn top_level_browser(item: &IDispatch) -> windows::core::Result<IShellBrowser> {
    item.cast::<IServiceProvider>()?
        .QueryService(&SID_STopLevelBrowser)
}

unsafe fn files_in(browser: &IShellBrowser) -> windows::core::Result<Vec<PathBuf>> {
    let view: IFolderView = browser.QueryActiveShellView()?.cast()?;

    // Asking for the items of an empty selection is an error.
    if view.ItemCount(SVGIO_SELECTION)? == 0 {
        return Ok(Vec::new());
    }

    file_paths(&view.Items::<IShellItemArray>(SVGIO_SELECTION)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_explorer_windows() {
        assert_eq!(
            explorer_window_from_class("CabinetWClass"),
            Some(ExplorerWindow::Folder)
        );
        assert_eq!(
            explorer_window_from_class("Progman"),
            Some(ExplorerWindow::Desktop)
        );
        assert_eq!(explorer_window_from_class("Notepad"), None);
    }

    #[test]
    fn a_missing_window_is_not_explorer() {
        assert!(!is_explorer(HWND::default()));
        assert!(selected_files(HWND::default()).unwrap().is_empty());
    }
}
