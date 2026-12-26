# 0.1.0 development evaluation · R1 scope

**Not release-ready.** This is an unsigned internal review build of the R1 work. It retains the development version shared by Cargo, Tauri and npm. No public release, tag, repository merge, remote binary upload or production signing was performed.

## Changes since M1

The device list now polls a local server. Failed observations preserve prior data and invalidate targeting. The desktop includes a bilingual navigation shell, native tool and file selection, local metadata, operation history, shared-storage transfers, verified selective backups, package queries and guarded changes, Screen Studio, support JSON and explicit wireless endpoints. See the [operator guide](guide.md), [test record](validation.md), [security model](../SECURITY.md) and [notices](notices.md).

## Local build outputs

The Windows packages from code revision a19e45ccce93a0f476d53fefa7b9cf579fd890f4 were inspected locally. These SHA-256 values identify the unsigned files from this build only. Installer timestamps can vary on rebuild.

| Under src-tauri/target/release/bundle | Bytes | SHA-256 |
|---|---:|---|
| nsis/4uTools_0.1.0_x64-setup.exe | 3018664 | `be4739814ac59bbcd747641f7602b45ed83e51e3913292d2d522601e43eb54b5` |
| msi/4uTools_0.1.0_x64_en-US.msi | 5259264 | `dc603017abb328cdc6eee7655892a495d284e8826d4bccbb99cf434b9d3f409a` |

Use `npm run package:review -- --bundles nsis,msi --ci -- --locked` for the evaluation configuration. It includes a provisional THIRD-PARTY-NOTICES.txt covering 206 possible runtime versions. The local notice SHA-256 is `70b2c504fc7e073438cc718ec3b00548547bf4745546aa95a5448ec13f1de06e`. The MSI table lists the application, its library and both text resources. No redistribution clearance is implied.

Run `node scripts/check-evaluation.mjs` at the repository root with these local installers present to verify the recorded byte counts, SHA-256 digests, tracked application inputs and version agreement across npm, Cargo and Tauri. A different local build may have different bytes. This check provides no publisher authentication.

The Windows executable is src-tauri/target/release/fourutools.exe. Linux CI produces a .deb in the runner workspace, with no public artifact retention. [Ubuntu 24.04](https://github.com/farmcr7/4uTools/actions/runs/51987042945/job/160736388694) installed it, checked both notice files, opened a visible window under Xvfb, verified SQLite and removed the package with metadata intact. See [R1 acceptance](acceptance.md) for limitations.

## Upgrade and release gates

1. Close the prior version. Preserve the app-local metadata directory and separately protected user backups. Opening a v1 database upgrades it transactionally to v2. Earlier builds reject v2. Retain the pre-upgrade metadata copy for rollback. Reapprove legacy tools to pin companion files. An unfinished operation is marked interrupted at the next start. No automatic replay. Manual tool updates require reapproval when a file changes.
2. Before a production version bump, test upgrade, database corruption handling, downgrade refusal, clean installation and removal on disposable Windows 10 and 11 machines and a Linux desktop. Confirm backups and user choices survive.
3. Complete native MTP and multi-device QA, compatibility evidence and recovery, asynchronous cancellation boundaries, package-change testing, privacy review, accessibility review and wireless/screen verification. See [roadmap](../ROADMAP.md).
4. First-party [MIT licensing](../LICENSE) is approved. Complete distribution notices, dependency review, publisher credentials and independent review of both PRs. Sign final executables and installers in a controlled environment, verify signatures and checksums, and rerun installation tests. Do not distribute these evaluation binaries.
