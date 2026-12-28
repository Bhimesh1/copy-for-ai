# Settings

Copy for AI should be simple by default and configurable for power users.

There is no settings screen or settings file yet. The `convert` and `copy` commands take the options below. The right-click menu and the keyboard shortcut always use the defaults.

## Output format

Set with `--format`:

| Value | Output |
| --- | --- |
| `markdown` (default) | Markdown, with code and data in a labelled code block |
| `text` | Plain text |
| `prompt` | Markdown wrapped in a short prompt that tells the AI tool to use it as context |

## Output style

Set with `--style`:

| Value | Output |
| --- | --- |
| `clean` (default) | The file name, then the content |
| `compact` | Only the content |
| `detailed` | The file name, file type, and estimated tokens, then the content |

For example:

```powershell
.\copy-for-ai.exe copy report.pdf --format prompt --style detailed
```

With several files, the style applies to each file. `compact` leaves out the file names, so use `clean` or `detailed` if the AI tool needs to tell the files apart. `prompt` adds the prompt once and wraps each file separately.

The full file path is never included.

## Keyboard shortcut

Set with `hotkey install --keys`. The default is `Ctrl+Alt+C`.

Use Ctrl, Alt, Shift, or Win, followed by a letter, a number, or F1 to F12, such as `Ctrl+Shift+F9`. At least one of Ctrl, Alt, or Win is needed.

## Planned

### Metadata

Choose whether to include each of these:

- File name
- Page numbers
- Token estimate
- OCR warning
- Extraction timestamp

### OCR

- Modes: auto, always, and never
- A raw OCR output style

### Clipboard

- Copy immediately (the current behavior, and the default)
- Preview before copying

## Privacy

All processing is local, and there is no cloud processing to turn on.

If cloud processing is ever added, it must never be enabled without explicit user consent.
