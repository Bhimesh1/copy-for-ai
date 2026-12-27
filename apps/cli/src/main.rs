use anyhow::{Context, Result};
use arboard::Clipboard;
use clap::{Args, Parser, Subcommand, ValueEnum};
use copy_for_ai_core::{
    convert_file, estimate_tokens, format_document, ConvertedDocument, OutputFormat, OutputStyle,
};
use std::path::{Path, PathBuf};

#[derive(Debug, Parser)]
#[command(name = "copy-for-ai")]
#[command(about = "Convert files into AI-ready Markdown or text")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Convert a file and print the result
    Convert {
        #[command(flatten)]
        options: ConvertOptions,

        /// Print only the estimated token count
        #[arg(long)]
        tokens_only: bool,
    },

    /// Convert a file and copy the result to the clipboard
    Copy {
        #[command(flatten)]
        options: ConvertOptions,
    },
}

#[derive(Debug, Args)]
struct ConvertOptions {
    /// File to convert
    path: PathBuf,

    /// Output format
    #[arg(long, value_enum, default_value_t = CliOutputFormat::Markdown)]
    format: CliOutputFormat,

    /// Output style
    #[arg(long, value_enum, default_value_t = CliOutputStyle::Clean)]
    style: CliOutputStyle,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliOutputFormat {
    Markdown,
    Text,
    Prompt,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CliOutputStyle {
    Clean,
    Compact,
    Detailed,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Convert {
            options,
            tokens_only,
        } => {
            let document = load_document(&options.path)?;

            if tokens_only {
                println!("{}", estimate_tokens(&document.content));
                return Ok(());
            }

            let output = format_document(&document, options.format.into(), options.style.into());
            println!("{output}");
        }

        Commands::Copy { options } => {
            let document = load_document(&options.path)?;
            let output = format_document(&document, options.format.into(), options.style.into());
            let token_count = estimate_tokens(&output);

            copy_to_clipboard(output)?;
            println!(
                "Copied {} to the clipboard (~{token_count} tokens)",
                document.file_name
            );
        }
    }

    Ok(())
}

fn load_document(path: &Path) -> Result<ConvertedDocument> {
    let document = convert_file(path)?;

    if document.encoding_guessed {
        eprintln!(
            "Warning: {} is not UTF-8, so it was read as Windows-1252. Check that special characters look right.",
            document.file_name
        );
    }

    Ok(document)
}

fn copy_to_clipboard(text: String) -> Result<()> {
    Clipboard::new()
        .context("Failed to open the clipboard")?
        .set_text(text)
        .context("Failed to copy to the clipboard")
}

impl From<CliOutputFormat> for OutputFormat {
    fn from(value: CliOutputFormat) -> Self {
        match value {
            CliOutputFormat::Markdown => OutputFormat::Markdown,
            CliOutputFormat::Text => OutputFormat::PlainText,
            CliOutputFormat::Prompt => OutputFormat::PromptWrappedMarkdown,
        }
    }
}

impl From<CliOutputStyle> for OutputStyle {
    fn from(value: CliOutputStyle) -> Self {
        match value {
            CliOutputStyle::Clean => OutputStyle::Clean,
            CliOutputStyle::Compact => OutputStyle::Compact,
            CliOutputStyle::Detailed => OutputStyle::Detailed,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_uses_clean_markdown_by_default() {
        let cli = Cli::try_parse_from(["copy-for-ai", "copy", "notes.md"]).unwrap();

        let Commands::Copy { options } = cli.command else {
            panic!("expected the copy command");
        };

        assert_eq!(options.path, PathBuf::from("notes.md"));
        assert!(matches!(options.format, CliOutputFormat::Markdown));
        assert!(matches!(options.style, CliOutputStyle::Clean));
    }

    #[test]
    fn copy_accepts_format_and_style() {
        let cli = Cli::try_parse_from([
            "copy-for-ai",
            "copy",
            "notes.md",
            "--format",
            "prompt",
            "--style",
            "compact",
        ])
        .unwrap();

        let Commands::Copy { options } = cli.command else {
            panic!("expected the copy command");
        };

        assert!(matches!(options.format, CliOutputFormat::Prompt));
        assert!(matches!(options.style, CliOutputStyle::Compact));
    }

    #[test]
    fn copy_requires_a_file() {
        assert!(Cli::try_parse_from(["copy-for-ai", "copy"]).is_err());
    }

    /// Replaces the clipboard contents, so it only runs when asked for:
    /// `cargo test -- --ignored`
    #[test]
    #[ignore = "needs a desktop session and replaces the clipboard contents"]
    fn copied_text_can_be_read_back() {
        let text = "Copy for AI: Grüße, नमस्ते 👋\nsecond line";

        copy_to_clipboard(text.to_string()).unwrap();

        assert_eq!(Clipboard::new().unwrap().get_text().unwrap(), text);
    }
}
