use std::path::Path;

/// How a supported file should be presented in Markdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileType {
    /// Prose that is already readable as-is, such as Markdown or plain text.
    Text,
    /// A PDF, whose text is extracted as Markdown.
    Pdf,
    /// Code or data, shown in a code block with this language label.
    Code(&'static str),
}

/// Detects the file type from the file name. Returns `None` if it is unsupported.
pub fn detect_file_type(path: &Path) -> Option<FileType> {
    use FileType::{Code, Pdf, Text};

    let file_name = path.file_name()?.to_str()?.to_lowercase();

    match file_name.as_str() {
        "readme" | "license" | "changelog" => return Some(Text),
        "dockerfile" => return Some(Code("dockerfile")),
        "makefile" => return Some(Code("makefile")),
        ".gitignore" | ".dockerignore" | ".editorconfig" => return Some(Code("text")),
        _ => {}
    }

    let extension = path.extension()?.to_str()?.to_lowercase();

    let file_type = match extension.as_str() {
        "txt" | "md" | "markdown" => Text,
        "pdf" => Pdf,

        // Data and configuration
        "json" => Code("json"),
        "jsonc" => Code("jsonc"),
        "jsonl" | "ndjson" => Code("jsonl"),
        "csv" => Code("csv"),
        "tsv" => Code("tsv"),
        "yaml" | "yml" => Code("yaml"),
        "toml" => Code("toml"),
        "xml" => Code("xml"),
        "ini" | "cfg" | "conf" => Code("ini"),
        "log" => Code("text"),

        // Web
        "html" | "htm" => Code("html"),
        "css" => Code("css"),
        "scss" => Code("scss"),
        "js" | "mjs" | "cjs" => Code("javascript"),
        "jsx" => Code("jsx"),
        "ts" | "mts" | "cts" => Code("typescript"),
        "tsx" => Code("tsx"),
        "vue" => Code("vue"),
        "svelte" => Code("svelte"),

        // Programming languages
        "rs" => Code("rust"),
        "py" => Code("python"),
        "java" => Code("java"),
        "kt" | "kts" => Code("kotlin"),
        "c" | "h" => Code("c"),
        "cpp" | "cc" | "cxx" | "hpp" => Code("cpp"),
        "cs" => Code("csharp"),
        "go" => Code("go"),
        "rb" => Code("ruby"),
        "php" => Code("php"),
        "swift" => Code("swift"),
        "dart" => Code("dart"),
        "lua" => Code("lua"),
        "r" => Code("r"),
        "sql" => Code("sql"),

        // Scripts
        "sh" | "bash" => Code("bash"),
        "ps1" | "psm1" => Code("powershell"),
        "bat" | "cmd" => Code("batch"),

        _ => return None,
    };

    Some(file_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn detect(name: &str) -> Option<FileType> {
        detect_file_type(Path::new(name))
    }

    #[test]
    fn detects_text_and_code_files() {
        assert_eq!(detect("notes.txt"), Some(FileType::Text));
        assert_eq!(detect("notes.md"), Some(FileType::Text));
        assert_eq!(detect("report.pdf"), Some(FileType::Pdf));
        assert_eq!(detect("src/main.rs"), Some(FileType::Code("rust")));
        assert_eq!(detect("data.csv"), Some(FileType::Code("csv")));
    }

    #[test]
    fn ignores_letter_case() {
        assert_eq!(detect("SCRIPT.PY"), Some(FileType::Code("python")));
        assert_eq!(detect("LICENSE"), Some(FileType::Text));
    }

    #[test]
    fn detects_files_without_an_extension_by_name() {
        assert_eq!(detect("Dockerfile"), Some(FileType::Code("dockerfile")));
        assert_eq!(detect(".gitignore"), Some(FileType::Code("text")));
    }

    #[test]
    fn rejects_unsupported_files() {
        assert_eq!(detect("photo.png"), None);
        assert_eq!(detect("unknown"), None);
        // May contain secrets, so it is left out on purpose.
        assert_eq!(detect(".env"), None);
    }
}
