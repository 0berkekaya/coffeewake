<p align="center">
  <img src="assets/coffeewake.svg" width="88" alt="">
</p>

<h1 align="center">Coffeewake</h1>

<p align="center">Keep your computer awake during a download, a long build, or a video export.</p>

<p align="center">
  <a href="docs/RELEASE-0.1.0.md"><img src="assets/badges/preview-en.svg" alt="Preview · 0.1.0"></a>
  <a href="docs/packaging.md"><img src="assets/badges/macos.svg" alt="macOS · Apple Silicon"></a>
  <a href="docs/packaging.md"><img src="assets/badges/windows-en.svg" alt="Windows · x64 build"></a>
  <a href="LICENSE"><img src="assets/badges/license-en.svg" alt="License · MIT"></a>
</p>

<p align="center">
  <a href="https://github.com/0berkekaya/coffeewake/actions/workflows/macos.yml"><img src="https://github.com/0berkekaya/coffeewake/actions/workflows/macos.yml/badge.svg?branch=main&amp;event=push" alt="macOS CI"></a>
  <a href="https://github.com/0berkekaya/coffeewake/actions/workflows/windows.yml"><img src="https://github.com/0berkekaya/coffeewake/actions/workflows/windows.yml/badge.svg?branch=main&amp;event=push" alt="Windows CI"></a>
</p>

<p align="center">
  <a href="README.md">English</a> · <a href="README.tr.md">Türkçe</a> · <a href="docs/cli.md">CLI guide</a> · <a href="CONTRIBUTING.md">Contribute</a>
</p>

## Start a timer

Choose a preset or type a duration in minutes. During a session, turn on **Keep display awake** for a presentation or leave it off to let the screen sleep while work continues.

<p align="center">
  <img src="assets/screenshots/panel-en-light.png" width="45%" alt="Light theme, timer running with the display allowed to sleep">
  &nbsp;
  <img src="assets/screenshots/panel-en-dark.png" width="45%" alt="Dark theme, timer running with the display kept awake">
</p>

## Stay awake while an app runs

In **Settings → Auto mode**, track a running app once or save it for every launch. In the example below, HandBrake is running and Blender will be tracked the next time it opens.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/screenshots/auto-en-dark.png">
  <img src="assets/screenshots/auto-en-light.png" width="100%" alt="Auto mode with HandBrake running and Blender saved for future launches">
</picture>

## Troubleshooting

In **Settings → Diagnostics**, select **Test engine** to check the connection without starting a timer. For a slowdown, record 30, 60 or 120 seconds, reproduce the problem and return to Diagnostics. CPU and memory cover the desktop and engine processes, excluding separate webview processes. The recording stays in memory until another recording or exit.

The local log stores only timestamps and error or warning codes for up to seven days and 5 MB. You can clear it or export a text report to Downloads. **Report a bug** previews the report and up to five recent events. Opening the draft shares the preview and your optional description with GitHub. Submit only after checking for personal information. [Report security issues privately](SECURITY.md).

## Getting started

**0.1.0 preview.** Tested on Apple Silicon. The Windows x64 desktop and CLI have been cross-compiled. Automated tests run on both platforms. The Windows installer and UI still need hands-on testing.

[Preview notes](docs/RELEASE-0.1.0.md) · [CLI guide](docs/cli.md) · [Packaging](docs/packaging.md) · [Third-party notices](licenses/README.md)

### Use a local package

- **Mac arm64** — Drag the app from the DMG into Applications. The ZIP includes standalone CLI binaries. The app has a local signature and no Apple notarization.
- **Windows x64** — Use Setup or extract the entire portable ZIP. Microsoft Edge WebView2 Runtime is required. Windows binaries are unsigned.
- **First launch** — Click the menu bar or tray icon. Install the tools from Settings → CLI. If PATH changes, open a new terminal. Keep the desktop open for persistent app scanning.

The desktop and CLI share one engine. Start a timer in the terminal and check it in the panel, or use `cw status` to inspect a session started in the app.

```sh
cw 15m
cw status
cw stop
cw auto list
```

### Build from source

With a recent stable Rust toolchain and native build tools installed, run these commands at the repository root.

```sh
cargo test
cargo run -p coffeewake --bin cw -- 10m
cargo run -p coffeewake --bin cw -- status --json
cargo run -p coffeewake --bin cw -- stop
```

Both `cw` and `coffeewake` build into `target/debug`. See [CLI examples](docs/cli.md).

The desktop needs Node.js 22.12+ or 24+, pnpm 11, Rust and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). Use the same Rust toolchain for both components.

```sh
cd apps/desktop
pnpm install --frozen-lockfile
pnpm exec tauri build --debug --no-bundle
```

The Tauri build embeds both console programs. Install them from [Settings → CLI](docs/cli.md). For a Cargo-only desktop build, first run `node build-cli.mjs` from the desktop directory.

Launch `target/debug/coffeewake-desktop` from the repository root (add `.exe` on Windows). For a local macOS app bundle, use `pnpm exec tauri build --debug --bundles app --no-sign`. This build is for local testing only.

## Features and settings

A custom time starts after a short pause or Enter. Hiding the panel cancels unconfirmed input. Existing sessions continue. Use Quit in the tray menu to exit.

Battery protection is enabled by default at 20% (adjustable from 5% to 90%). On battery power, the desktop panel gives you 60 seconds to stop or add 10 minutes. Without a reply, the engine releases its own requests, including PID watches. This only works when a battery reading is available. The CLI alone does not show a popup.

On macOS, clicking the menu bar bean moves the panel to the selected display. macOS 26+ with the corresponding SDK uses NSGlassEffectView. Earlier versions use NSVisualEffectView. Reduce Motion suppresses animations. On Windows 11, Settings prefers Mica. The tray panel uses Acrylic where supported.

**Settings → General → Transparency** starts at 50% in manual mode. Turn on **Follow system** to hide the manual slider and use 50% when system effects are enabled or an opaque background when they are disabled. Turning it off restores your manual level. If the native backdrop is unavailable, the app stays opaque.

**Shortcuts** lets you change ⌥ ⇧ A to toggle Coffeewake and ⌥ ⇧ S to show the panel. Use Alt on Windows. You can also assign shortcuts for display wake and the first timer preset.

**Auto mode** lets you watch a running app once or save its executable path. Add it again if it moves. While the desktop runs, rules are checked about once a second. Stop all ignores current instances until they restart.

**Right-click the tray icon** for status, active process count, persistent tracking, presets and custom time. The display control and its shortcut apply during active sessions. Set the preference for future sessions under Power & battery. Unwatching a process from its submenu leaves it running.

**Notifications** supports individual events and a master switch. Timer completion, all tasks finished and low battery stops are on by default. OS permissions and Focus settings may affect delivery. The battery extension panel remains independent.

**Power** lets you require AC power or stop when unplugged. The optional time limit applies to the entire continuous awake period across manual sessions, CLI and watches. Adding a watch does not restart the clock. When time runs out, watched apps keep running.

**General** lets you enable launch at login. Move the app to a permanent location first. If you hide the tray icon, reopen Coffeewake to bring back the panel.

**About** offers a manual update check. The optional daily check is enabled by default and queries the GitHub API for the latest stable release of 0berkekaya/coffeewake. Updates are never installed automatically.

The current build can drain a battery. It does not override explicit sleep, closing a laptop lid or operating system power policy. No telemetry or usage analytics.

[Architecture](docs/architecture.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT](LICENSE)
