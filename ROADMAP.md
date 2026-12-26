# 4uTools Roadmap

**Status:** Milestone 1 implementation and review remediation are published in PR [#1](https://github.com/farmcr7/4uTools/pull/1). Linux compilation and real-device hardware coverage remain open exit checks.

## Milestone 0 — Research and architecture (complete)

- [x] Define product boundary, capability tiers, R1 scope, and architecture baseline.
- [x] Record security principles and contribution workflow.
- [ ] Review dependency licensing and packaging terms before selecting distributable binaries (open release prerequisite).

**Exit:** initial product and architecture documentation baseline completed; no application functionality was implied by this planning milestone. Dependency/licensing review remains a prerequisite to distribution, not a blocker to local development.

## Milestone 1 — Core infrastructure (in progress; next unfinished milestone)

The Device Center supports startup and manual discovery, English and Arabic resources, and explicit read-only session inspection. Failed observations preserve last-known facts and block inspection. Successful rediscovery renews the generation. The app neither starts nor replaces the external ADB server. See [SPEC §5.1](SPEC.md#51-current-implementation-status) for scope.

**Exit checks**

- [x] Windows helper tests cover server failure, valid absence, recovery, transport changes and stale targets.
- [x] Verify absolute socket deadlines, frame caps, bounded output, cancellation and inherited pipe cleanup on Windows.
- [x] Run Rust and frontend checks and generate Windows x64 MSI and NSIS bundles.
- [x] Lock dependency resolution and document tool provenance requirements. Integrity enforcement remains pending.
- [ ] Validate Linux prerequisites, shared build, process groups and packaging on Linux.
- [ ] Test multi-device state changes on physical devices across OEMs.
- [ ] Complete independent review of PR #1.

Manual refresh can miss changes between observations. Device commands and M2 workflows remain outside this milestone.

## Milestone 2 — File workflows and operation engine

Deliver user-selected MTP/ADB transport discovery, browse/list/transfer, conflict handling, queue progress, cancellation, and actionable errors. Implement the central operation lifecycle, per-device target binding, resource locks, operation records/events, and conservative retry policy needed by transfers. Complete Windows and Linux MTP integration spikes first; choose system delegation vs a supported library based on observed device coverage.

**Exit:** integrity/size verification, clear partial failure semantics, destination preview, and tested device/OS matrix.

## Milestone 3 — App management and diagnostics

Add package inventory, APK install, conservative uninstall, logcat capture, screenshots where supported, and redacted support bundle export. Introduce a risk classifier and operation history before adding any mutating app actions.

**Exit:** target-bound operations, verifiable results, package risk labels, and bundle redaction preview.

## Milestone 4 — Screen Studio and wireless ADB

Integrate verified scrcpy distribution or user-installed detection after licensing decision. Add guided Android 11+ pairing and session management. Report version/API-dependent audio and input capabilities.

**Exit:** no hidden network listener, explicit pairing, process cleanup, and support matrix for screen and audio.

## Milestone 5 — Selective backup and restore

Implement user-selected accessible-file backups with a versioned manifest, file data, checksums, metadata, and backup report. Add restore planning, destination preview, conflict choices, validation, and safe interruption behavior. Do not include private app data or claim a full-device backup.

**Exit:** required checks are recorded before a backup is reported complete; restore never silently overwrites/deletes; supported transport limitations are disclosed; backup contents remain in a user-selected location.

## Milestone 6 — Release hardening

Signed Windows installer, Linux package channel, dependency inventory, update validation, crash-safe settings migrations, accessibility review, docs/help content, and clean install/upgrade/uninstall flows.

**Exit:** release gates in [SPEC.md](SPEC.md) met; security review complete; known compatibility limitations published.

## Later milestones

- **M7 Maintenance Lab:** device/image compatibility catalog and carefully constrained Fastboot/recovery workflows.
- **M8 Optional root capabilities:** only after threat review and supported-device evidence.
- **M9 Extensibility:** reviewed adapter/plugin contract if there is a concrete demand and permission isolation model.

## Cross-cutting work

Every milestone updates docs, dependency inventory, platform compatibility notes, and security decisions. Maintain CI for Windows and Linux from the first implementation milestone. Hardware coverage must include different OEM USB stacks, Android API levels, authorization states, and multiple attached devices. Avoid claims of universal behavior based on emulator-only results.

## Audit remediation mapping

| Finding | Priority | Roadmap placement |
|---|---|---|
| No ADB execution timeout | P0 before future ADB device operations | M1 runner has absolute process deadline and tree cleanup; use it for every future subprocess |
| Output readers could block after parent exit | P0 | M1 polls both pipes without reader threads and limits cleanup after tree termination to 300 ms |
| ADB socket timeout reset on partial reads | P1 | M1 uses one absolute deadline across all request phases |
| Output was buffered before size checking | P0 | M1 caps retained data per stream and reports incomplete capture separately from truncation |
| Truncation mistaken for redaction | P0 before support/log export | Safe UI error mapping exists; general redaction pipeline remains M3/support-export prerequisite |
| Device discovery is manual only | P1 | Disclosed M1 limitation; polling/event discovery remains follow-up |
| Unauthorized/offline rows were called connected | P0 | M1 UI distinguishes states |
| Dependency ranges and lockfile gaps | P1 | Exact frontend direct versions and npm/Cargo lockfiles in M1 |
| No tool provenance/hash/signature verification | P0 before bundling/updating device tools | Manifest design documented; implementation and release review remain open |
| CSP permitted unused external Google Fonts origins | P1 | Removed in M1 configuration |
| Failed discovery was treated as an empty list | P0 | Corrected: preserve last-known data, mark stale, block stale targets and renew generation on rediscovery. Only valid lists establish absence |

