//! The "Copy for AI" entry in the File Explorer right-click menu.
//!
//! Everything is registered for the current user only, so no administrator
//! rights are needed.

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};
use windows_registry::CURRENT_USER;

/// Identifies the app to Windows, which shows `APP_NAME` on its notifications.
pub const APP_ID: &str = "CopyForAI";
const APP_NAME: &str = "Copy for AI";

const HELPER_FILE_NAME: &str = "copy-for-ai-menu.exe";
const CLASSES_KEY: &str = r"Software\Classes";
const MENU_KEY: &str = r"*\shell\CopyForAI";
const APP_ID_KEY: &str = r"AppUserModelId\CopyForAI";

/// Adds the menu entry, or updates it if this program has moved.
pub fn install() -> Result<()> {
    install_in(CLASSES_KEY, &find_helper()?)
}

/// Removes the menu entry. Returns false if it was not installed.
pub fn remove() -> Result<bool> {
    remove_from(CLASSES_KEY)
}

fn find_helper() -> Result<PathBuf> {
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

fn install_in(classes_key: &str, helper: &Path) -> Result<()> {
    let helper = helper
        .to_str()
        .context("The program's folder name contains unsupported characters")?;

    let write_keys = || -> windows_registry::Result<()> {
        CURRENT_USER
            .create(format!(r"{classes_key}\{APP_ID_KEY}"))?
            .set_string("DisplayName", APP_NAME)?;

        let menu = CURRENT_USER.create(format!(r"{classes_key}\{MENU_KEY}"))?;
        menu.set_string("", APP_NAME)?;
        // Each selected file would start its own copy and replace the previous
        // one on the clipboard, so only offer the entry for a single file.
        menu.set_string("MultiSelectModel", "Single")?;
        menu.create("command")?
            .set_string("", format!(r#""{helper}" "%1""#))
    };

    write_keys().context("Failed to add the right-click menu entry")
}

fn remove_from(classes_key: &str) -> Result<bool> {
    let mut removed = false;

    for key in [MENU_KEY, APP_ID_KEY] {
        let path = format!(r"{classes_key}\{key}");

        if CURRENT_USER.open(&path).is_ok() {
            CURRENT_USER
                .remove_tree(&path)
                .context("Failed to remove the right-click menu entry")?;
            removed = true;
        }
    }

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A registry key outside `Software\Classes` that is deleted after the test.
    struct TestKey(String);

    impl TestKey {
        fn new(name: &str) -> Self {
            Self(format!(
                r"Software\CopyForAI-Test-{}-{name}",
                std::process::id()
            ))
        }
    }

    impl Drop for TestKey {
        fn drop(&mut self) {
            let _ = CURRENT_USER.remove_tree(&self.0);
        }
    }

    #[test]
    fn install_writes_the_menu_entry() {
        let root = TestKey::new("install");
        let helper = Path::new(r"C:\My Tools\copy-for-ai-menu.exe");

        install_in(&root.0, helper).unwrap();

        let menu = CURRENT_USER
            .open(format!(r"{}\{MENU_KEY}", root.0))
            .unwrap();
        assert_eq!(menu.get_string("").unwrap(), "Copy for AI");
        assert_eq!(menu.get_string("MultiSelectModel").unwrap(), "Single");
        assert_eq!(
            menu.open("command").unwrap().get_string("").unwrap(),
            r#""C:\My Tools\copy-for-ai-menu.exe" "%1""#
        );
    }

    #[test]
    fn installing_again_updates_the_program_path() {
        let root = TestKey::new("update");

        install_in(&root.0, Path::new(r"C:\old.exe")).unwrap();
        install_in(&root.0, Path::new(r"C:\new.exe")).unwrap();

        let command = CURRENT_USER
            .open(format!(r"{}\{MENU_KEY}\command", root.0))
            .unwrap();
        assert_eq!(command.get_string("").unwrap(), r#""C:\new.exe" "%1""#);
    }

    #[test]
    fn remove_deletes_only_our_keys() {
        let root = TestKey::new("remove");
        let other = format!(r"{}\*\shell\OtherApp", root.0);
        CURRENT_USER.create(&other).unwrap();
        install_in(&root.0, Path::new(r"C:\app.exe")).unwrap();

        assert!(remove_from(&root.0).unwrap());

        for key in [MENU_KEY, APP_ID_KEY] {
            assert!(CURRENT_USER.open(format!(r"{}\{key}", root.0)).is_err());
        }
        assert!(CURRENT_USER.open(&other).is_ok());
        assert!(!remove_from(&root.0).unwrap());
    }
}
