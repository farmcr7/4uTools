# 4uTools Architecture

**Status:** Architecture baseline, reconciled 2026-12-25. Decisions below are the approved direction; implementation status and unresolved controls are called out separately. [SPEC.md](SPEC.md) remains authoritative for product scope.

## 1. Decisions

| Area | Decision | Reason |
|---|---|---|
| Desktop shell | Tauri 2 | Rust core, native webview UI, Windows and Linux targets with controlled IPC surface |
| UI | TypeScript + React + Vite | Broad component ecosystem, accessible desktop UI, fast iteration, typed client boundary |
| Core | Rust | Safe process management, concurrency, filesystem handling, shared platform abstractions |
| Android transport | Official Android SDK Platform Tools (`adb`, `fastboot`) as pinned/manageable subprocess dependencies | Mature compatibility surface and official toolchain; avoid reimplementing ADB protocol in R1 |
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

The logical modules above describe the target architecture. Currently, only the Tauri shell, one typed `list_devices` command, ADB executable lookup, synchronous ADB subprocess calls, basic device parsing, and the Device Center UI exist. The current IPC response is typed at the Rust/JSON boundary, but errors are plain strings and there is no versioned use-case contract, operation ID/event stream, policy layer, risk classification, session-generation binding, or persistence. MTP, Fastboot operations, scrcpy integration, and platform-specific adapters are not implemented.

## 4. Process and device lifecycle

**Target behavior:** At startup validate bundled-tool signatures/version manifest, locate or launch the managed ADB server, and report conflicts with an external server. Do not kill another ADB server without explaining impact and obtaining a user action. Discovery is event-driven and debounced. Every operation receives an immutable target session ID and rechecks that mapping immediately before execution. Disconnect invalidates active sessions; operations cancel or return a clearly partial state. Reconnect creates a new generation so stale UI actions cannot execute on the replacement device.

**Current behavior and gaps:** A user-triggered refresh invokes `adb devices -l`; no polling/event-driven discovery, disconnected state, managed server lifecycle, or server-conflict detection exists. The official ADB client may start/use its server. The UI currently labels any selected ADB row “Connected through ADB,” including unauthorized or offline rows; status wording must be corrected before operations are added. No operation currently has a target-generation binding.

Use a single managed ADB server per app instance where feasible. Avoid competing embedded ADB implementations. Multiple devices are routed by serial on every command. Wireless endpoints are treated as network targets and display their address/session state.

## 5. Command execution boundary

Never interpolate user-entered text into a shell command. Launch executable plus argument array with a controlled environment and working directory. Target behavior requires operation-specific deadlines, output-size limits, cancellation, structured stdout/stderr parsing, and redaction. Avoid invoking `cmd.exe`, PowerShell, or a POSIX shell except for a documented adapter that cannot be expressed as a direct process call. User-visible “custom command” (if later offered) is a separate advanced capability with clear device and shell boundary.

**Current gaps:** ADB is launched with direct argument arrays, but `Command::output()` has no deadline and buffers stdout and stderr before the 1 MiB stdout check, so the current size check does not bound memory use. Error handling truncates the first stderr line to 240 characters; it does not redact identifiers or secrets. Cancellation and process cleanup are not implemented. These are open remediation items, not delivered controls.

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

**Current gaps:** `package.json` uses semver ranges and there is no npm lockfile; there is no `Cargo.lock`. The repository does not yet have a dependency inventory, tool manifest, verified hashes/signatures, provenance record, or update verification path. The current app-relative/PATH ADB lookup accepts an executable without integrity verification. The Tauri CSP still permits Google Fonts origins even though the current stylesheet uses system fonts and makes no font request. Remove that stale allowance during a source/configuration change; this documentation-only reconciliation does not alter it.

## 9. Validation spikes before feature breadth

1. Windows: discover USB ADB + MTP simultaneously across at least Pixel, Samsung, and one non-Samsung OEM.
2. Linux: test udev, MTP via desktop stack, and ADB on two distro families.
3. Verify ADB server conflict handling and multi-device target binding.
4. Verify scrcpy process lifecycle, audio capability reporting, and packaged binary licensing.
5. Decide whether product-owned MTP session management is worth the native API/dependency cost.

