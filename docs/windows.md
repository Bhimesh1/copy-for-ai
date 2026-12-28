# Windows Integration

Copy for AI is Windows-first.

## Features

Available now:

- Right-click menu for one or more files
- Clipboard copy
- Keyboard shortcut
- Notifications

Planned:

- System tray app
- Drag-and-drop file conversion

## Right-click menu

```text
Right-click file → Copy for AI
```

The selected files are converted into AI-ready Markdown and copied to the clipboard as one document, sorted by name. Files that cannot be converted are skipped and listed in the notification. If no file can be converted, the clipboard is left unchanged.

`copy-for-ai menu install` adds the entry for the current user, and `copy-for-ai menu remove` deletes it. Neither needs administrator rights. The entry starts `copy-for-ai-menu.exe`, which does the same work as `copy-for-ai copy` without opening a console window. It shows a notification on success and a message box on failure.

File Explorer would start a normal menu command once per file. To get all selected files at once, `copy-for-ai-menu.exe` is registered as a COM server (`DelegateExecute`). File Explorer starts it once and sends it the whole selection.

The entry points to the folder it was installed from. If you move the programs, run `menu install` again from the new location.

Current limits:

- On Windows 11, the entry is under "Show more options". The main menu only accepts packaged apps, so that has to wait for the installer.
- The entry appears for every file type, including unsupported ones.
- Folders cannot be copied.

## Clipboard behavior

```text
Convert → copy to clipboard → show notification
```

The converted text replaces what was on the clipboard. It is not saved to a file.

## Keyboard shortcut

```text
Select files → press Ctrl+Alt+C → copied for AI
```

`copy-for-ai hotkey install` turns it on for the current user, and `copy-for-ai hotkey remove` turns it off. `--keys` sets a different shortcut.

The command adds `copy-for-ai-menu.exe --hotkey` to the programs that start when you sign in, and starts it right away. It runs in the background without a window and takes the shortcut only while File Explorer or the desktop is active. On many keyboards, Ctrl+Alt is the same as AltGr, so taking it everywhere would stop some people from typing certain letters.

Current limits:

- It does not work in the "Open" and "Save" windows of other programs.
- The program file is in use while the shortcut is on. Run `hotkey remove` before you replace, move, or rebuild it.
- If you turn the program off under Startup apps in Windows Settings, the shortcut does not start when you sign in.
