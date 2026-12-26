# Architecture

SkillDock is organized around a shared domain core and agent-specific discovery adapters.

## Implemented in Milestone 2

The core exposes a read-only `discover(agent, scope, project_root)` operation and returns a `DiscoveryReport` containing discovered skills, checked roots, and non-fatal warnings.

Initial locations:

| Agent | User scope | Project scope |
|---|---|---|
| Claude Code | `~/.claude/skills` | `.claude/skills` |
| Codex | `~/.agents/skills` | `.agents/skills` |
| Gemini CLI | `~/.gemini/skills`, `~/.agents/skills` | `.gemini/skills`, `.agents/skills` |
| Cursor | `~/.cursor/skills`, `~/.agents/skills`, Claude/Codex compatibility paths | `.cursor/skills`, `.agents/skills`, Claude/Codex compatibility paths |
| OpenCode | `~/.config/opencode/skills`, Claude/Agent Skills compatibility paths | `.opencode/skills`, Claude/Agent Skills compatibility paths |

Discovery depth is bounded per adapter. OpenCode's root-level Markdown skill form is recognized in addition to directory-based `SKILL.md` manifests. Directory-level precedence and duplicate conflict resolution are not yet presented as a final effective-skill view; discovery currently reports the physical sources it finds.

## Planned layers

1. **CLI / Desktop UI** — user interaction, previews, confirmations, status.
2. **Application services** — discovery, import, validation, planning, install, backup, rollback.
3. **Core domain** — skill metadata, source references, agent identifiers, install plans, errors.
4. **Agent adapters** — resolve supported agent directories and agent-specific conventions.
5. **Filesystem boundary** — constrained reads and writes with path validation and atomic operations.

## Discovery safety boundary

- Discovery is read-only and never invokes a shell, interpreter, package manager, or agent runtime.
- Only regular manifest files are read; manifest size is capped at 64 KiB.
- Directory traversal is bounded by depth and a 5,000-entry per-root limit.
- Symlink entries are skipped; canonical manifest paths must remain under the canonical skills root.
- Front matter is read using a small plain-text scalar parser, not a general YAML deserializer.
- Skill body text and neighboring scripts are not executed or interpreted by discovery.

The current metadata parser supports simple single-line `name` and `description` values. Full YAML/front-matter compatibility, path race hardening, and comprehensive platform fixtures remain open work.

## Adapter contract

Each adapter should declare its agent identifier, supported scopes, skill directory resolution, and any format-specific validation. Adapters should produce plans; a centralized installation service performs guarded writes.

## Trust boundary

Imported skill content is data, not executable code. Parsing and scanning must not invoke shells, interpreters, package managers, or agent runtimes.
