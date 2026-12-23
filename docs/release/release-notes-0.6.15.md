# ScreenCraft 0.6.15

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.15.exe`, no administrator rights required). User interface in English.

This version fixes a crash in the editor. The update is recommended for everyone who uses 0.6.12, 0.6.13 or 0.6.14.

## Fixed

- **Crash when the pointer rested on a tool icon.** After about half a second the designs of the tool opened and the program ended without a message; unsaved drawings were lost.
- **Crash in a very low editor window.** Selecting an object no longer ends the program when there is no room for the drawing options.

## New

- **Crash note.** If the program ever ends unexpectedly, the place in the program is written to the local log (`%LOCALAPPDATA%\ScreenCraft\hotkeys.log`). Nothing is sent.

## Update

From 0.6.6 on: *About* or the tray menu, *Check for updates*. 0.6.5 and older need this installer once by hand.
