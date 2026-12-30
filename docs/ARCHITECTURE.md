# Architecture

SkillDock is organized around a shared domain core and agent-specific discovery adapters.

## Implemented discovery

The core exposes a read-only `discover(agent, scope, project_root)` operation and returns a `DiscoveryReport` containing discovered skills, checked roots, and non-fatal warnings.

Initial locations checked:

| Agent | User scope | Project scope |
|---|---|---|
| Claude Code | `~/.claude/skills` | `.claude/skills` |
| Codex | `~/.agents/skills` | `.agents/skills` |
| Gemini CLI | `~/.gemini/skills`, `~/.agents/skills` | `.gemini/skills`, `.agents/skills` |
| Cursor | `~/.cursor/skills`, `~/.agents/skills`, `~/.claude/skills`, `~/.codex/skills` | `.cursor/skills`, `.agents/skills`, `.claude/skills`, `.codex/skills` |
| OpenCode | `~/.config/opencode/skills`, `~/.claude/skills`, `~/.agents/skills` | `.opencode/skills`, `.claude/skills`, `.agents/skills` |

The current implementation scans one directory level below each skills root for a regular `SKILL.md` manifest. Codex's full project ancestor traversal, managed/admin paths, plugin-provided skills, and agent-specific precedence rules are not implemented yet. Discovery reports physical sources; it does not yet resolve an agent's final effective skill set.

## Implemented validation and inspection

- `validate_manifest(path)` reads a regular, non-symlink `SKILL.md` file with a 64 KiB cap.
- YAML frontmatter is limited to 16 KiB and parsed into a typed metadata structure; no embedded expression or script is evaluated.
- Required fields are `name` and `description`. Names are constrained to lowercase alphanumeric segments separated by single hyphens, up to 64 characters. Descriptions are limited to 1,024 printable characters.
- Optional fields include `license`, `compatibility`, `allowed-tools`, and an inert metadata map.
- `inspect_skill(directory)` validates the manifest and invokes the static scanner. It is read-only.

## Static scanner limits

The scanner traverses directories iteratively, skips symlinks and binary/non-UTF-8 files, and examines a fixed set of text extensions. Limits are 2,000 files, 256 KiB per file, and 10 MiB total content. It reports line-numbered heuristic findings for selected dangerous shell patterns, dynamic execution, process spawning, and credential references.

Findings are advisory, not proof of maliciousness or safety. Pattern matching can produce false positives and false negatives. No scanner result should be represented as a security guarantee. The scanner never executes the content it inspects.

## Planned layers

1. **CLI / Desktop UI** — user interaction, previews, confirmations, status.
2. **Application services** — discovery, import, validation, planning, install, backup, rollback.
3. **Core domain** — skill metadata, source references, agent identifiers, install plans, errors.
4. **Agent adapters** — resolve supported agent directories and agent-specific conventions.
5. **Filesystem boundary** — constrained reads and writes with path validation and atomic operations.

## Discovery safety boundary

- Discovery is read-only and never invokes a shell, interpreter, package manager, or agent runtime.
- Only regular manifest files are read; manifest size is capped at 64 KiB.
- Directory traversal is bounded to one child-directory level and a 5,000-entry per-root limit.
- Symlink entries are skipped; canonical manifest paths must remain under the canonical skills root.
- The discovery parser reads simple scalar values only. The separate validation parser handles bounded YAML frontmatter.

## Trust boundary

Imported skill content is data, not executable code. Parsing and scanning must not invoke shells, interpreters, package managers, or agent runtimes. Archive extraction and writes are intentionally deferred until traversal and resource limits can be tested independently.
