# 0.1.0 development evaluation · R1 scope

**Not release-ready.** This is an unsigned internal review build of the R1 work. It retains the development version shared by Cargo, Tauri and npm. No public release, tag, repository merge, remote binary upload or production signing was performed.

## Changes since M1

The device list now polls a local server. Failed observations preserve prior data and invalidate targeting. The desktop includes a bilingual navigation shell, native tool and file selection, local metadata, operation history, shared-storage transfers, verified selective backups, package queries and guarded changes, Screen Studio, support JSON and explicit wireless endpoints. See the [operator guide](guide.md), [test record](validation.md), [security model](../SECURITY.md) and [notices](notices.md).

## Local build outputs

The Windows packages from code revision c5a051b18edc2044684b324458ecae29a7a49b92 were inspected locally. These SHA-256 values identify the unsigned files from this build only. Installer timestamps can vary on rebuild.

| Under src-tauri/target/release/bundle | Bytes | SHA-256 |
|---|---:|---|
| nsis/4uTools_0.1.0_x64-setup.exe | 2944996 | `32a5b00aa32c3203e7793f83e487aeb9d22a10b8362204fa77f340832718a82b` |
| msi/4uTools_0.1.0_x64_en-US.msi | 5128192 | `a1a295c690edd65f18dd8982c088c521099e42f79641e4fa7717e0bd957eb9e6` |

The Windows executable is src-tauri/target/release/fourutools.exe. Linux CI produces a .deb in the runner workspace, with no public artifact retention.

## Upgrade and release gates

1. Close the prior version. Preserve the app-local metadata directory and separately protected user backups. Opening a v1 database upgrades it transactionally to v2. Earlier builds reject v2. Retain the pre-upgrade metadata copy for rollback. Reapprove legacy tools to pin companion files. An unfinished operation is marked interrupted at the next start. No automatic replay. Manual tool updates require reapproval when a file changes.
2. Before a production version bump, test upgrade, database corruption handling, downgrade refusal, clean installation and removal on disposable Windows 10 and 11 machines and a Linux desktop. Confirm backups and user choices survive.
3. Complete native MTP and multi-device QA, compatibility evidence and recovery, asynchronous cancellation boundaries, package-change testing, privacy review, accessibility review and wireless/screen verification. See [roadmap](../ROADMAP.md).
4. Resolve first-party license authority, distribution notices, dependency review, publisher credentials and independent review of both PRs. Sign final executables and installers in a controlled environment, verify signatures and checksums, and rerun installation tests. Do not distribute these evaluation binaries.
