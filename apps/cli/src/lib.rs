//! Shared by the `copy-for-ai` command and the `copy-for-ai-menu` helper.

pub mod clipboard;
#[cfg(windows)]
pub mod explorer_menu;
#[cfg(windows)]
pub mod explorer_selection;
