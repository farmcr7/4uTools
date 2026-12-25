# 4uTools Architecture

**Status:** Architecture baseline, reconciled 2026-12-25. Decisions below are the approved direction; implementation status and unresolved controls are called out separately. [SPEC.md](SPEC.md) remains authoritative for product scope.

## 1. Decisions

| Area | Decision | Reason |
|---|---|---|
| Desktop shell | Tauri 2 | Rust core, native webview UI, Windows and Linux targets with controlled IPC surface |
| UI | TypeScript + React + Vite | Broad component ecosystem, accessible desktop UI, fast iteration, typed client boundary |
| Core | Rust | Safe process management, concurrency, filesystem handling, shared platform abstractions |
| Android transport | ADB server smart-socket client for read-only discovery in M1; official Android SDK Platform Tools for later device operations | Discovery can query an existing server without taking ownership or triggering the official client’s version-mismatch server replacement behavior |
| Screen control | Upstream scrcpy executable and its server, invoked through an integration adapter | Proven low-latency solution; do not fork or reimplement its protocol in R1 |
| File transfer | Windows: evaluate native Windows Portable Devices (WPD) API; Linux: integrate with system MTP/GVFS first, with optional libmtp adapter only if product-owned session management proves necessary | Respect existing drivers/OS device ownership and avoid privileged USB-driver replacement |
| Persistence | SQLite for settings, device aliases, operation metadata, and history; no copied personal data by default | Local, transactional, migration-friendly state without mandatory cloud |
| Updates | Signed application/dependency manifests, staged rollout and rollback-capable app update strategy | Tool binaries have high device-control impact |

