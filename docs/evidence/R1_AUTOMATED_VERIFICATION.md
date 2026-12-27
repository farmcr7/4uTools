# Automated verification of private RC3

**Source** `bd6e23f62862d6ca58edb4276fd63c2938382936`, branch codex/r1-device-suite, 2026-12-27 UTC. Git reported a clean worktree before verification and during manifest creation. Later documentation references this exact revision. Links in this file refer to the source runs. [PR #2](https://github.com/farmcr7/4uTools/pull/2) tracks the subsequent evidence-only head separately.

## Windows workstation

Windows 11 Pro 26H2 x64 build 26300, PowerShell 7, Node 26.13.1, npm 11.20.0, TypeScript 5.9.3, Vite 7.3.8, Cargo and rustc 1.100.1, LLVM 23.1.5. Existing local installation with locked versions. Hosted runners perform clean npm installs. The CLI package inventory and native tools are in the [manifest](ARTIFACT_MANIFEST.md).

Run in src-tauri unless indicated. Each command below returned 0.

```powershell
cargo fmt --check
cargo check --locked --all-targets
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo test --locked --lib enumerate_wpd_without_logging_identifiers -- --ignored --nocapture
.\target\audit-tools\bin\cargo-audit.exe audit
```

- 79 passed, zero failed, three opt-in tests ignored in the default suite. The separate WPD test passed with zero devices. Attached portable device and authorized Android roundtrip were unavailable locally. The initial focused `cargo test --locked --lib portable::` run during development passed 12 with two ignored. The full suite reran those regressions.
- Coverage includes failed versus empty discovery, trickle deadlines, inherited handles, queue cancellation, stale generations, path guards, interrupted history, SQLite migration/snapshot/downgrade/corruption, confirmed actions, synthetic diagnostics masking, backup reread, short and overlong input, quota, changed sources, provider ownership and cancellation. See [native limitations](../../SECURITY.md).
- RustSec scanned 403 crate dependencies against 1,695 advisories and reported no vulnerabilities. The result is time-bound.

From the repository root, each command below returned 0. The final evaluation check ran after recording the new hashes in release.md.

```powershell
npm run build
npm run test:ui
node scripts/check-docs.mjs
node scripts/test-release.mjs
npm audit
node scripts/inventory.mjs --check
node scripts/verify-packages.mjs --build-only
npm run package:review -- --target x86_64-pc-windows-msvc --bundles nsis,msi --ci -- --locked
npm run test:ui
node scripts/check-evaluation.mjs
```

- Build ran `npm run check:locales`, `tsc -b` and `vite build`. 333 en/ar keys and placeholders matched. Comparison routing and cancellation passed. Both browser runs covered 760, 1220, 814, 610, 507 and 380 CSS px at scales 1, 1.5 or 2. Each checked ten offline workspaces, English → Arabic → actual reload → English, focus, keyboard navigation, layout and both-theme contrast. The second used the Tauri-generated frontend. No native IPC or phone was simulated.
- 137 local references in 18 documents at the source revision. Package substitution, missing installer format/path, invalid digest, scope and approval negative tests passed. npm audit found zero vulnerabilities. Checked 391 target versions, 486 locked entries, 206 runtime notice candidates. Installer and input validation passed for the local [artifact list](ARTIFACT_MANIFEST.md).
- The SDK command used ANDROID_HOME and verified FOURUTOOLS_TEST_ADB_SHA256 and FOURUTOOLS_TEST_AAPT_SHA256 environment pins for the installed SDK. It generated and signature-checked the four synthetic APKs without installation. Read-only observation with a verified adb and WPD enumeration found zero devices. Local WSL listing exited 1. Ubuntu verification was hosted.
- **Expected refusal, exit 1**. `node scripts/collect-notices.mjs --release` verified metadata then stopped at six unresolved native decisions. [Required decisions](LICENSE_CLEARANCE.md) remain open. This is a failing distribution gate.
- Initial sandbox queries to CIM and the NSIS cache were denied. Scoped read access succeeded on retry. Git warned about LF to CRLF conversion in the Windows working copy. The repository keeps shell scripts LF and pins selected notice bytes. No application assertion was relaxed.

## Hosted source results

The [desktop workflow](../../.github/workflows/desktop.yml) and [disposable integration workflow](../../.github/workflows/android.yml) contain the exact runner setup, commands, environment guards and tool checks. Node 22, Windows Server 2022 and Ubuntu 24.04. The PR checkout was synthetic merge `dd699eb534ffede7afd77c12dbfb13cc692c230a` against `ab6dd54ee3599aca64eee428955c0105b7fc727a`, verified from checkout logs. Neither PR was merged.

| Event | Desktop | Android 14 API 34 |
|---|---|---|
| push | [3/3](https://github.com/farmcr7/4uTools/actions/runs/52110817430) | [1/1](https://github.com/farmcr7/4uTools/actions/runs/52110817440), 37 video and 268 audio frames decoded |
| pull_request | [3/3](https://github.com/farmcr7/4uTools/actions/runs/52110821852) | [1/1](https://github.com/farmcr7/4uTools/actions/runs/52110821777), 22 video and 259 audio frames decoded |

- Desktop runners used `npm ci`, build, docs, policy, npm audit, Rust formatting, locked checks, Clippy with denied warnings, tests and `npm run package:review -- --bundles <format> --ci -- --locked`. Windows reported 79 passed and three ignored per job. Ubuntu reported 82 passed and three ignored. The Linux mount and picker regressions passed. Browser assertions ran on NSIS and Ubuntu. Installer scripts ran only in disposable hosted environments.
- `./scripts/verify-installer.ps1 -Format nsis` and `-Format msi` exercised installation, WebView2 launch, orderly close, removal, same-payload version upgrade and downgrade refusal, repair/reinstall, relaunch and metadata retention. `xvfb-run -a dbus-run-session -- bash scripts/verify-deb.sh` checked package structure, notices, launch and SQLite. Only push installed system-wide, tested upgrade, explicit dpkg downgrade refusal, removal and retention. Ubuntu logged portal choice and matching warnings, RealtimeKit property failures, missing skeleton and PipeWire connection warnings. No real desktop multimedia result is inferred.
- `node scripts/verify-packages.mjs`, `cargo test --locked --manifest-path src-tauri/Cargo.toml --lib android_roundtrip -- --ignored --nocapture` and `bash scripts/verify-screen.sh` exercised disposable fixture package changes, incomplete split rejection, authorized transfer and restore, diagnostics and headless recording. Both opt-in Rust tests passed per event. Emulator scripts must never be run as a device qualification shortcut.
- **Unavailable**. See [physical cases](PHYSICAL_DEVICE_QUALIFICATION.md) for each skipped device and native test and [the register](../R1_FINALIZATION.md) for real Windows clients, second Linux family, actual historical upgrades, independent review, credentials, signing and release-only checks. No production authorization.
