# RC3 private artifact manifest

Version 0.9.2, source `bd6e23f62862d6ca58edb4276fd63c2938382936`, dirty false, distribution blocked, 2026-12-27 UTC. [Commands and environment](R1_AUTOMATED_VERIFICATION.md). The retained Windows root is `src-tauri/target/x86_64-pc-windows-msvc/release/`. No artifacts are included in Git.

| Path under that root | Bytes | SHA-256 |
|---|---:|---|
| bundle/nsis/4uTools_0.9.2_x64-setup.exe | 4270013 | `0c0b3987fffd29c3faa7d423a78607d387ded2a7beef2ec8c6cb63b5520209bf` |
| bundle/msi/4uTools_0.9.2_x64_en-US.msi | 4419584 | `b2e2729aa97b0a6c84de09948c1f11ba328a19f91e8c75c060d023bcbd37309d` |
| fourutools.exe | 11895296 | `b18c3eeefda5e20d947c800ed285331bcc19a5e1b9ae68cf00cd1b583d6d023a` |
| review/manifest-0.9.2.json | 2949 | `ac27db9697ffeb0377693a0eeeae3e09a31161cb017331249bcfe4454f7fe914` |
| SHA256SUMS-0.9.2 | 385 | `7c16cadeba03edbc8773b4d079137ad1fb77b42d1455a944e68eda21cb91094e` |

The checksum list covers the executable, manifest and two installers. It was created exclusively and read back. `Get-FileHash` confirmed Windows executable and installer digests. `Get-AuthenticodeSignature` reported NotSigned on all three. `node scripts/check-evaluation.mjs` verified version consistency, tracked build input drift, package hashes, executable, manifest and MSI file table. Fresh bytes require fresh evidence.

## Payload observations

- Read-only Windows Installer database inspection and `expand.exe` on the app.cab stream verified exactly three File entries. The cabinet SHA-256 was `666cdc8f1a2cb444b122622259d2713438e6aa090ec87b7096c1db73e311a3ac`. The MSI application SHA-256 was `4312fb943f6cbe70f13dc08d4b75785885e17f880ca960574f7befc287541173`.
- Read the NSIS header, checked the frame length, inflated the solid zlib stream with a 64 MB output ceiling and walked the 12 length-prefixed blocks. The application SHA-256 was `a8cbbb201dc22c60137f41025c3889ad6248cc03b0512191292fe451911ba395`. Each installer matched its expected [bundle marker](../../scripts/windows-payload.mjs) and both texts byte-for-byte. Installer-only payloads are described in [license evidence](LICENSE_CLEARANCE.md). Inspection cannot establish every runtime side effect.
- Toolchain includes Tauri CLI 2.13.1, NSIS 3.13, nsis_tauri_utils 0.6.1, WiX 3.14.1. [Native register](../licenses/native.json) identifies five pinned bundler inputs. Rust attribution retained in the private review directory. See [installation and rollback](R1_RELEASE_CANDIDATE.md). Historical RC2 copies were preserved separately.

## Local manifest inputs

These digests cover this checkout's actual bytes, including line endings.

| Repository-relative input | Bytes | SHA-256 |
|---|---:|---|
| package-lock.json | 45665 | `d4bd986651a328fb02a7c9ab9e1dd485571826d592fdfd808c261fb0f851b39f` |
| src-tauri/Cargo.lock | 102430 | `26f8215ec07b4d7d5ce207b787671d06393aca9c84cbce6ccaa1c1481d788832` |
| src-tauri/tauri.conf.json | 1046 | `32179a3f33b8a0457a6a1b172121eccc2066ac594baeaf663085fa7019750185` |
| src-tauri/tauri.review.conf.json | 159 | `b3dfb9c82fcae31c146e741575d238d04f4a19848d5de9ab16456c8c6f8cefd6` |
| docs/licenses/clearance.json | 202599 | `65b40489660f38aaa8d4a43f6c92a4f15c48cbc5636f852b82be06ece102c39a` |
| docs/licenses/native.json | 3575 | `62bc47627de509bb9b3030809dc62d411b4ca7ad6217c4b836dddbdf36d6d653` |
| LICENSE | 1077 | `7721a0a100e95e124b8e17fb1dd359e39e1134b10ac1aaec3b525c29c87eacdf` |
| src-tauri/target/release/review/RUNTIME-NOTICES.txt | 1742105 | `ca45b4e8758ef51226ba9042b52bc93cc0e55856197078d269252b01d5938c6c` |

## Hosted outputs

Ephemeral runner builds use `src-tauri/target/release/bundle/` and the relevant format directory. Linux produced `deb/4uTools_0.9.2_amd64.deb` after excluding the Tauri playback plug-in with digest `7e94585bd146e20022df4fee574f10967840bae9ded3b5099a13b182cdb0d2f8`. The [synthetic merge](R1_AUTOMATED_VERIFICATION.md) and push use different checkouts. No hosted binaries were uploaded or retained. These log values identify individual runs only. Reproducibility and a retained Linux candidate remain open.

| Job | Format | Bytes | SHA-256 |
|---|---|---:|---|
| [push](https://github.com/farmcr7/4uTools/actions/runs/52110817430/job/161133160747) | NSIS | 4262341 | `b191c0316239e98438260651025488453d99ab222c77cb702e31111c8e2d9df4` |
| [push](https://github.com/farmcr7/4uTools/actions/runs/52110817430/job/161133160769) | MSI | 4415488 | `6b2e9bf0617b85e3c9d0ab4a85be95a146f968ffe72f7401572e9ed7016e8f85` |
| [push](https://github.com/farmcr7/4uTools/actions/runs/52110817430/job/161133160875) | deb | 3754194 | `c498c94cc016739981f7887931d33ddcf281efb3aa63de7f491d7998a5bb20a4` |
| [pull_request](https://github.com/farmcr7/4uTools/actions/runs/52110821852/job/161133175648) | NSIS | 4262341 | `c3c63c9fe3b075a0e9b7ec13f08e8eb900fee7e28960d4b340765593aec4827a` |
| [pull_request](https://github.com/farmcr7/4uTools/actions/runs/52110821852/job/161133175582) | MSI | 4415488 | `6ce8fd739cb0e2d86087c531c4dade5517a8590c09eea134ffca3e77e1698777` |
| [pull_request](https://github.com/farmcr7/4uTools/actions/runs/52110821852/job/161133175384) | deb | 3754006 | `1baadbb67d011cbce2668bea5057c92f15a3117058c4d3c2c7dc41921cf5646d` |
