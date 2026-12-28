# Windows Integration

Copy for AI is Windows-first.

## Features

Available now:

- Right-click file menu
- Clipboard copy
- Notifications

Planned:

- Copying several selected files together
- Global hotkey
- System tray app
- Drag-and-drop file conversion

## Right-click menu

```text
Right-click file → Copy for AI
```

The selected file is converted into AI-ready Markdown and copied directly to the clipboard.

`copy-for-ai menu install` adds the entry for the current user, and `copy-for-ai menu remove` deletes it. Neither needs administrator rights. The entry starts `copy-for-ai-menu.exe`, which does the same work as `copy-for-ai copy` without opening a console window. It shows a notification on success and a message box on failure.

The entry points to the folder it was installed from. If you move the programs, run `menu install` again from the new location.

Current limits:

- On Windows 11, the entry is under "Show more options". The main menu only accepts packaged apps, so that has to wait for the installer.
- The entry appears for every file type and only when one file is selected.

## Clipboard behavior

```text
Convert → copy to clipboard → show notification
```

The converted text replaces what was on the clipboard. It is not saved to a file.

## Hotkey (planned)

```text
Select file → press hotkey → copied for AI
```

The exact hotkey will be configurable.
