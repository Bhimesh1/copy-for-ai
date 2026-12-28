# Changelog

All notable changes to this project will be documented in this file.

This project follows a simple changelog format.

## Unreleased

If you are updating from 0.1.0, run `copy-for-ai menu install` again to use the menu with several files.

### Added

- Copy several files together, by selecting them in File Explorer or with `copy-for-ai copy a.md b.md`. Files that cannot be converted are skipped and listed.
- A keyboard shortcut that copies the files selected in File Explorer, turned on with `copy-for-ai hotkey install`. The default is Ctrl+Alt+C.

## 0.1.0 - 2026-12-28

The first release: a Windows command and right-click menu that copy files to the clipboard as AI-ready Markdown.

### Added

- CLI `convert` command for `.txt` and `.md` files, with output formats, styles, and a token estimate.
- CLI `copy` command that puts the converted file on the clipboard.
- Support for common code, data, and configuration files, shown in labelled code blocks in Markdown output.
- Support for UTF-16 and Windows-1252 text files.
- Support for PDFs with selectable text, with a warning when some text may be missing.
- "Copy for AI" in the Windows File Explorer right-click menu, added with `copy-for-ai menu install`.
