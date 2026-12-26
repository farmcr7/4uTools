# Contributing to 4uTools

## Project direction

4uTools targets Windows first and Linux as a planned shared platform. macOS is out of current scope. English is the primary language and Arabic is secondary; keep UI structure ready for additional languages and RTL layouts. [SPEC.md](SPEC.md) is the single product authority. Read it, plus [ARCHITECTURE.md](ARCHITECTURE.md) and [SECURITY.md](SECURITY.md), before proposing changes that affect scope, device access, transport, data handling, or platform support. Follow concise repository-wide rules in [AGENTS.md](AGENTS.md) and collaboration rules in [AI_WORKFLOW.md](AI_WORKFLOW.md).

## Development expectations

- Keep UI code separate from device/OS access; use typed application services and transport adapters.
- Put every user-facing string in centralized localization resources. English is the default, Arabic must support RTL, and new locales must not require component redesign. Keep backend errors language-independent and map stable error codes in the UI.
- Preserve Windows and Linux compatibility in shared code. Put OS-specific behavior behind explicit platform interfaces.
- Never silently broaden permissions or add a device-side agent.
- Do not assume root, unlocked bootloader, or vendor-specific capabilities.
- Use direct process execution with validated arguments; do not construct shell command strings.
- Surface device target, required access, side effects, and failures in UI and operation results.
- Treat logs, screenshots, and identifiers as potentially sensitive.
- Pin third-party tools and libraries and record source, version, hash, and license.
- Do not bundle binaries from unofficial mirrors.
- Keep docs and `CHANGELOG.md` synchronized with meaningful product/architecture/security changes.
- Be explicit about implementation state: implemented, partial, planned, or unsupported. Do not describe a requirement or intended control as delivered without evidence.

## Change proposals

For a change proposal, include the user problem, supported access mode, platform impact, Android/device limitations, security implications, dependency/license changes, and how success will be verified. For architecture changes, update `ARCHITECTURE.md` and state what evidence motivated the change. For scope changes, update `SPEC.md` and `ROADMAP.md`.

## Code review checklist

- Is the operation bound to the intended current device session?
- Are inputs and host paths validated, with no shell interpolation?
- Are destructive effects stated and confirmed?
- Are cancellation, disconnect, partial completion, and retry semantics defined?
- Are errors actionable without exposing secrets or sensitive device output?
- Does the feature preserve Linux compatibility or explain its platform-specific boundary?
- Are attribution, license, provenance, and update implications documented?

## Hardware reports

Include app version, host OS/version, device model and Android version, transport, authorization state, and a redacted diagnostic result. Remove serial numbers, account details, message content, tokens, and personal paths unless a private report explicitly needs them.

## R1 validation

Follow [the test record](docs/validation.md) for locked checks and [Linux prerequisites](docs/linux-development.md). Keep platform-specific code isolated. Opt-in hardware tests need a dedicated authorized target and an independently checked adb digest. Never use a personal device for package mutation tests. Record scoped evidence without private names, paths, serials or logs. Refresh [the inventory](docs/dependencies.json) with `node scripts/inventory.mjs` after lockfile changes and review [notice obligations](docs/notices.md).

