use crate::converter::ConvertedDocument;
use crate::file_type::FileType;
use crate::token_estimator::estimate_tokens;

#[derive(Debug, Clone, Copy)]
pub enum OutputFormat {
    Markdown,
    PlainText,
    PromptWrappedMarkdown,
}

#[derive(Debug, Clone, Copy)]
pub enum OutputStyle {
    Clean,
    Compact,
    Detailed,
}

pub fn format_document(
    document: &ConvertedDocument,
    output_format: OutputFormat,
    output_style: OutputStyle,
) -> String {
    match output_format {
        OutputFormat::Markdown => format_markdown(document, output_style),
        OutputFormat::PlainText => format_plain_text(document, output_style),
        OutputFormat::PromptWrappedMarkdown => {
            format_prompt_wrapped_markdown(document, output_style)
        }
    }
}

/// Combines several files into one text, in the given order.
///
/// A single file gives the same result as `format_document`.
pub fn format_documents(
    documents: &[ConvertedDocument],
    output_format: OutputFormat,
    output_style: OutputStyle,
) -> String {
    if let [document] = documents {
        return format_document(document, output_format, output_style);
    }

    let format_each = |format: fn(&ConvertedDocument, OutputStyle) -> String| {
        documents
            .iter()
            .map(|document| format(document, output_style))
            .collect::<Vec<_>>()
            .join("\n\n")
    };

    match output_format {
        OutputFormat::Markdown => format_each(format_markdown),
        OutputFormat::PlainText => format_each(format_plain_text),
        OutputFormat::PromptWrappedMarkdown => format!(
            "I extracted the following content from {} files. Please use it as context.\n\n{}",
            documents.len(),
            format_each(wrap_in_document_tag)
        ),
    }
}

fn format_markdown(document: &ConvertedDocument, output_style: OutputStyle) -> String {
    let content = markdown_content(document);

    match output_style {
        OutputStyle::Compact => content,

        OutputStyle::Clean => {
            format!("# Extracted from: {}\n\n{}", document.file_name, content)
        }

        OutputStyle::Detailed => {
            let estimated_tokens = estimate_tokens(&document.content);

            format!(
                "# Extracted from: {}\n\n- File type: {}\n- Estimated tokens: ~{}\n\n---\n\n{}",
                document.file_name,
                document.file_extension.as_deref().unwrap_or("unknown"),
                estimated_tokens,
                content
            )
        }
    }
}

fn format_plain_text(document: &ConvertedDocument, output_style: OutputStyle) -> String {
    let content = trim_content(document.plain_text.as_ref().unwrap_or(&document.content));

    match output_style {
        OutputStyle::Compact => content.to_string(),

        OutputStyle::Clean => {
            format!("Extracted from: {}\n\n{}", document.file_name, content)
        }

        OutputStyle::Detailed => {
            let estimated_tokens = estimate_tokens(&document.content);

            format!(
                "Extracted from: {}\nFile type: {}\nEstimated tokens: ~{}\n\n{}",
                document.file_name,
                document.file_extension.as_deref().unwrap_or("unknown"),
                estimated_tokens,
                content
            )
        }
    }
}

/// Returns the content as Markdown, with code and data inside a code block.
fn markdown_content(document: &ConvertedDocument) -> String {
    let content = trim_content(&document.content);

    match document.file_type {
        FileType::Text | FileType::Pdf => content.to_string(),
        FileType::Code(language) => {
            let fence = "`".repeat(longest_backtick_run(content).max(2) + 1);
            format!("{fence}{language}\n{content}\n{fence}")
        }
    }
}

/// Removes surrounding blank lines but keeps the first line's indentation.
fn trim_content(content: &str) -> &str {
    let content = content.trim_end();
    let first_text = content.len() - content.trim_start().len();
    let line_start = content[..first_text]
        .rfind('\n')
        .map_or(0, |index| index + 1);

    &content[line_start..]
}

fn longest_backtick_run(content: &str) -> usize {
    content
        .split(|character| character != '`')
        .map(str::len)
        .max()
        .unwrap_or(0)
}

fn format_prompt_wrapped_markdown(
    document: &ConvertedDocument,
    output_style: OutputStyle,
) -> String {
    format!(
        "I extracted the following content from a file. Please use it as context.\n\n{}",
        wrap_in_document_tag(document, output_style)
    )
}

