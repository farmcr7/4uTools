# 4uTools Handoff

**Updated** 2026-12-27
**Phase** · R1 development evaluation on [PR #2](https://github.com/farmcr7/4uTools/pull/2), branch codex/r1-device-suite. Based on unmerged [PR #1](https://github.com/farmcr7/4uTools/pull/1). Keep both open for independent review. The branch now loads [device workspaces automatically](docs/evidence/DEVICE_WORKSPACES.md). Rebuild for manual desktop evaluation. The retained packages do not contain this change. Private RC3 0.9.2 was built from clean source `bd6e23f62862d6ca58edb4276fd63c2938382936`. Start with [the issue register](docs/R1_FINALIZATION.md) and [release decision](docs/evidence/RELEASE_CHECKLIST.md). Retain the [unsigned artifacts](docs/evidence/ARTIFACT_MANIFEST.md) locally. The 13fa3e3 installers are historical. See [qualification procedures](docs/qualification.md) before connecting lab devices. Physical validation and third-party clearance remain open. Refer to the [acceptance list](docs/acceptance.md) for missing evidence. See the scoped evidence and warnings in [validation](docs/validation.md).

Current release decision is blocked. Run the [lab matrix](docs/qualification.md), verify actual native redistribution evidence and retain only reviewed hashes for evaluation. Latest hosted checks are linked from PR #2. The development entries below are chronological.

## Current decisions

- Windows is the primary target; Linux remains in the shared design and CI plan; macOS is deferred.
- Tauri 2 + React/TypeScript UI and Rust application core are the selected baseline.
- Official Android Platform Tools are the initial ADB/Fastboot integration; scrcpy is the screen engine.
- MTP is an OS-sensitive integration: use queued WPD and GVFS tree operations plus native single-file and desktop alternatives.
- R1 includes device overview, transfers, conservative app workflows, screen control, diagnostics, and guided wireless debugging.
- R1 also includes selective backup/restore of user-selected accessible files, not private app data or full-device state.
- English/Arabic resource localization, persisted language choice, RTL direction, locale-aware number/date formatting, and missing/extra translation key checks are implemented in the current branch.
- No generic full backup, private app data extraction, root exploit, or universal firmware repair promise.
- Core use is local with no required account or telemetry.

## Implementation state

- [SPEC §5.1](SPEC.md#51-current-implementation-status) defines the implemented boundary. [Validation](docs/validation.md) records Windows, Pixel 5, upstream scrcpy and CI evidence. See [release notes](docs/release.md) for local packages.
- The active shell uses Tauri, React, TypeScript, Rust and SQLite. Startup, manual and periodic ADB discovery preserve uncertainty. Jobs use explicit sessions and verified user-installed tools. The desktop has both language catalogs and persisted RTL/LTR switching.
- Windows x64 checks, unsigned installers, Ubuntu Debian CI, Pixel synthetic shared-file roundtrips and WPD enumeration passed within the test record. Device coverage remains narrow.

## Research findings that shape the plan

- ADB requires Developer options and device-side RSA authorization for USB; Android 11+ supports pairing-based wireless debugging.
- scrcpy is cross-platform and non-invasive, but audio/input support depends on Android version and OEM behavior.
- MTP file transfer depends on device USB mode and host OS/device-driver integration.
- Fastboot and firmware operations are device-specific and can erase data or brick a device.
- 3uTools is an iOS-focused reference. Samsung Smart Switch and Microsoft Phone Link have vendor/platform privileges that generic Android interfaces do not provide.
- The original foundation ZIP added important requirements now merged into the current spec: selective user-file backup/restore, explicit compatibility evidence labels, centralized localization, a centralized operation engine, and approved-tool integrity tracking.

## Immediate next actions

1. Obtain independent maintainer review of M1 and the stacked R1 branch. Preserve history and do not merge without approval.
2. Repeat the physical Pixel checks after reconnecting a test phone. Exercise desktop package prompts on a disposable phone, plus physical multi-device, multi-OEM, wireless, MTP and Linux desktop validation. Exercise screen controls, audio and recording with non-sensitive content.
3. Close the [remaining roadmap gates](ROADMAP.md), including physical qualification of queued MTP transfers, cancellation/partial-write recovery, evidence mapping, dependency and provenance review, licensing, installation/upgrade and signing.

## Open risks

Polling cannot detect every reconnect. Shared external tools can change state independently. Unix descendants may escape a process group. Native dialogs and local I/O can delay cancellation. Files and exports remain unencrypted. Keep installers private and unsigned builds out of production.

## R1 development · Runtime and device access

Stacked on PR #1. Added SQLite schema v1 and interrupted-job recovery, a serialized cancellable queue, generation-bound queries, tool selection and digest approval, battery/display/storage queries and explicit wireless endpoints. Discovery no longer launches an unapproved binary. Tool trust is local approval, not publisher authentication. For subsequent integration see the later validation sections.

## R1 development · Desktop packaging path

Added Windows NSIS and Linux Debian CI checks with a PNG conversion of the existing app icon. No binary upload or signing. Windows library tests passed 30/30 on the runtime batch, with unused-code warnings. Later runs passed both CI jobs.

## R1 development · Transfer and backup engine

Added shared-storage enumeration, bounded recursive plans, local picker grants, digest conflict checks, staged writes, selective backup and restore. Backups preserve selected paths relative to /sdcard. Incomplete directories lack a verified report. Three local path and integrity regressions passed on Windows. Later Pixel checks exercised the required toybox commands.

## R1 development · Applications, media and diagnostics

Added primary-user package queries and guarded changes, AAPT2 identity checks, supervised scrcpy, bounded logcat, explicit PNG and JSON exports, and OS file-manager launch for MTP. Package parser test passed on Windows. The desktop owns MTP copy outcomes. Android, audio, control, screen recording and wireless flows require real-device validation.

## R1 development · Bilingual desktop workspace

Replaced planned navigation with session-aware workspaces, confirmations, transfer previews, queue activity, tool onboarding, light/dark preferences and redacted-by-default report composition. Locale and TypeScript build checks passed before final formatting. Audit identified Vite advisories. Updated to 7.3.8 within the existing major, with zero findings on install.

## R1 development · Windows and Pixel validation

Verified Windows WPD enumeration, Android 14 API 34 facts, inventory, root and recursive listings, an isolated push, verified pull into a backup, manifest inspection and restore on Pixel 5. The first run exposed a retained temp-file handle after adb replaced the file. Reopening the downloaded path corrected verification. Repeated the roundtrip with cleanup. Checked scrcpy 5.0.1 archive against upstream, then observed video frames in a four-second software-renderer test with audio and control disabled. No personal data captured. Added opt-in tests and desktop SDK path discovery.

## R1 development · Release safeguards

Added native prompts for tool trust, package changes and conflict replacement. Guarded metadata recovery with an app-data lock and added revocation. Fixed premature ADB controls on the file page and shortened device choices. Windows release builds, 246 localized keys, 35 default tests, both opt-in hardware checks, all-target check and strict Clippy passed. Full product approval remains open.

## R1 development · Dependency remediation

RustSec flagged the original bundled SQLite and three unmaintained D-Bus dependencies. Pinned rusqlite 0.44.0 with libsqlite3-sys 0.41.0 and rfd 0.18.0. The repeated cargo-audit 0.23.0 scan of 403 locked dependencies reported no advisories. Regenerated the Windows/Linux and npm inventory with 391 entries. Linux desktop confirmation requires Zenity. The updated dependencies passed Windows packaging, Rust checks and both hardware tests. See [release notes](docs/release.md) for unsigned artifact digests and [notices](docs/notices.md) for the 70 outstanding license items.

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

Regenerated the 391-entry inventory and checked the 547 local documents. Mapped all 70 local notice gaps to supplemental references. The collector now detects unmapped versions. Upstream license text and parent references are review material. At this revision the maintainer grant was pending. MIT was subsequently approved. Final payload review and signing remain outstanding. Updated private installer hashes for 414b606 in docs/release.md.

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

Checked the private a19e45c installer sizes, SHA-256 digests, notice digest and versions against docs/release.md. Ubuntu on edee3e9 built its package but failed its new lifecycle probe. MSI and NSIS lifecycle passed on edee3e9. Verify the adjusted Debian name check and the installed third-party resource comparisons on the next CI run. The acceptance list tracks blocked hardware, release and review work.

## R1 development · Hosted review package gates

[Desktop verification](https://github.com/farmcr7/4uTools/actions/runs/51987042945) passed Windows MSI and NSIS maintenance and the Ubuntu 24.04 Debian lifecycle on cd65d5e. All three matched the local notice SHA-256. [Android verification](https://github.com/farmcr7/4uTools/actions/runs/51987042909) passed. Keep the [acceptance checklist](docs/acceptance.md) open for the client and device matrix, security and accessibility review, license clearance, tool provenance, signing and independent PR review.

## R1 development · RC1 engineering and evidence

0.9.0 is a private review candidate. Added skip, keep-both and overwrite plans, guarded MKV publication and offline inspection, tool rechecks, APK failure guidance, database integrity checks, onboarding, manual update channels and bilingual browser coverage. The 486-version evidence register, native exceptions and installer fixtures are release engineering inputs. Redistribution remains blocked. Windows local checks passed with 58 Rust tests, two hosted tests skipped, 312 paired locale keys and two offline browser sizes. See docs/release.md for checksums and docs/acceptance.md for pending physical and approval gates.

## R1 development · Bound ADB path expansion

Replaced repeated path prefixes with a linear sequence of quoted shell components and byte-budgeted stat groups. Added a depth and quoting regression, an emulator download conflict exercise and opt-in retention of four signed no-code APKs for manual dialog QA. Rebuilt both unsigned review installers. Windows passed 59 default Rust tests with two opt-in tests skipped, including all eight file unit tests. No current physical phone attached.

## R1 development · Require a clean MSI payload

WiX included an older local cdylib from a shared release directory. Restricted desktop library outputs to rlib, rebuilt in a new target-specific directory and added a read-only File table check to CI and local verification. The checker rejected the superseded MSI and accepted the clean candidate with exactly the executable and both notices. Never distribute intermediate output. See [review package evidence](docs/release.md).

## R1 development · Independent review follow-up

Resolved native prompt examples after skip and keep-both, preflighted directory destinations, preserved published results across late cancellation, moved the recording guard before final framing verification and inspected one open file for header, size and digest. Windows passed 62 default tests, including nine focused file cases. Packaging now remaps local Rust source paths, rejects builder paths and release DLLs, and checks installed executable bytes. Native approvals require exact artifact and notice digests. External hardware and release authority remain outstanding.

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

## RC2 targeted verification

See [validation](docs/validation.md) for reproduction, local Windows checks and provider limits. Verify both push and PR merge contexts in the PR #2 evidence. Keep M3 and M4, native distribution and signing open. Do not reuse the historical RC2 hashes.

## RC3 verification and handoff

**R1 NOT READY — BLOCKED BY EXPLICITLY LISTED ITEMS**. The [source verification](docs/evidence/R1_AUTOMATED_VERIFICATION.md) covers 79 passing Windows tests, 82 on Ubuntu and eight successful hosted jobs across both events. The two private Windows installers were freshly built and inspected. The [manifest](docs/evidence/ARTIFACT_MANIFEST.md) distinguishes local bytes and ephemeral runner outputs. No Linux binary was retained.

1. Lab owner runs the [physical cases](docs/evidence/PHYSICAL_DEVICE_QUALIFICATION.md) and client I1–I4. ADB and WPD reported zero attached devices. Do not reuse historical claims.
2. Release and legal owners close [native decisions](docs/evidence/LICENSE_CLEARANCE.md), review final source delivery and arrange approved signing and clean rebuilds. The release command still exits 1.
3. Independent maintainers review both stacked PRs and residual security risks. Recheck the [decision](docs/evidence/RELEASE_CHECKLIST.md) with final signed evidence. Keep both PRs open and all binaries private.

## Automatic workspace correction

See [current read evidence](docs/evidence/DEVICE_WORKSPACES.md). ADB and WPD enumeration were functioning. Missing entry queries, separate approval and browsing actions, and selection of retained disconnected rows prevented the expected display. Files now requests both supported transports independently. Apps resumes after explicit trust. Overview, Backup, Screen and Diagnostics load their available data. The physical read probes passed. Keep the active branch, build current source for desktop testing, manually verify in-place native consent and persisted approval, then complete the [remaining qualification](docs/qualification.md). Historical RC3 installers will still show the previous UI. No release gate closed by implication.

A separate local Windows development executable from `026ef8f` is available for manual evaluation with [hash and CI follow-up](docs/evidence/DEVICE_WORKSPACES.md). The subsequent browser harness change affects tests only. Confirm the push and pull request results for the current head on PR #2.

