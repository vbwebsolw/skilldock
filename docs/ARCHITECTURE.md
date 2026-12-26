# Architecture

SkillDock is organized around a shared domain core and agent-specific adapters.

## Planned layers

1. **CLI / Desktop UI** — user interaction, previews, confirmations, status.
2. **Application services** — discovery, import, validation, planning, install, backup, rollback.
3. **Core domain** — skill metadata, source references, agent identifiers, install plans, errors.
4. **Agent adapters** — resolve supported agent directories and agent-specific conventions.
5. **Filesystem boundary** — constrained reads and writes with path validation and atomic operations.

## Adapter contract

Each adapter should declare its agent identifier, supported scopes, skill directory resolution, and any format-specific validation. Adapters should produce plans; a centralized installation service performs guarded writes.

## Trust boundary

Imported skill content is data, not executable code. Parsing and scanning must not invoke shells, interpreters, package managers, or agent runtimes.
