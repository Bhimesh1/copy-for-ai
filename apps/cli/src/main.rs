use anyhow::Result;
use clap::{Args, Parser, Subcommand, ValueEnum};
use copy_for_ai::clipboard::copy_file;
use copy_for_ai_core::{convert_file, estimate_tokens, format_document, OutputFormat, OutputStyle};
use std::path::PathBuf;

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

    /// Add or remove the File Explorer right-click menu entry (Windows only)
    Menu {
        #[command(subcommand)]
        action: MenuAction,
    },
}

#[derive(Debug, Clone, Copy, Subcommand)]
enum MenuAction {
    /// Add "Copy for AI" to the right-click menu
    Install,

    /// Remove "Copy for AI" from the right-click menu
    Remove,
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
            let document = convert_file(&options.path)?;

            if document.encoding_guessed {
                warn_about_guessed_encoding(&document.file_name);
            }

            if tokens_only {
                println!("{}", estimate_tokens(&document.content));
                return Ok(());
            }

            let output = format_document(&document, options.format.into(), options.style.into());
            println!("{output}");
        }

        Commands::Copy { options } => {
            let copied = copy_file(&options.path, options.format.into(), options.style.into())?;

            if copied.encoding_guessed {
                warn_about_guessed_encoding(&copied.file_name);
            }

            println!(
                "Copied {} to the clipboard (~{} tokens)",
                copied.file_name, copied.token_count
            );
        }

        Commands::Menu { action } => run_menu_action(action)?,
    }

    Ok(())
}

fn warn_about_guessed_encoding(file_name: &str) {
    eprintln!(
        "Warning: {file_name} is not UTF-8, so it was read as Windows-1252. Check that special characters look right."
    );
}

#[cfg(windows)]
fn run_menu_action(action: MenuAction) -> Result<()> {
    use copy_for_ai::explorer_menu;

    match action {
        MenuAction::Install => {
            explorer_menu::install()?;
            println!("Added \"Copy for AI\" to the File Explorer right-click menu.");
            println!("On Windows 11, it is under \"Show more options\" (Shift+F10).");
        }
        MenuAction::Remove => {
            if explorer_menu::remove()? {
                println!("Removed \"Copy for AI\" from the right-click menu.");
            } else {
                println!("\"Copy for AI\" was not in the right-click menu.");
            }
        }
    }

    Ok(())
}

#[cfg(not(windows))]
fn run_menu_action(_action: MenuAction) -> Result<()> {
    anyhow::bail!("The right-click menu is only available on Windows")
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

    #[test]
    fn menu_can_be_installed_and_removed() {
        let install = Cli::try_parse_from(["copy-for-ai", "menu", "install"]).unwrap();
        let remove = Cli::try_parse_from(["copy-for-ai", "menu", "remove"]).unwrap();

        assert!(matches!(
            install.command,
            Commands::Menu {
                action: MenuAction::Install
            }
        ));
        assert!(matches!(
            remove.command,
            Commands::Menu {
                action: MenuAction::Remove
            }
        ));
    }
}
