# Architecture

Copy for AI is a local-first clipboard utility written in Rust.

## Core flow

```text
Right-click menu, keyboard shortcut, or command line
  ↓
File paths
  ↓
Converter
  ↓
Formatter
  ↓
Token estimator
  ↓
Clipboard
  ↓
Notification or command output
```

## Code layout

| Path | Contents |
| --- | --- |
| `crates/core` | Library with the converter, formatter, and token estimator. It has no clipboard or Windows code. |
| `apps/cli/src/main.rs` | The `copy-for-ai` command |
| `apps/cli/src/bin/copy-for-ai-menu.rs` | The `copy-for-ai-menu` program, started by the right-click menu and the keyboard shortcut |
| `apps/cli/src/clipboard.rs` | Clipboard layer, used by both programs |
| `apps/cli/src/explorer_menu.rs` | Adds and removes the right-click menu entry |
| `apps/cli/src/explorer_selection.rs` | Receives the selected files from the right-click menu |
| `apps/cli/src/hotkey.rs` | Turns the keyboard shortcut on and off, and waits for it |
| `apps/cli/src/explorer_window.rs` | Reads the selected files from the active File Explorer window |

## Main components

### Converter

The converter turns a supported file into structured text or Markdown.

1. `file_type.rs` detects the file type from the file name. Unsupported types are rejected.
2. `text_decoder.rs` reads text files as UTF-8, UTF-16, or Windows-1252, and rejects binary files.
3. `pdf.rs` extracts the text of PDFs as Markdown and as plain text.
4. `converter.rs` returns a `ConvertedDocument`, with a warning if some text may be missing.

### Formatter

The formatter controls what gets copied. It supports three formats (Markdown, plain text, and prompt-wrapped Markdown) and three styles (clean, compact, and detailed). See [Settings](settings.md).

### Token estimator

The token estimator gives an approximate count:

```text
estimated tokens = characters / 4, rounded up
```

More accurate model-specific tokenizers can be added later.

### Clipboard layer

The clipboard layer converts and combines the files, copies the result to the system clipboard, and returns the file names, token estimate, warnings, and skipped files to show to the user.

### Desktop app (planned)

The desktop app will reuse `crates/core` and provide:

- Tray menu
- Settings UI
- Drag-and-drop file input

## Platform integration

On Windows, the right-click menu, the keyboard shortcut, and notifications are in place. See [Windows Integration](windows.md).

macOS support may be added later with equivalent platform-specific integrations.
