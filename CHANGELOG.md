# Changelog

All meaningful product, architecture, and security changes are recorded here. Dates use UTC.

## 2026-12-25 — Initial product planning baseline

- Added authoritative product scope, access tiers, Android limitation statements, user journeys, and R1 acceptance direction in `SPEC.md`.
- Chose Tauri 2, React/TypeScript, Rust, official Platform Tools, and an upstream scrcpy integration baseline in `ARCHITECTURE.md`.
- Defined outcome-based milestones beginning with a safe device-discovery vertical slice in `ROADMAP.md`.
- Added planning status, decisions, risks, and next actions in `HANDOFF.md`.
- Added security threat model and contributor workflow in `SECURITY.md` and `CONTRIBUTING.md`.
- No application scaffolding or feature implementation was created.

## 2026-12-25 — Milestone 1 foundation started

- Added Tauri 2 / React / TypeScript / Rust application structure and an initial Device Center screen.
- Added ADB executable discovery and read-only device list parsing, with explicit authorization/connection states and selection.
- Kept the UI on system fonts so the initial app does not fetch remote assets.
- No build or test command was run; tool bundling, timeout enforcement, and real-device validation remain open.

## 2026-12-25 — Documentation reconciliation

- Kept `SPEC.md` authoritative and added an implementation-status matrix without changing the product’s no-root-first direction or Android capability limits.
- Aligned Milestone 0 as complete and Milestone 1 as in progress/next unfinished across the roadmap and handoff.
- Recorded current-vs-target architecture and the ADB timeout, buffering, redaction, discovery, status wording, dependency lock, provenance/integrity, and CSP gaps with remediation priorities.
- Added README, ignore rules, agent instructions, and the ChatGPT/Codex/GitHub collaboration workflow.
- Application source was not changed; no tests, builds, or CI were run.

## 2026-12-25 — Original foundation archive review

- Read and compared the original foundation ZIP in place; preserved the archive in Downloads.
- Merged unique product requirements into the current authoritative spec: free/open-source direction, selective accessible-file backup/restore, explicit compatibility evidence labels, detailed English/Arabic/future localization requirements, multi-device target/session rules, and tool management.
- Expanded architecture and roadmap with the centralized operation engine, backup validation/conflict safety, localization contracts, and a dedicated R1 selective backup milestone.
- Did not restore the archive's pre-implementation handoff or old milestone sequence; current implementation status and roadmap remain authoritative.
- Application source was not changed.

## 2026-12-26 — Milestone 1 core infrastructure (in progress)

- Added accurate ADB state parsing, disconnected device retention, session generations, and explicit stale-safe device inspection targets.
- Switched read-only discovery to the loopback ADB smart socket so refresh does not start, stop, or replace a server; added unavailable/conflict reporting and response bounds.
- Added reusable direct-process execution with deadlines, cancellation, bounded concurrent output capture, and typed outcomes.
- Added English/Arabic localization, persisted language selection, RTL switching, locale formatting, and a translation completeness check.
- Added exact frontend dependency versions and lockfiles, Linux prerequisite guidance/checking, and removed unused external font CSP permissions.
- Added the missing Windows application icon required by Tauri's resource build.
- Updated project status/security/roadmap docs to distinguish implemented controls from remaining provenance, redaction, Linux validation, and manual-discovery work.
- Verified locale completeness (74 keys), frontend production build, Rust formatting/check, 13 Rust tests, and Windows x64 MSI/NSIS bundles. Linux compilation was unverified. Rust emits six dead-code warnings for foundation contracts and helpers not yet consumed by runtime workflows.
- No M2+ workflows were added.

## 2026-12-26 — Milestone 1 review remediation

- Changed failed ADB observations to preserve last-known device facts, mark freshness as unverified, and block inspection. Rediscovery issues a fresh generation so old targets remain invalid. Only a successful complete list, including an empty list, can mark devices disconnected.
- Added Windows Job Object and Unix process-group cleanup for subprocess trees, with suspended Windows startup, pipe polling, a 300 ms cleanup budget and explicit incomplete capture reporting. Windows builds require Rust 1.100+.
- Applied one absolute ADB socket deadline across connection, write, status, length, and payload handling.
- Added regressions for unavailable/conflicting/protocol ADB observations, successful empty observations, stale-target recovery, descendant-inherited pipes on timeout/cancellation, and slow-trickle socket responses.
- Reconciled the product status matrix and implementation documents. Windows passed all 24 Rust tests, formatting, static checks and frontend build with 76 matching localization keys. Six library dead-code warnings remain. Linux build and real-device coverage remain unverified.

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

