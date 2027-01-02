<img src="assets/logo.png" width="96" alt="RLight logo">

# RLight (beta)

[Українською](README.uk.md)

A small native lighting app for Razer devices on Windows, written in Rust with egui. No Electron, no account.

![RLight window](docs/screenshot.png)

## Features
- Keyboards, mice and accessories, controlled together or separately
- Static, breathing, spectrum, wave, reactive, starlight, gradient, fire and per-zone colors
- HEX color codes and profiles
- Tray mode, autostart, stock spectrum restored on quit (optionally on PC shutdown too)
- Battery level of wireless devices with a low battery notification
- Game profiles that switch while a program is running
- Update check against GitHub Releases (GitHub builds only; nothing is downloaded automatically)
- One-click device report for bug reports, without serial numbers
- English, Українська, Deutsch, Español, Français, 日本語, 한국어, Português (Brasil), Русский, 简体中文, 繁體中文

## Install
Download `RLight-Setup.exe` from Releases and run it. Close Razer Synapse first.
The installer is not signed by a trusted authority, so SmartScreen may warn you.

## Status
Beta. Device support comes from OpenRazer data and most models have not been tested on real hardware.
DeathAdder 3.5G and Orochi 2011 cannot be controlled. Devices without lighting are only listed.

## Build
```
cargo test --lib
cargo build --release
makensis installer\rlight.nsi   # create the dist folder first
```
Regenerate tables: `python tools/i18n.py`, `python installer/strings.py`,
`python tools/gen.py <openrazer checkout> src/devices.rs`.

## Credits and license
GPL-2.0-or-later. Device protocols and the device table are derived from
[OpenRazer](https://github.com/openrazer/openrazer).
RLight is not affiliated with or endorsed by Razer Inc. Razer is a trademark of Razer Inc.
