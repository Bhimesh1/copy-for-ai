//! Shared by the `copy-for-ai` command and the `copy-for-ai-menu` helper.

pub mod clipboard;

#[cfg(windows)]
pub mod app_id;
#[cfg(windows)]
pub mod explorer_menu;
#[cfg(windows)]
pub mod explorer_selection;
#[cfg(windows)]
mod explorer_window;
#[cfg(windows)]
mod helper;
#[cfg(windows)]
pub mod hotkey;