Tauri’s architecture uses a Rust core bridged to a webview frontend and supports Windows/Linux desktop targets ([architecture](https://v2.tauri.app/concept/architecture/), [prerequisites](https://v2.tauri.app/start/prerequisites/)). Tauri is a decision, not a claim that the UI framework has no platform-specific behavior; Windows WebView2 and Linux WebKitGTK packaging remain release concerns. Microsoft documents WPD as the Windows interface for attached portable devices and MTP ([WPD overview](https://learn.microsoft.com/en-us/windows-hardware/drivers/portable/wpd-drivers-overview)); Linux `libmtp` is POSIX-oriented ([project](https://libmtp.sourceforge.net/)).

## 2. System context

```mermaid
flowchart LR
  U[User] --> UI[React UI in Tauri WebView]
  UI --> IPC[Typed command/event IPC]
  IPC --> APP[Rust application services]
  APP --> POLICY[Policy and confirmation layer]
  POLICY --> ADB[ADB / Fastboot adapters]
  POLICY --> MTP[MTP adapters]
  POLICY --> SCRCPY[scrcpy adapter]
  ADB --> D[Android device]
  MTP --> D
  SCRCPY --> D
  APP --> STORE[(Local SQLite metadata)]
  APP --> FS[User-selected host files]
```

## 3. Logical modules

- **Shell/UI:** navigation, device selector, dialogs, tables, accessibility, progress and event presentation. It has no direct shell or filesystem authority.
- **Application services:** use cases (`DiscoverDevices`, `ListPackages`, `TransferFile`, `CaptureLogs`, etc.) and orchestration. Inputs are typed, bounded, and validated.
- **Policy layer:** access prerequisites, target binding, risk classification, confirmation token, path allowlisting, cancellation, and operation audit metadata.
- **Device domain:** stable device-session identity, transport, capabilities, authorization state, model facts and connection lifecycle. Device identity can be incomplete or spoofable; do not treat serial as proof of trust.
- **Transport adapters:** ADB/Fastboot, MTP, and scrcpy behind interfaces. Adapters return structured results and typed errors, not raw strings as the whole API.
- **Platform services:** process launch, USB/driver diagnostics, file picker, secure storage, notifications, app packaging, and OS-specific MTP support.
- **Persistence:** SQLite migrations and settings. Avoid storing raw logs, file contents, or sensitive device data by default.
- **Localization:** centralized frontend translation resources with English fallback, Arabic RTL support, persisted language choice, locale-aware formatting, and translation completeness checks. Backend errors remain stable language-independent codes and the UI maps them to translated messages.

### Device registry and operation engine

The target Device Registry maintains identities and connection state; a Session Manager keeps separate USB/wireless sessions, capabilities, authorization, active operations, and last communication time. Display names are never unique identities. Backend requests carry an explicit target ID, and ADB calls include explicit serial targeting. Session changes invalidate or interrupt operations that can no longer safely continue.

Substantial work goes through a centralized Operation Engine rather than feature-specific subprocess calls. Its lifecycle is `Created → Validation → Queued → Running → Completed / Failed / Cancelled / Interrupted`. Each operation has an ID, device target, operation type, timestamps, state, progress, result, and safe error. Engine services own resource locks, scheduling, persistence, event delivery, cancellation, and recovery. Retry is operation-specific and conservative; destructive operations are never blindly replayed. A disconnect is reported as interrupted/failed as appropriate, never as success.

The compatibility service separates prediction from observed success. It emits the `Verified`, `Compatible`, `Experimental`, `Unsupported`, or `Unknown` states defined in [SPEC.md](SPEC.md), with evidence/configuration and a user-readable reason.

### Selective backup and tool management

The Backup Manager plans selection, destination, manifest, checksums, validation, and restore conflicts. A backup includes a versioned `manifest.json`, user-selected accessible files, checksums, metadata, and a backup report. Restore previews conflicts and never silently overwrites or deletes. The engine reports a backup as complete only after required checks succeed. Personal file contents remain in the user-selected backup location, not SQLite.

The Tool Manager tracks approved source, version, license, checksum/signature where available, installation state, and integrity. Verify a tool before execution and do not update it while dependent operations are active. This is target architecture; the current app has no manager or integrity verification.

### Implementation status

Implemented in the M1 branch: Tauri shell; manual `list_devices` refresh against the existing ADB server's local smart-socket interface; ADB executable lookup/version display; parsing authorized, unauthorized, offline, bootloader/recovery/sideload, and unknown states; disconnected records on a later refresh; device session generations; and an explicit `{deviceId, sessionGeneration}` inspection request that rejects stale sessions. The app does not infer a device target for inspection. Current discovery is manual, and discovery itself is host-server-level rather than a device-targeted command.

The Rust boundary now has structured language-independent error codes, device state/identity/target contracts, bounded process outcomes, cancellation tokens, deadlines, and output capture that drains streams while retaining only configured limits. English and Arabic resources power the current interface, persist language choice, switch document direction, format numbers/dates, and are checked for missing or extra keys. Exact frontend dependency versions and npm/Cargo lockfiles are maintained. These controls do not establish executable provenance or checksum/signature verification.

Not implemented: a full versioned operation API/event stream, centralized Operation Engine, persistent device/session store, active discovery/polling, ADB device commands, MTP, Fastboot actions, scrcpy, and platform packaging. Linux uses the shared Rust/UI code and has a prerequisite detector plus development guidance; Linux compilation/package compatibility remains unverified until run in a suitable Linux environment.

## 4. Process and device lifecycle

**Target behavior:** Validate bundled-tool signatures/version manifest, then explicitly manage or attach to ADB according to a documented ownership policy. Do not kill another ADB server without explaining impact and obtaining a user action. Discovery is event-driven and debounced. Every operation receives an immutable target session ID and rechecks that mapping immediately before execution. Disconnect invalidates active sessions; operations cancel or return a clearly partial state. Reconnect creates a new generation so stale UI actions cannot execute on the replacement device.

**Current behavior and gaps:** A user-triggered refresh sends `host:devices-l` to `127.0.0.1:5037` with connection and I/O deadlines, a 32 KiB response cap, and response validation. It does not invoke ADB in a way that can start, stop, or replace a server. An unavailable server and an invalid/conflicting service are reported separately. Refresh is manual; a device absent from a successful refresh is retained as disconnected. The registry generation protects the current read-only inspection command, but no ADB device operation exists yet. The app cannot reliably detect every difference between a healthy ADB server that reports no devices and all USB/device-level failure causes.

Use a single managed ADB server per app instance where feasible. Avoid competing embedded ADB implementations. Multiple devices are routed by serial on every command. Wireless endpoints are treated as network targets and display their address/session state.

## 5. Command execution boundary

Never interpolate user-entered text into a shell command. Launch executable plus argument array with a controlled environment and working directory. Target behavior requires operation-specific deadlines, output-size limits, cancellation, structured stdout/stderr parsing, and redaction. Avoid invoking `cmd.exe`, PowerShell, or a POSIX shell except for a documented adapter that cannot be expressed as a direct process call. User-visible “custom command” (if later offered) is a separate advanced capability with clear device and shell boundary.

**Current behavior and gaps:** The reusable Rust runner launches a direct executable with argument arrays, null stdin, concurrent stdout/stderr readers, bounded retained output, a deadline, cancellation, child termination, and structured process outcomes. `adb version` uses this runner. User-facing failures map to safe codes rather than rendering captured stderr. The runner does not yet provide a general redaction pipeline for diagnostic data; truncation is never treated as redaction. No device-targeting ADB command currently uses this process runner, because M1 discovery queries the server protocol directly. Tests cover bounded draining, timeout, cancellation, and ADB server framing/conflicts.

## 6. Platform strategy

### Windows first

Package signed x64 installer. Use standard Android USB driver behavior and diagnose missing/incompatible OEM drivers without silently changing them. For MTP, prefer Windows Portable Devices APIs so Windows’ normal device driver stack remains in control. Verify concurrency with ADB because composite USB interfaces and OEM drivers vary. WebView2 runtime and installer behavior are part of the supported platform matrix.

### Linux from the start

Compile the same Rust domain/services and React UI. Package first for a selected mainstream distro family, then add AppImage/Flatpak or other formats as support is proven. Diagnose udev permissions and group/device access; never tell users to run the whole application as root as the normal fix. Prefer desktop MTP integration (GVFS where available) or a documented adapter. Account for WebKitGTK package prerequisites and distro variation.

### macOS

Out of scope. Avoid platform assumptions that block future ports, but do not add macOS-specific services or release commitments.

## 7. Interface contracts

Frontend invokes named use cases through versioned typed payloads. Every device operation includes an explicit target; the backend does not infer a target from the UI selection. Long operations return an operation ID and stream typed events (`started`, `progress`, `warning`, `completed`, `failed`, `cancelled`, `interrupted`). UI cannot construct arbitrary executable paths or raw command lines. Errors include a stable language-independent code, safe technical details, troubleshooting hint, and optional redacted detail; the frontend maps codes to localized messages. Capabilities are discovered per device/session rather than inferred only from Android version. This is a target contract; current errors remain plain strings.

## 7.1 Localization contract

All user-facing strings live in centralized locale resources, with English as default/fallback and Arabic resources supporting RTL. Persist language selection, format dates/numbers with the chosen locale, and detect missing translations during development/release checks. Components must use direction-aware layouts and avoid hardcoded directional assumptions. Additional languages are resource additions. Current UI strings are hardcoded; localization is not implemented.

## 8. Licensing and supply chain

Maintain a dependency bill of materials with versions, hashes, source URLs, licenses, and update owner. The Android Platform Tools terms and scrcpy GPL-3.0-or-later license require a release/legal packaging review; bundling and distribution must preserve applicable notices/source obligations. If obligations or binary provenance cannot be met, use a user-installed upstream tool with verified version detection until resolved. Never download binaries from unofficial mirrors. The official scrcpy repository warns against unofficial downloads ([scrcpy](https://github.com/Genymobile/scrcpy)); Android identifies Platform Tools as an SDK component ([Android](https://developer.android.com/tools/releases/platform-tools)).

**Current behavior and gaps:** Frontend dependencies use exact direct versions with a committed npm lockfile, and Rust dependencies use `Cargo.lock`. This improves resolution reproducibility but does not replace dependency review or a software bill of materials. A tool provenance/integrity manifest schema and release verification expectations are documented in [docs/tool-provenance.md](docs/tool-provenance.md); implementation is still design work. ADB lookup accepts a configured/app-relative/PATH executable without checksum/signature verification. The unused Google Fonts CSP origins were removed; the UI uses system fonts.

## 9. Validation spikes before feature breadth

1. Windows: discover USB ADB + MTP simultaneously across at least Pixel, Samsung, and one non-Samsung OEM.
2. Linux: test udev, MTP via desktop stack, and ADB on two distro families.
3. Verify ADB server conflict handling and multi-device target binding.
4. Verify scrcpy process lifecycle, audio capability reporting, and packaged binary licensing.
5. Decide whether product-owned MTP session management is worth the native API/dependency cost.

