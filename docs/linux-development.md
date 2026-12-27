# Linux Development Prerequisites

4uTools shares Rust application services and the React/TypeScript frontend across Windows and Linux. [Ubuntu 24.04 x64 CI](https://github.com/farmcr7/4uTools/actions/runs/51980048726/job/160714185324) passed compilation, 39 default Rust tests, Debian packaging, extraction, a visible desktop window under Xvfb and a SQLite integrity check on 406f2c4. The virtual session reported GTK portal selection, PipeWire and RealtimeKit warnings. A separate [Android emulator run](https://github.com/farmcr7/4uTools/actions/runs/51980048752) exercised backend and upstream media operations. Later hosted checks exercise real package installation, a same-payload version fixture and removal. See [current validation](validation.md). Physical desktops, upgrades from older application logic and other distributions remain unverified.

## Check the development environment

From a Linux shell at the repository root, run:

```sh
npm run check:linux-env
```

The checker verifies `rustc`, `cargo`, `node`, `npm`, `pkg-config`, and the `webkit2gtk-4.1` and `gtk+-3.0` pkg-config modules. Passing this check detects prerequisites; it does not prove that the app compiles or packages.

For Debian/Ubuntu, Tauri's current prerequisites include the build toolchain and development libraries such as `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, and `librsvg2-dev`. Package names and dependencies vary by distribution. Follow the [official Tauri v2 prerequisite guide](https://v2.tauri.app/start/prerequisites/) for the target distro rather than assuming these Debian package names apply everywhere.

## Project boundary

Shared device, error, and process contracts must remain in the common Rust crate. Linux-only package checks, desktop integration, udev guidance, and packaging belong behind platform adapters or platform-specific scripts. Do not run 4uTools as root as the normal device-permission fix. macOS is not part of this milestone.

## Debian packaging

Install the development libraries above plus patchelf and use Node 22 and a current stable Rust toolchain. Run the following in a clean checkout.

```sh
npm ci
npm run check:linux-env
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run package:review -- --bundles deb --ci -- --locked
```

The generated .deb is under src-tauri/target/release/bundle/deb. Use an isolated test system for installation. A desktop session needs a working xdg-desktop-portal backend for pickers, zenity for native confirmation dialogs, gio, gvfs-backends and gvfs-fuse for mounted MTP browsing and an appropriate USB permission rule for the manufacturer. Consult the distribution Android udev package and log out and back in after group changes. Keep the desktop app unprivileged. No macOS build is provided.
