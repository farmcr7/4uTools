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

Implemented M1 controls include direct argument-array subprocess launching, operation deadlines, bounded concurrent output capture, cancellation and child termination, typed outcomes, and localized safe error codes. Device inspection requires an explicit identity and session generation. Read-only discovery talks only to the loopback ADB smart socket and does not start, stop, or replace the server; malformed responses are surfaced as conflicts. The UI distinguishes authorized, unauthorized, offline, bootloader, disconnected, and unknown states.

Remaining gaps: there is no general redaction pipeline for future diagnostic exports; tool checksum/signature verification is not implemented; no active device-operation adapter exists; and there is no Linux build evidence yet. The future manifest and verification design is recorded in [docs/tool-provenance.md](docs/tool-provenance.md). ADB version output and discovered device metadata are bounded but can contain identifiers; the current UI displays a selected serial locally. Do not log or export those values without an explicit privacy and redaction design. See [ROADMAP.md](ROADMAP.md) and [HANDOFF.md](HANDOFF.md).

## 4. Risk classes

| Level / class | Example | Required control |
|---|---|---|
| 0 — Read-only | Device facts, package list | Show target and source; bound output |
| 1 — Ordinary/reversible | Copy file, install APK | Preview target/source, progress, verify outcome, allow cancel where possible |
| 2 — Sensitive | Uninstall/disable package, clear data, privacy-sensitive export | Exact target, consequence statement, explicit confirmation, verification and audit record |
| 3 — Destructive/high impact | Overwrite/delete, bootloader unlock, partition write, firmware flash, root shell | High-impact operations are excluded from R1; later work requires compatibility preflight, image provenance, recovery plan, second confirmation, and security review |

Selective file backup/restore is an R1 requirement. Its risk controls apply to archive parsing and host writes as well as device access: a backup is complete only after required checks pass, and restore cannot silently overwrite or delete data.

## 5. Android-specific limitations

An ADB-authorized desktop is a powerful debugging principal, but it does not automatically have root or access to all app-private/protected data. Android’s device-side authorization is a deliberate trust gate. Wireless ADB exposes a network service while enabled and must be paired and disconnected intentionally. Fastboot commands may change boot state or erase data. OEMs may add permissions or deny behavior. 4uTools must not market these limits away.

## 6. Privacy defaults

No account or telemetry is required for core operation. Do not upload logs, files, screenshots, package inventory, or device identifiers automatically. Crash reporting, analytics, cloud sync, and remote support require a separate product/security decision, explicit disclosure, and opt-in design.

## 7. Security response

Report vulnerabilities privately through the repository’s configured security contact once established. Triage severity, affected versions, exploit conditions, and mitigations; publish a coordinated advisory and fixed release when appropriate. Do not include real device logs or personal data in public issues.

## 8. References

- [Android ADB authorization and wireless pairing](https://developer.android.com/tools/adb)
- [Android SDK Platform Tools](https://developer.android.com/tools/releases/platform-tools)
- [Tauri security and architecture](https://v2.tauri.app/concept/architecture/)
- [scrcpy official repository and provenance warning](https://github.com/Genymobile/scrcpy)

