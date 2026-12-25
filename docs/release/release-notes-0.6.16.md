# ScreenCraft 0.6.16

Windows 11, x64. Installer (`ScreenCraft-Setup-0.6.16.exe`, no administrator rights required). User interface in English.

Capture mode now opens at once when the shortcut is pressed.

## Fixed

- **Late reaction on a busy PC.** Capture mode waited until every window on the desktop was known, which could take several seconds. The search now stops after a fifth of a second; the rest is chosen with the mouse. With all processor cores busy, capture mode opened after 0.21 instead of 0.74 seconds in our measurement, on an idle PC after 0.15 instead of 0.26 seconds.
- **No reaction while a program with administrator rights is in front** (Task Manager, setup programs). Windows hides keys from the way ScreenCraft listened so far. The shortcuts are now registered with Windows as well.

## Better

- Pressing the shortcut again while capture mode is open brings it to the front.
- Capture mode asks for the keyboard again when another program keeps it, so Escape works.
- The local log (`%LOCALAPPDATA%\ScreenCraft\hotkeys.log`) shows the time from the press to capture mode. Nothing is sent.

## Good to know

- On a very busy PC the frame may follow the edges of windows less exactly. Dragging a frame always works.
- The Windows prompt for administrator rights (dark screen) cannot be captured.

## Update

From 0.6.6 on: *About* or the tray menu, *Check for updates*. 0.6.5 and older need this installer once by hand.
