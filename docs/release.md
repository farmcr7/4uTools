# 0.9.0 private candidate · R1 RC1

**Not release-ready.** This is an unsigned internal review build of the R1 work. It reserves 1.0.0 for a qualified release and uses a numeric pre-1.0 version across Cargo, Tauri, npm and both installer formats. No public release, tag, repository merge, remote binary upload or production signing was performed.

## Changes since M1

The device list now polls a local server. Failed observations preserve prior data and invalidate targeting. The desktop includes a bilingual navigation shell, native tool and file selection, local metadata, operation history, shared-storage transfers, verified selective backups, package queries and guarded changes, Screen Studio, support JSON and explicit wireless endpoints. See the [operator guide](guide.md), [test record](validation.md), [security model](../SECURITY.md) and [notices](notices.md).

RC1 adds batch conflict choices, command sizing, authenticated-session checks at recording publication, offline recording inspection, tool rechecks, APK compatibility errors, guided setup and wireless recovery, database quick checks, and bilingual navigation tests. Hardware evidence from earlier revisions is historical. See [lab qualification](qualification.md).

## Local build outputs

Use only the target-specific directory below. Intermediate 0.9.0 installers in the default Windows release directory are superseded. The MSI there includes a stale DLL. The current File table check rejects it.

The Windows packages from code revision b3d76a4481e53004017a5b2e023dc3745416afaf were inspected locally. These SHA-256 values identify the unsigned files from this build only. Installer timestamps can vary on rebuild.

| Under src-tauri/target/x86_64-pc-windows-msvc/release/bundle | Bytes | SHA-256 |
|---|---:|---|
| nsis/4uTools_0.9.0_x64-setup.exe | 4190936 | `741ca514fc52d66ba09ac0e30dc93b5b51c46e2b8f82b554f0975abb951c7c9c` |
| msi/4uTools_0.9.0_x64_en-US.msi | 4345856 | `f9d45a8808388aaed08fa38d24f039be86a577a0905fc0eae60ac354614c8e62` |

Use `npm run package:review -- --target x86_64-pc-windows-msvc --bundles nsis,msi --ci -- --locked` for the evaluation configuration. It includes a provisional THIRD-PARTY-NOTICES.txt covering 206 possible runtime versions. The local notice SHA-256 is `dc6175cd17677bd625ae500469cd79e18337912827c4dcb5e3e22ffe928f2f8e`. The MSI table lists only the application and both text resources. No redistribution clearance is implied.

Use PowerShell 7 (pwsh) with local script execution permitted. Run `node scripts/check-evaluation.mjs` at the repository root with these local installers present to verify the recorded byte counts, SHA-256 digests, tracked application inputs and version agreement across npm, Cargo and Tauri. A different local build may have different bytes. This check provides no publisher authentication.

Local inputs included Windows 11 Pro x64, rustc 1.100.1, Node 26.13.1, npm 11.20.0, Tauri CLI 2.13.1, WiX 3.14.1 and NSIS 3.13. Start with a clean checkout, npm ci and the committed locks. Run the package command above. Verify local hashes using Get-FileHash. The changelog and PR record identify later documentation and CI changes. Review builds remap compiler paths and reject literal builder home and workspace paths. Start without custom compiler flags or target directories. These builds do not claim bit-for-bit reproducibility.

## Installation in an isolated lab

1. Confirm the build source, hashes and authorization. On Windows preinstall Microsoft WebView2 Runtime from Microsoft. Setup skips fetching it. In a fresh VM use either the NSIS setup or `msiexec /i 4uTools_0.9.0_x64_en-US.msi` from its folder. Do not mix formats in one profile. Respect OS warnings. Open 4uTools, verify Settings and About, then exit. Use Installed apps for removal.
2. On Ubuntu follow [Linux prerequisites](linux-development.md). Build with `npm run package:review -- --bundles deb --ci -- --locked`. From the bundle/deb directory inspect the single deb with `dpkg-deb --info ./*.deb` and `sha256sum ./*.deb`. Use `sudo apt install ./*.deb`, launch `fourutools` as a regular desktop user and remove it using the package name in the control metadata. Keep application data separate. Hosted checks retain no binary.
3. See [troubleshooting](guide.md) for missing tools, device permissions and recovery. No system driver installation, automatic app update, standalone Android tools or automatic metadata rollback is provided.

The Windows executable is src-tauri/target/x86_64-pc-windows-msvc/release/fourutools.exe. Linux CI produces a .deb in the runner workspace, with no public artifact retention. Earlier [Ubuntu 24.04](https://github.com/farmcr7/4uTools/actions/runs/51987042945/job/160736388694) installed it, checked both notice files, opened a visible window under Xvfb, verified SQLite and removed the package with metadata intact. See [R1 acceptance](acceptance.md) for limitations.

## Upgrade and release gates

1. Close the prior version. Preserve the app-local metadata directory and separately protected user backups. Opening a v1 database upgrades it transactionally to v2. Earlier builds reject v2. Retain the pre-upgrade metadata copy for rollback. Reapprove legacy tools to pin companion files. An unfinished operation is marked interrupted at the next start. No automatic replay. Manual tool updates require reapproval when a file changes.
2. Before a production version bump, test upgrade, database corruption handling, downgrade refusal, clean installation and removal on disposable Windows 10 and 11 machines and a Linux desktop. Confirm backups and user choices survive.
3. Complete native MTP and multi-device QA, compatibility evidence and recovery, asynchronous cancellation boundaries, package-change testing, privacy review, accessibility review and wireless/screen verification. See [roadmap](../ROADMAP.md).
4. First-party [MIT licensing](../LICENSE) is approved. Complete distribution notices, dependency review, publisher credentials and independent review of both PRs. Sign final executables and installers in a controlled environment, verify signatures and checksums, and rerun installation tests. Do not distribute these evaluation binaries.

## Ephemeral Linux evidence

[Ubuntu build on 8f9e01b](https://github.com/farmcr7/4uTools/actions/runs/52015481273/job/160827517408) produced `src-tauri/target/release/bundle/deb/4uTools_0.9.0_amd64.deb` in the hosted checkout. Size 4,899,350 bytes. SHA-256 `94cf88b61b5a39e7ef3f318bc469f231fce1a79f42c1756ddd3b971b45d0710b`. This is evidence for one transient build. No binary was uploaded. Rebuild and retain a new checksum in an approved private Linux environment for release review. Installed Windows executables differ from the unbundled executable by Tauri's package-type marker. See [validation](validation.md).
