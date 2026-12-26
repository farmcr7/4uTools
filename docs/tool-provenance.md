# Approved Tool Provenance Manifest Design

**Local approval implemented.** The app discovers adb, fastboot, aapt2 and scrcpy or lets the user select the expected filename. Settings shows the full path and digest. A native approval allows the version probe. On acceptance SQLite stores name, path, version, SHA-256, reference URL, license family, companion digests and signature status. Legacy approvals require explicit renewal. A changed digest, component set or trust result fails closed. Forget approval removes the stored entry. Source links and licenses describe the expected upstream, not authenticated provenance. Windows checks WinVerifyTrust using cached trust data, without online revocation or a publisher allowlist. Unsigned tools require the same explicit approval. The native prompt summarizes sorted companion names and hashes with an aggregate digest. Settings lists the individual digests. Checks cover adjacent Windows DLLs and local scrcpy-server or scrcpy-server.jar files. System libraries and server files elsewhere remain outside this check. No binaries are bundled or auto-updated.

ADB accepts protocol 1.0.41. Fastboot is limited to version detection. AAPT2 is used to inspect package name and version code. Screen Studio admits scrcpy 3–5 after version, help and API checks. These checks do not certify every release. See [notices](notices.md) and [validation](validation.md).

**Future distribution requirements**

Before a third-party executable is bundled or downloaded, its reviewed manifest entry should contain:

| Field | Purpose |
|---|---|
| `toolId`, `version`, `target` | Stable identity and exact OS/architecture artifact |
| `sourceUrl`, `sourceRepository`, `releaseId` | Traceable upstream origin and release |
| `retrievedAt`, `reviewedAt`, `reviewer` | Acquisition and review record |
| `licenseId`, `licenseNoticePath`, `redistributionDecision` | License and redistribution evidence |
| `artifactFile`, `sizeBytes`, `sha256` | Exact artifact identity and integrity reference |
| `signatureType`, `signatureFile`, `signerIdentity`, `signaturePolicy` | Signature evidence when upstream provides it |
| `archiveRoot`, `executablePath` | Expected extracted layout and invoked file |
| `minimumVersion`, `maximumVersion`, `compatibilityNotes` | Supported behavior and constraints |

The release pipeline must verify artifact size and SHA-256 against a reviewed manifest before extraction; verify an upstream signature where available and record whether it was valid; reject unexpected paths, links, or executable layout; and preserve license notices. A checksum proves bytes match the reviewed manifest, not that upstream is trustworthy. The manifest itself must be reviewed and protected with the signed application release. Updates must be atomic, retain rollback material, and never replace a tool while a dependent operation runs.

The disposable CI video check uses only [the official Linux x86_64 v5.0.1 download](https://github.com/Genymobile/scrcpy/blob/v5.0.1/doc/linux.md) with its published SHA-256 pinned in scripts/verify-screen.sh. Only the two regular files named scrcpy and scrcpy-server are copied into a fresh hosted temporary directory. They are never packaged or uploaded.

For user-installed tools, display the resolved path and detected version, but do not claim provenance verification. Do not fetch artifacts from unofficial mirrors. If a legal/provenance review or required verification is unavailable, keep the tool user-installed and do not bundle it. This design does not approve any particular Android Platform Tools or scrcpy redistribution.
