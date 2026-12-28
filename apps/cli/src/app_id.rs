//! The name that Windows shows on the app's notifications.
//!
//! The menu entry and the hotkey both need it, so it is only removed when
//! neither is installed.

use windows_registry::{Result, CURRENT_USER};

pub const APP_ID: &str = "CopyForAI";
pub const APP_NAME: &str = "Copy for AI";

const APP_ID_KEY: &str = r"AppUserModelId\CopyForAI";

pub(crate) fn register(classes_key: &str) -> Result<()> {
    CURRENT_USER
        .create(format!(r"{classes_key}\{APP_ID_KEY}"))?
        .set_string("DisplayName", APP_NAME)
}

pub(crate) fn unregister(classes_key: &str) -> Result<()> {
    let path = format!(r"{classes_key}\{APP_ID_KEY}");

    match CURRENT_USER.open(&path) {
        Ok(_) => CURRENT_USER.remove_tree(&path),
        Err(_) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_be_registered_and_unregistered() {
        let root = format!(r"Software\CopyForAI-Test-{}-app-id", std::process::id());
        let key = format!(r"{root}\{APP_ID_KEY}");

        register(&root).unwrap();
        let name = CURRENT_USER.open(&key).unwrap().get_string("DisplayName");
        unregister(&root).unwrap();
        let removed = CURRENT_USER.open(&key).is_err();
        let removed_again = unregister(&root);
        let _ = CURRENT_USER.remove_tree(&root);

        assert_eq!(name.unwrap(), APP_NAME);
        assert!(removed);
        assert!(removed_again.is_ok());
    }
}
