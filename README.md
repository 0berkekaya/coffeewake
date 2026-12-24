<img src="assets/coffeewake.svg" alt="Coffeewake" width="80">

# Coffeewake

[English](README.md) · [Türkçe](README.tr.md)

Keep a Mac or Windows PC awake while a timer or a tracked process runs. The display can sleep independently.

**0.1.0 local test build.** Tested on Apple Silicon. The Windows x64 desktop and CLI were cross-compiled. Runtime testing on Windows is pending.

[Preview notes](docs/RELEASE-0.1.0.md) · [CLI guide](docs/cli.md) · [Packaging](docs/packaging.md) · [Third-party notices](licenses/README.md)

## Use a local package

- **Mac arm64** — Drag the app from the DMG into Applications. The ZIP includes standalone CLI binaries. The app has a local signature and no Apple notarization.
- **Windows x64** — Use Setup or extract the entire portable ZIP. Microsoft Edge WebView2 Runtime is required. Windows binaries are unsigned.
- **First launch** — Click the menu bar or tray icon. Install the tools from Settings → CLI. If PATH changes, open a new terminal. Keep the desktop open for persistent app scanning.

```sh
cw 15m
cw status
cw stop
cw auto list
```

## Try it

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

## Scope

The first build includes a tray panel, adjustable presets, custom minutes, display control, light and dark themes, English and Turkish UI, process ID tracking and a standalone CLI. A custom time starts after a short pause or Enter. Hiding the panel cancels unconfirmed input. Existing sessions continue. Use Quit in the tray menu to exit.

Battery protection is enabled by default at 20% (adjustable from 5% to 90%). On battery power, the desktop panel gives you 60 seconds to stop or add 10 minutes. Without a reply, the engine releases its own requests, including PID watches. This only works when a battery reading is available. The CLI alone does not show a popup.

On macOS, clicking the menu bar bean moves the panel to the selected display. macOS 26+ with the corresponding SDK uses NSGlassEffectView. Earlier versions use NSVisualEffectView. Reduce Motion suppresses animations. Windows uses Acrylic where supported.

**Settings → General → Transparency** starts at 50% in manual mode. Turn on **Follow system** to hide the manual slider and use 50% when system effects are enabled or an opaque background when they are disabled. Turning it off restores your manual level. If the native backdrop is unavailable, the app stays opaque.

**Shortcuts** lets you change ⌥ ⇧ A to toggle Coffeewake and ⌥ ⇧ S to show the panel. Use Alt on Windows. You can also assign shortcuts for display wake and the first timer preset.

**Auto mode** lets you watch a running app once or save its executable path. Add it again if it moves. While the desktop runs, rules are checked about once a second. Stop all ignores current instances until they restart.

**Right-click the tray icon** for status, active process count, persistent tracking, presets and custom time. The display control and its shortcut apply during active sessions. Set the preference for future sessions under Power & battery. Unwatching a process from its submenu leaves it running.

**Notifications** supports individual events and a master switch. Timer completion, all tasks finished and low battery stops are on by default. OS permissions and Focus settings may affect delivery. The battery extension panel remains independent.

**Power** lets you require AC power or stop when unplugged. The optional time limit applies to the entire continuous awake period across manual sessions, CLI and watches. Adding a watch does not restart the clock. When time runs out, watched apps keep running.

**General** lets you enable launch at login. Move the app to a permanent location first. If you hide the tray icon, reopen Coffeewake to bring back the panel.

**About** offers a manual update check. The optional daily check is enabled by default and queries the GitHub API for the latest stable release of 0berkekaya/coffeewake. Updates are never installed automatically. Links and release information depend on the repository and release being published.

The current build can drain a battery. It does not override explicit sleep, closing a laptop lid or operating system power policy. No telemetry or usage analytics.

[Architecture](docs/architecture.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [MIT](LICENSE)
