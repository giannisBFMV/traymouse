# 🖱️ TrayMouse

**Your wireless mouse battery, right on the Windows taskbar.**
No vendor software, no tray clutter, no surprises when your mouse dies mid-game.

<p align="center">
  <img src="assets/demo.gif" alt="TrayMouse on the Windows 11 taskbar: battery level, custom colors, low battery, charging and disconnected" width="720">
</p>

- 🔋 **Always visible.** A tiny mouse icon and the battery percentage, sitting right next to your tray.
- 🎨 **Any color you like.** Right-click → *Mouse color…* opens a color picker with live preview, an eyedropper and presets.
- 🔴 **Low battery warning.** Below 25% the mouse and the number turn red.
- ⚡ **Charging indicator.** Plug in the cable and you get a bolt plus the current level.
- ❌ **Connection status.** A red ✕ when the receiver is unplugged or the mouse is off.
- 🎮 **Stays out of your way.** Hides automatically over fullscreen games and videos, unless you turn on *Always on top*.
- 🪶 **Tiny.** One ~450 KB `.exe`, about 12 MB of RAM, nothing to install.

**What's new in v1.0.9:** move the widget to your other monitor in one click, and keep it on top of fullscreen videos and games. See the [changelog](CHANGELOG.md).

## Download

**Option 1: the exe.** Grab **`traymouse.exe`** from the [latest release](../../releases/latest) and double-click it. That's it.