fn wrap_in_document_tag(document: &ConvertedDocument, output_style: OutputStyle) -> String {
    let formatted = format_markdown(document, output_style);

    format!("<document>\n{}\n</document>", formatted.trim())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn document(file_name: &str, file_type: FileType, content: &str) -> ConvertedDocument {
        ConvertedDocument {
            source_path: PathBuf::from(file_name),
            file_name: file_name.to_string(),
            file_extension: file_name.rsplit_once('.').map(|(_, end)| end.to_string()),
            file_type,
            content: content.to_string(),
            plain_text: None,
            warning: None,
        }
    }

    #[test]
    fn markdown_keeps_text_files_unfenced() {
        let document = document("notes.md", FileType::Text, "\n# Title\n\nBody\n");

        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Clean),
            "# Extracted from: notes.md\n\n# Title\n\nBody"
        );
    }

    #[test]
    fn markdown_puts_code_in_a_labelled_block() {
        let document = document("main.rs", FileType::Code("rust"), "fn main() {}\n");

        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Clean),
            "# Extracted from: main.rs\n\n```rust\nfn main() {}\n```"
        );
        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Compact),
            "```rust\nfn main() {}\n```"
        );
    }

    #[test]
    fn code_block_fence_is_longer_than_backticks_in_the_content() {
        let document = document("a.py", FileType::Code("python"), "x = '````'");

        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Compact),
            "`````python\nx = '````'\n`````"
        );
    }

    #[test]
    fn plain_text_has_no_code_block_and_keeps_indentation() {
        let document = document(
            "a.py",
            FileType::Code("python"),
            "\r\n\n    x = 1\n    y = 2\n",
        );

        assert_eq!(
            format_document(&document, OutputFormat::PlainText, OutputStyle::Compact),
            "    x = 1\n    y = 2"
        );
    }

    #[test]
    fn plain_text_version_is_used_only_for_plain_text() {
        let mut document = document("report.pdf", FileType::Pdf, "# Title");
        document.plain_text = Some("Title".to_string());

        assert_eq!(
            format_document(&document, OutputFormat::PlainText, OutputStyle::Compact),
            "Title"
        );
        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Compact),
            "# Title"
        );
    }

    #[test]
    fn detailed_style_includes_metadata() {
        let document = document("data.csv", FileType::Code("csv"), "a,b\n1,2");

        assert_eq!(
            format_document(&document, OutputFormat::Markdown, OutputStyle::Detailed),
            "# Extracted from: data.csv\n\n- File type: csv\n- Estimated tokens: ~2\n\n---\n\n```csv\na,b\n1,2\n```"
        );
    }

    #[test]
    fn prompt_format_wraps_the_markdown() {
        let document = document("main.rs", FileType::Code("rust"), "fn main() {}");
        let output = format_document(
            &document,
            OutputFormat::PromptWrappedMarkdown,
            OutputStyle::Compact,
        );

        assert!(output.ends_with("<document>\n```rust\nfn main() {}\n```\n</document>"));
    }

    #[test]
    fn several_files_are_combined_in_order() {
        let documents = [
            document("notes.md", FileType::Text, "Hello\n"),
            document("main.rs", FileType::Code("rust"), "fn main() {}\n"),
        ];
        let format = |format| format_documents(&documents, format, OutputStyle::Clean);

        assert_eq!(
            format(OutputFormat::Markdown),
            "# Extracted from: notes.md\n\nHello\n\n# Extracted from: main.rs\n\n```rust\nfn main() {}\n```"
        );
        assert_eq!(
            format(OutputFormat::PlainText),
            "Extracted from: notes.md\n\nHello\n\nExtracted from: main.rs\n\nfn main() {}"
        );
        assert_eq!(
            format(OutputFormat::PromptWrappedMarkdown),
            "I extracted the following content from 2 files. Please use it as context.\n\n<document>\n# Extracted from: notes.md\n\nHello\n</document>\n\n<document>\n# Extracted from: main.rs\n\n```rust\nfn main() {}\n```\n</document>"
        );
    }

    #[test]
    fn one_file_is_formatted_the_same_way_as_before() {
        let documents = [document("notes.md", FileType::Text, "Hello")];

        for format in [
            OutputFormat::Markdown,
            OutputFormat::PlainText,
            OutputFormat::PromptWrappedMarkdown,
        ] {
            assert_eq!(
                format_documents(&documents, format, OutputStyle::Clean),
                format_document(&documents[0], format, OutputStyle::Clean)
            );
        }
    }

    #[test]
    fn handles_empty_and_blank_files() {
        for content in ["", " \n\t\n"] {
            let document = document("empty.txt", FileType::Text, content);

            assert_eq!(
                format_document(&document, OutputFormat::Markdown, OutputStyle::Compact),
                ""
            );
        }
    }
}
