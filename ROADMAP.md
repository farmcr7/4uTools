# 4uTools Roadmap

**Status:** Reconciled milestone baseline, 2026-12-25. Planning is complete. Milestone 1 is in progress and is the next unfinished milestone.

## Milestone 0 — Research and architecture (complete)

- [x] Define product boundary, capability tiers, R1 scope, and architecture baseline.
- [x] Record security principles and contribution workflow.
- [ ] Review dependency licensing and packaging terms before selecting distributable binaries (open release prerequisite).

**Exit:** initial product and architecture documentation baseline completed; no application functionality was implied by this planning milestone. Dependency/licensing review remains a prerequisite to distribution, not a blocker to local development.

## Milestone 1 — Device foundation (in progress; next unfinished milestone)

The initial shell, a Rust `list_devices` command, ADB path lookup, basic ADB device parsing, and Device Center selection UI are present. Complete the vertical slice: distinguish authorization/offline/disconnected states accurately in UI, add bounded/deadlined subprocess execution and safe errors, resolve ADB server conflict behavior, define session-safe target identity, establish the typed operation/error/localization contracts, and establish Windows packaging plus Linux shared compile/package path. Do not add destructive operations.

**Exit criteria:** Windows recognizes authorized ADB devices and accurately distinguishes unauthorized/offline/disconnected states; multi-device target is explicit; Linux builds from shared code and reports environment prerequisites; ADB conflict behavior is safe and visible; commands use direct argument arrays; discovery subprocesses have enforced deadlines and bounded output; selected devices cannot be mislabeled as connected when unauthorized/offline. Current manual-only discovery is acceptable for the initial slice but must be clearly disclosed; decide whether event-driven discovery belongs in this milestone based on implementation evidence.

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
| No ADB execution timeout | P0 before further ADB operations | M1 |
| Output limit checked only after full buffering | P0 before further ADB operations | M1 |
| Stderr truncation is not redaction | P0 before support/log export and user-facing errors | M1; reinforce M3 |
| Device discovery is manual only | P1; disclose now and decide polling/event approach | M1 |
| Unauthorized/offline row wording says connected | P0 UI correctness | M1 |
| JS/Rust dependency version ranges and missing lockfiles | P1 reproducibility/supply chain | M1 release path and M6 |
| No tool provenance/hash/signature manifest | P0 before bundling or updating device tools | M1 design; M6 release gate |
| CSP permits unused external Google Fonts origins | P1 configuration cleanup | Next source/configuration change, M1 |

