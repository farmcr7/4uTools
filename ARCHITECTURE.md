# 4uTools Architecture

**Status:** R1 development evaluation. Decisions below are the approved direction; implementation status and unresolved controls are called out separately. [SPEC.md](SPEC.md) remains authoritative for product scope.

## 1. Decisions

| Area | Decision | Reason |
|---|---|---|
| Desktop shell | Tauri 2 | Rust core, native webview UI, Windows and Linux targets with controlled IPC surface |
| UI | TypeScript + React + Vite | Broad component ecosystem, accessible desktop UI, fast iteration, typed client boundary |
| Core | Rust | Safe process management, concurrency, filesystem handling, shared platform abstractions |
| Android transport | ADB server smart-socket client for read-only discovery in M1; official Android SDK Platform Tools for device operations | Discovery can query an existing server without taking ownership or triggering the official client’s version-mismatch server replacement behavior |
| Screen control | Upstream scrcpy executable and its server, invoked through an integration adapter | Proven low-latency solution; do not fork or reimplement its protocol in R1 |
| File transfer | Windows WPD COM and Linux GVFS FUSE adapters behind a shared provider, plus native picker and system fallback | Respect existing drivers/OS device ownership and avoid privileged USB-driver replacement |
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

The target Device Registry maintains identities and connection state; a Session Manager keeps separate USB/wireless sessions, capabilities, authorization, active operations, and last communication time. Display names are never unique identities. Backend requests carry an explicit target ID, and ADB calls bind the selected serial to its current transport ID or explicitly pass the serial. Session changes invalidate or interrupt operations that can no longer safely continue.

Substantial work goes through a centralized Operation Engine rather than feature-specific subprocess calls. Its lifecycle is `Created → Validation → Queued → Running → Completed / Failed / Cancelled / Interrupted`. Each operation has an ID, device target, operation type, timestamps, state, progress, result, and safe error. Engine services own resource locks, scheduling, persistence, event delivery, cancellation, and recovery. Retry is operation-specific and conservative; destructive operations are never blindly replayed. A disconnect is reported as interrupted/failed as appropriate, never as success.

The planned compatibility service separates prediction from observed success. It emits the `Verified`, `Compatible`, `Experimental`, `Unsupported`, or `Unknown` states defined in [SPEC.md](SPEC.md), with evidence/configuration and a user-readable reason.

### Selective backup and tool management

The Backup Manager plans selection, destination, manifest, checksums, validation, and restore conflicts. A backup includes a versioned `manifest.json`, user-selected accessible files, checksums, metadata, and a backup report. Restore previews conflicts and never silently overwrites or deletes. The engine reports a backup as complete only after required checks succeed. Personal file contents remain in the user-selected backup location, not SQLite.

The Tool Manager tracks approved source, version, license, checksum/signature where available, installation state, and integrity. Verify a tool before execution and do not update it while dependent operations are active. The trust adapter checks the executable digest, up to 128 adjacent DLLs on Windows, adjacent scrcpy server files and cached Windows signature status. Approval links record the expected upstream and license family. Signed release metadata and automated updates remain open.

### Implementation status

The React shell polls every four seconds and exposes manual refresh. Rust serializes observations and returns session generations. Recovery and sideload use unknown. ADB startup remains external. The command adapter checks the loopback protocol version, approves only ADB 1.0.41, then passes `-t` or `-s`. Checks reduce but cannot eliminate races against server restarts.

- `engine.rs` validates known operation kinds, generates UUIDs in the command handler, serializes up to 32 jobs and sends job/progress events. The invoking promise receives the final result. A separate exclusive application-data file lock prevents concurrent desktop sessions from resetting live jobs. This conservative process-local queue also blocks work during mirroring. File selection and approval use native dialogs. Cancellation cannot dismiss an OS picker.
- `store.rs` opens metadata.sqlite3 in Tauri local app data. A quick check and, for v1/v2, an integrity-checked and synced VACUUM INTO copy precede migration. A transaction applies v2.sql when needed, writes the app version and schema v3 and marks unfinished jobs interrupted. Newer schemas and higher v3 app versions fail closed. Settings, approved tools and operation states, outcome codes and item counts are persisted. Activity displays the last 100 overall or the last 100 backups and restores. About reads scoped observations from the five-level evidence table. No serial, file payload or logcat is required in the DB.
- `files.rs` holds up to eight backend plans, one per device, with single-use five-minute tokens bound to mode and generation. It checks conflicts again, hashes both sides and rereads the full manifest, indexes and payload before publishing the completion marker. Host-only inspection reuses restore verification without resolving a device. WPD and GVFS counts are advisory. A queued import binds the native Windows Shell item to an IStream or opens a selected Linux GVFS MTP file. The adapter verifies size and compares incoming SHA-256 with a staged local reread. The OS picker owns object selection. No ADB identity is inferred.
- `apps.rs` restricts package changes to user 0 and checks inventory after a mutation. `android.rs` provides facts and validated wireless requests. `media.rs` supervises scrcpy with a session watcher. Explorer receives a detached request. Linux GIO uses the bounded runner. Neither reports the outcome of an OS-managed copy. The viewer receives the approved ADB and adjacent server paths. The queue stays locked logically during tool approval without retaining its mutex. Closing with active jobs requests cancellation and defers exit until another close attempt.

