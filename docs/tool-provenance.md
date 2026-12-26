# Approved Tool Provenance Manifest Design

**Local approval implemented.** The app discovers adb, fastboot, aapt2 and scrcpy or lets the user select the expected filename. Settings shows the full path and digest. A native approval allows the version probe. On acceptance SQLite stores name, path, version and SHA-256. A changed digest fails closed. Forget approval removes the stored entry. Source links and licenses describe the expected upstream, not authenticated provenance. No publisher signature or companion library verification is performed by the app. No binaries are bundled or auto-updated.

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

For user-installed tools, display the resolved path and detected version, but do not claim provenance verification. Do not fetch artifacts from unofficial mirrors. If a legal/provenance review or required verification is unavailable, keep the tool user-installed and do not bundle it. This design does not approve any particular Android Platform Tools or scrcpy redistribution.
