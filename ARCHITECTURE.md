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

M1 implements a Tauri Device Center with startup and manual `list_devices` snapshots, ADB executable lookup and version display, and read-only `inspect_device` requests. The registry tracks authorization, offline, disconnected, unknown and bootloader states. Recovery and sideload currently share the bootloader label.

Rust returns typed device records, observation status, per-device freshness and structured application errors. The English and Arabic catalogs cover the current Device Center. The committed npm and Cargo locks pin dependency resolution.

Not implemented: a full versioned operation API/event stream, centralized Operation Engine, persistent device/session store, active discovery/polling, ADB device commands, MTP, Fastboot actions, scrcpy, and Linux packaging. Windows x64 packaging passed locally. Linux uses shared Rust/UI code and has a prerequisite detector plus development guidance; Linux compilation/package compatibility remains unverified until run in a suitable Linux environment. Real-device multi-OEM and multi-device coverage is also unverified.

## 4. Process and device lifecycle

**Target behavior:** Validate bundled-tool signatures/version manifest, then explicitly manage or attach to ADB according to a documented ownership policy. Do not kill another ADB server without explaining impact and obtaining a user action. Discovery is event-driven and debounced. Every operation receives an immutable target session ID and rechecks that mapping immediately before execution. Disconnect invalidates active sessions; operations cancel or return a clearly partial state. Reconnect creates a new generation so stale UI actions cannot execute on the replacement device.

**Discovery today**

The client sends `host:devices-l` to an existing server at `127.0.0.1:5037`. It never launches or replaces the server. One monotonic two-second budget covers connection, writes, status, four hexadecimal length digits and payload. Partial I/O uses only the remaining time. Device lists are limited to 32 KiB and failure messages to 4 KiB. Invalid UTF-8, malformed rows, unrecognized state tokens or duplicate serials invalidate the entire observation.

| Observation | Registry and UI |
|---|---|
| Valid list | Reconcile every row. Mark omitted devices disconnected from ADB, even when the list is empty. This says nothing about USB cable presence. |
| Unavailable, timeout, conflict or invalid response | Keep previous metadata, state and generation as `last_known`. Hide the live count and readiness indicators, skip inspection and reject target resolution. |
| Device seen again | Issue a new generation after any failed observation, observed absence or changed transport ID. A continuous session retains its generation. |

Inspection validates `{deviceId, sessionGeneration}` against the latest registry. The UI limits refresh to one request at a time and renders connection facts from its snapshot. Manual refresh can miss an intervening reconnect with unchanged identifiers.

Use a single managed ADB server per app instance where feasible. Avoid competing embedded ADB implementations. Multiple devices are routed by serial on every command. Wireless endpoints are treated as network targets and display their address/session state.

## 5. Command execution boundary

Never interpolate user-entered text into a shell command. Launch executable plus argument array with a controlled environment and working directory. Target behavior requires operation-specific deadlines, output-size limits, cancellation, structured stdout/stderr parsing, and redaction. Avoid invoking `cmd.exe`, PowerShell, or a POSIX shell except for a documented adapter that cannot be expressed as a direct process call. User-visible “custom command” (if later offered) is a separate advanced capability with clear device and shell boundary.

**Current runner**

Only the optional `adb version` probe uses the runner. Its separate two-second timer starts before setup. It retains up to 4 KiB per pipe while draining excess data. The runner alternates reads of available bytes using Windows `PeekNamedPipe` or Unix `poll`. There are no reader threads or blocking joins. Parent exit alone cannot report completion while a descendant retains a writer.

Windows creates the child suspended, assigns it to a private kill-on-close Job Object and resumes the primary thread only after assignment. This uses Rust 1.100+ on Windows. Unix creates a private process group before execution. Timeout or cancellation requests termination for the job or group and direct child, then polls for child exit and EOF for up to 300 ms. A failed reap returns `WaitFailed`. Missing EOF or a pipe error sets `output_complete = false` and precludes success. Truncation has separate flags. OS call latency and scheduling can extend elapsed time. The Windows tests exercise ordinary descendants. Unix behavior is unverified.

