# Copy for AI

Copy for AI is a local-first desktop utility that converts files into AI-ready Markdown or text and copies the result directly to your clipboard.

The goal is simple:

> Right-click a file or press a shortcut, convert it into clean AI-ready context, and paste it into ChatGPT, Claude, Cursor, or any other AI tool.

## Current status

This project is in early development, and Windows is the first target platform. You can convert files from the File Explorer right-click menu, with a keyboard shortcut, or from the command line. There is no settings screen yet.

## Install (Windows)

1. Download the `windows-x64.zip` file from the [latest release](https://github.com/Bhimesh1/copy-for-ai/releases/latest).
2. Right-click the zip, choose **Properties**, tick **Unblock** if it is shown, and click **OK**. The programs are not code-signed yet, so Windows may otherwise warn you when they start.
3. Extract the zip to a folder you will keep, such as `C:\Tools`.
4. Open a terminal in the extracted folder and add the right-click menu entry:

   ```powershell
   .\copy-for-ai.exe menu install
   ```

Now right-click a file and choose **Copy for AI**. On Windows 11, it is under **Show more options** (or press Shift+F10).

To uninstall, run `.\copy-for-ai.exe menu remove` and `.\copy-for-ai.exe hotkey remove`, then delete the folder.

To update, run `.\copy-for-ai.exe hotkey remove` if you use the keyboard shortcut, replace the files, and run the `install` commands again.

## Supported files

- PDFs with selectable text
- Text and Markdown files
- Common code files, such as `.rs`, `.py`, `.js`, `.ts`, `.java`, and `.html`
- Data files, such as `.json`, `.csv`, `.yaml`, and `.toml`

In Markdown output, code and data are placed in a code block with a language label. PDF headings, tables, and bold text are kept as Markdown where they can be detected.

Images and scanned or password-protected PDFs are not supported yet. If some of a PDF's text may be missing, you get a warning.

## Right-click menu

Right-click a file and choose **Copy for AI**. The file is copied as Markdown, and a notification shows its estimated token count.

You can also select several files first. They are copied together, sorted by name, each under its own file name. Files that cannot be read are skipped and listed in the notification.

The menu entry points to the folder you installed it from. If you move the programs, run `menu install` again from the new location.

## Keyboard shortcut

The shortcut is off until you turn it on:

```powershell
.\copy-for-ai.exe hotkey install
```

Then select one or more files in File Explorer or on the desktop and press **Ctrl+Alt+C**. To use other keys, add them:

```powershell
.\copy-for-ai.exe hotkey install --keys Ctrl+Shift+F9
```

The shortcut starts when you sign in. It only works while File Explorer or the desktop is active, so the same keys keep working in your other programs.

To turn it off:

```powershell
.\copy-for-ai.exe hotkey remove
```

## Command line

Run these in the folder you extracted. To run them from the source code instead, see [`docs/development.md`](docs/development.md).

Convert a file and copy the result to the clipboard:

```powershell
.\copy-for-ai.exe copy report.pdf
```

Copy several files together, in the order you list them:

```powershell
.\copy-for-ai.exe copy main.rs lib.rs notes.md
```

Convert a file and print the result instead:

```powershell
.\copy-for-ai.exe convert report.pdf
```

Print only the estimated token count:

```powershell
.\copy-for-ai.exe convert report.pdf --tokens-only
```

Both commands also accept:

- `--format`: `markdown` (default), `text`, or `prompt`
- `--style`: `clean` (default), `compact`, or `detailed`

See [`docs/settings.md`](docs/settings.md) for what each one does.

## Planned features

- OCR for images, screenshots, and scanned PDFs
- PDF context: structure, fonts, layout, and descriptions of images
- Desktop app with settings for formatting, metadata, OCR, and clipboard behavior
- Windows installer

See [`docs/roadmap.md`](docs/roadmap.md) for the full list.

## Product principles

- Clipboard-first
- Local-first
- Simple by default
- Configurable for power users
- Open-source friendly
- No auto-submit to AI tools in v1

## Development

See [`docs/development.md`](docs/development.md) and [`docs/architecture.md`](docs/architecture.md).

## Contributing

Contributions are welcome. See [`CONTRIBUTING.md`](CONTRIBUTING.md).

## Security

See [`SECURITY.md`](SECURITY.md).

## License

This project is licensed under the MIT License.