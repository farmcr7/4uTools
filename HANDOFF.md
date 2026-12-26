# 4uTools Handoff

**Updated:** 2026-12-26
**Phase** Milestone 1 remediation is under independent review in [PR #1](https://github.com/farmcr7/4uTools/pull/1) on `codex/milestone-1-core-infrastructure`. Linux and hardware checks remain open.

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
- Authorized, unauthorized, offline, bootloader and unknown states come from the ADB list. Recovery and sideload share the bootloader label. Only a valid complete observation can mark missing devices disconnected from ADB. A failed refresh preserves the last known facts, marks them unverified and blocks inspection. Rediscovery after failure or disconnect, or a changed transport ID, issues a new generation.
- The optional `adb version` subprocess uses capped output, a separate two-second timer and cancellation. Windows assigns a suspended child to a private job before resuming it. Unix uses process groups. The runner polls both pipes without reader threads and allows 300 ms for cleanup after timeout or cancellation. Incomplete output prevents success.
- The ADB socket uses one absolute two-second request deadline across connect, write, status, frame length, and payload reads. A slow-trickle peer regression test verifies the deadline is not reset per read.
- The UI localizes the current Device Center in English and Arabic, persists language, switches RTL/LTR, and labels stale observation state as unverified. It has locale number/date formatters; the date formatter is not currently used by a visible date field.
- Frontend direct dependency versions are exact and aligned to Tauri 2.13.x; both npm and Cargo lockfiles are present. Google Fonts CSP allowances have been removed.
- Windows x64 with Rust 1.100.1 passed the focused regressions and `cargo test --locked` (24 passed), `cargo fmt --all -- --check`, `cargo check --locked --all-targets` and `npm run build` (76 matching keys and placeholders, TypeScript and Vite). Windows requires Rust 1.100+ for the main thread handle.
- `npm run tauri -- build` produced Windows x64 MSI and NSIS bundles. Installation and upgrade were not exercised.
- Six library dead-code warnings remain for unused error variants, `with_safe_detail`, `stderr`, `kind`, `cancel` and `safe_process_error`. The test build repeats three.
- Linux build, package and process group behavior remain unverified. WSL enumeration requested elevation, so no Linux checks ran.
- ADB executable provenance/hash/signature verification is not implemented. Safe errors avoid displaying captured stderr, but a general redaction system for diagnostics/export is not implemented.

## Research findings that shape the plan

- ADB requires Developer options and device-side RSA authorization for USB; Android 11+ supports pairing-based wireless debugging.
- scrcpy is cross-platform and non-invasive, but audio/input support depends on Android version and OEM behavior.
- MTP file transfer depends on device USB mode and host OS/device-driver integration.
- Fastboot and firmware operations are device-specific and can erase data or brick a device.
- 3uTools is an iOS-focused reference. Samsung Smart Switch and Microsoft Phone Link have vendor/platform privileges that generic Android interfaces do not provide.
- The original foundation ZIP added important requirements now merged into the current spec: selective user-file backup/restore, explicit compatibility evidence labels, centralized localization, a centralized operation engine, and approved-tool integrity tracking.

## Immediate next actions

1. Review the recovery generation, inherited pipe tests and absolute socket deadline in PR #1.
2. Run the Linux prerequisite checker, build, process tests and packaging on Linux.
3. Validate authorization, server failures, reconnects and simultaneous devices on physical devices across OEMs.
4. Keep event-driven discovery and general diagnostics redaction as follow-up work.

## Open risks

- MTP access and simultaneous ADB behavior vary by OEM driver and desktop stack.
- Manual discovery can miss reconnects with identical identifiers. An escaped Unix descendant may survive group termination.
- Tool redistribution terms, especially scrcpy and platform tools, need release review.
- Device coverage cannot be claimed until hardware test inventory exists.
- Linux distro compatibility and real USB/ADB device state coverage remain unverified.
- ADB tool lookup is not protected by a provenance, checksum, or signature verification system.
- There is no general redaction pipeline; support-bundle/log export remains out of scope.

## R1 development · Runtime and device access

Stacked on PR #1. Added SQLite schema v1 and interrupted-job recovery, a serialized cancellable queue, generation-bound queries, tool selection and digest approval, battery/display/storage queries and explicit wireless endpoints. Discovery no longer launches an unapproved binary. Tool trust is local approval, not publisher authentication. UI integration and hardware validation pending.

## R1 development · Desktop packaging path

Added Windows NSIS and Linux Debian CI checks with a PNG conversion of the existing app icon. No binary upload or signing. Windows library tests passed 30/30 on the runtime batch, with unused-code warnings. CI outcome pending.

## R1 development · Transfer and backup engine

Added shared-storage enumeration, bounded recursive plans, local picker grants, digest conflict checks, staged writes, selective backup and restore. Backups preserve selected paths relative to /sdcard. Incomplete directories lack a verified report. Three local path and integrity regressions passed on Windows. Device-side toybox behavior remains unverified.

## R1 development · Applications, media and diagnostics

Added primary-user package queries and guarded changes, AAPT2 identity checks, supervised scrcpy, bounded logcat, explicit PNG and JSON exports, and OS file-manager launch for MTP. Package parser test passed on Windows. The desktop owns MTP copy outcomes. Android, audio, control, screen recording and wireless flows require real-device validation.

## R1 development · Bilingual desktop workspace

Replaced planned navigation with session-aware workspaces, confirmations, transfer previews, queue activity, tool onboarding, light/dark preferences and redacted-by-default report composition. Locale and TypeScript build checks passed before final formatting. Audit identified Vite advisories. Updated to 7.3.8 within the existing major, with zero findings on install.

## R1 development · Windows and Pixel validation

Verified Windows WPD enumeration, Android 14 API 34 facts, inventory, root and recursive listings, an isolated push, verified pull into a backup, manifest inspection and restore on Pixel 5. The first run exposed a retained temp-file handle after adb replaced the file. Reopening the downloaded path corrected verification. Repeated the roundtrip with cleanup. Checked scrcpy 5.0.1 archive against upstream, then observed video frames in a four-second software-renderer test with audio and control disabled. No personal data captured. Added opt-in tests and desktop SDK path discovery.

## R1 development · Release safeguards

Added native prompts for tool trust, package changes and conflict replacement. Guarded metadata recovery with an app-data lock and added revocation. Fixed premature ADB controls on the file page and shortened device choices. Windows release builds, 246 localized keys, 35 default tests, both opt-in hardware checks, all-target check and strict Clippy passed. Full product approval remains open.

