use anyhow::{Context, Result};
use arboard::Clipboard;
use copy_for_ai_core::{convert_file, estimate_tokens, format_document, OutputFormat, OutputStyle};
use std::path::Path;

/// What was copied, for telling the user about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopiedFile {
    pub file_name: String,
    pub token_count: usize,
    /// Something the user should know, such as text that may be missing.
    pub warning: Option<String>,
}

/// Converts a file and puts the result on the clipboard.
pub fn copy_file(path: &Path, format: OutputFormat, style: OutputStyle) -> Result<CopiedFile> {
    let document = convert_file(path)?;
    let output = format_document(&document, format, style);
    let token_count = estimate_tokens(&output);

    copy_text(output)?;

    Ok(CopiedFile {
        file_name: document.file_name,
        token_count,
        warning: document.warning,
    })
}

fn copy_text(text: String) -> Result<()> {
    Clipboard::new()
        .context("Failed to open the clipboard")?
        .set_text(text)
        .context("Failed to copy to the clipboard")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Replaces the clipboard contents, so it only runs when asked for:
    /// `cargo test -- --ignored`
    #[test]
    #[ignore = "needs a desktop session and replaces the clipboard contents"]
    fn copied_text_can_be_read_back() {
        let text = "Copy for AI: Grüße, नमस्ते 👋\nsecond line";

        copy_text(text.to_string()).unwrap();

        assert_eq!(Clipboard::new().unwrap().get_text().unwrap(), text);
    }
}
