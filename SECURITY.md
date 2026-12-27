# 4uTools Security

## 1. Security goals

Protect host and device data; make device authority visible; prevent accidental commands against the wrong device; minimize privileged access; preserve integrity of bundled tools and updates; and report operation results accurately. 4uTools does not bypass Android authorization or claim that a connected device is trusted solely because it is detected.

## 2. Trust boundaries and assets

**Assets:** host files selected for transfer, device shared storage, package inventory, captured logs/screenshots, operation history, pairing information, bundled executables, update signing keys, and device authorization keys managed by ADB.

**Boundaries:** UI webview ↔ Rust IPC; app ↔ subprocesses; host ↔ USB/MTP device; host ↔ ADB network endpoint; app ↔ update/download source; support bundle ↔ user-selected destination.

**Threat actors:** malicious or compromised connected device; malicious USB device; hostile local process manipulating ADB state; malicious APK, firmware image, or backup archive selected by the user; tampered update/dependency; accidental user action; log or backup recipient with unintended access.

## 3. Core controls

- Restrict Tauri IPC to named, typed commands; no general shell or filesystem bridge.
- Validate all paths and targets; use canonical paths and prevent traversal/symlink surprises in host operations.
- For backup/restore archives, validate every entry and normalized destination path, reject traversal and unsafe links, verify manifest/checksums, and require an explicit conflict plan before writing.
- Use direct process argument arrays; never shell-interpolate paths, package names, or device identifiers.
- Bind each operation to a device session generation and revalidate target before mutation.
- Gate destructive/high-impact actions behind plain-language impact, exact device, and a deliberate confirmation.
- Use timeouts, output bounds, cancellation, and safe cleanup for subprocesses and transfers.
- Do not auto-enable debugging, accept an ADB prompt, unlock bootloaders, obtain root, install APKs, or flash images.
- Keep update manifests and releases signed; verify hashes/signatures before execution; pin tool versions and retain provenance.
- Store only minimal local metadata. Protect secrets with platform facilities if credentials are ever introduced; never log secrets.
- Never log passwords, pairing codes, file contents, or unnecessary personal/device data.
- Preview support-bundle contents and provide redaction. Logcat and screenshots may contain messages, tokens, names, and other personal data.
- Avoid elevated app execution. Linux udev guidance must be narrow and explain the permissions changed.

**Discovery and targets**

Only complete, valid lists from the existing loopback ADB server can establish absence. A failed observation keeps the last known facts, marks them unverified and blocks target resolution. Reappearance after uncertainty, an observed disconnect or a changed transport ID issues a new generation. Inspection checks identity, freshness and generation. Device operations resolve the selected target again before commands and completion. CLI invocations preflight server version 41. Discovery alone uses no executable. The socket has one two-second deadline and limits of 32 KiB for a device list and 4 KiB for a failure message.

**Process containment**

Before managed commands the runner removes ADB server routing, default serial, trace and scrcpy server overrides. Other user environment values are inherited. The Windows runner creates a suspended child and resumes it after assignment to a private kill-on-close job. Setup failures abort the launch. The Unix adapter uses a separate process group. On timeout or cancellation the runner requests tree termination, then spends up to 300 ms polling for child exit and output completion. It checks both pipes for available data and never joins a reader thread. Incomplete capture cannot produce a successful result. Windows helper tests cover inherited pipes and an independent descendant connection.

**Remaining exposure**

Unix descendants can leave the process group. Such a process could survive beyond cleanup. Closing our pipe handles bounds the wait. Ubuntu build, package and process tests have passed on CI. Hardware coverage is limited. Before use, the app checks approved executable and adjacent component digests and Windows WinVerifyTrust status using cached data. A changed set requires reapproval. This does not pin the publisher, check online revocation, authenticate system libraries or prevent a local replacement after validation. Users can explicitly approve unsigned tools. Redaction relies on default exclusions and user review. Treat version text and locally displayed device identifiers as sensitive. Keep them out of logs and exports without privacy review. See [tool provenance](docs/tool-provenance.md), [roadmap](ROADMAP.md) and [handoff](HANDOFF.md).

**R1 review items**