## R1 development · Dependency remediation

RustSec flagged the original bundled SQLite and three unmaintained D-Bus dependencies. Pinned rusqlite 0.44.0 with libsqlite3-sys 0.41.0 and rfd 0.18.0. The repeated cargo-audit 0.23.0 scan of 403 locked dependencies reported no advisories. Regenerated the Windows/Linux and npm inventory with 391 entries. Linux desktop confirmation requires Zenity.

## R1 development · Evaluation documentation

Aligned product, architecture, handoff and security evidence with the stacked branch. Added operator guidance, test and packaging instructions, dependency and notice collection, local artifact hashes and explicit release blockers. Corrected scrcpy v5.0.1 attribution against the tagged upstream license. No binaries published.

Added a disposable APK fixture generator and guarded emulator-only package probe. The build-only path verifies signatures and AAPT2 package identity without contacting a phone. Confirmed both CI jobs on c5a051b.

## R1 development · Isolated package QA

The Android 14 integration job provisions a disposable AVD on hosted Ubuntu, tests signed no-code APK fixtures and limits state changes to one randomly generated user package. Windows verified fixture generation only. No package was installed on the personal Pixel. Consult the CI run for device-side results.

## R1 development · CI provisioning

The first disposable Android runner lacked sdkmanager on PATH. Resolve SDK utilities under ANDROID_HOME and pin checkout and setup-node to upstream v6 commits after the Node 20 runner warning.

## R1 development · Emulator runner recovery

Hosted SDK provisioning passed. The first headless process exited before boot. Added Linux runtime libraries, bounded CPU and memory settings, SwiftShader and boot failure reporting. The verification script still requires a live disposable emulator and fails on boot errors.

## R1 development · Shared Android emulator directory

The runner created an AVD that the emulator could not find. Pin ANDROID_AVD_HOME for both SDK processes and verify the INI file and emulator inventory before boot.

## R1 development · Local trust, history and Android QA

