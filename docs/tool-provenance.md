# Approved Tool Provenance Manifest Design

**Status:** Design only. 4uTools does not currently bundle tools and does not verify tool signatures or checksums before execution.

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
