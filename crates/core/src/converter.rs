use crate::file_type::{detect_file_type, FileType};
use crate::text_decoder::decode_text;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct ConvertedDocument {
    pub source_path: PathBuf,
    pub file_name: String,
    pub file_extension: Option<String>,
    pub file_type: FileType,
    /// True if the text encoding was a guess, so some characters may be wrong.
    pub encoding_guessed: bool,
    pub content: String,
}

pub fn convert_file(path: impl AsRef<Path>) -> Result<ConvertedDocument> {
    let path = path.as_ref();

    if !path.exists() {
        bail!("File does not exist: {}", path.display());
    }

    if !path.is_file() {
        bail!("Path is not a file: {}", path.display());
    }

    let file_extension = path
        .extension()
        .and_then(|value| value.to_str())
        .map(|value| value.to_lowercase());

    let Some(file_type) = detect_file_type(path) else {
        match file_extension {
            Some(extension) => bail!("Unsupported file type for now: .{extension}"),
            None => bail!("Unsupported file without an extension: {}", path.display()),
        }
    };

    let bytes =
        fs::read(path).with_context(|| format!("Failed to read file: {}", path.display()))?;
    let decoded =
        decode_text(&bytes).with_context(|| format!("Failed to read file: {}", path.display()))?;

    let file_name = path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("unknown")
        .to_string();

    Ok(ConvertedDocument {
        source_path: path.to_path_buf(),
        file_name,
        file_extension,
        file_type,
        encoding_guessed: decoded.encoding_guessed,
        content: decoded.content,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn convert(name: &str, bytes: &[u8]) -> Result<ConvertedDocument> {
        let directory = TempDir::new().unwrap();
        let path = directory.path().join(name);
        fs::write(&path, bytes).unwrap();
        convert_file(&path)
    }

    #[test]
    fn converts_a_code_file() {
        let document = convert("Main.RS", b"fn main() {}\n").unwrap();

        assert_eq!(document.file_name, "Main.RS");
        assert_eq!(document.file_extension.as_deref(), Some("rs"));
        assert_eq!(document.file_type, FileType::Code("rust"));
        assert_eq!(document.content, "fn main() {}\n");
        assert!(!document.encoding_guessed);
    }

    #[test]
    fn reports_a_guessed_encoding() {
        let document = convert("notes.txt", b"Gr\xFC\xDFe").unwrap();

        assert_eq!(document.content, "Grüße");
        assert!(document.encoding_guessed);
    }

    #[test]
    fn rejects_unsupported_and_binary_files() {
        let unsupported = convert("photo.png", b"data").unwrap_err();
        assert!(unsupported.to_string().contains(".png"));

        let binary = convert("notes.txt", b"\x00\x01").unwrap_err();
        assert!(format!("{binary:#}").contains("binary"));
    }

    #[test]
    fn rejects_missing_files_and_folders() {
        let directory = TempDir::new().unwrap();

        assert!(convert_file(directory.path().join("missing.txt")).is_err());
        assert!(convert_file(directory.path()).is_err());
    }
}
