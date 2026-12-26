# Validation record

Scope is the R1 development branch stacked on PR #1. Release approval is open. Verify the tested code revision separately from later documentation-only changes. See [release notes](release.md) and [the authoritative status](../SPEC.md#51-current-implementation-status).

## Windows x64

- Rust formatting, all-target check and Clippy with warnings denied passed. Three needless borrows found by the initial Clippy run were corrected before rechecking.
- The updated suite passed 39 tests, including ambiguous transport rejection, v1 migration, companion set changes and rejection of invalid recording headers. Both opt-in hardware checks passed separately on c5a051b. A repeat on the new worktree failed both presence assertions. No target appeared on ADB and WPD counted zero. The new Windows hardware pass remains blocked. Coverage includes failure versus absence, session generation changes and loss of authorization, bounded ADB frames and slow trickle, inherited pipes and process tree cancellation, database migration protection and interrupted-job recovery, queue locking, executable tampering, path rejection, package parsing, invalid endpoints, non-clobber writes and corrupted backups.
- Production build passed TypeScript, Vite 7.3.8 and 269 matching English/Arabic keys and placeholders. npm audit initially reported Vite issues. Updating from 7.2.0 to 7.3.8 resolved the findings in the subsequent audit.
- Local MSI and NSIS creation succeeded. Both signatures were checked and both report NotSigned. The release executable launched with a live ADB server. Observed the Pixel overview with a masked identifier, navigation to Files, English to Arabic RTL and back, and one portable device via WPD. Reopened the final evaluation build after the local instance guard and selector changes. The dependency-updated executable also showed live Android version, API, battery, storage and display facts. No clean-machine install, upgrade, uninstallation or screen-reader certification.

## Dependency checks

The initial cargo-audit run identified [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459) in libsqlite3-sys and unmaintained zbus_names, zvariant and zvariant_derive dependencies. Updated rusqlite from 0.37.0 to 0.44.0, libsqlite3-sys to 0.41.0 and rfd from 0.15.4 to 0.18.0. cargo-audit 0.23.0 then checked 403 locked dependencies against the freshly fetched database of 1,691 advisories without findings. Repeated Rust, frontend, packaging and both hardware checks on Windows. The desktop license inventory has a different scope because it filters Cargo by platform and includes npm.

## Scoped compatibility evidence

| Level | Environment | Operation and observations |
|---|---|---|
| Verified | Windows x64, Google Pixel 5, Android 14 API 34, USB, Platform Tools 37.0.3 | Session discovery and authorization. Device facts present for manufacturer, model, OS/API, battery, charging, health, capacity, free space, resolution, density and uptime. Package enumeration returned system entries. No private inventory saved. |
| Verified | Same phone, generated fixture only | Pushed a file containing synthetic bytes in an exclusively created directory. Checked SHA-256, browsed root and directory, enumerated recursively, pulled the file into a versioned backup, verified the manifest, restored to a distinct path, checked bytes by digest and removed the fixture. The first run exposed handle reuse after adb replaced a temporary path. Reopening the downloaded path corrected the failure. Later runs passed. |
| Verified | Windows WPD | The native count API and desktop control reported at least one device. This is separate from permission to browse or transfer. |
| Verified | Same phone, upstream scrcpy 5.0.1 | Matched Windows zip SHA-256 to official release metadata and compared its 16 files. A separate four-second software renderer probe with control and audio off received video frames and exited normally. This does not certify the entire application workflow. |
| Experimental | Shared desktop implementation | App-directed scrcpy lifecycle and options, diagnostics, update/install including splits, user-package changes and pairing. No personal packages were modified. |
| Unknown | Other phones, simultaneous physical sessions, Linux hardware, Wi-Fi, OEM policy | No multi-OEM, multi-device physical, audio/control, personal recording, screenshot, log export, actual wireless or destructive-package evidence. MTP copy is OS-managed. |
| Unsupported | All R1 configurations | Arbitrary private-app access, firmware flashing, rooting and universal backup. |

A compatibility level attaches to the exact observation. Compatible means inferred from confirmed capabilities without a complete workflow test. The UI leaves unclassified live devices Unknown. Neither the schema nor a model string certifies a new session.

## Reproduction

Run `npm ci`, `npm run build`, `npm audit` and `node scripts/inventory.mjs` in the repository. In src-tauri run `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo test --locked` and `cargo clippy --locked --all-targets -- -D warnings`. Build from the repository with `npm run tauri -- build --bundles nsis,msi --ci -- --locked`. For Ubuntu see [Linux development](linux-development.md).

For an explicitly approved hardware run, use one authorized test phone with a writable shared Download directory. Verify the installed adb publisher and digest independently. Set FOURUTOOLS_ADB_PATH to that executable and FOURUTOOLS_TEST_ADB_SHA256 to the approved digest. From src-tauri run `cargo test --locked --lib android_roundtrip -- --ignored --nocapture`. This writes only test paths, reads facts, file metadata and package inventory, and attempts fixture cleanup. A failed transfer can leave a test directory or partial upload. Inspect before retrying. Use `cargo test --locked --lib portable_attached -- --ignored` with an attached portable device to check enumeration. Never print or publish personal identifiers or contents.

### Disposable APK fixture

`node scripts/verify-packages.mjs --build-only` generated signed no-code APKs for a single install, an update and a base plus split. apksigner verification and AAPT2 package identity checks passed on Windows. The script requires a JDK, ANDROID_HOME, Build Tools 36.0.0, android-36 platform and previously verified FOURUTOOLS_TEST_ADB_SHA256 and FOURUTOOLS_TEST_AAPT_SHA256 values. A fresh test certificate is generated per run. These keys are never application signing credentials.

To test Package Manager operations, start an isolated disposable AVD named fourutoolsQA. Set FOURUTOOLS_TEST_EMULATOR to its emulator-NNNN transport. Omit --build-only to exercise the SDK commands and check each state. The probe refuses physical targets and only removes its own randomized package. [The API 34 job](https://github.com/farmcr7/4uTools/actions/runs/51976568208) verified both single versions, disable/enable, a two-APK update, split presence and uninstall on acc992c. This checks the command contract separately from the desktop confirmation UI. [The expanded job on a6d4256](https://github.com/farmcr7/4uTools/actions/runs/51977738381) passed those checks and the Rust backend roundtrip on Ubuntu. The same API 34 AVD returned a framed PNG, bounded logcat, device facts and inventory. The Rust probe verified push, directory listings, selective backup, manifest and restore. No physical Linux hardware was involved. The next hosted probe uses an upstream static scrcpy build for a six-second recording and asks ffprobe to decode audio and video frames.

## CI

Hosted-only lifecycle probes use a fresh Windows profile to install the per-user NSIS bundle, launch and close the app, reinstall the same version, relaunch and uninstall without a data purge. They compare database digests before and after each installer action. The Ubuntu probe extracts the amd64 Debian payload without a system install and checks a visible X11 window and database integrity in isolated XDG directories. These automated checks do not certify a version upgrade or interactive client operating systems.

[Ubuntu 24.04 Debian and Windows Server 2022 NSIS checks](https://github.com/farmcr7/4uTools/actions/runs/51949393779) passed on dfde41b. [Native safeguards and UI revisions](https://github.com/farmcr7/4uTools/actions/runs/51950414413) passed on 35bdf2b. [The security update build](https://github.com/farmcr7/4uTools/actions/runs/51951252891) passed both jobs on c5a051b. CI does not upload installers or sign anything. Compilation does not establish hardware or desktop-session support.