## 4. Process and device lifecycle

**Target behavior:** Validate bundled-tool signatures/version manifest, then explicitly manage or attach to ADB according to a documented ownership policy. Do not kill another ADB server without explaining impact and obtaining a user action. Discovery is event-driven and debounced. Every operation receives an immutable target session ID and rechecks that mapping immediately before execution. Disconnect invalidates active sessions; operations cancel or return a clearly partial state. Reconnect creates a new generation so stale UI actions cannot execute on the replacement device.

**Discovery today**

The client sends `host:devices-l` to an existing server at `127.0.0.1:5037`. It never launches or replaces the server. One monotonic two-second budget covers connection, writes, status, four hexadecimal length digits and payload. Partial I/O uses only the remaining time. Device lists are limited to 32 KiB and failure messages to 4 KiB. Invalid UTF-8, malformed rows, unrecognized state tokens or duplicate serials invalidate the entire observation.

| Observation | Registry and UI |
|---|---|
| Valid list | Reconcile every row. Mark omitted devices disconnected from ADB, even when the list is empty. This says nothing about USB cable presence. |
| Unavailable, timeout, conflict or invalid response | Keep previous metadata, state and generation as `last_known`. Hide the live count and readiness indicators, skip inspection and reject target resolution. |
| Device seen again | Issue a new generation after any failed observation, observed absence or changed transport ID. A continuous session retains its generation. |

Inspection validates `{deviceId, sessionGeneration}` against the latest registry. The UI limits refresh to one request at a time and renders connection facts from its snapshot. Polling can miss an intervening reconnect with unchanged identifiers.

Use a single managed ADB server per app instance where feasible. Avoid competing embedded ADB implementations. Commands bind the selected serial to its live transport as described above. Wireless endpoints are treated as network targets and display their address/session state.

## 5. Command execution boundary

Never interpolate user-entered text into a shell command. Launch executable plus argument array with a controlled environment and working directory. Target behavior requires operation-specific deadlines, output-size limits, cancellation, structured stdout/stderr parsing, and redaction. Avoid invoking `cmd.exe`, PowerShell, or a POSIX shell except for a documented adapter that cannot be expressed as a direct process call. User-visible “custom command” (if later offered) is a separate advanced capability with clear device and shell boundary.

**Current runner**

The runner manages adb, fastboot version detection, aapt2 and scrcpy. It retains up to 16 MiB stdout and 32 KiB stderr while draining excess data. Timeouts range from five seconds for version probes to 30 minutes per file or eight hours per mirror session. These are command bounds. Native dialogs and local filesystem operations have independent latency. ADB shell calls use fixed subcommands and validated package tokens or POSIX-quoted, restricted device paths. The runner alternates reads of available bytes using Windows `PeekNamedPipe` or Unix `poll`. There are no reader threads or blocking joins. Parent exit alone cannot report completion while a descendant retains a writer.

Windows creates the child suspended, assigns it to a private kill-on-close Job Object and resumes the primary thread only after assignment. This uses Rust 1.100+ on Windows. Unix creates a private process group before execution. Timeout or cancellation requests termination for the job or group and direct child, then polls for child exit and EOF for up to 300 ms. A failed reap returns `WaitFailed`. Missing EOF or a pipe error sets `output_complete = false` and precludes success. Truncation has separate flags. OS call latency and scheduling can extend elapsed time. The Windows tests exercise ordinary descendants. Ubuntu CI also runs the process-group tests.

The process adapters use locked windows-sys and libc dependencies. WPD uses the Windows COM bindings. The rfd dialog adapter needs a desktop portal and Zenity on Linux. External programs are user-installed. Raw stderr is excluded from user errors. Support JSON omits logs and identifiers by default.

## 6. Platform strategy

### Windows first

Package signed x64 installer. Use standard Android USB driver behavior and diagnose missing/incompatible OEM drivers without silently changing them. For MTP, prefer Windows Portable Devices APIs so Windows’ normal device driver stack remains in control. Verify concurrency with ADB because composite USB interfaces and OEM drivers vary. WebView2 runtime and installer behavior are part of the supported platform matrix.

### Linux from the start