- Treat the renderer and installed tool directories as sensitive. The CSP limits network origins. Native picker selection and pending tool identity prevent arbitrary renderer paths. Rust displays native confirmations for approving executable digests, modifying packages, all planned transfers, portable imports, support exports, accessing logs and screenshots, starting screen sessions and changing wireless connections. Reports reject unknown or duplicate keys and bound text. Native approval names sensitive categories. Edited log and fact text still needs manual review. Screenshot and report bytes are staged, reread and published without replacing existing files. A screenshot rechecks its target before publication. Review remaining high-impact grants before release.
- The generic ADB client may manage its server if another process replaces or stops the service after preflight. Polling, explicit targeting and post-checks cannot establish physical identity. No connection scanning or automatic wireless pairing is used.
- Shared storage accepts portable names and rejects traversal, unsafe links, Android/data and Android/obb. Revalidation reduces filesystem races but does not make multi-file replacement atomic. Malicious concurrent writers, unusual filesystems, untrusted manifests and out-of-space behavior need additional review. A verified hash checks consistency, not authenticity.
- Before IPC, captured logcat lines matching the selected serial, credential labels, common paths, URLs, address patterns or long digit strings are replaced with a marker. This heuristic may remove useful context and miss sensitive text. Logcat may contain secrets even after editing. Editing or recapturing logs clears export consent. Device specifications, serial and logs each require opt-in. Screenshots, recordings and included text can still reveal accounts and identifiers. No auto-export. Pairing codes go to a short stdin pipe and are excluded from history. ADB device trust keys are managed by Android tools. Backups and exports are unencrypted. Keep them on protected storage.
- Only use trusted APKs. AAPT2 and installation use the same staged copies, removed on normal return. Crashes can leave temporary copies. Package checks are scoped to user 0. Classification is rechecked after the native prompt. Other writers can still change state between the check and Android processing the command. Changing a user app may affect another profile or dependent apps. Do not use mutating workflows on production hardware until independently reviewed.

## 4. Risk classes

| Level / class | Example | Required control |
|---|---|---|
| 0 — Read-only | Device facts, package list | Show target and source; bound output |
| 1 — Ordinary/reversible | Copy file, install APK | Preview target/source, progress, verify outcome, allow cancel where possible |
| 2 — Sensitive | Uninstall/disable package, clear data, privacy-sensitive export | Exact target, consequence statement, explicit confirmation, verification and audit record |
| 3 — Destructive/high impact | Unrestricted overwrite/delete, bootloader unlock, partition write, firmware flash, root shell | High-impact operations are excluded from R1; later work requires compatibility preflight, image provenance, recovery plan, second confirmation, and security review |

The limited R1 exception for replacing selected shared files requires a preview, explicit overwrite selection, native confirmation and unchanged destination digest. Selective file backup/restore is an R1 requirement. Its risk controls apply to archive parsing and host writes as well as device access: a backup is complete only after required checks pass, and restore cannot silently overwrite or delete data.

## 5. Android-specific limitations

An ADB-authorized desktop is a powerful debugging principal, but it does not automatically have root or access to all app-private/protected data. Android’s device-side authorization is a deliberate trust gate. Wireless ADB exposes a network service while enabled and must be paired and disconnected intentionally. Fastboot commands may change boot state or erase data. OEMs may add permissions or deny behavior. 4uTools must not market these limits away.

## 6. Privacy defaults

No account or telemetry is required for core operation. Do not upload logs, files, screenshots, package inventory, or device identifiers automatically. Crash reporting, analytics, cloud sync, and remote support require a separate product/security decision, explicit disclosure, and opt-in design.

## 7. Security response

Run npm audit and cargo audit against the committed locks. See [validation](docs/validation.md) for the Vite and SQLite fixes. No advisory findings in one snapshot does not constitute a security certification. The Linux native confirmation path requires a trusted Zenity installation on PATH.

Report vulnerabilities privately through the repository’s configured security contact once established. Triage severity, affected versions, exploit conditions, and mitigations; publish a coordinated advisory and fixed release when appropriate. Do not include real device logs or personal data in public issues.

## 8. References

