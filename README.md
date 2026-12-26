# 4uTools

4uTools is a free and open-source, Windows-first Android device management suite, with Linux planned as a shared platform. The product is designed around documented Android interfaces, visible permission requirements, and honest capability limits. macOS is out of current scope.

## Project status

Milestone 1 is being implemented on `codex/milestone-1-core-infrastructure`. The app currently has a Tauri/React/Rust Device Center, manual refresh against an already-running local ADB server, typed ADB device states, session generations, explicit device inspection targets, a bounded subprocess boundary, and English/Arabic UI localization. This does not start, stop, or replace the ADB server. MTP transfers, selective backup/restore, app management, diagnostics, screen integration, tool integrity verification, and signed releases remain planned. Local Windows x64 MSI and NSIS builds have passed. Linux builds and real-device coverage remain unverified. See [HANDOFF.md](HANDOFF.md) for verified progress and remaining work.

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

## Development setup

Install Node.js/npm and Rust using their official distribution channels. Windows builds require Rust 1.100 or newer for suspended process startup. On Windows, install the current Tauri prerequisites and WebView2 runtime as described in the [Tauri prerequisite guide](https://v2.tauri.app/start/prerequisites/). Linux prerequisites and the project checker are documented in [Linux development](docs/linux-development.md).

```sh
npm ci
npm run tauri -- dev
```

ADB discovery is currently manual and expects a compatible ADB server already listening on `127.0.0.1:5037`. The app does not take ownership of or launch that server. ADB executable lookup checks `FOURUTOOLS_ADB_PATH`, app-relative resources, then `PATH`; executable provenance and integrity are not yet verified. See the project documents for exact security limits and milestone status.