Compile the same Rust domain/services and React UI. Package first for a selected mainstream distro family, then add AppImage/Flatpak or other formats as support is proven. Diagnose udev permissions and group/device access; never tell users to run the whole application as root as the normal fix. Prefer desktop MTP integration (GVFS where available) or a documented adapter. Account for WebKitGTK package prerequisites and distro variation.

### macOS

Out of scope. Avoid platform assumptions that block future ports, but do not add macOS-specific services or release commitments.

## 7. Interface contracts

Native confirmation is required for executable approval, package changes, replacing files, wireless actions, diagnostic capture and screen sessions. The renderer calls named Tauri commands. `operate` accepts a constrained request envelope plus action-specific JSON, an optional target and a confirmation flag. Every device operation requires a matching live session. Pair/connect bind to typed endpoints instead. Progress and status travel through events and history. Read-only IPC errors and operation error strings map to centralized messages. A formally versioned IPC schema, independent confirmation grants for all high-impact actions and comprehensive capability evaluation are still planned.

## 7.1 Localization contract

The entire desktop uses English/Arabic catalogs, persisted locale, RTL/LTR switching, number/date formatters and placeholder checks. Register an additional locale in localization.ts and extend the catalog checker when adding a language.

## 8. Licensing and supply chain

Maintain a dependency bill of materials with versions, hashes, source URLs, licenses, and update owner. The Android Platform Tools terms and [scrcpy v5.0.1 Apache-2.0 license](https://github.com/Genymobile/scrcpy/blob/v5.0.1/LICENSE) require a release/legal packaging review; bundling and distribution must preserve applicable notices/source obligations. If obligations or binary provenance cannot be met, use a user-installed upstream tool with verified version detection until resolved. Never download binaries from unofficial mirrors. The official scrcpy repository warns against unofficial downloads ([scrcpy](https://github.com/Genymobile/scrcpy)); Android identifies Platform Tools as an SDK component ([Android](https://developer.android.com/tools/releases/platform-tools)).

**Current behavior and gaps:** Frontend dependencies use exact direct versions with a committed npm lockfile, and Rust dependencies use `Cargo.lock`. This improves resolution reproducibility but does not replace dependency review or a software bill of materials. A tool provenance/integrity manifest schema and release verification expectations are documented in [docs/tool-provenance.md](docs/tool-provenance.md); bundled distribution remains design work. Local tools require native approval of the path and SHA-256 before version probing or use. The unused Google Fonts CSP origins were removed; the UI uses system fonts.

## 9. Validation spikes before feature breadth

1. Windows: discover USB ADB + MTP simultaneously across at least Pixel, Samsung, and one non-Samsung OEM.
2. Linux: test udev, MTP via desktop stack, and ADB on two distro families.
3. Verify ADB server conflict handling and multi-device target binding.
4. Verify scrcpy process lifecycle, audio capability reporting, and packaged binary licensing.
5. Qualify the native WPD and mounted GVFS adapters before extending provider scope.

## 0.9.0 review boundaries

A device-bound plan owns the preview token, path roots, expected digests and transfer direction. Rust derives alternate names from the token. Skip removes conflicting files from the execution set. Replacement preserves expected prior digests. Native consent precedes destination preflight, with per-file rechecks before publication. Link checks traverse quoted components in order from /sdcard. Stat groups are limited by argument bytes and count. Item progress does not estimate bytes or time. Files already published survive subsequent failures.

Screen Studio writes an adjacent temporary MKV. Publication requires successful exit, recognizable Matroska framing, a current session and a no-replace destination. A separate local operation lets a native picker supply an existing recording for framing and SHA-256 checks. SQLite quick_check precedes migration. Stable and preview settings display manual GitHub references and never download code. Tool rechecks validate stored executable and companion digests without a version probe.

The private packaging path includes both first-party and runtime notices. See [native decisions](docs/licenses/native.json) and [release evidence](docs/release.md). Upgrade fixtures vary packaging metadata with the same executable. They cannot exercise old application logic.

Conflict confirmations sample the resolved source and destination pairs, excluding skipped files. Both file and directory destinations are checked before any writes. Final device checks belong inside the transfer or media handler for committed output. Read-only operations still revalidate before returning. For recordings, perform the potentially blocking refresh before the final staging-file checks, then a cached generation and cancellation guard immediately before no-replace publication.

## Portable storage

The portable tree service accepts only a chain of process-scoped opaque object keys. It reconstructs the chain by enumerating each ancestor. No raw device locator is sent to React. A dedicated thread retains its Windows COM apartment for the entire native workflow. [WPD object creation](https://learn.microsoft.com/en-us/windows/win32/api/portabledeviceapi/nf-portabledeviceapi-iportabledevicecontent-createobjectwithpropertiesanddata) requires an explicit stream commit and returned object ID. Storage must advertise write access. Linux uses the [GVfs](https://wiki.gnome.org/Projects/gvfs/doc) FUSE view of mounted mtp: roots with canonical path, mount, device and inode checks. This avoids launching shell commands or competing for USB ownership. Other GIO URI providers and direct USB drivers are outside this adapter.

Create-only uploads use a fresh wrapper. Each file is read back and hashed against both the transmitted bytes and reopened source. Downloads publish verified local staging files without replacement. Budgets are 4,096 entries, 32 levels and a one-hour caller deadline. Native calls are not preemptible. A provider reusing IDs or reporting stale cached data can defeat observation. No session continuity guarantee across invisible disconnects.

### Portable ownership after cancellation

The queue grants one worker a reservation before any provider is opened. Count has a 15-second budget. Browse, single-file import and tree transfers have one hour including picker time. The supervisor waits in intervals up to 25 ms, requests cooperative stop at expiry and allows 250 ms for cleanup after observing cancellation or deadline. These are caller wait parameters, subject to scheduling and IPC overhead. They cannot bound a kernel call, COM teardown, dialog or database transaction.

Only the worker holds provider objects, streams, confirmation text and temporary files. WPD stays in an MTA, the Shell import in its own STA. The worker owns no database handle or UI event emitter. It returns progress through a bounded channel. After grace the caller records portablePending without joining. A late result cannot publish a second terminal status. A separate reservation prevents new queue work, maintenance, provider counts and normal window closure until the worker unwinds. Discarding the caller does not release the reservation.

[WPD cancellation](https://learn.microsoft.com/en-us/windows/win32/api/portabledeviceapi/nf-portabledeviceapi-iportabledevicecontent-cancel) is session-wide. [Cancelling a write](https://learn.microsoft.com/en-us/windows/win32/api/portabledeviceapi/nf-portabledeviceapi-iportabledevice-cancel) can damage data. [FUSE interrupts](https://docs.kernel.org/filesystems/fuse/fuse.html) can be ignored. Never cancel an unrelated handle or abort a shared mount. Process isolation was evaluated. Killing a helper could strand a committed object without acknowledgment and would bypass normal COM release. A future helper would need authenticated private IPC, inherited-handle restrictions, a job lifetime bound to the parent, native consent and target validation in the owner, and durable recovery before any forced termination.

The in-memory transfer journal marks possible writes before creation or publication. Activity stores the reason and number of files that passed individual verification on partial return. Folder completion requires a second pass over private relative paths, provider identities, directory membership and file digests, then a fresh lookup of the selected route. The journal is never a resume token. Recovered running transfers are interrupted with an uncertainty warning. Queued-only operations have no write warning.

### RC3 source identity and evaluation

A keep-both name changes the local destination only. Recursive download validates the original storage-level parent and child before creating the destination. The Linux picker, counts and tree use the same canonical runtime bridge and unique GVFS FUSE mount ID. Tree keys incorporate that ID. A selected regular file is bound to device, inode, length and high-resolution mtime, reopened and rehashed before create-only publication. A local destination inside the bridge is refused. Windows keeps the original virtual stream in its STA and verifies the staged and published bytes. It cannot assume a replayable stream. Neither transport promises an atomic source snapshot.

An explicit language choice takes precedence over late settings responses during the current session. The UI serializes the preference button through the native write. A new session initializes from local storage and loads persisted native preferences. Browser reload coverage exercises only the web path.

The [private package record](docs/evidence/ARTIFACT_MANIFEST.md) separates the clean source from later evidence edits. The verifier checks the recorded manifest, binary, package sizes, hashes and eight input records. Debian preparation checks exact regular file names including control metadata after removal of the playback plug-in. The native review gate separately requires known installer input paths and final decisions.

## Device-driven read lifecycle

The startup snapshot and four-second ADB observations remain independent of binary execution. Selection filters disconnected and stale rows. A sole current row may replace an absent one. The desktop checks saved adb approval via verify_tool before enabling workspaces. In-place candidate, explicit native approve and settings reload retain the existing executable, companion and signature checks. Every device command still resolves its exact generation in Rust.

The shared React read hook invokes operate for facts, packages or browse. Navigation, target ID, generation and folder determine the active observation. Effect cleanup ignores late replies and the render key hides prior data during a change. An in-flight promise map coalesces equivalent reads and removes settled entries. Only a new entry, target change or requested refresh reloads those lists. Existing write plans and dialogs stay separate. Activity receives job events.

Overview and Files observe portable_roots on entry and while visible at ten-second intervals, backing off when the queue is occupied. This read uses the provider reservation and a 15-second supervisor budget without recurring history writes. A changed root set retires the open tree. Files resolves a unique root and storage with at most two automatic portableBrowse operations, each with a 30-second caller budget plus cleanup grace. A manual parent action remains at that level. Nested browsing and transfers use validated opaque paths independent of ADB. The exclusive queue and pending-provider rules remain in force. No recursive polling or shell handoff is needed.

