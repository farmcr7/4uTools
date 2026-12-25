# Linux Development Prerequisites

4uTools shares Rust application services and the React/TypeScript frontend across Windows and Linux. Linux packaging and distro compatibility are not yet verified.

## Check the development environment

From a Linux shell at the repository root, run:

```sh
npm run check:linux-env
```

The checker verifies `rustc`, `cargo`, `node`, `npm`, `pkg-config`, and the `webkit2gtk-4.1` and `gtk+-3.0` pkg-config modules. Passing this check detects prerequisites; it does not prove that the app compiles or packages.

For Debian/Ubuntu, Tauri's current prerequisites include the build toolchain and development libraries such as `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, and `librsvg2-dev`. Package names and dependencies vary by distribution. Follow the [official Tauri v2 prerequisite guide](https://v2.tauri.app/start/prerequisites/) for the target distro rather than assuming these Debian package names apply everywhere.

## Project boundary

Shared device, error, and process contracts must remain in the common Rust crate. Linux-only package checks, desktop integration, udev guidance, and packaging belong behind platform adapters or platform-specific scripts. Do not run 4uTools as root as the normal device-permission fix. macOS is not part of this milestone.
