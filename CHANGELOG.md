# Changelog

All notable changes to this project will be documented in this file.

This project follows a simple changelog format.

## Unreleased

## 0.2.0 - 2026-12-28

The first public release: copy files from File Explorer or the command line to the clipboard as AI-ready Markdown. Everything runs on your computer.

### Added

- "Copy for AI" in the File Explorer right-click menu, turned on with `copy-for-ai menu install`.
- A keyboard shortcut that copies the files selected in File Explorer, turned on with `copy-for-ai hotkey install`. The default is Ctrl+Alt+C.
- Copy several files together, by selecting them in File Explorer or with `copy-for-ai copy a.md b.md`. Files that cannot be converted are skipped and listed.
- CLI `copy` command that puts the converted files on the clipboard.
- CLI `convert` command that prints a converted file or its estimated token count.
- Markdown, plain text, and prompt output formats, in clean, compact, and detailed styles.
- Support for PDFs with selectable text, with a warning when some text may be missing.
- Support for text, Markdown, and common code, data, and configuration files. Code and data are shown in labelled code blocks in Markdown output.
- Support for UTF-16 and Windows-1252 text files.

## 0.1.0

Not published. Its features are part of 0.2.0. If you built it yourself, run `copy-for-ai menu install` again to use the menu with several files.
