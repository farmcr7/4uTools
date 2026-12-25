# AI Collaboration Workflow

## Roles

- **ChatGPT:** product architecture, planning, technical research, and independent review.
- **Codex:** implementation, repository maintenance, and documentation updates.
- **GitHub:** shared source of truth for project files, changes, issues, and review history once repository hosting is established.

The repository is hosted on GitHub. Use topic branches and pull requests; do not make milestone implementation commits directly on `main`.

## Working model

- Read the existing source and relevant documentation before making changes. Preserve valid work and inspect exact files before editing them.
- Treat [SPEC.md](SPEC.md) as the single authoritative product specification. Update other documents to reflect it; do not create competing product requirements elsewhere.
- Work in substantial, coherent batches with a clear outcome. Keep changes scoped to the authorized task and avoid unnecessary approval requests for routine, reversible work.
- Do not silently drop approved requirements. If a requirement conflicts with Android/OS limits or implementation evidence, preserve it in the record and explain the resolution and affected scope.
- Never claim an operation, build, validation, device action, or research step succeeded unless it was actually performed and its result was checked.
- Distinguish implemented, partially implemented, planned, and unsupported behavior in user-facing claims and project documents.
- Preserve Windows-first delivery, Linux compatibility in shared architecture, English as primary language, Arabic as secondary language, localization extensibility, and the no-root-first direction.
- Do not make macOS a current target or imply generic Android access to private data, universal backup, or universal firmware repair.
- Update [HANDOFF.md](HANDOFF.md) after meaningful work so the next contributor can continue without reconstructing project state. Update [CHANGELOG.md](CHANGELOG.md) for meaningful product, architecture, security, or workflow changes.
- Keep [ARCHITECTURE.md](ARCHITECTURE.md), [ROADMAP.md](ROADMAP.md), [SECURITY.md](SECURITY.md), and [CONTRIBUTING.md](CONTRIBUTING.md) synchronized when relevant, while keeping product scope in `SPEC.md`.

## Reporting work

Final reports state what changed, what was preserved, what was actually checked, and what remains open. Do not describe an unrun test/build/CI or an unverified device result as successful.

## Git conventions

Use descriptive commits and keep unrelated work separate. Preferred branch prefixes are `feat/`, `fix/`, `docs/`, and `refactor/`; `main` remains the stable shared branch. Never commit secrets, credentials, personal device data, or sensitive diagnostic exports.

