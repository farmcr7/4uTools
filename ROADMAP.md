# 4uTools Roadmap

**Status** · M1 remains open for external review and broader hardware coverage. [PR #2](https://github.com/farmcr7/4uTools/pull/2) is stacked on [PR #1](https://github.com/farmcr7/4uTools/pull/1). M2–M6 have implementation work in parallel. None is closed on UI or compilation evidence alone. See [validation](docs/validation.md).

## Milestone 0 — Research and architecture (complete)

- [x] Define product boundary, capability tiers, R1 scope, and architecture baseline.
- [x] Record security principles and contribution workflow.
- [ ] Review dependency licensing and packaging terms before selecting distributable binaries (open release prerequisite).

**Exit:** initial product and architecture documentation baseline completed; no application functionality was implied by this planning milestone. Dependency/licensing review remains a prerequisite to distribution, not a blocker to local development.

## Milestone 1 — Core infrastructure (in progress; next unfinished milestone)

The Device Center supports startup, four-second and manual discovery, English and Arabic resources, and explicit read-only session inspection. Failed observations preserve last-known facts and block inspection. Successful rediscovery renews the generation. Discovery attaches to an existing server. CLI operations preflight compatibility. See [SPEC §5.1](SPEC.md#51-current-implementation-status) for scope.

**Exit checks**

- [x] Windows helper tests cover server failure, valid absence, recovery, transport changes and stale targets.
- [x] Verify absolute socket deadlines, frame caps, bounded output, cancellation and inherited pipe cleanup on Windows.
- [x] Run Rust and frontend checks and generate Windows x64 MSI and NSIS bundles.
- [x] Lock dependency resolution and document tool provenance requirements. Local SHA-256, adjacent component and cached Windows signature checks implemented. Publisher pinning remains open.
- [x] Validate Linux prerequisites, shared build, process groups, Debian packaging and extracted app startup on Linux.
- [ ] Test multi-device state changes on physical devices across OEMs.
- [ ] Complete independent review of PR #1.

Polling can miss changes between observations. Device commands and M2 workflows remain outside this milestone.

## Milestone 2 — File workflows and operation engine

**Partial.** ADB selection, transfer plans, per-item verification, queue and SQLite history implemented. Native WPD and mounted GVFS browsing and recursive create-only copies now share queued checks. Test stable object identity, folder and outbound transfers, conflicts, blocked calls and disconnects on real providers.

Deliver user-selected MTP/ADB transport discovery, browse/list/transfer, conflict handling, queue progress, cancellation, and actionable errors. Implement the central operation lifecycle, per-device target binding, resource locks, operation records/events, and conservative retry policy needed by transfers. Complete Windows and Linux MTP integration spikes first; choose system delegation vs a supported library based on observed device coverage.

**Exit:** integrity/size verification, clear partial failure semantics, destination preview, and tested device/OS matrix.

## Milestone 3 — App management and diagnostics

**Partial.** Inventory, staged APK input and schema-checked support JSON with native confirmation implemented. Install/update/split and primary-user commands passed on a disposable API 34 emulator. Exercise desktop confirmation and policy handling on a test phone. Emulator PNG framing and bounded logcat passed. Verify private-text removal, exports and secure-window restrictions.

Add package inventory, APK install, conservative uninstall, logcat capture, screenshots where supported, and redacted support bundle export. Introduce a risk classifier and operation history before adding any mutating app actions.

**Exit:** target-bound operations, verifiable results, package risk labels, and bundle redaction preview.

## Milestone 4 — Screen Studio and wireless ADB

**Partial.** Upstream video observed on Pixel and audio/video decoded from an emulator MKV with timing and shutdown warnings. Supervision now pins the server, disables clipboard autosync in control mode and supports timed stops. Wireless acknowledgments must match the requested endpoint. Verify OEM control, audio restrictions, pairing and disconnect.

Integrate verified scrcpy distribution or user-installed detection after licensing decision. Add guided Android 11+ pairing and session management. Report version/API-dependent audio and input capabilities.

**Exit:** no hidden network listener, explicit pairing, process cleanup, and support matrix for screen and audio.

## Milestone 5 — Selective backup and restore

**Partial.** One historical Pixel fixture roundtrip, offline inspection, filtered history and full readback before publishing the completion marker. Test large folders, conflicts, storage exhaustion, corrupt media and actual disconnects.

Implement user-selected accessible-file backups with a versioned manifest, file data, checksums, metadata, and backup report. Add restore planning, destination preview, conflict choices, validation, and safe interruption behavior. Do not include private app data or claim a full-device backup.

**Exit:** required checks are recorded before a backup is reported complete; restore never silently overwrites/deletes; supported transport limitations are disclosed; backup contents remain in a user-selected location.

## Milestone 6 — Release hardening

**Open.** The maintainer approved MIT for first-party code. [Release gates](docs/release.md) include Windows client and MSI QA, independent security and licensing review, signing and manual update verification.

Windows Server 2022 NSIS and MSI installation, same-version reinstall or repair, launch and removal retained metadata in CI. Ubuntu 24.04 now exercises installation, Xvfb startup, SQLite integrity and removal with retained metadata. The review packaging command checks the dependency inventory and includes 206 runtime notice sets and installer texts. RC1 records all 486 lock versions, enforces notice drift checks, requires preinstalled WebView2, rejects Windows installer downgrade by configuration and adds same-payload version fixtures. Independent follow-up verifies post-policy paths and directory conflicts, checks publication boundaries and rejects literal local builder paths in release executables. Hosted Windows checks compare installed executable digests and MSI downgrade detection. NSIS policy is checked in the generated script alongside observed rejection and unchanged registration. Final native obligations are tracked in [notices](docs/notices.md). Remaining work includes a signed Windows installer, Linux package channel, final payload clearance, update validation, crash-safe settings migrations, accessibility review, docs/help content, and clean install/upgrade/uninstall flows.

**Exit:** release gates in [SPEC.md](SPEC.md) met; security review complete; known compatibility limitations published.

## Later milestones

- **M7 Maintenance Lab:** device/image compatibility catalog and carefully constrained Fastboot/recovery workflows.
- **M8 Optional root capabilities:** only after threat review and supported-device evidence.
- **M9 Extensibility:** reviewed adapter/plugin contract if there is a concrete demand and permission isolation model.

## Cross-cutting work

Every milestone updates docs, dependency inventory, platform compatibility notes, and security decisions. Maintain CI for Windows and Linux from the first implementation milestone. Hardware coverage must include different OEM USB stacks, Android API levels, authorization states, and multiple attached devices. Avoid claims of universal behavior based on emulator-only results.

## RC1 follow-through

Implemented in 0.9.0 for review are explicit conflict policies, bounded path expansion, temporary recording publication, offline recording inspection, tool digest recheck, APK error mapping, persistent manual channel selection, first-run guidance, database quick checks and offline bilingual navigation tests. Desktop interaction, hard cancellation of blocking provider calls, real file interruption recovery, physical MTP scope, native supply-chain evidence and cross-platform qualification remain open. Use the [acceptance record](docs/acceptance.md) and [lab procedure](docs/qualification.md) before setting release status.

## RC2 follow-through

0.9.1 adds experimental native tree transfers, stronger publication and package checks, metadata rollback material, opt-in facts and explicit failure tests for the distribution gate. See the [RC2 evidence](docs/validation.md) and [native review packet](docs/notices.md).

1. Complete provider qualification. Measure abort latency on locked, disconnected and full devices. Caller waits now end independently while blocked workers retain ownership. Assess process isolation only with a safe crash-recovery and ownership protocol. Preserve the committed prefix and require fresh preview before retry.
2. Run the physical matrix and genuine previous-version upgrades on client systems, including assistive technology and missing WebView2. Keep emulator, fake-provider and same-payload results separate.
3. Resolve six native decisions on retained final binaries, obtain independent approval and sign only after authorization. No automatic release from CI.

### RC2 targeted follow-up

Implemented the browser readiness handshake, bounded caller waits, exclusive native cleanup and uncertain-transfer history. Regression evidence is in [validation](docs/validation.md). PR merge-context and push checks are separate acceptance requirements. Record both against the same head in PR #2. Hard driver termination, recovery from a permanently wedged provider, real phone coverage and third-party clearance remain open.

## RC3 finalization

Engineering follow-through covers keep-both source checks, Linux mount identity and reread, persisted Arabic reload, installer pin validation and private package evidence. [R1 tracking](docs/R1_FINALIZATION.md) separates completed automation from the still-open M1 device and session qualification, M2–M5 physical workflows and M6 distribution gates. Run the [lab matrix](docs/evidence/PHYSICAL_DEVICE_QUALIFICATION.md) and obtain independent decisions before considering either PR for merge.

## Audit remediation mapping

| Finding | Priority | Roadmap placement |
|---|---|---|
| No ADB execution timeout | P0 before future ADB device operations | M1 runner has absolute process deadline and tree cleanup; use it for every future subprocess |
| Output readers could block after parent exit | P0 | M1 polls both pipes without reader threads and limits cleanup after tree termination to 300 ms |
| ADB socket timeout reset on partial reads | P1 | M1 uses one absolute deadline across all request phases |
| Output was buffered before size checking | P0 | M1 caps retained data per stream and reports incomplete capture separately from truncation |
| Truncation mistaken for redaction | P0 before support/log export | Stable error mapping, pre-IPC masking of common sensitive lines, log editing and default exclusion exist. Review residual sensitive text before distribution |
| Device discovery is manual only | P1 | Four-second polling added. Event-driven discovery remains follow-up |
| Unauthorized/offline rows were called connected | P0 | M1 UI distinguishes states |
| Dependency ranges and lockfile gaps | P1 | Exact frontend direct versions and npm/Cargo lockfiles in M1 |
| No tool provenance/hash/signature verification | P0 before bundling/updating device tools | Local executable, adjacent DLL and scrcpy server hashes checked. Windows signature status pinned. Signed provenance and redistribution review remain open |
| CSP permitted unused external Google Fonts origins | P1 | Removed in M1 configuration |
| Failed discovery was treated as an empty list | P0 | Corrected: preserve last-known data, mark stale, block stale targets and renew generation on rediscovery. Only valid lists establish absence |

## Automatic workspace follow-up

[Workspace checks](docs/evidence/DEVICE_WORKSPACES.md) cover section entry, current session selection, in-place trust and independent portable browsing. Windows Pixel 5 backend reads passed for facts, inventory and shared storage. WPD returned real storage entries. Next run installed WebView and native trust interaction, device switches, physical MTP interruption cases and Linux GVFS. The existing RC3 packages predate these changes.

