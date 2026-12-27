# RC3 physical qualification

**BLOCKED** for full RC3 qualification. A [later source-only read check](DEVICE_WORKSPACES.md) returned Android facts, inventory and separate WPD listings. The old installer has no evidence for the new behavior. On 2026-12-27 the Windows workstation reported zero ADB rows, zero present WPD entries and zero WPD roots. No physical Linux session was available. Neither a previous Pixel observation nor a virtual Android device qualifies this revision. Use [the candidate record](R1_RELEASE_CANDIDATE.md) and [detailed case cards](../qualification.md).

## Operator run sheet

Use only disposable, unlocked lab hardware with permission. Stop at any wrong target, privacy leak, unexpected write or false success. Leave the failure intact for private investigation. Never use a personal account or phone. No script here installs, deletes or changes anything on a phone.

1. Start with one clean client snapshot, one installer family and the verified hash. Record version, OS, OEM, Android API, locale and tool versions privately. Follow [setup and evidence](../qualification.md#setup-and-evidence) once to create RC-lab with empty, Unicode and large files. Use the approved adb path and a local private terminal. Run `adb start-server` and `adb devices -l` there only. Retain counts and states, never terminal output.
2. **D1–D2**. Deny the first RSA prompt, accept the correct one, compare model/API/storage to Settings. Check offline, stop the lab server, reconnect and refresh. A failed poll must block actions without implying removal. With two devices, switch targets while queued and compare. A stale generation must fail and the untouched peer must remain unchanged.
3. **F1–F2**. Browse Download, round-trip the disposable tree via ADB. Compare relative file counts, byte lengths and SHA-256 with `Get-FileHash -Algorithm SHA256 -LiteralPath <file>` or `sha256sum -- <file>`. Exercise skip, keep both and denied replacement. Verify the backup offline, change a copy and require restore refusal. Test a complete restore to an empty lab folder.
4. **M1–M4**. Switch off debugging and use USB file transfer. Repeat on WPD and mounted GVFS, for single import and both tree directions. Reject an ordinary folder named like a mount, paths through links and restricted Android folders even on keep both. Change the selected file or remount before confirmation. Expect rejection on detected change. Check duplicate names and empty files. A Windows virtual stream can be single-use.
5. **F1, M3, M4, I3**. Repeat in each direction with a capped disposable volume or quota. Never fill the system disk. Cancel during a read and a write, unplug mid-copy, reconnect, then terminate only the lab app during a separate copy. Record elapsed time, state, error and verified count. A delayed provider must keep ownership and prevent conflicting work and ordinary exit. Verify no automatic replay on restart, no unrelated deletion, intact verified files and explicit uncertainty after possible writes. Inspect both ends before retrying into an empty destination. A permanently stuck provider is a failure to qualify.
6. **A1–A2**. Prepare only the [signed synthetic fixtures](../qualification.md#apk-fixtures-for-a1) using `node scripts/verify-packages.mjs --build-only --keep-apks`. Deny first, then manually test install, update, split rejection, disable, enable and removal of that one test package. Check actual state after each decision, including stale selection and policy refusal. Never change system packages.
7. **S1, W1**. Verify scrcpy view-only, explicit control and separate recording with supported audio. Check normal stop, cable loss and no orphan on exit. Respect protected content. On API 30+ pair over an isolated LAN, test expired code, distinct connection port, selected peer, disconnect and forget. Disable debugging and revoke lab access after testing.
8. **P1, L1, I1–I4**. Run both languages, restart, keyboard, screen reader, scale, prompts, synthetic diagnostics and client lifecycle cases. Inspect exported files privately. No sensitive value may appear without informed consent. Preserve closed metadata snapshots for recovery.

## Compatibility register

Use one row per actual host, installer and device combination. Replace target placeholders only after execution. Store private evidence by opaque case reference. Use PASS, FAIL, BLOCKED or NOT APPLICABLE with reasons per capability. Record dates in UTC. A dash means no observation.

| Manufacturer target | Model | Android | Windows version | Linux distribution | ADB | MTP | Transfer | APK | scrcpy | Wireless | Test date | Evidence | Result |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Google | Pixel 5 | 14 / API 34 | 11 Pro x64 | — | Read pass | Listing only | — | Inventory only | — | — | 2026-12-27 | [Source probe](DEVICE_WORKSPACES.md) | BLOCKED for full qualification |
| Samsung | — | — | — | — | — | — | — | — | — | — | — | — | BLOCKED |
| Third OEM | — | — | — | — | — | — | — | — | — | — | — | — | BLOCKED |
| Same-model pair | — | — | — | — | — | — | — | — | — | — | — | — | BLOCKED |

Cross Windows 10 and 11 x64, both installers, Ubuntu GNOME and a second Linux family with the API spread in the case cards. For each case record expected and actual behavior, code, counts, hash equality, pass/fail and a private evidence reference. Omit all serials, network addresses, codes, usernames, paths, logs, screenshots and user files from shared records. Report unsupported combinations explicitly.
