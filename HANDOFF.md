# 4uTools Handoff

**Updated:** 2026-12-25  
**Phase:** Planning complete; Milestone 1 is in progress and remains the next unfinished milestone.

## Current decisions

- Windows is the primary target; Linux remains in the shared design and CI plan; macOS is deferred.
- Tauri 2 + React/TypeScript UI and Rust application core are the selected baseline.
- Official Android Platform Tools are the initial ADB/Fastboot integration; scrcpy is the screen engine.
- MTP is an OS-sensitive integration: investigate Windows WPD and Linux desktop MTP before choosing a shared library.
- R1 includes device overview, transfers, conservative app workflows, screen control, diagnostics, and guided wireless debugging.
- R1 also includes selective backup/restore of user-selected accessible files, not private app data or full-device state.
- Localization requirements include centralized English/Arabic resources, persisted language choice, RTL, locale formatting, and missing-translation checks; none is implemented yet.
- No generic full backup, private app data extraction, root exploit, or universal firmware repair promise.
- Core use is local with no required account or telemetry.

## Implementation state

- Added initial Tauri 2 / React / TypeScript / Rust project shell.
- Added typed ADB device discovery and parsing for authorized, unauthorized, offline, and bootloader states.
- Added an initial Device Center UI with explicit device selection and access messaging.
- ADB is located from `FOURUTOOLS_ADB_PATH`, an app-relative resource path, or `PATH`; no ADB binary is bundled yet.
- The current source implements manual-only discovery, not event-driven discovery. Disconnected devices disappear from the returned list rather than receiving a disconnected state.
- The UI can select unauthorized/offline rows but currently labels any selected row “Connected through ADB”; correct this before treating the status as reliable.
- ADB invocation has no enforced timeout. Its 1 MiB output check occurs after `Command::output()` has buffered stdout, and stderr truncation is not content redaction.
- Dependency pinning/lockfiles, executable provenance/integrity checks, safe ADB conflict handling, and Windows/Linux packaging are incomplete.
- No build or test command has been run in this milestone.

## Research findings that shape the plan

- ADB requires Developer options and device-side RSA authorization for USB; Android 11+ supports pairing-based wireless debugging.
- scrcpy is cross-platform and non-invasive, but audio/input support depends on Android version and OEM behavior.
- MTP file transfer depends on device USB mode and host OS/device-driver integration.
- Fastboot and firmware operations are device-specific and can erase data or brick a device.
- 3uTools is an iOS-focused reference. Samsung Smart Switch and Microsoft Phone Link have vendor/platform privileges that generic Android interfaces do not provide.
- The original foundation ZIP added important requirements now merged into the current spec: selective user-file backup/restore, explicit compatibility evidence labels, centralized localization, a centralized operation engine, and approved-tool integrity tracking.

## Immediate next actions

1. Add an enforced ADB execution deadline and streaming/bounded output handling; do not treat the current post-buffer check as a limit.
2. Replace “connected” wording for unauthorized/offline rows; define disconnected state behavior and document manual refresh until discovery changes.
3. Implement safe ADB server conflict reporting and target-session binding before mutating actions.
4. Add genuine redaction for any error/log details that may contain identifiers or secrets.
5. Pin dependencies and generate lockfiles when dependency installation/build work is authorized; create a tool provenance/integrity plan before bundling.
6. Complete Windows and Linux packaging path and run the transport validation spikes on real hardware in the relevant implementation phase.
7. Keep Milestone 5 selective backup/restore in the R1 plan; it must not be marketed as full-device or private app-data backup.

## Open risks

- MTP access and simultaneous ADB behavior vary by OEM driver and desktop stack.
- ADB server conflicts with Android Studio or other tools need safe, visible handling.
- Tool redistribution terms, especially scrcpy and platform tools, need release review.
- Device coverage cannot be claimed until hardware test inventory exists.
- CSP still permits external Google Fonts origins although the CSS currently uses system fonts; cleanup requires a configuration/source change.

