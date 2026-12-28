# Changelog

All notable changes to this project will be documented in this file.

This project follows a simple changelog format.

## Unreleased

### Added

- Initial project foundation.
- Open-source documentation structure.
- Roadmap and development docs.
- GitHub issue and pull request templates.
- Initial CI workflow placeholder.
- CLI `convert` command for `.txt` and `.md` files, with output formats, styles, and a token estimate.
- CLI `copy` command that puts the converted file on the clipboard.
- Windows CI checks.
- Support for common code, data, and configuration files, shown in labelled code blocks in Markdown output.
- Support for UTF-16 and Windows-1252 text files.
- Support for PDFs with selectable text, with a warning when some text may be missing.
- "Copy for AI" in the Windows File Explorer right-click menu, added with `copy-for-ai menu install`.

### Fixed

- The first line of a file no longer loses its indentation.
- The UTF-8 byte order mark is no longer included in the output.