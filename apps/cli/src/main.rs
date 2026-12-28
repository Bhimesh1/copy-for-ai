use anyhow::{bail, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use copy_for_ai::clipboard::copy_files;
use copy_for_ai_core::{convert_file, estimate_tokens, format_document, OutputFormat, OutputStyle};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "copy-for-ai", version)]
#[command(about = "Convert files into AI-ready Markdown or text")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Convert a file and print the result
    Convert {
        /// File to convert
        path: PathBuf,

        #[command(flatten)]
        options: ConvertOptions,

        /// Print only the estimated token count
        #[arg(long)]
        tokens_only: bool,
    },

    /// Convert one or more files and copy the result to the clipboard
    Copy {
        /// Files to convert, in the order they should appear
        #[arg(required = true)]
        paths: Vec<PathBuf>,

        #[command(flatten)]
        options: ConvertOptions,
    },

    /// Add or remove the File Explorer right-click menu entry (Windows only)
    Menu {
        #[command(subcommand)]
        action: MenuAction,
    },

    /// Turn the keyboard shortcut for File Explorer on or off (Windows only)
    Hotkey {
        #[command(subcommand)]
        action: HotkeyAction,
    },
}

#[derive(Debug, Clone, Subcommand)]
enum HotkeyAction {
    /// Turn on the shortcut, now and whenever you sign in
    Install {
        /// Ctrl, Alt, Shift, or Win, then a letter, a number, or F1 to F12
        #[arg(long, default_value = "Ctrl+Alt+C")]
        keys: String,
    },

    /// Turn off the shortcut
    Remove,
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
            path,
            options,
            tokens_only,
        } => {
            let document = convert_file(&path)?;

            print_warning(document.warning.as_deref());

            if tokens_only {
                println!("{}", estimate_tokens(&document.content));
                return Ok(());
            }

            let output = format_document(&document, options.format.into(), options.style.into());
            println!("{output}");
        }

        Commands::Copy { paths, options } => {
            let copied = copy_files(&paths, options.format.into(), options.style.into())?;

            for warning in &copied.warnings {
                print_warning(Some(warning));
            }

            println!(
                "Copied {} to the clipboard (~{} tokens)",
                copied.description(),
                copied.token_count
            );

            if !copied.skipped.is_empty() {
                for file in &copied.skipped {
                    eprintln!("Skipped {}: {}", file.file_name, file.reason);
                }

                bail!(
                    "{} of {} files could not be copied",
                    copied.skipped.len(),
                    paths.len()
                );
            }
        }

        Commands::Menu { action } => run_menu_action(action)?,

        Commands::Hotkey { action } => run_hotkey_action(action)?,
    }

    Ok(())
}

fn print_warning(warning: Option<&str>) {
    if let Some(warning) = warning {
        eprintln!("Warning: {warning}.");
    }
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
    bail!("The right-click menu is only available on Windows")
}

#[cfg(windows)]
fn run_hotkey_action(action: HotkeyAction) -> Result<()> {
    use copy_for_ai::hotkey::{self, Hotkey};

    match action {
        HotkeyAction::Install { keys } => {
            let hotkey: Hotkey = keys.parse()?;
            hotkey::install(hotkey)?;
            println!("Select files in File Explorer and press {hotkey} to copy them.");
            println!("The shortcut also starts when you sign in.");
        }
        HotkeyAction::Remove => {
            if hotkey::remove()? {
                println!("Turned off the shortcut.");
            } else {
                println!("The shortcut was not turned on.");
            }
        }
    }

    Ok(())
}

#[cfg(not(windows))]
fn run_hotkey_action(_action: HotkeyAction) -> Result<()> {
    bail!("The shortcut is only available on Windows")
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

        let Commands::Copy { paths, options } = cli.command else {
            panic!("expected the copy command");
        };

        assert_eq!(paths, [PathBuf::from("notes.md")]);
        assert!(matches!(options.format, CliOutputFormat::Markdown));
        assert!(matches!(options.style, CliOutputStyle::Clean));
    }

    #[test]
    fn copy_accepts_several_files_with_format_and_style() {
        let cli = Cli::try_parse_from([
            "copy-for-ai",
            "copy",
            "notes.md",
            "main.rs",
            "--format",
            "prompt",
            "--style",
            "compact",
        ])
        .unwrap();

        let Commands::Copy { paths, options } = cli.command else {
            panic!("expected the copy command");
        };

        assert_eq!(paths, [PathBuf::from("notes.md"), PathBuf::from("main.rs")]);
        assert!(matches!(options.format, CliOutputFormat::Prompt));
        assert!(matches!(options.style, CliOutputStyle::Compact));
    }

    #[test]
    fn copy_requires_a_file() {
        assert!(Cli::try_parse_from(["copy-for-ai", "copy"]).is_err());
    }

    #[test]
    fn hotkey_has_a_default_that_can_be_changed() {
        for (arguments, expected) in [
            (vec!["install"], "Ctrl+Alt+C"),
            (vec!["install", "--keys", "win+f2"], "win+f2"),
        ] {
            let cli = Cli::try_parse_from(["copy-for-ai", "hotkey"].into_iter().chain(arguments))
                .unwrap();

            let Commands::Hotkey {
                action: HotkeyAction::Install { keys },
            } = cli.command
            else {
                panic!("expected the hotkey install command");
            };
            assert_eq!(keys, expected);
        }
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
