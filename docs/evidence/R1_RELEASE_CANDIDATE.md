# RC3 private candidate decision

**R1 NOT READY — BLOCKED BY EXPLICITLY LISTED ITEMS**

Build 0.9.2, source [bd6e23f62862d6ca58edb4276fd63c2938382936](https://github.com/farmcr7/4uTools/commit/bd6e23f62862d6ca58edb4276fd63c2938382936) on codex/r1-device-suite. Built from a clean working tree on 2026-12-27 UTC after [portable and locale changes](https://github.com/farmcr7/4uTools/commit/b2276af4c8e4d84d2b2a997822909c50f24ac60b). Numeric version distinguishes these artifacts from RC2. 1.0.0 is unassigned. No production keys, signing, publication, PR retargeting or merge.

- [Manifest](ARTIFACT_MANIFEST.md) identifies the retained Windows build, separate hosted Linux evidence and verification limits. See [automated checks](R1_AUTOMATED_VERIFICATION.md).
- [Physical run sheet](PHYSICAL_DEVICE_QUALIFICATION.md) and [client cases](../qualification.md#client-and-recovery-cases) require lab access. [Distribution assessment](LICENSE_CLEARANCE.md) and [open decisions](../R1_FINALIZATION.md) remain mandatory.
- [Release checklist](RELEASE_CHECKLIST.md) is the final decision record. Independent approval has not been obtained.

## Safe evaluation and rollback

1. Confirm authorization for the private lab. Verify [file hashes and build inputs](../release.md) before launch. Treat unsigned output as untrusted outside that environment. Use a separate VM per package family and a fresh user. Leave OS protections enabled.
2. Windows needs a separately installed WebView2 Runtime. Launch the verified NSIS package or use `msiexec /i 4uTools_0.9.2_x64_en-US.msi`. Linux needs a freshly verified rebuilt deb on the intended distribution. Inspect control data and dependencies before `sudo apt install ./4uTools_0.9.2_amd64.deb`. Never install the intermediate unapproved package.
3. Start as a normal user, inspect About, both notice resources and the language after restart. Verify clean exit. Before same-family upgrade stop all jobs, wait for native handles to unwind, close the app and snapshot the entire VM plus separate encrypted user backups. Inspect pre-v3 snapshots where applicable and verify preferences, schema and history after reopening. Do not equate a lower version label on identical payloads with a historical migration.
4. Remove via Installed apps or `sudo apt remove <verified-package-name>` using the actual Debian control name. Verify removal and retention of the test profile. Do not purge app data. If startup or migration fails, preserve the failure, close all instances and restore the matching pre-upgrade app and data snapshot together in isolation. Never bypass downgrade guards or replay transfers.
5. Before external use, the release owner must approve the version and channels, verify provenance on a clean builder and arrange controlled Authenticode signing and trusted timestamp verification for Windows. Decide and test a signed Linux trust path for the chosen distribution channel. Recompute all hashes, rebind license review, requalify the final artifacts and obtain independent written approval and separate publication authorization.
