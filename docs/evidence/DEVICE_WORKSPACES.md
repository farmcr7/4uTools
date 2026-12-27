# Automatic workspace loading after RC3

2026-12-27 UTC · Windows 11 Pro x64 · development branch codex/r1-device-suite · baseline `7c326cd01ac708aade1484824cb4ff51f7e8883e`. [PR #2](https://github.com/farmcr7/4uTools/pull/2) records the resulting commit and both hosted contexts. The unsigned RC3 installers predate this change. Their hashes remain historical.

## Reproduction and correction

| Path | Previous behavior | Corrected behavior |
|---|---|---|
| Discovery | A nonempty selected ID won indefinitely, and historical disconnected rows contributed to the sole-device count. | Choose the sole current connected row. Never infer a choice between several. The state, freshness and generation determine whether an operation may run. |
| Overview and other sections | Facts were tied to a session change rather than view readiness. A delayed result could displace newer state. | Query facts on entering Overview, Diagnostics and Screen Studio with an eligible session. Disconnect or a changed session removes the previous result. Logs, screenshots, recording inspection, screen control, APK changes and wireless pairing still require explicit actions. |
| Files and backup | ADB browsing required pressing a button. Counting portable devices did not invoke the tree service. | Open shared storage automatically through a trusted ADB session. Files independently observes portable roots and opens a sole phone and sole storage. Multiple options need selection. No Explorer handoff is required. Photos are files in accessible folders. No dedicated media library. |
| Apps | Local tool approval led to Settings. Returning to Apps still required an explicit package request. | Inspect the exact candidate and approve through the native dialog in place. Reload saved state and verify the tool. Inventory for user 0 loads automatically and exposes package IDs, category, version codes and reported installers. AAPT2 is an installation prerequisite only. |
| Trust | A stored source string alone selected the approved UI path. | Verify saved approval on settings load and recheck immediately before commands. Missing or invalidated approval can be renewed locally. Phone authorization and an online server do not approve a host binary. |

## Real read-only evidence

A signed adb matching the existing test digest reported one authorized Pixel 5. The application backend independently discovered one authorized target. The test refused an inventory request with no approval in an isolated in-memory store, checked the supplied SHA-256, used the real approval/version and reload/verification paths in that store and ran the normal Job engine. The installed profile was untouched.

| Observation | Actual result | Boundary |
|---|---|---|
| ADB facts | Pixel 5, Android 14, API 34 matched | One physical Android device on Windows |
| Package inventory | 329 rows | Read only, no package changes |
| ADB shared root | 24 rows | One directory listing |
| WPD | 1 device, 1 storage, 24 root entries | Independent provider enumeration and two real tree queries. No identity mapping from ADB. No file bytes, upload or download tested. |

Both opt-in reads passed again after tightening package parsing. No private paths, file names, package names or phone identifiers are retained here. No production approval, live WebView interaction or native dialog acceptance is inferred. A device count alone is insufficient evidence of accessible storage.

## Reproduction commands and results

In src-tauri, `cargo fmt --check`, `cargo check --locked --all-targets`, `cargo clippy --locked --all-targets -- -D warnings` and `cargo test --locked` passed. Windows default suite had 81 passes, zero failures and five opt-in exclusions. The following four read-only tests ran separately. Supply FOURUTOOLS_TEST_ADB_SHA256 from an independently checked official SDK and FOURUTOOLS_ADB_PATH pointing to that executable. Use one authorized phone and one visible portable storage. Only run in a private lab with the owner's permission.

```powershell
cargo test --locked --lib enumerate_wpd_without_logging_identifiers -- --ignored --nocapture
cargo test --locked --lib portable_attached -- --ignored
cargo test --locked --lib workspace_checks -- --ignored --nocapture --test-threads=1
```

Do not run the separate write-enabled android_roundtrip test on personal hardware. All three commands above passed. The probe deliberately refuses ambiguous device or storage counts.

From the root, `npm run build` passed TypeScript, Vite and 356 English/Arabic keys with matching placeholders. `npm run test:ui` passed twice consecutively after the final frontend changes. The first development run found an unreachable focus target inside collapsed help. Moving the import controls outside restored all original keyboard assertions. The six offline frames remain separate from the seventh synthetic IPC profile. It exercises actual rendered workspaces, selection, incomplete storage access, missing/unapproved/changed/saved tools, explicit approval and reload, stale and empty responses, errors, rejoining an in-flight inventory, switching targets, reconnecting with a new generation and RTL. These fixtures never run in the shipped application. `node scripts/test-release.mjs`, `node scripts/inventory.mjs --check` and `npm audit` passed. No dependency was changed.

## Browser validation follow-up

The [first Windows NSIS PR job](https://github.com/farmcr7/4uTools/actions/runs/52138369505/job/161221238764) for `026ef8f` exhausted the browser watchdog before the first 760 px result. A single timer covered cold launch, initial frame load and the entire exercise. The log cannot isolate which phase stalled. The harness now waits for an explicit frame load, keeps the outer result script asynchronous and disables background throttling. It allows 30 seconds for launch through initial load and keeps the original 35 seconds for assertions including reload. Each readiness check still has its 10-second bound. Both a validated start/reload sequence and a matching DOM result are required. Regression checks cover missing reload and late success. No retry or skipped profile.

After this change, `npm run test:ui` passed four consecutive times locally on Windows with all seven profiles.

A private unsigned Windows executable was built from `026ef8f685f7156291e0ffcf9b89f3c997a3735c` with the review config and `--no-bundle --ci -- --locked`. SHA-256 `94a971acc9ec8bae40ad8cfecb099b29419756c1a563c85cc8bab05cfb8a2b0e`. Keep the matching license and notices with it. This is a separate development build outside the retained RC3 artifact set.

## Remaining qualification

On an authorized installed evaluation build, open Files before approving adb, verify WPD navigation and the locked-phone case, then approve the exact tool in Apps and restart to confirm persistence. Compare a second device while the first disconnects. Run [the full matrix](PHYSICAL_DEVICE_QUALIFICATION.md) for native dialogs, storage reliability, OEMs and Linux GVFS. Root polling cannot prove an unplug and replug between observations or observe every content change. Refresh the displayed level after an external edit or unlocking. The [release decision](RELEASE_CHECKLIST.md) remains blocked.
