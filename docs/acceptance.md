# R1 acceptance record

[Product requirements](../SPEC.md) govern acceptance. This review build is **blocked for production**. A pass applies only to the named environment or check. See [validation](validation.md), [distribution review](notices.md) and [package evidence](release.md). Keep [M1](https://github.com/farmcr7/4uTools/pull/1) and [R1](https://github.com/farmcr7/4uTools/pull/2) independent.

## Automatic workspaces after RC3

- [x] Verify single-session selection, automatic reads, inline ADB approval, empty and failed responses, late response rejection, disconnect and reconnect, Arabic reload and independent portable routing in the [browser and backend checks](evidence/DEVICE_WORKSPACES.md).
- [x] Observe an authorized Pixel 5 through the Rust operation engine and independently list Windows portable devices, storage and root entries. These read-only checks supersede the earlier zero-device observation for this session only.
- [ ] Verify the installed desktop and actual native trust prompt together, phone lock transitions, concurrent physical devices, transfer safety, additional OEMs and Linux providers. Keep all unrelated gates open.

## RC3 engineering evidence

- [x] Check mounted-provider identity, restricted-source handling during keep-both, unpublished import failures and Arabic persistence after reload. See [current results](evidence/R1_AUTOMATED_VERIFICATION.md).
- [x] Inspect the retained [unsigned Windows packages](evidence/ARTIFACT_MANIFEST.md), including installer-only components. The [release checklist](evidence/RELEASE_CHECKLIST.md) still blocks production.
- [ ] Execute [physical qualification](evidence/PHYSICAL_DEVICE_QUALIFICATION.md) and client I1–I4. Complete legal, security, signing and independent human review.

## Earlier engineering checks

- [x] Five consecutive full Windows browser runs using separate profiles per frame. Check the first React commit, delayed locale persistence, missing persistence and all existing navigation, scaling, contrast and focus assertions.
- [x] Inject blocked native calls, cancellation during a short write or read, lost provider, full storage, same-size edits and interrupted database records. Verify caller return, continued exclusive ownership, no false completion, preserved unrelated data and release after unwind.
- [ ] Qualify M3 and M4 on physical providers. A bounded caller wait does not establish native cancellation. Check push and pull_request separately in the [current PR evidence](https://github.com/farmcr7/4uTools/pull/2).

- [x] Windows x64 locked all-target check, formatting, Clippy with warnings denied, 78 default Rust tests, TypeScript, Vite, 331 matching English/Arabic keys and placeholders. A separate read-only WPD invocation found zero devices. Two other ignored integration tests need an authorized Android target and pinned tools.
- [x] Verify stale generations, failed discovery versus absence, bounded runner and inherited pipes, cross-target plan isolation, backup reread before completion, no-clobber publication, cancelled and short imports, APK staging, strict report schema and common sensitive log suppression with regression tests.
- [x] Check both dependency locks against available advisories. Verify 486 lock versions, the 391-version target inventory, 206 runtime candidates and supplemental references. Confirm the release check rejects missing decisions.
- [x] Build and signature-check synthetic APKs locally. Exercise SDK package lifecycle, Rust discovery and synthetic transfers, backup and restore, screenshot framing and bounded log capture on a disposable Android 14 emulator. Test the Rust scrcpy launch path with pinned tools, no input, a six-second recording and decoded audio and video. [Evidence on edee3e9](https://github.com/farmcr7/4uTools/actions/runs/51985819992).
- [x] Earlier RC2 only. Produce private unsigned x64 Windows MSI and NSIS review packages. Inspect the MSI file table, verify local sizes and SHA-256 against the [historical evaluation record](https://github.com/farmcr7/4uTools/blob/1706e93483179cbedf47e6ac2f366a6267019871/docs/release.md).
- [x] Historical [Ubuntu 24.04 amd64](https://github.com/farmcr7/4uTools/actions/runs/51987042945/job/160736388694) passed 54 default Rust tests and installed the review package. Verified both text resources, a visible window, SQLite v2 integrity, uninstall and metadata retention. GTK portal, RealtimeKit and PipeWire warnings remain.
- [x] Historical Windows Server 2022 [MSI](https://github.com/farmcr7/4uTools/actions/runs/51987042945/job/160736388431) and [NSIS](https://github.com/farmcr7/4uTools/actions/runs/51987042945/job/160736388966) passed installation, both notice comparisons, launch, same-version repair or reinstall, relaunch, removal and metadata retention on cd65d5e.
- [ ] Obtain independent maintainer review of both PRs. Three read-only AI passes on the original R1 branch provided engineering findings. They do not represent review approval.

## Device and desktop matrix still required

Run [the isolated lab procedures](qualification.md) per installer and device combination. Keep all open boxes blocked until there is revision-specific evidence.

The earlier RC3 Windows check found zero authorized ADB sessions and zero active WPD entries. Earlier Pixel evidence remains scoped to the recorded revision. No physical Linux desktop or secondary device was available.

- [ ] Test Pixel, Samsung and a third OEM across supported Android versions. Check initial authorization, denied or revoked access, offline, unplug, reconnect, driver advice, server interruption, concurrent USB and Wi-Fi, selection changes and no wrong-target action. Compare at least two authorized devices with the same model, cancel mid-comparison and reconnect one while the other completes.
- [ ] Test recursive WPD and mounted GVFS transfers plus Windows virtual-stream and Linux GVFS imports with real devices. Include locked phones, missing driver or mount, duplicates, empty and large files, Unicode, removal and cancellation during reads. Verify errors, progress, data and cleanup. Confirm OS handoff and separately qualify two-way MTP folder workflows. Exercise both native tree directions and the separate single-file picker.
- [ ] Exercise ADB directory transfer and restore from the UI with real conflicts, storage exhaustion, concurrent writers, long paths, corrupted media and physical interruption. Inspect partial results and retry without replacing changed destinations. Exercise private-path refusals. Hard cancellation during driver or picker calls and automatic recovery of every partial write remain open.
- [ ] Verify desktop native consent on disposable devices for APK install, splits, update, user disable and removal, system restrictions and work-profile policy. Confirm refusal and denial on-device. SDK command tests skip desktop dialogs.
- [ ] Complete Android 11+ pairing with separate pairing and connection ports, expired/wrong codes, peer failure, successful connect and disconnect, automatic mDNS behavior, stale targets and firewall recovery on a trusted network. No live pairing endpoint was available.
- [ ] Verify live screen rendering, opt-in control, manual clipboard behavior, audio and protected-content restrictions, normal recording close and interrupted output across supported tools and OEMs. A headless recording cannot establish interactive playback.
- [ ] Validate diagnostics and export consent in English and Arabic, custom text and false negatives in log filtering, offline status, private screenshots and device identifiers. Complete keyboard, scaling, contrast, screen-reader and RTL review on real desktops. Keep compatibility labels tied to recorded evidence.

## Release and operational gates

- [ ] Verify both Windows installers on clean Windows 10 and 11 clients, including WebView2 prerequisites, previous-version upgrade, same-version maintenance, user data retention, uninstall, downgrade refusal and rollback. Hosted Server testing is narrower. No disposable client images or previously released signed packages were available.
- [ ] Qualify installation on a second Linux family, desktop portals and Zenity, permissions, udev, GTK/WebKitGTK, multimedia, accessibility, upgrade and removal. Hosted Ubuntu under Xvfb covers one environment.
- [ ] Complete publisher and provenance review, local tool renewal and tamper response, update channel controls, local troubleshooting and recovery guidance. Current updates are manual. Test crash recovery against corrupted databases, unclean exits and interrupted writes. Finish independent security and privacy review.
- [ ] Review final linked code, generated code, native payloads, runtime installers and distribution channel terms. Record included/excluded evidence and license choices, notices and corresponding source where applicable. Resolve all decisions and rerun the release gate. The first-party MIT grant does not clear third-party materials.
- [ ] Have the release maintainer verify a reproducible candidate, approved version and signing process on clean systems. Production signing credentials, distribution approval and a clean-room rebuild were unavailable. Recheck hashes, signatures and installation after signing. No binary publication or merge is authorized here.

## RC execution queue from c4836e2

- [x] P0. Add skip, keep-both and confirmed replacement with immutable sources and per-file digest checks. Test path length budgeting, duplicate names, cancellation, corrupt backups and changed inputs. Physical interruption remains open above.
- [x] P0. Classify both lock graphs and native inputs. Reject drift and missing approvals. Six native decisions still block distribution.
- [x] P1. Improve APK compatibility errors, recording publication and inspection, update preferences, onboarding, wireless recovery and item progress. Exercise offline locale navigation at six viewport widths and three device scales. Real accessibility and native prompt cases remain open.
- [x] P1. Produce unsigned local Windows packages and validate their byte counts and hashes. Exercise Debian and Android in ephemeral CI. Keep [release evidence](release.md) separate from client qualification.
- [x] P1. Review PR #1 separately from the downstream operation and UI changes. Request independent maintainer review before merge. No approval inferred.
