# 4uTools Product Specification

**Status** Authoritative product baseline with Milestone 1 remediation under review.

**Authority:** Product requirements and release scope. Architecture details live in [ARCHITECTURE.md](ARCHITECTURE.md).

## 1. Product statement

First-party code is licensed under [MIT](LICENSE) by 4uTools contributors. The desktop exposes this notice in About and packages include LICENSE.txt. Review third-party terms independently.

4uTools is a free and open-source, Windows-first desktop suite for managing Android devices through documented Android interfaces, with Linux planned as a shared platform. It brings device discovery, file transfer, app workflows, diagnostics, screen control, and carefully guided maintenance into one understandable workspace. It is an independent product; 3uTools is a reference for an approachable all-in-one experience, not a technical or brand template. 3uTools currently describes itself as an iPhone/iPad/iPod manager, which makes it an adjacent UX reference rather than an Android competitor ([3uTools](https://www.3u.com/news/articles/2624/how-to-download-install-3utools)).

The product should be useful for consumers, repair and support technicians, developers, and Android enthusiasts without disguising the permissions or risks behind an action.

## 1.1 Product language and localization

English is the default and primary product language. Arabic is the secondary language. The UI and documentation-facing product design must allow additional languages later, including right-to-left layout where required. The Device Center implements these language choices. See §5.1 for current coverage.

## 2. Product principles

1. Explain what access is needed before asking the user to enable it.
2. Read-only and reversible work comes before destructive maintenance.
3. Show where a capability comes from: Android API, ADB, MTP, Fastboot, or optional rooted access.
4. Report uncertainty and partial results honestly; never claim an operation succeeded without verification.
5. Keep device data local by default. No account or cloud service is required for core use.
6. Design shared workflows for Windows and Linux; keep OS-specific transport code behind adapters.
7. Prefer stock-device-safe operations. Root and bootloader operations remain explicitly advanced and opt-in.

## 3. Users and primary jobs

| User | Core job | Product response |
|---|---|---|
| Everyday owner | Browse or move photos, videos, documents, and downloads | Guided MTP or ADB file access with clear destination and progress |
| Support technician | Identify a device, inspect state, capture logs, and demonstrate steps | Device overview, diagnostics, screen mirror/control, exportable support bundle |
| Developer/power user | Install APKs, inspect packages, use shell/logcat and wireless debugging | Explicit ADB tools, multi-device selection, command output and audit history |
| Backup-conscious owner | Preserve selected accessible files and restore them safely | Versioned local file backups with manifests, checksums, and explicit restore conflict handling |
| Rooted-device owner | Perform feasible privileged tasks | Detect root capability; expose only supported actions with per-action confirmation |

## 4. Capability and permission model

### Access modes

- **MTP (no debugging):** file transfer when the phone is unlocked as needed and its USB mode is set to file transfer. This is a user-selected connection mode; it is not raw disk access. Support varies across devices and OS stacks.
- **ADB (authorized):** USB debugging or paired wireless debugging enabled in Android Developer options, followed by the on-device authorization prompt. Android documents the RSA approval as a security gate; wireless pairing on Android 11+ uses an on-device pairing code or QR flow ([ADB documentation](https://developer.android.com/tools/adb)).
- **Fastboot (bootloader mode):** only when a device exposes compatible bootloader interfaces. Availability and commands differ by vendor and device. Bootloader unlocking may erase user data and can affect warranty/security; it is not a routine support action ([Platform Tools](https://developer.android.com/tools/releases/platform-tools)).
- **Root (optional):** a device that already has a supported `su` path may permit operations beyond the normal shell identity. Root is not supplied, enabled, or bypassed by 4uTools. Device-specific root managers can prompt or deny access.

### What stock Android usually prevents

ADB does not grant unrestricted access to private app data, protected system settings, DRM-protected content, or secure hardware. ADB backup is not a dependable universal full-device backup path on current Android versions. App-private data, account credentials, passkeys, payment data, and encrypted content cannot be promised as exportable. Screen capture and input injection can be blocked by secure windows, OEM policy, or special permission requirements. A locked bootloader does not become unlockable without the vendor/device rules, and unlocking commonly wipes data. Recovery/firmware flashing is hardware-, vendor-, and image-specific with real brick risk. SIM/eSIM, calls, SMS, contacts, and cloud account content require supported APIs, companion apps, or vendor services; they are not generally exposed through generic desktop ADB.

The UI must describe operation limits at the point of use and offer a way to inspect the actual command/transport being used for advanced actions.

### Device sessions and compatibility claims

Multi-device support is foundational. Devices may have independent USB or authenticated wireless sessions. Every operation must identify its device target in the backend request; backend code must not infer the target only from the UI's current selection. Resolve the serial from the immutable target. Prefer the corresponding ADB transport ID when available and use explicit serial targeting otherwise. Conflicting operations on the same device must be serialized or rejected; safe independent work on separate devices may run concurrently. A disconnect or interruption is never a successful completion. Report batch results per device.

Compatibility claims use evidence labels: **Verified** means tested on the stated device/configuration; **Compatible** means expected based on confirmed capabilities but not fully tested; **Experimental** means available with known limitations; **Unsupported** means incompatibility is confirmed; **Unknown** means evidence is insufficient. Never label an untested device Verified. Explain unavailable capabilities when possible.

## 5. Product modules

### A. Device Center

Show connected device cards with transport, authorization state, model/manufacturer, Android release/API, battery, storage summary, and last-seen status where available. Support multiple simultaneous devices with an explicit target selector. Do not equate transport identity with verified hardware identity.

### B. File Manager and Transfer Queue

Browse accessible shared storage, transfer files/folders, queue work, preserve names, show conflicts and errors, and support pause/cancel/retry where the transport allows. MTP is the ordinary file-transfer path; ADB shell file operations may be available only on authorized devices. Do not present app-private directories as accessible unless the device truly permits it.

### C. App Manager

List installed packages with package name, source/type when inferable, version, and install status. Offer APK and split-APK installation where supported, update, uninstall for removable user apps, and disable/enable where Android permits. Clearly identify system packages and warn that uninstalling updates, disabling packages, or clearing data can break workflows. No third-party app store or APK hosting is part of the initial release.

### D. Screen Studio

Integrate the upstream scrcpy project for display/control and recording. scrcpy works on Windows and Linux, requires ADB authorization for normal mode, and supports Android 5.0+ mirroring; audio forwarding requires Android 11+, and some OEMs require an additional USB debugging security setting for input injection ([official scrcpy project](https://github.com/Genymobile/scrcpy)). Surface these requirements, upstream attribution, and supported options. No custom device-side agent in the first release.

### E. Diagnostics

Device facts, connectivity checks, battery/storage summary, logcat capture, screenshot capture when supported, and support bundle export. Bundle preview must reveal included identifiers/logs and allow redaction before writing. Logs may contain personal data.

### F. Wireless Connection

Guide users through Android’s supported pairing workflow and connect only to the endpoint the user approves. Show active wireless sessions and provide a disconnect action. No network scanning beyond user-triggered discovery of ADB pairing/service endpoints.

### G. Maintenance Lab (post-first release)

Clearly separated advanced tools for Fastboot, bootloader state, image inspection, and explicitly supported recovery flows. Every destructive action gets a preflight checklist, device/image compatibility check, backup warning, and result verification. No universal “one-click repair” promise.

### H. Root Tools (later, optional)

Capabilities gated on detected/approved root access. Per-command least privilege, preview, clear effect statement, audit event, and rollback path where possible. No root exploit, rooting wizard, or stealth behavior.

### I. Selective Backup & Restore

Back up only user-selected files that are accessible through the supported transport. Use a versioned backup containing `manifest.json`, `files/`, `checksums/`, `metadata/`, and `backup-report.json`. Restore must preview the destination and conflicts; never silently overwrite or delete existing data. Verify checksums where both source and destination can be read. Do not include private app data or imply that a selective file backup is a full-device backup. This module is included in R1 subject to transport support and the release gates below.

### J. Tool Management

Manage approved versions of ADB, Fastboot, scrcpy, and future utilities. Record source, version, license, checksum/signature where available, installation state, and integrity result. Verify tools before execution. Do not update a tool while an operation depends on it. Tool distribution remains subject to provenance and license review.

## 5.1 Current implementation status

This table covers [R1 development](https://github.com/farmcr7/4uTools/pull/2) on the [M1 remediation](https://github.com/farmcr7/4uTools/pull/1). Requirements and release gates below remain in force. See [validation](docs/validation.md) for the scope of each observation and [acceptance](docs/acceptance.md) for open gates.

| Area | Status | Current evidence and boundary |
|---|---|---|
| Device Center | Implemented | Startup, four-second and manual observations, selection from current connected rows, and masked serials. A sole live device can be selected automatically. Multiple live devices require a current selection. Overview, Diagnostics and Screen Studio request available facts on entry. A read-only comparison collects facts sequentially for 2–8 authorized sessions and suppresses stale results. Stopping a comparison prevents the next read. Historical Pixel 5 facts and inventory tested on Windows. Recovery and sideload stay unknown. |
| Session safety | Implemented | Only a complete valid list establishes absence. Failed polls preserve last-known facts and block resolution. Model, product, state, transport and recovery changes invalidate generations. Ambiguous transport IDs invalidate the observation. A reconnect invisible to ADB between observations cannot be ruled out. |
| Runtime | Partially Implemented | Serialized queue, UUIDs, cancellation, progress events, structured outcomes and SQLite v3 history with counts and error codes. Revalidate before commands and at completion. Possible portable writes are reported with their cause and verified-file count when available. A saved media path survives a later cancellation or disconnect. A skipped item is excluded from native transfer examples. An app-data lock guards against concurrent instances. SQLite quick checks and verified v1/v2 snapshots precede migration. Newer schema and v3 application markers block downgrade. No automatic replay. |
| Discovery and process bounds | Implemented | Single two-second smart-socket budget, capped frames, bounded output and descendant cleanup tests on Windows and Ubuntu. See [limitations](SECURITY.md). |
| Localization and settings | Implemented | English default, Arabic RTL, persisted locale, themes, native pickers, localized dates/counts and catalog parity checks. Onboarding and stable/preview preferences change the manual release reference. No background update or self-install. The production web UI has offline navigation, direction and Arabic reload checks at six viewport sizes. Explicit language selection takes precedence over delayed settings reads. OS dialogs and physical workflows still need manual QA. |
| Tool management | Partially Implemented | In-place ADB review resumes the requesting workspace after native approval. Persisted tool verification, user-approved paths, versions, executable and adjacent component SHA-256, Windows offline signature status, explicit digest recheck without execution and upstream references. Fastboot is limited to version detection. External dependencies, publisher trust, managed updates and signing remain release work. |
| Portable devices | Partially Implemented | Files automatically lists experimental WPD or mounted GVFS roots and follows a unique device and storage to the first folder listing. Multiple choices remain explicit. Storage enumeration, recursive file and folder downloads and create-only uploads with readback, native single-file picker and OS fallback. Keep-both preserves source restrictions. Linux counts and single imports require a live GVFS mount. A selected Linux file is reopened and hashed before publication. Windows virtual streams can be single-use. A supervised wait can end while a provider is still active. Retain exclusive ownership and report uncertain output, including after a restart. No MTP overwrite, deletion, atomic folder transaction or resume. A Windows read-only run returned one portable root, one storage and 24 entries. Real transfers remain unverified. |
| ADB file transfers and backup | Implemented | Files and Backup automatically list authorized ADB shared storage on entry. Accessible photos are ordinary files. No dedicated gallery. Recursive selection, conflict previews with a batch choice of skip, backend-generated sibling or confirmed replacement, staged files, checksums and verified selective restore. Local integrity inspection works without a phone and Activity filters backup and restore history. Pixel roundtrip passed with generated data. Device/OEM and interruption matrix open. |
| Apps | Partially Implemented | Primary-user inventory loads automatically when phone authorization and executable approval are current. No AAPT2 or MTP requirement for listing. Metadata depends on Android. APK preflight checks both known minimum SDK labels, one base, distinct named splits and declared split dependencies. Inventory and the selected version are rechecked around confirmation. AAPT2 cannot establish complete device compatibility. Selected Android installer failures map to localized guidance. Staged copies checked with AAPT2 and used for installation. Android 14 emulator SDK tests cover installation, updates, split APKs, enable/disable and removal. Desktop interaction and device-policy QA remain open. |
| Diagnostics | Implemented | Offline connection reports, facts, bounded logcat with heuristic line masking before IPC, explicit screenshots, opt-in facts, editable logs with renewed consent on changes and opt-in identifiers in exact JSON preview. Rust checks the export schema, requests native approval and publishes verified bytes without replacement. API 34 emulator PNG framing and logcat tested in memory. Privacy review remains necessary. |
| Wireless and screen | Partially Implemented | Explicit IP pairing with peer-specific acknowledgments and connection, authorized endpoint disconnect, scrcpy settings and lifecycle. The UI checks approval and API level. A hosted Android 14 test exercised the Rust launch path, session watcher and container check with decoded video and audio. The backend checks the local tool and exact flags, pinned adjacent server and session at launch. Control disables clipboard autosync. Timers support graceful stops. MKV files are published from a sibling temporary file only after normal exit, session, segment length, video track and cluster checks. Offline inspection reports size and digest, without certifying playback. Upstream video frames observed on Pixel. A separate emulator recording yielded decoded video and audio. Desktop-directed recording, playback, input and wireless pairing await end-to-end testing. |
| Compatibility and release | Partially Implemented | About lists historical evidence scoped to a test environment and capability. Live sessions do not inherit certification. Windows and Ubuntu builds exercised. MSI and NSIS lifecycle passed on Windows Server 2022 and the Debian package installed, launched under Xvfb and was removed on Ubuntu 24.04. The historical private 0.9.2 RC3 packages predate automatic workspaces. Windows requires preinstalled WebView2 on Windows. Signing, secondary hardware, physical client lifecycle and license clearance remain open. |
| Physical qualification and distribution | Blocked | See the [lab matrix](docs/qualification.md), [native evidence](docs/notices.md) and [approval gates](docs/acceptance.md). |
| Broader OS integration | Planned | Evaluate additional Linux providers and event-driven discovery after current provider qualification. |
| Root operations | Unsupported | Product direction remains no-root-first; future optional rooted operations are outside R1. |
| Full-device backup, private app data extraction, arbitrary firmware repair | Unsupported | Android/OEM limits and risk are described in the capability model; no implementation is planned for universal support. |

The [RC3 finalization record](docs/R1_FINALIZATION.md) tracks acceptance evidence without changing scope. The implementation has known reliability and security gaps. `ARCHITECTURE.md`, `SECURITY.md`, `ROADMAP.md`, and `HANDOFF.md` identify the gaps and their remediation milestones. Do not infer completion of a requirement from a UI placeholder.

## 6. First release (R1) scope

**Target:** Windows 10/11 x64, with Linux builds and shared-architecture support planned from the start. R1 is a dependable everyday and technician suite, not a firmware repair suite.

Included:

- Device discovery/state for authorized ADB and MTP where host integration permits.
- Device Center with multi-device selection and clear access state.
- File transfer and progress/error queue (MTP first; ADB shared-storage fallback where available).
- Selective accessible-file backup and safe restore with versioned manifest, checksums, and conflict preview.
- APK install and package inventory; conservative user-app uninstall.
- scrcpy launch/configuration for mirroring, input, and recording.
- Basic diagnostics, log capture, and redacted support bundle export.
- Guided ADB authorization and Android 11+ wireless pairing.
- Settings, tool versions, update channel controls, and local troubleshooting logs.
- English/Arabic localization foundation, language selection with persisted preference, locale-aware formatting, and translation completeness checks.

Explicitly out of R1: universal full-device backup/restore; contacts/SMS/call history management; private app-data export; rooting/unlocking; firmware downloads/flashing; recovery from arbitrary boot failure; vendor cloud integration; app marketplace; remote access relay; macOS. R1 must use signed, traceable dependency packages and publish license/attribution notices. Selective backup only covers accessible files explicitly selected by the user; it is not a system or private-app-data backup.

## 7. UX direction

Open implemented workspaces on current data, with a loading state while reads run. Keep setup guidance secondary. Distinguish unapproved or missing software, stale discovery, phone permission, disconnection, empty results and failed reads. Discard late observations when the target or view changes. Reuse concurrent identical reads. Keep MTP selection independent of ADB. A provider count establishes neither storage availability nor file access. Navigation must never start a transfer, package change, screen session, pairing, log capture or export. See [workspace verification](docs/evidence/DEVICE_WORKSPACES.md).

- Calm, modern desktop workbench: neutral dark/light themes, restrained accent color, readable tables and visible connection state.
- Persistent device selector and transport/authorization badge; never make the user guess which phone an action targets.
- Navigation organized by jobs: Overview, Files, Apps, Screen, Diagnostics, Advanced.
- Progressive disclosure: ordinary tasks first, command details and advanced options on demand.
- Action layouts always show source, destination, estimated/actual progress, cancel state, and actionable error text.
- Risk language uses concrete effects (“This erases user data”) and names the exact target. Avoid vague “optimize” buttons.
- Keyboard access, scalable text, high-contrast states, and no color-only status encoding.
- User data and backups have explicit storage locations; first-run defaults are local and visible.
- English is the default, Arabic is the secondary language, and layouts must be localization-ready for future languages and right-to-left presentation. All workspaces share one locale and direction.
- All user-facing strings must come from centralized localization resources. Persist the user's selected language, use locale-aware date/number formatting, and detect missing translations. Backend errors use stable language-independent codes; the frontend maps them to localized messages. Catalog parity is checked during the production build.

## 8. Success measures

R1 quality gates: first authorized device recognized reliably; file transfer and backup completion are verified; restore conflict plans are explicit; multiple-device actions cannot silently target the wrong device; compatibility labels reflect evidence; actionable diagnostics for common driver/authorization failures; no destructive command without explicit confirmation; English/Arabic strings are resource-based with RTL and translation checks; reproducible Windows installer and Linux packaging path; dependency inventory and license notices complete. Product metrics (if telemetry is ever introduced) require a separate privacy decision; initial default is no telemetry.

## 9. Research basis

- Android documents USB debugging authorization and Android 11+ wireless pairing in [ADB](https://developer.android.com/tools/adb).
- Google distributes `adb` and `fastboot` as Android SDK Platform Tools and recommends using current compatible tools ([release notes](https://developer.android.com/tools/releases/platform-tools)).
- scrcpy’s upstream scope and OS/API feature requirements are documented in its [official repository](https://github.com/Genymobile/scrcpy).
- Samsung Smart Switch demonstrates a vendor-supported PC backup/restore experience, but Samsung itself notes some formats/items are unsupported; it is not evidence that generic Android backup can do the same ([Smart Switch support](https://www.samsung.com/us/support/answer/ANS10002458/)).
- Microsoft Phone Link offers messaging, notifications, calls, photos, and device-specific app access through its own integration; this is not generic ADB capability ([Microsoft](https://www.microsoft.com/en-us/windows/sync-across-your-devices)).
- 3uTools’ official description is centered on Apple mobile devices and Windows ([3uTools](https://www.3u.com/news/articles/2624/how-to-download-install-3utools)).
- `libmtp` is a POSIX-oriented MTP implementation, while Windows MTP integration is tied to OS APIs and device drivers ([libmtp](https://libmtp.sourceforge.net/)).