**Option 2: npm.** If you have [Node.js](https://nodejs.org), one command puts it on your taskbar ([npm package](https://www.npmjs.com/package/traymouse)):

```bash
npx traymouse
```

Running it again while TrayMouse is already up does nothing, so you never get two. npx keeps the copy it downloaded; to get the newest version, run `npx traymouse@latest`.

> Windows SmartScreen may warn you because the app isn't code-signed (signing costs money).
> Click **More info → Run anyway**, or build it yourself from source (see below).

**Start with Windows:** right-click the widget and tick **Start with Windows** (off by default). TrayMouse keeps its own copy in `%LOCALAPPDATA%\TrayMouse` and starts that one, so you can delete the download or clear the npx cache. Running a newer version (for example `npx traymouse@latest`) updates the copy, which takes over at the next sign-in. Untick it to remove the startup entry.

If you added a shortcut or `.cmd` file to `shell:startup` yourself before, delete it.

## Supported mice

| Mouse | Status | How the battery is read |
|---|---|---|
| **LAMZU Maya X** (8K dongle) | ✅ Tested (receiver and cable)| The same request LAMZU's official web driver ([lamzu.net](https://www.lamzu.net)) sends to the dongle. |
| **LAMZU Maya S V2** (Orbital 8K dongle) | ✅ Tested (receiver and cable) | Same request as the Maya X; the Orbital 8K dongle just has a new USB vendor ID (`37B0`). |
| **VXE R1 SE+** (1K nano dongle) | ✅ Tested (receiver and cable) | The same request [ATK HUB](https://hub.atk.pro) sends. Other VXE and ATK mice on the same dongle (`373B:133F`) may work too. |
| **Logitech G Pro Wireless** | ✅ Tested (receiver and cable) | Logitech's HID++ 2.0 protocol, battery voltage feature (`0x1001`), converted to a percentage. |
| **Logitech G Pro X Superlight** | 🧪 Untested | Same protocol and battery feature as the G Pro Wireless, so it's very likely to work. |
| **Logitech G Pro X Superlight 2** | 🧪 Untested | HID++ 2.0 unified battery feature (`0x1004`), which reports a percentage directly. |
| **Razer Viper V3 Pro** | 🧪 Untested | Razer's control protocol (battery `07 80`, charging `07 84`), wired or HyperSpeed dongle. |
| **Razer DeathAdder V3 Pro** | 🧪 Untested | Same as the Viper V3 Pro. |
| **Endgame Gear XM2w 4k v2** | 🧪 Untested | Endgame Gear's 4K config report (`A1 B4`, battery % in the reply), 4K dongle or cable. The XM2w 4k v1 and OP1w 4k (v1/v2) use the same protocol. |

Other Logitech mice on a Lightspeed receiver will often work too, since they speak the same protocol.

**How the untested mice were added:** they were written from the protocol work of well-known open-source projects: [Solaar](https://github.com/pwr-Solaar/Solaar) for Logitech, [OpenRazer](https://github.com/openrazer/openrazer) for Razer, and the Endgame Gear 4K notes of [vole](https://github.com/johanneszab/vole) and [Endgame_Gear_Web_Configurator](https://github.com/Janlhin/Endgame_Gear_Web_Configurator). The device IDs, commands and checksums come from their drivers, so they're not guesses, but nobody has run them on that exact mouse yet. If you own one, please [tell me whether it works](../../issues/new/choose). One quick report moves it to ✅.

If several supported mice are connected, TrayMouse shows the first one that's switched on.

### Want your mouse supported?

**I'm happy to add new mice on request.** [Open a mouse request](../../issues/new/choose) with the model name, and I'll take it from there. Feedback, bug reports and ideas are all welcome.

## Usage

| Do this | To |
|---|---|
| **Drag** the widget | move it anywhere on the taskbar (it's remembered). Drop it next to the tray and it follows the tray icons; drop it anywhere else and it stays put |
| **Right-click** → *Move to other monitor* | put it at the same spot on your other monitor, and back |
| **Right-click** → *Always on top (even fullscreen)* | keep it visible over fullscreen videos and borderless games (turn it on before going fullscreen) |
| **Right-click** → *Start with Windows* | start TrayMouse when you sign in |
| **Right-click** → *Refresh now* | read the battery immediately (it also refreshes every 5 seconds) |
| **Right-click** → *Mouse color…* / *Reset color* | change the mouse icon's color |
| **Right-click** → *Reset position* | put it back next to the tray |
| **Right-click** → *Quit* | close TrayMouse |

## Privacy

TrayMouse is **100% open source**, and **it collects no data at all**. It has no network code: no telemetry, no analytics, no update checks, no accounts. It only talks to your mouse's USB receiver. Your settings are saved in small text files in `%APPDATA%\TrayMouse`. If you turn on *Start with Windows*, a copy of the app goes in `%LOCALAPPDATA%\TrayMouse` and one entry is added to your user's startup list in the registry.

## Good to know

- **Windows 10 and 11**, with the taskbar at the bottom of the screen. The text is white, so it looks best on a dark taskbar.
- **Voltage-based mice** (G Pro Wireless, original Superlight) report a voltage, not a percentage, so the number is an estimate (±10%). Right after unplugging the charger it reads a little high and settles over the next 30–60 minutes.
- **Logitech G HUB** may show a different number for those mice, because G HUB estimates battery from its own usage timers instead of reading the battery.
- Windows 11 doesn't allow apps inside the taskbar, so TrayMouse floats just above it and hides itself when a fullscreen app is in front on the same monitor (unless *Always on top* is on). Games in *exclusive* fullscreen draw over everything, so use borderless there.

## Build from source

```bash
cargo build --release
```

Needs [Rust](https://rustup.rs). On the MSVC toolchain you also need the Windows SDK. Without it, the GNU toolchain works too:

```bash
rustup toolchain install stable-x86_64-pc-windows-gnu
cargo +stable-x86_64-pc-windows-gnu build --release
```

To run the tests, use `cargo test`. With a supported mouse connected, `cargo test -- --ignored reads_real_mouse` also checks it on real hardware.

The mouse protocols live in [`src/mice.rs`](src/mice.rs), with one short section per brand, so adding a mouse is usually a few lines.

### Publishing a new version (maintainers)

1. Set the new `version` in `package.json` and `Cargo.toml`, run `cargo build` so `Cargo.lock` picks it up, and add a `## vX.Y.Z` section to `CHANGELOG.md`.
2. Merge to `main`.
3. Tag that commit and push the tag:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

The [release workflow](.github/workflows/release.yml) does the rest: it checks that the versions agree, builds and tests the exe, creates the GitHub release with the changelog section, and publishes the same exe to npm. If a step fails for a passing reason, use **Re-run failed jobs**, not **Re-run all jobs**, so the release and npm get the same exe.

#### One-time npm setup

The workflow uses [trusted publishing](https://docs.npmjs.com/trusted-publishers), so there is no npm token to store.

1. On npmjs.com, open the `traymouse` package, then **Settings → Trusted Publisher → GitHub Actions**.
2. Enter organization or user `giannisBFMV`, repository `traymouse`, workflow filename `release.yml`, and leave the environment empty. These are case-sensitive.
3. Under **Allowed actions**, tick `npm publish`. Without it the workflow can only stage a version, and the publish step fails.
4. Do this shortly before a release: a new trusted publisher expires if nothing is published with it within 2 days. If it expires, delete it and add it again.
5. After the first release from the workflow works, set **Settings → Publishing access** to **Require two-factor authentication and disallow tokens**, and revoke old npm tokens.

## Credits

Protocol knowledge from [Solaar](https://github.com/pwr-Solaar/Solaar) (Logitech) and [OpenRazer](https://github.com/openrazer/openrazer) (Razer). Thank you to everyone who reverse-engineered these mice.

## License

[MIT](LICENSE)
