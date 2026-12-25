# 4uTools Handoff

**Updated:** 2026-12-26
**Phase:** Milestone 1 implementation is published on `codex/milestone-1-core-infrastructure` in [PR #1](https://github.com/farmcr7/4uTools/pull/1). Windows and shared-code checks passed; Linux build and hardware validation remain open M1 exit checks.

## Current decisions

- Windows is the primary target; Linux remains in the shared design and CI plan; macOS is deferred.
- Tauri 2 + React/TypeScript UI and Rust application core are the selected baseline.
- Official Android Platform Tools are the initial ADB/Fastboot integration; scrcpy is the screen engine.
- MTP is an OS-sensitive integration: investigate Windows WPD and Linux desktop MTP before choosing a shared library.
- R1 includes device overview, transfers, conservative app workflows, screen control, diagnostics, and guided wireless debugging.
- R1 also includes selective backup/restore of user-selected accessible files, not private app data or full-device state.
- English/Arabic resource localization, persisted language choice, RTL direction, locale-aware number/date formatting, and missing/extra translation key checks are implemented in the current branch.
- No generic full backup, private app data extraction, root exploit, or universal firmware repair promise.
- Core use is local with no required account or telemetry.

## Implementation state

- Added initial Tauri 2 / React / TypeScript / Rust project shell.
- Rust discovery queries the already-running `127.0.0.1:5037` ADB smart socket directly; it does not start, stop, or replace a server. Manual refresh only; no background discovery.
- Parsed states include authorized, unauthorized, offline, bootloader/recovery/sideload and unknown. Devices absent from a refresh are retained as disconnected. Session generations change after disconnect/reconnect, and explicit inspection rejects stale `{deviceId, sessionGeneration}` requests.
- The process runner uses direct argument arrays, operation deadlines, concurrent bounded output drains, cancellation, child termination, and typed outcomes. It is currently used for ADB version metadata, not device commands; no device commands exist in M1.
- The UI localizes the current Device Center in English and Arabic, persists language, switches RTL/LTR, and labels device authorization states accurately.
- Frontend direct dependency versions are exact and aligned to Tauri 2.13.x; both npm and Cargo lockfiles are present. Google Fonts CSP allowances have been removed.
- `npm run check:locales` passed (74 matching keys/placeholders); `npm run build` passed; `cargo fmt --all -- --check` passed; `cargo test` passed (13 tests); `cargo check` passed; and `npm run tauri -- build` produced Windows x64 MSI and NSIS bundles.
- Rust builds emit six dead-code warnings for foundation contracts/helpers not yet used by M1 runtime flows; no warning was hidden. The stable error codes and cancellation/diagnostic accessors are intended for later target-bound operation integration.
- Linux prerequisite detection and development/package guidance exist. `wsl --list --quiet` found no installed distro, so Linux compilation and packaging remain unverified on this host.
- ADB executable provenance/hash/signature verification is not implemented. Safe errors avoid displaying captured stderr, but a general redaction system for diagnostics/export is not implemented.

## Research findings that shape the plan

- ADB requires Developer options and device-side RSA authorization for USB; Android 11+ supports pairing-based wireless debugging.
- scrcpy is cross-platform and non-invasive, but audio/input support depends on Android version and OEM behavior.
- MTP file transfer depends on device USB mode and host OS/device-driver integration.
- Fastboot and firmware operations are device-specific and can erase data or brick a device.
- 3uTools is an iOS-focused reference. Samsung Smart Switch and Microsoft Phone Link have vendor/platform privileges that generic Android interfaces do not provide.
- The original foundation ZIP added important requirements now merged into the current spec: selective user-file backup/restore, explicit compatibility evidence labels, centralized localization, a centralized operation engine, and approved-tool integrity tracking.

## Immediate next actions

1. Run Linux prerequisite/build validation in a Linux environment; this host has no WSL distro, so this M1 exit criterion remains open.
2. Run real-device multi-OEM and multi-device state checks; no device hardware was available for this verification.
3. Review PR #1 and the six Rust dead-code warnings; they correspond to foundation hooks not yet exercised by runtime operations.
4. Preserve manual-only discovery as a disclosed limitation; event-driven discovery and general diagnostics redaction are later follow-up work.

## Open risks

- MTP access and simultaneous ADB behavior vary by OEM driver and desktop stack.
- ADB server conflicts with Android Studio or other tools need safe, visible handling.
- Tool redistribution terms, especially scrcpy and platform tools, need release review.
- Device coverage cannot be claimed until hardware test inventory exists.
- Linux distro compatibility and real USB/ADB device state coverage remain unverified.
- ADB tool lookup is not protected by a provenance, checksum, or signature verification system.
- There is no general redaction pipeline; support-bundle/log export remains out of scope.

