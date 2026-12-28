# Copy for AI

Copy for AI is a local-first desktop utility that converts files into AI-ready Markdown or text and copies the result directly to your clipboard.

The goal is simple:

> Right-click or hotkey on a file, convert it into clean AI-ready context, and paste it into ChatGPT, Claude, Cursor, or any other AI tool.

## Current status

This project is in early development.

The first target platform is Windows.

## Install (Windows)

1. Download the `windows-x64.zip` file from the [latest release](https://github.com/Bhimesh1/copy-for-ai/releases/latest).
2. Right-click the zip, choose **Properties**, tick **Unblock** if it is shown, and click **OK**. The programs are not code-signed yet, so Windows may otherwise warn you when they start.
3. Extract the zip to a folder you will keep, such as `C:\Tools`.
4. Open a terminal in the extracted folder and add the right-click menu entry:

   ```powershell
   .\copy-for-ai.exe menu install
   ```

Now right-click a file and choose **Copy for AI**. On Windows 11, it is under **Show more options** (or press Shift+F10).

To uninstall, run `.\copy-for-ai.exe menu remove` and delete the folder.

## Planned features

- Convert scanned PDFs using OCR
- Convert images/screenshots using OCR
- Convert text-based files into clean AI-ready context
- Copy converted output directly to clipboard
- Show estimated token count
- Support output modes such as Markdown, plain text, and prompt-wrapped Markdown
- Add Windows right-click menu integration
- Add global hotkey support
- Add settings for formatting, metadata, OCR, and clipboard behavior

## Product principles

- Clipboard-first
- Local-first
- Simple by default
- Configurable for power users
- Open-source friendly
- No auto-submit to AI tools in v1

## Development

See [`docs/development.md`](docs/development.md).

## CLI preview

The first development milestone is a small CLI. It supports PDFs with selectable text, text and Markdown files, common code files (such as `.rs`, `.py`, `.js`, `.ts`, `.java`, and `.html`), and data files (such as `.json`, `.csv`, `.yaml`, and `.toml`).

In Markdown output, code and data are placed in a code block with a language label. PDF headings, tables, and bold text are kept as Markdown where they can be detected.

Scanned and password-protected PDFs are not supported yet. If some of a PDF's text may be missing, you get a warning.

Convert a file and copy the result to the clipboard:

```bash
cargo run -p copy-for-ai -- copy ./examples/example.md
```

Convert a file and print the result instead:

```bash
cargo run -p copy-for-ai -- convert ./examples/example.md
```

`--format` and `--style` work with both commands.

Output formats:

```
cargo run -p copy-for-ai -- convert ./examples/example.md --format markdown
cargo run -p copy-for-ai -- convert ./examples/example.md --format text
cargo run -p copy-for-ai -- convert ./examples/example.md --format prompt
```

Output styles:

```
cargo run -p copy-for-ai -- convert ./examples/example.md --style clean
cargo run -p copy-for-ai -- convert ./examples/example.md --style compact
cargo run -p copy-for-ai -- convert ./examples/example.md --style detailed
```

Token estimate only:
```
cargo run -p copy-for-ai -- convert ./examples/example.md --tokens-only
```

## Right-click menu (Windows)

To use the menu with your own build, build the programs and add the entry:

```powershell
cargo build --release
.\target\release\copy-for-ai.exe menu install
```

Right-click a file and choose **Copy for AI**. On Windows 11, it is under **Show more options** (or press Shift+F10). A notification confirms the copy.

The menu entry points to the folder you installed it from. If you move the programs, run `menu install` again from the new location.

To remove the entry:

```powershell
.\target\release\copy-for-ai.exe menu remove
```

## Roadmap

See [`docs/roadmap.md`](docs/roadmap.md).

## Contributing

Contributions are welcome. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Security

See [`SECURITY.md`](SECURITY.md).

## License

This project is licensed under the MIT License.