The process adapters use the existing locked crates `windows-sys` 0.61.2 and `libc` 0.2.192 as direct platform dependencies. No device tools were added. Stderr stays out of UI responses. Diagnostic redaction is pending.

## 6. Platform strategy

### Windows first

Package signed x64 installer. Use standard Android USB driver behavior and diagnose missing/incompatible OEM drivers without silently changing them. For MTP, prefer Windows Portable Devices APIs so Windows’ normal device driver stack remains in control. Verify concurrency with ADB because composite USB interfaces and OEM drivers vary. WebView2 runtime and installer behavior are part of the supported platform matrix.

### Linux from the start

Compile the same Rust domain/services and React UI. Package first for a selected mainstream distro family, then add AppImage/Flatpak or other formats as support is proven. Diagnose udev permissions and group/device access; never tell users to run the whole application as root as the normal fix. Prefer desktop MTP integration (GVFS where available) or a documented adapter. Account for WebKitGTK package prerequisites and distro variation.

### macOS

Out of scope. Avoid platform assumptions that block future ports, but do not add macOS-specific services or release commitments.

## 7. Interface contracts

Frontend invokes named use cases through versioned typed payloads. Every device operation includes an explicit target; the backend does not infer a target from the UI selection. Long operations return an operation ID and stream typed events (`started`, `progress`, `warning`, `completed`, `failed`, `cancelled`, `interrupted`). UI cannot construct arbitrary executable paths or raw command lines. Errors include a stable language-independent code, safe technical details, troubleshooting hint, and optional redacted detail; the frontend maps codes to localized messages. Capabilities are discovered per device/session rather than inferred only from Android version. Versioned operations, events and capability evidence remain planned. Current IPC errors include a stable code, a translation key and an optional technical detail.

## 7.1 Localization contract

The current Device Center uses centralized English/Arabic resources, persisted locale selection, document lang and RTL/LTR switching, locale number/date formatters, and a checker for all 76 resource keys and placeholders. Other modules are not localized because they are not implemented. Additional languages require registering a resource catalog and locale.

## 8. Licensing and supply chain

Maintain a dependency bill of materials with versions, hashes, source URLs, licenses, and update owner. The Android Platform Tools terms and scrcpy GPL-3.0-or-later license require a release/legal packaging review; bundling and distribution must preserve applicable notices/source obligations. If obligations or binary provenance cannot be met, use a user-installed upstream tool with verified version detection until resolved. Never download binaries from unofficial mirrors. The official scrcpy repository warns against unofficial downloads ([scrcpy](https://github.com/Genymobile/scrcpy)); Android identifies Platform Tools as an SDK component ([Android](https://developer.android.com/tools/releases/platform-tools)).

**Current behavior and gaps:** Frontend dependencies use exact direct versions with a committed npm lockfile, and Rust dependencies use `Cargo.lock`. This improves resolution reproducibility but does not replace dependency review or a software bill of materials. A tool provenance/integrity manifest schema and release verification expectations are documented in [docs/tool-provenance.md](docs/tool-provenance.md); implementation is still design work. ADB lookup accepts a configured/app-relative/PATH executable without checksum/signature verification. The unused Google Fonts CSP origins were removed; the UI uses system fonts.

## 9. Validation spikes before feature breadth

1. Windows: discover USB ADB + MTP simultaneously across at least Pixel, Samsung, and one non-Samsung OEM.
2. Linux: test udev, MTP via desktop stack, and ADB on two distro families.
3. Verify ADB server conflict handling and multi-device target binding.
4. Verify scrcpy process lifecycle, audio capability reporting, and packaged binary licensing.
5. Decide whether product-owned MTP session management is worth the native API/dependency cost.

