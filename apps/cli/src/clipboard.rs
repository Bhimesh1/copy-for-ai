use anyhow::{bail, Context, Result};
use arboard::Clipboard;
use copy_for_ai_core::{
    convert_file, estimate_tokens, format_documents, OutputFormat, OutputStyle,
};
use std::path::Path;

/// How many files an error message lists before it only counts them.
const MAX_LISTED_FILES: usize = 10;

/// What was copied, for telling the user about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopiedFiles {
    pub file_names: Vec<String>,
    pub token_count: usize,
    /// Things the user should know, such as text that may be missing.
    pub warnings: Vec<String>,
    pub skipped: Vec<SkippedFile>,
}

/// A file that could not be converted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkippedFile {
    pub file_name: String,
    pub reason: String,
}

impl CopiedFiles {
    /// The file name, or the number of files if there are several.
    pub fn description(&self) -> String {
        match self.file_names.as_slice() {
            [file_name] => file_name.clone(),
            file_names => format!("{} files", file_names.len()),
        }
    }
}

/// Converts files and puts the combined result on the clipboard.
///
/// Files that cannot be converted are skipped. If there is nothing to copy,
/// this fails and leaves the clipboard unchanged.
pub fn copy_files(
    paths: &[impl AsRef<Path>],
    format: OutputFormat,
    style: OutputStyle,
) -> Result<CopiedFiles> {
    let (output, copied) = convert_files(paths, format, style)?;

    copy_text(output)?;

    Ok(copied)
}

fn convert_files(
    paths: &[impl AsRef<Path>],
    format: OutputFormat,
    style: OutputStyle,
) -> Result<(String, CopiedFiles)> {
    // With a single file, its error says everything.
    if let [path] = paths {
        let document = convert_file(path)?;
        let output = format_documents(std::slice::from_ref(&document), format, style);
        let copied = CopiedFiles {
            token_count: estimate_tokens(&output),
            file_names: vec![document.file_name],
            warnings: document.warning.into_iter().collect(),
            skipped: Vec::new(),
        };

        return Ok((output, copied));
    }

    let mut documents = Vec::new();
    let mut skipped = Vec::new();

    for path in paths {
        let path = path.as_ref();

        match convert_file(path) {
            Ok(document) => documents.push(document),
            Err(error) => skipped.push(SkippedFile {
                file_name: path
                    .file_name()
                    .unwrap_or(path.as_os_str())
                    .to_string_lossy()
                    .into_owned(),
                reason: format!("{error:#}"),
            }),
        }
    }

    if documents.is_empty() {
        bail!("{}", nothing_copied_message(&skipped));
    }

    let output = format_documents(&documents, format, style);
    let copied = CopiedFiles {
        token_count: estimate_tokens(&output),
        warnings: documents
            .iter()
            .filter_map(|document| {
                let warning = document.warning.as_ref()?;
                Some(format!("{}: {warning}", document.file_name))
            })
            .collect(),
        file_names: documents
            .into_iter()
            .map(|document| document.file_name)
            .collect(),
        skipped,
    };

    Ok((output, copied))
}

fn nothing_copied_message(skipped: &[SkippedFile]) -> String {
    if skipped.is_empty() {
        return "No files were selected".to_string();
    }

    let mut message = "None of the files could be copied:".to_string();

    for file in skipped.iter().take(MAX_LISTED_FILES) {
        message += &format!("\n- {}: {}", file.file_name, file.reason);
    }

    if skipped.len() > MAX_LISTED_FILES {
        message += &format!("\n- and {} more", skipped.len() - MAX_LISTED_FILES);
    }

    message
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
    use std::fs;
    use std::path::PathBuf;
    use tempfile::TempDir;

    fn convert(files: &[(&str, &[u8])]) -> Result<(String, CopiedFiles)> {
        let directory = TempDir::new().unwrap();
        let paths: Vec<PathBuf> = files
            .iter()
            .map(|(name, bytes)| {
                let path = directory.path().join(name);
                fs::write(&path, bytes).unwrap();
                path
            })
            .collect();

        convert_files(&paths, OutputFormat::Markdown, OutputStyle::Clean)
    }

    #[test]
    fn combines_files_in_the_given_order() {
        let (output, copied) = convert(&[("b.md", b"second"), ("a.md", b"first")]).unwrap();

        assert_eq!(
            output,
            "# Extracted from: b.md\n\nsecond\n\n# Extracted from: a.md\n\nfirst"
        );
        assert_eq!(copied.file_names, ["b.md", "a.md"]);
        assert_eq!(copied.token_count, estimate_tokens(&output));
        assert_eq!(copied.description(), "2 files");
        assert!(copied.warnings.is_empty() && copied.skipped.is_empty());
    }

    #[test]
    fn skips_files_that_cannot_be_converted() {
        let (output, copied) = convert(&[
            ("photo.png", b"data"),
            ("notes.txt", b"Gr\xFC\xDFe"),
            ("bad.txt", b"\x00\x01"),
        ])
        .unwrap();

        assert_eq!(output, "# Extracted from: notes.txt\n\nGrüße");
        assert_eq!(copied.description(), "notes.txt");
        assert!(copied.warnings[0].starts_with("notes.txt: "));

        let skipped: Vec<_> = copied.skipped.iter().map(|file| &file.file_name).collect();
        assert_eq!(skipped, ["photo.png", "bad.txt"]);
        assert!(copied.skipped[0].reason.contains(".png"));
    }

    #[test]
    fn fails_if_no_file_can_be_converted() {
        let files: Vec<_> = (0..12).map(|index| format!("{index}.png")).collect();
        let files: Vec<_> = files
            .iter()
            .map(|name| (name.as_str(), b"x".as_slice()))
            .collect();
        let message = convert(&files).unwrap_err().to_string();

        assert!(message.contains("- 0.png: Unsupported"));
        assert!(!message.contains("10.png"));
        assert!(message.ends_with("- and 2 more"));
        assert!(convert(&[]).is_err());
    }

    #[test]
    fn a_single_file_reports_its_own_error_and_warning() {
        let error = convert(&[("photo.png", b"data")]).unwrap_err();
        assert!(error.to_string().starts_with("Unsupported file type"));

        let (_, copied) = convert(&[("notes.txt", b"Gr\xFC\xDFe")]).unwrap();
        assert!(copied.warnings[0].starts_with("the file is not UTF-8"));
    }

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
