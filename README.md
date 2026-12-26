# 4uTools

4uTools is a Windows-first Android device management suite with a shared Linux build. The product is designed around documented Android interfaces, visible permission requirements, and honest capability limits. macOS is out of current scope.

## Project status

[R1 development](https://github.com/farmcr7/4uTools/pull/2) is stacked on [Milestone 1](https://github.com/farmcr7/4uTools/pull/1). This unsigned build is for review. It includes a bilingual device workspace, shared-file transfers, selective backups and offline inspection, app management, scrcpy integration, diagnostics and wireless setup. Review [validation and limitations](docs/validation.md) before use. The original project code is available under the [MIT License](LICENSE), copyright 2026 4uTools contributors. Third-party components retain their own terms.

- [Install and operate 4uTools](docs/guide.md)
- [Development release notes](docs/release.md)
- [Third-party notices](docs/notices.md)
- [R1 acceptance record](docs/acceptance.md)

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

Windows is the first platform. Ubuntu packaging runs in CI. Linux device behavior remains unverified. ADB requires Android-side debugging authorization. MTP requires supported USB file-transfer mode and host integration. Root, bootloader, private app data, full-device backup, and firmware behavior are device- and Android-dependent; the product does not promise universal access or repair. Details are in [SPEC.md](SPEC.md).

## Development setup

Install Node.js/npm and Rust using their official distribution channels. Windows builds require Rust 1.100 or newer for suspended process startup. On Windows, install the current Tauri prerequisites and WebView2 runtime as described in the [Tauri prerequisite guide](https://v2.tauri.app/start/prerequisites/). Linux prerequisites and the project checker are documented in [Linux development](docs/linux-development.md).

```sh
npm ci
npm run tauri -- dev
```

Discovery polls the existing loopback ADB server on port 5037. Start the server with official Android Platform Tools before connecting. Approve local tools in Settings after checking their origin. No device tools are bundled.

For a private evaluation build use `npm run package:review -- --bundles nsis,msi --ci -- --locked` on Windows or substitute `deb` on Ubuntu. This validates the inventories and includes runtime reference texts. Plain Tauri builds omit those review materials. Neither workflow approves redistribution.

