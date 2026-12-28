//! The "Copy for AI" entry in the File Explorer right-click menu.
//!
//! Everything is registered for the current user only, so no administrator
//! rights are needed.

use crate::app_id::{self, APP_NAME};
use crate::explorer_selection::CLASS_ID;
use crate::helper::find_helper;
use crate::hotkey;
use anyhow::{Context, Result};
use std::path::Path;
use windows_registry::CURRENT_USER;

const CLASSES_KEY: &str = r"Software\Classes";
const MENU_KEY: &str = r"*\shell\CopyForAI";

/// The program that Windows starts to receive the selected files.
fn class_key() -> String {
    format!(r"CLSID\{{{CLASS_ID:?}}}")
}

/// Adds the menu entry, or updates it if this program has moved.
pub fn install() -> Result<()> {
    install_in(CLASSES_KEY, &find_helper()?)
}

/// Removes the menu entry. Returns false if it was not installed.
pub fn remove() -> Result<bool> {
    let removed = remove_from(CLASSES_KEY)?;

    if !hotkey::is_installed() {
        app_id::unregister(CLASSES_KEY).context("Failed to remove the notification settings")?;
    }

    Ok(removed)
}

pub(crate) fn is_installed() -> bool {
    CURRENT_USER
        .open(format!(r"{CLASSES_KEY}\{MENU_KEY}"))
        .is_ok()
}

fn install_in(classes_key: &str, helper: &Path) -> Result<()> {
    let helper = helper
        .to_str()
        .context("The program's folder name contains unsupported characters")?;

    let write_keys = || -> windows_registry::Result<()> {
        app_id::register(classes_key)?;

        let class = CURRENT_USER.create(format!(r"{classes_key}\{}", class_key()))?;
        class.set_string("", APP_NAME)?;
        class
            .create("LocalServer32")?
            .set_string("", format!(r#""{helper}""#))?;

        let menu = CURRENT_USER.create(format!(r"{classes_key}\{MENU_KEY}"))?;
        menu.set_string("", APP_NAME)?;
        // Offer the entry for any number of selected files.
        menu.set_string("MultiSelectModel", "Player")?;

        // Version 0.1 stored a command line here.
        let _ = menu.remove_tree("command");
        menu.create("command")?
            .set_string("DelegateExecute", format!("{{{CLASS_ID:?}}}"))
    };

    write_keys().context("Failed to add the right-click menu entry")
}

fn remove_from(classes_key: &str) -> Result<bool> {
    let mut removed = false;

    for key in [MENU_KEY, &class_key()] {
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

    fn server_program(root: &TestKey) -> String {
        CURRENT_USER
            .open(format!(r"{}\{}\LocalServer32", root.0, class_key()))
            .unwrap()
            .get_string("")
            .unwrap()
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
        assert_eq!(menu.get_string("MultiSelectModel").unwrap(), "Player");
        assert_eq!(
            menu.open("command")
                .unwrap()
                .get_string("DelegateExecute")
                .unwrap(),
            "{C68EDFF8-B139-433C-A2F6-FA8E4C02BBD1}"
        );
        assert_eq!(
            server_program(&root),
            r#""C:\My Tools\copy-for-ai-menu.exe""#
        );
    }

    #[test]
    fn installing_again_updates_the_program_path() {
        let root = TestKey::new("update");

        install_in(&root.0, Path::new(r"C:\old.exe")).unwrap();
        install_in(&root.0, Path::new(r"C:\new.exe")).unwrap();

        assert_eq!(server_program(&root), r#""C:\new.exe""#);
    }

    #[test]
    fn install_replaces_the_entry_from_version_0_1() {
        let root = TestKey::new("upgrade");
        let command = format!(r"{}\{MENU_KEY}\command", root.0);
        CURRENT_USER
            .create(&command)
            .unwrap()
            .set_string("", r#""C:\old.exe" "%1""#)
            .unwrap();

        install_in(&root.0, Path::new(r"C:\new.exe")).unwrap();

        let command = CURRENT_USER.open(&command).unwrap();
        assert!(command.get_string("").is_err());
        assert!(command.get_string("DelegateExecute").is_ok());
    }

    #[test]
    fn remove_deletes_only_our_keys() {
        let root = TestKey::new("remove");
        let other = format!(r"{}\*\shell\OtherApp", root.0);
        CURRENT_USER.create(&other).unwrap();
        install_in(&root.0, Path::new(r"C:\app.exe")).unwrap();

        assert!(remove_from(&root.0).unwrap());

        for key in [MENU_KEY, &class_key()] {
            assert!(CURRENT_USER.open(format!(r"{}\{key}", root.0)).is_err());
        }
        assert!(CURRENT_USER.open(&other).is_ok());
        assert!(!remove_from(&root.0).unwrap());
    }
}
