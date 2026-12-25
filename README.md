# 4uTools

4uTools is a free and open-source, Windows-first Android device management suite, with Linux planned as a shared platform. The product is designed around documented Android interfaces, visible permission requirements, and honest capability limits. macOS is out of current scope.

## Project status

Planning is complete. Milestone 1, the device foundation, is in progress. The current application is an initial Tauri/React/Rust shell with manual ADB device discovery and a Device Center UI. MTP transfers, selective backup/restore, app management, diagnostics, screen integration, localization, packaging, and Linux release support are not implemented yet. See [HANDOFF.md](HANDOFF.md) for the current state and next actions.

## Product and engineering documents

- [Product specification](SPEC.md) — authoritative product scope, requirements, platform boundaries, and release direction.
- [Architecture](ARCHITECTURE.md) — target architecture, implementation status, platform strategy, and open technical gaps.
- [Roadmap](ROADMAP.md) — milestone status, exit criteria, and prioritized remediation.
- [Security](SECURITY.md) — threat model, required controls, and current security gaps.
- [Handoff](HANDOFF.md) — implementation status and immediate next actions.
- [Contributing](CONTRIBUTING.md) — contribution and review expectations.
- [AI workflow](AI_WORKFLOW.md) — collaboration model and repository work rules.
- [Changelog](CHANGELOG.md) — meaningful product, architecture, and security changes.
- [Agent instructions](AGENTS.md) — concise rules for coding agents.

## Platform and Android limitations

Windows is the first platform. Linux compatibility is considered in shared architecture and is planned for validation. ADB requires Android-side debugging authorization. MTP requires supported USB file-transfer mode and host integration. Root, bootloader, private app data, full-device backup, and firmware behavior are device- and Android-dependent; the product does not promise universal access or repair. Details are in [SPEC.md](SPEC.md).

## Current development state

Git has not been initialized, and the workspace has no lockfiles, bundled Android tools, or installer. ADB is found from `FOURUTOOLS_ADB_PATH`, app-relative locations, or `PATH`; executable provenance and integrity verification are open work. The current implementation has no enforced ADB timeout, only post-buffer output size checking, and incomplete error redaction. Consult the architecture and handoff documents before extending the transport code.