- [Android ADB authorization and wireless pairing](https://developer.android.com/tools/adb)
- [Android SDK Platform Tools](https://developer.android.com/tools/releases/platform-tools)
- [Tauri security and architecture](https://v2.tauri.app/concept/architecture/)
- [scrcpy official repository and provenance warning](https://github.com/Genymobile/scrcpy)

## Review findings and residual exposure

- Device identity changes invalidate the old generation even on the same transport. Disconnect resolves the selected session after tool checks. Pairing requires an affirmative response naming the endpoint. Connect and disconnect also require a matching fresh observation. Local ADB server impersonation and changes between observation and launch remain trust assumptions.
- Control mode requires [scrcpy clipboard autosync disabled](https://github.com/Genymobile/scrcpy/blob/v5.0.1/doc/control.md). Manual paste, drag/drop and APK installation in the external viewer can bypass desktop workflows. Use view-only mode on sensitive sessions. Select a distribution with exactly one adjacent scrcpy-server or scrcpy-server.jar. Other layouts are unsupported. OS libraries, the tool search environment and upstream publisher identity are outside local hash pinning.
- Native prompts reject bidi override and isolate characters. Transfer consent shows a conflict count and up to six examples. Review all items in the application. An untrusted renderer remains a risk for misleading previews. Save only to trusted local directories. Directory replacement races, privileged local writers and dishonest remote content cannot be ruled out.
- Portable import accepts a user-selected virtual stream on Windows or a mounted MTP file on Linux. A streamable Shell provider need not be a phone. File content is untrusted. No scan or source authentication is implied by matching bytes. Native dialog, driver and filesystem calls may block cancellation until they return. Forced exit can leave temporary files or unfinished media.

## Candidate safeguards and residual risks

- Treat user-selected directories as private and stable. Symlink, reparse and digest checks reduce risk. They cannot make path lookup and rename atomic against an adversarial writer, remount or remote filesystem. Stop concurrent writers. Keep-both names are generated internally. Skip leaves existing files untouched. An interrupted group may contain committed files and remote .part data. Inspect the destination and request another preview. Avoid shared writable output directories.
- Digest rechecks do not prove publisher identity or secure a writable tool directory against subsequent replacement. Install platform tools and WebView2 independently from trusted sources. Channel selection only changes a displayed reference. A browser page, APK filename, Android message or local hash alone never authorizes execution.
- A database quick check can reject damage. Before schema migration, v1/v2 copies are checked for integrity and preserved privately. These unencrypted files can contain tool and backup paths. Protect the entire directory. Newer v3 app markers and future schemas prevent this build from opening incompatible metadata. It cannot authenticate local metadata. Preserve the database and sidecars before recovery. Bounded MKV container checks do not prove decodability. Recording, screenshot, log and backup outputs may contain sensitive content. Never attach raw output to public issues.
- The [distribution gate](docs/notices.md) is deliberately closed while native attribution, corresponding sources, publisher review and final binary inspection remain outstanding. Installer downgrade settings cannot protect against manually launched older executables. Preserve a matching database snapshot and test rollback in isolation.

Private review builds remap Rust source paths and reject literal local home and workspace paths in the executable. This does not inspect every compressed string, debug record or nested installer resource. Never distribute build directories, intermediate payloads or symbols. Inspect installed bytes independently. Success for a published screenshot or recording is decided at publication. Cancellation arriving afterwards cannot retract a file. Verify destination access and private storage before capture.

MTP keys are scoped to one application process, independent of ADB. Never infer device identity from a model label. Use trusted host folders and one phone if ambiguous. Treat provider results and filenames as untrusted. A lost commit acknowledgment, partial device file or committed prefix needs operator inspection. No rollback or blind cleanup is attempted.

### Portable cancellation and data recovery

A timeout bounds waiting for the portable worker. A still-running provider may finish a previously issued write. The owning thread keeps the queue reservation, including during COM release. Never share a provider object across apartments or force unmount. Uncommitted WPD streaming errors attempt Revert. Lost confirmations, committed prefixes, filesystem exhaustion and external mutation produce an uncertain outcome. Review Activity and both destinations before any new operation. Path and checksum observations are not atomic against a concurrent writer. No automatic remote deletion or replay. Normal closure can remain blocked by a permanently stuck provider.

### RC3 focused review

- **Source paths.** A keep-both destination previously obscured the storage-root Android name during recursion. Validate restricted source pairs independently. The Linux picker and counter previously trusted directory shape. Require a unique live GVFS FUSE mount, check the selected regular file and bridge, reject private subtrees with or without a storage prefix, and compare a second read before publication. An unrecognized mount layout fails closed. Races after the last observation, identifiers reused by providers, hostile local writers and single-use Windows streams remain limits. Never elevate or take ownership of an OS mount.
- **Execution and targeting.** Reviewed fixed host arguments, quoted device paths, process-tree cleanup, socket deadlines, stale generations, APK staging, native confirmations and tool rechecks. Local approval and pinned companion hashes cannot prove publisher trust, prevent every verify-to-execute race or authenticate a hostile local ADB server. Use trusted, access-controlled tool directories and manual renewal. No background download or installer approval is implied.
- **State and privacy.** Checked queue reservations, close veto, temporary publication, schema guards, backup digests, report allowlisting and log masking. Filesystem permissions and profile security depend on the host. Keep backups, application data and lab material private. Inspect exports manually for indirect identifiers, device text and sensitive images. No claim of complete redaction, encrypted local history or recoverability after arbitrary termination.
- **Supply chain.** Missing installer input paths or formats can no longer silently disable expected checks. Exact Debian payload and control-file checks reject unexpected entries. Runtime advisory scans do not cover every embedded native object. [Distribution review](docs/evidence/LICENSE_CLEARANCE.md), [physical checks](docs/evidence/PHYSICAL_DEVICE_QUALIFICATION.md), clean client lifecycle and independent security disposition are still required. No external audit, approval or residual-risk acceptance is asserted.

### Automatic workspace reads

Automatic actions are limited to discovery, tool verification, authorized facts, package metadata and requested directory listings. These may expose personal information on screen. The root observer never infers a portable target from ADB. Native approval remains mandatory before executing a new adb candidate. No automatic capture, file content export, APK mutation, pairing or scrcpy launch. A switch invalidates affected views, and Rust still checks the current generation or portable path before work. A provider that does not return continues to reserve its slot. The opt-in [workspace probes](docs/evidence/DEVICE_WORKSPACES.md) use an isolated store and report only aggregate counts and a model/API match.

