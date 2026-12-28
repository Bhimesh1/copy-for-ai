# Windows Integration

Copy for AI is Windows-first.

## Planned Windows features

- System tray app
- Drag-and-drop file conversion
- Right-click file menu
- Global hotkey
- Clipboard copy
- Toast notifications

## Right-click menu

The target user experience is:

```text
Right-click file → Copy for AI
```

The selected file is converted into AI-ready Markdown and copied directly to the clipboard.

`copy-for-ai menu install` adds the entry for the current user, and `copy-for-ai menu remove` deletes it. The entry starts `copy-for-ai-menu.exe`, which does the same work as `copy-for-ai copy` without opening a console window. It shows a notification on success and a message box on failure.

Current limits:

- On Windows 11, the entry is under "Show more options". The main menu only accepts packaged apps, so that has to wait for the installer.
- The entry appears for every file type and only when one file is selected.

## Hotkey

The target hotkey experience is:

``Select file → press hotkey → copied for AI``

The exact hotkey will be configurable.

## Clipboard behavior

The default behavior should be:

``Convert → copy to clipboard → show toast``

No file should be saved by default.

