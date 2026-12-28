use anyhow::{bail, Context, Result};
use std::path::PathBuf;

const HELPER_FILE_NAME: &str = "copy-for-ai-menu.exe";

/// Finds the program that the menu entry and the hotkey start.
pub(crate) fn find_helper() -> Result<PathBuf> {
    let helper = std::env::current_exe()
        .context("Failed to find the location of this program")?
        .with_file_name(HELPER_FILE_NAME);

    if !helper.is_file() {
        bail!(
            "{} was not found. It must be in the same folder as this program; `cargo build` creates both.",
            helper.display()
        );
    }

    Ok(helper)
}
