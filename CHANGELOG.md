# Changelog

## Unreleased

- **Start with Windows** (right-click menu): starts TrayMouse when you sign in. Off by default. It runs from its own copy in `%LOCALAPPDATA%\TrayMouse`, so deleting the download or clearing the npx cache doesn't break it, and launching a newer version updates the copy.

## v1.0.9

- **Move to other monitor** (right-click menu): puts the widget at the same spot on your other monitor, and back again.
- **Always on top (even fullscreen)** (right-click menu): keeps the battery visible over fullscreen videos and borderless games. Off by default.
- A fullscreen app now only hides the widget when it's on the same monitor.

## v1.0.8

- **VXE R1 SE+** now works through its 1K nano dongle or on the cable. Tested on the real mouse.
- Other VXE and ATK mice that use the same dongle may work as well.

## v1.0.7

**New: a modern color picker** 🎨

- *Mouse color…* now opens TrayMouse's own dark color picker instead of the old Windows color dialog. It has a color square, a hue slider, R/G/B boxes, presets and an eyedropper.
- The widget previews the color live while you pick. Cancel, Esc or clicking outside the picker brings the old color back.

## v1.0.6

- **LAMZU Maya S V2** now works: its new Orbital 8K dongle uses a different USB vendor ID that TrayMouse didn't recognise. Tested on the real mouse.

## v1.0.5

**New: Endgame Gear support** 🖱️

- **Endgame Gear XM2w 4k v2**, through its 4K dongle or on the cable. The XM2w 4k v1 and OP1w 4k (v1 and v2) use the same protocol, so they should work too.
- Built from the open-source protocol work of [vole](https://github.com/johanneszab/vole) and [Endgame_Gear_Web_Configurator](https://github.com/Janlhin/Endgame_Gear_Web_Configurator). It hasn't been tested on a real Endgame Gear mouse yet: if you own one, please [tell me whether it works](https://github.com/giannisBFMV/traymouse/issues/new/choose).
- This mouse doesn't report charging, so the ⚡ shows whenever it's plugged in by cable.

## v1.0.4

**New: an app icon** 🎨

`traymouse.exe` now has its own icon (the purple TrayMouse logo), so it's easy to spot in File Explorer, the Start menu, Task Manager and your Downloads folder.

## v1.0.3

**Fixed: the widget moved when tray icons changed** 🐛

If you dragged TrayMouse somewhere else on the taskbar (for example next to the Start button), it still moved whenever an app with a tray icon opened or closed (Discord, Spotify, Steam...).

- **Next to the tray:** drop it within a few pixels of the tray icons and it follows them as icons come and go, like before.
- **Anywhere else:** drop it anywhere else on the taskbar and it now stays exactly where you put it.
- **Your position is kept:** a spot you saved with an older version is converted automatically.
- **Reset position** (right-click) still puts it back next to the tray.

## v1.0.2

**New: install with npm** 📦

- **npm package:** `npx traymouse` puts TrayMouse on your taskbar if you have Node.js. `npx traymouse@latest` updates it.
- **Only one widget:** launching it again no longer opens a second copy.
- **Settings survive updates:** your mouse color and position are saved in `%APPDATA%\TrayMouse`.

## v1.0.1

**Squeak is now TrayMouse** 🖱️, a name that says what it does. Same app, same features.

## v1.0.0

First release (as Squeak) 🐭

- Battery percentage next to your tray, for LAMZU, Logitech and Razer wireless mice
- Pick any mouse color (right-click → Mouse color…)
- Red warning below 25%, ⚡ while charging, ✕ when the mouse is off
- Hides over fullscreen games and videos