Added Windows cached Authenticode status, DLL and scrcpy server digests, expected upstream references, native confirmations for wireless and capture operations, Matroska header validation, SQLite v2 migration, offline backup verification, filtered history and scoped evidence in About. Legacy tool approvals require renewal. The Windows suite passed 38 tests, formatting, all-target check, strict Clippy, TypeScript, Vite, 266 translation keys and both dependency audits. Physical reruns failed the presence checks with zero devices on ADB and WPD. Reconnect a dedicated test device before repeating. The [API 34 emulator contract](https://github.com/farmcr7/4uTools/actions/runs/51976568208) passed the package lifecycle. Extended CI to run the Rust transfer and diagnostic probes on the disposable emulator.

## R1 development · Android job environment

The first expanded job stopped before SDK provisioning because IMAGE was scoped to the new compile step. Moved the image identifier to job scope and expanded pull request paths to include backend changes. The failure occurred before the test probe.

## R1 development · Notice reconciliation and installer evidence

Regenerated the 391-entry inventory and checked the 547 local documents. Mapped all 70 local notice gaps to supplemental references. The collector now detects unmapped versions. Upstream license text and parent references are review material. The maintainer grant was pending at this revision. Final payload review and signing remain outstanding. Updated private installer hashes for 414b606 in docs/release.md.

## R1 development · Linux emulator roundtrip and screen qualification

[The expanded Android job](https://github.com/farmcr7/4uTools/actions/runs/51977738381) passed on a6d4256. A hosted Ubuntu runner exercised the Rust backend for device facts, package inventory, bounded logs, PNG capture, file browsing, transfer, backup and restore. Added a hosted-only scrcpy 5.0.1 recording test with pinned upstream checksum, explicit disposable target, no control, temporary output and decoded frame checks. No recordings are published.

## R1 development · Session routing and installer tests

Duplicated, zero or malformed transport IDs now invalidate the observation and preserve stale data. Recheck user package type after confirmation. A changed log selection needs new inclusion consent. Support exports can omit facts. Transfers offer fresh planning after a failure or cancellation. Added hosted Windows NSIS lifecycle and Ubuntu extracted-package startup tests. Windows passed 39 tests, formatting, all-target check, strict Clippy, TypeScript, 269 catalog keys and both installer builds. Hosted lifecycle results are recorded separately.

## R1 development · Offline diagnostics and readiness guidance

The desktop offers a connection report without a live device. Native capture remains restricted to an authorized session. The app now directs users to missing AAPT2, scrcpy or ADB approvals, checks the reported Android API for video and audio, handles unreported battery states and displays recording paths. Windows checks passed with 39 default Rust tests, strict Clippy, TypeScript, 273 matching translation keys, MSI and NSIS. Ubuntu emulator runs on 6429b9c and 6670ee8 produced decodable temporary video and audio streams. Initial timestamp and server shutdown warnings are recorded in docs/validation.md. No live playback or control certification.

## R1 development · Installer verification and Linux display initialization

Recorded installer digests for code 469008f. The local evaluation checker confirmed both hashes and lengths, npm/Cargo/Tauri versions and tracked application input consistency. No publisher signature. Ubuntu built the Debian package on 6670ee8 but its first launch check failed with GTK portal display errors. Start the session bus inside Xvfb, pass display variables to activation services and wait for both the application window and SQLite setup. The rerun determines the result.

## R1 development · Windows Server NSIS lifecycle

[Windows Server 2022](https://github.com/farmcr7/4uTools/actions/runs/51978851168/job/160710514748) completed NSIS installation, application launch and shutdown, same-version reinstall, relaunch and ordinary uninstall with unchanged metadata during installer actions. This does not establish MSI or Windows 10/11 upgrade behavior.

## R1 development · First-party MIT grant and packaged notice

The maintainer authorized MIT for 4uTools contributors. Added LICENSE with the 2026 notice, aligned npm, Cargo and Tauri metadata and embedded the same text in About. Both Windows installer definitions include LICENSE.txt. Added byte comparisons to the hosted NSIS and Debian probes. Rebuilt both unsigned local installers. Rust, Clippy, TypeScript, 275 localization keys, npm audit, RustSec, inventory and supplementary notice checks passed. The pre-license run on 406f2c4 passed both desktop probes and the disposable emulator job. Preserve the third-party review and signing gates.

## R1 development · MIT evaluation package digests

The private MSI and NSIS from 82bcd75 match the recorded sizes and SHA-256 digests. The evaluation check also verified version consistency, MIT declarations, copyright notice and the bundle resource map. Check the latest PR #2 CI results for the packaged license comparison. No public binaries or tags.

## R1 development · Independent engineering review remediation

Three independent read-only AI passes informed the session, tool, file, backup, diagnostic, screen, wireless and packaging fixes. Added read-only device comparisons, single-file portable import and expanded installer and Android probes. Windows passed 52 Rust tests with two attachment-dependent tests skipped, strict Clippy, TypeScript, 281 localization keys and both dependency audits. No authorized ADB sessions or active WPD entries at recheck. The new licensing gate rejects missing decisions as intended. Rebuild local packages and verify hosted runs before relying on them. PR approvals remain separate.

## R1 development · Log privacy and review notices

Suppressed common sensitive log lines before IPC and kept manual review. Added a locked review packaging command, versioned source references and installed notice comparisons. The private Windows MSI file table lists the 1,706,984-byte reference text alongside LICENSE.txt. Windows passed 53 Rust tests, strict Clippy, TypeScript, 281 localization keys and the APK build-only fixture. [Android on edee3e9](https://github.com/farmcr7/4uTools/actions/runs/51985819992) exercised the real Rust screen adapter and decoded 38 video and 237 audio frames. No physical device was available. See [R1 acceptance](docs/acceptance.md) for remaining checks.

## R1 development · Windows review package evidence

Checked the private a19e45c installer sizes, SHA-256 digests, notice digest and versions against docs/release.md. Ubuntu on edee3e9 built its package but failed its new lifecycle probe. Verify the adjusted Debian name check and the installed third-party resource comparisons on the next CI run. The acceptance list tracks blocked hardware, release and review work.

## R1 development · Hosted review package gates

[Desktop verification](https://github.com/farmcr7/4uTools/actions/runs/51987042945) passed Windows MSI and NSIS maintenance and the Ubuntu 24.04 Debian lifecycle on cd65d5e. All three matched the local notice SHA-256. [Android verification](https://github.com/farmcr7/4uTools/actions/runs/51987042909) passed. Keep the [acceptance checklist](docs/acceptance.md) open for the client and device matrix, security and accessibility review, license clearance, tool provenance, signing and independent PR review.

## R1 development · RC1 engineering and evidence

0.9.0 is a private review candidate. Added skip, keep-both and overwrite plans, guarded MKV publication and offline inspection, tool rechecks, APK failure guidance, database integrity checks, onboarding, manual update channels and bilingual browser coverage. The 486-version evidence register, native exceptions and installer fixtures are release engineering inputs. Redistribution remains blocked. Windows local checks passed with 58 Rust tests, two hosted tests skipped, 312 paired locale keys and two offline browser sizes. See docs/release.md for checksums and docs/acceptance.md for pending physical and approval gates.

## R1 development · Bound ADB path expansion

Replaced repeated path prefixes with a linear sequence of quoted shell components and byte-budgeted stat groups. Added a depth and quoting regression, an emulator download conflict exercise and opt-in retention of four signed no-code APKs for manual dialog QA. Rebuilt both unsigned review installers. Windows passed 59 default Rust tests with two opt-in tests skipped, including all eight file unit tests. No current physical phone attached.

## R1 development · Require a clean MSI payload

WiX included an older local cdylib from a shared release directory. Restricted desktop library outputs to rlib, rebuilt in a new target-specific directory and added a read-only File table check to CI and local verification. The checker rejected the superseded MSI and accepted the clean candidate with exactly the executable and both notices. Never distribute intermediate output. See [review package evidence](docs/release.md).

## R1 RC1 qualification record

Updated the authoritative capability table, installation and troubleshooting instructions, dependency review, qualification matrix, package evidence and owner gates for the private 0.9.0 candidate. No release approval, signing or merge.

## R1 development · Independent review follow-up

Resolved native prompt examples after skip and keep-both, preflighted directory destinations, preserved published results across late cancellation, moved the recording guard before final framing verification and inspected one open file for header, size and digest. Windows passed 62 default tests, including nine focused file cases. Packaging now remaps local Rust source paths, rejects builder paths and release DLLs, and checks installed executable bytes. Native approvals require exact artifact and notice digests. External hardware and release authority remain outstanding.

Updated private Windows evidence after compiler path remapping and independent review. The previous target-specific digests have been superseded. No binary upload.

## R1 development · Verify the Tauri installer payload

Both Windows jobs on 8f9e01b rejected a comparison against the restored unbundled executable. The verifier now computes the expected format marker in memory and checks the full digest. The extracted local MSI matched exactly and failed comparison with the NSIS expectation. The application and installer inputs are unchanged. See PR #2 for the corrected hosted run.

## R1 development · Windows verifier syntax check

Removed a duplicate script block introduced in 6373d25 while editing the payload hash guard. PowerShell parsing passed and the net verifier diff against 8f9e01b now only changes the expected digest source and validates its shape. No application or payload changes.

## R1 development · Portable provider implementation

Added an experimental shared WPD and mounted GVFS browser and recursive create-only transfer path. Windows locked Clippy passed and five portable tests passed with one hardware skip. Fake provider cases include short reads, corrupt readback, replacement, cancellation, timeout, folder roundtrip and conflicts. Physical Windows and Linux storage behavior remains blocked.

## R1 development · 0.9.1 review build and recovery safeguards

Added guarded v1/v2 metadata snapshots, v3 downgrade checks, repeated staged and published content checks, AAPT2 minimum SDK and split dependency validation, inventory refresh checks, mixed-transport and comparison cancellation tests, Matroska structure checks, opt-in support facts and bilingual keyboard checks. Windows passed fmt, check, Clippy, 71 Rust tests, an additional empty WPD scan, frontend build and six offline layouts. SDK fixtures built locally. Physical transfers and operator consent remain unverified.

## R1 development · Private package review controls

Added per-format manifest generation, Windows bundler input hash checks, pinned SQLite source and dedication, native gate negative tests, direct candidate installation before version fixtures, Windows WebView2 process and Debian payload checks. Local native scope tests passed. Packaging and hosted lifecycle results must be tied to the exact run. Six native decisions still block distribution.

## R1 development · Linux package contents and UI verification

Desktop run 52020847536 rejected an unexpected Debian member before installation. The Tauri CLI includes an asset playback plug-in unused by the application. Added a Linux-only preparation step to isolate the original, exclude that specific plug-in and rebuild and verify package metadata before a new review. A new hosted run is required. Added exact viewport tests at scales 1, 1.5 and 2, both theme text contrast, navigation focus, enabled form controls and repository Markdown links. The Android 14 job on 9177728 passed including split rejection, backend round trips and decoded recording.

## R1 development · Windows installer tool selection

The 9177728 MSI lifecycle passed on Windows Server 2022. The NSIS manifest check refused a missing reviewed compiler after Tauri selected a system installation. Require Tauri's NSIS 3.13 cache for both candidate and version fixture. Check existing pinned tool files before packaging and compare them again in the private manifest. Rebuild and repeat the lifecycle before accepting evidence.

## R1 development · RC2 Windows evidence

Rebuilt the private Windows packages from a clean 13fa3e3 with the reviewed compiler choice. Updated the release table and manifest digest. Both installer hashes, metadata agreement and MSI File table passed check-evaluation. No signing or distribution. Keep the validation history and PR #2 hosted run links with the acceptance checklist.

## RC2 follow-up · Browser readiness

PR desktop run 52022283304 failed before the first locale switch. A first-render probe reproduced ten buttons with direction and stored language both unset. Replace virtual-time sampling with a bounded, per-browser result handshake and explicit locale, navigation and page checks. Keep all focus, contrast, geometry and bilingual assertions. Added negative and delayed readiness regressions. Windows production build and all six layouts passed once. Repeat runs and both GitHub contexts remain required.

## RC2 follow-up · Portable transfer supervision and recovery

One owning worker now handles each portable call. A waiting caller can report an unresolved stop without abandoning ownership. The queue and normal exit stay guarded until native cleanup. Added short-write cancellation checks, repeat tree verification, partial-operation history, conservative crash warnings and bilingual guidance. Windows passed 78 default Rust tests, strict Clippy and five consecutive full browser runs. An extra WPD enumeration found zero devices. Physical MTP and distribution remain blocked.

Documented the RC2 follow-up's ownership, caller wait and recovery limits, separate CI event evidence and two physical qualification cases. The prior local Windows package hashes remain scoped to 13fa3e3.

## 2026-12-27 — 0.9.2 private candidate preparation

- Validate portable source restrictions even when keeping both copies. Bind Linux selection and enumeration to a live GVFS mount and recheck selected content before publication.
- Preserve explicit locale choices across delayed settings responses. Exercise Arabic persistence across a browser reload and localize the transfer heading and endpoint example.
- Reject missing installer pins, record supplemental SQLite and WebView2 evidence, check Debian payload and control entries and verify the Windows manifest against actual inputs. Extend hosted browser coverage to Linux and deny Clippy warnings on desktop runners. No redistribution decision changed.

## 2026-12-27 — RC3 evidence and decision

Recorded [source automation](docs/evidence/R1_AUTOMATED_VERIFICATION.md), the [private manifest](docs/evidence/ARTIFACT_MANIFEST.md), embedded native inputs, qualification procedures and [release blockers](docs/R1_FINALIZATION.md). Eight source jobs passed. Hardware, native distribution decisions, production signing, independent review and client qualification remain open. No merge or release.

## 2026-12-27 — Automatic device workspaces

- Added scoped, deduplicated reads for facts, files, backups and packages, and independent portable root discovery with bounded automatic storage traversal.
- Added explicit in-place ADB approval, revalidation of persisted trust, localized loading, absence and error states, and rejection of incomplete inventory output.
- Verified read-only [Pixel 5 and WPD paths](docs/evidence/DEVICE_WORKSPACES.md), added a connected-state browser fixture and preserved offline and RTL assertions. Previous RC3 artifacts remain historical.
- Separated browser startup from the timed UI assertions. Required an observed reload and matching DOM output in every profile, including the connected workspace checks.

