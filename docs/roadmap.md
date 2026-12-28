# Roadmap

Copy for AI is built phase by phase. Parts of later phases can be finished early.

| Phase | Status |
| --- | --- |
| 0 - Project foundation | Done |
| 1 - Core converter | Done |
| 2 - Clipboard command | Done |
| 3 - Desktop app | Not started |
| 4 - Windows integration | Partly done |
| 5 - OCR and advanced formatting | Partly done |
| 6 - Packaging and release | Partly done |

## Phase 0 - Project foundation

- [x] Repository setup
- [x] Documentation
- [x] License
- [x] Contribution guide
- [x] Code of conduct
- [x] Security policy
- [x] GitHub issue templates
- [x] Pull request template
- [x] Initial CI workflow

## Phase 1 - Core converter

Goal: convert supported files into Markdown or plain text.

- [x] TXT
- [x] Markdown
- [x] Code and data files
- [x] PDF with selectable text

Images and scanned PDFs need OCR, which is in phase 5.

## Phase 2 - Clipboard command

Goal: convert a file and copy the output directly to the clipboard.

- [x] `copy-for-ai copy ./example.pdf`

## Phase 3 - Desktop app

Goal: create a lightweight desktop app.

- [ ] System tray
- [ ] Settings
- [ ] Drag-and-drop file input

## Phase 4 - Windows integration

Goal: add Windows-first workflow features.

- [x] Right-click file → Copy for AI
- [x] Notifications
- [x] Copy several selected files together
- [ ] Global hotkey
- [ ] Entry in the main Windows 11 right-click menu (needs the installer)

## Phase 5 - OCR and advanced formatting

Goal: improve extraction quality.

- [x] Tables in PDFs, where they can be detected
- [ ] Image OCR
- [ ] Scanned PDF OCR
- [ ] Metadata controls
- [ ] Output profiles

## Phase 6 - Packaging and release

Goal: ship installable builds.

- [x] Windows zip download
- [x] GitHub releases
- [x] Release notes
- [x] Versioning
- [ ] Windows installer
- [ ] Code signing

## Future ideas

These are intentionally out of scope for the first versions:

- macOS support
- Browser extension
- React/UI element source context copying
- Cloud OCR providers
- Direct auto-submit to AI tools
