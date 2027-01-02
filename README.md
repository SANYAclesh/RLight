

# RLight (beta)



A small native app for controlling Razer lighting on Windows, written in Rust with egui.
No Electron, no account, no telemetry.



## Features

- **Devices:** keyboards, mice and accessories, controlled together or one by one
- **Effects:** static, breathing, spectrum, wave, reactive, starlight, gradient, fire, per-zone colors
- **Colors and profiles:** HEX color codes and saved profiles
- **Game profiles:** a profile switches on while a chosen program is running
- **Battery:** charge level of supported wireless devices, with a low battery notification
- **Tray:** closing the window keeps the app running; autostart with Windows
- **Stock lighting:** restored when you quit from the tray, and optionally on PC shutdown
- **Updates:** checks GitHub Releases and never downloads anything on its own
- **Bug reports:** copies a device report without serial numbers
- **11 languages:** English, Українська, Deutsch, Español, Français, 日本語, 한국어, Português (Brasil), Русский, 简体中文, 繁體中文

## Installation

1. Close Razer Synapse, so the two apps don't fight over your devices.
2. Download `RLight-Setup.exe` from [Releases](../../releases).
3. Run it and follow the wizard.

The installer is not signed by a trusted certificate authority, so Windows SmartScreen may warn you.

## Good to know

- Gradient, fire and per-zone effects are drawn by the app, so it has to stay running.
- The update check contacts GitHub on startup. You can turn it off in Settings.
- Settings are stored in `%APPDATA%\RLight\config.json`.

## Device support

Device data comes from [OpenRazer](https://github.com/openrazer/openrazer).
**Most models have not been tested on real hardware.**
DeathAdder 3.5G and Orochi 2011 cannot be controlled, and devices without lighting are only listed.

If something doesn't work, open Settings, click **Copy report** and paste it into a new issue.

## Building from source

You need a stable Rust toolchain and [NSIS](https://nsis.sourceforge.io/) for the installer.

```
cargo test --lib
cargo build --release
mkdir dist
makensis installer\rlight.nsi
```

To self-sign a file for your own PC: `scripts\sign.ps1 -Path <file>`.

## License

GPL-2.0-or-later. See [LICENSE](LICENSE).

RLight is an unofficial project and is not affiliated with or endorsed by Razer Inc.
