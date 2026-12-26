# SkillDock

**A universal, cross-platform AI skills manager.**

SkillDock is an open-source, local-first workspace for discovering, organizing, reviewing, and managing reusable skills across AI coding agents.

## Initial targets

- Claude Code
- OpenAI Codex
- Gemini CLI
- Cursor
- OpenCode

## Current implementation

The Rust core provides read-only discovery, manifest validation, and static inspection.

Discover skills in an agent's user directories:

```bash
cargo run -p skilldock-cli -- discover claude-code
```

Discover project skills (the project root must be explicit):

```bash
cargo run -p skilldock-cli -- discover cursor --scope project --project-root .
```

Validate and scan a local skill directory:

```bash
cargo run -p skilldock-cli -- inspect ./path/to/my-skill
```

The inspected directory must contain a `SKILL.md` file with YAML frontmatter containing `name` and `description`. Skill names are validated as 1–64 lowercase letters, digits, and single hyphens; descriptions are limited to 1,024 printable characters. Optional `license`, `compatibility`, and `allowed-tools` fields are accepted.

The static scanner inspects bounded UTF-8 text files and reports heuristic findings such as remote-download-to-shell pipelines, destructive deletion commands, dynamic execution primitives, process spawning, and credential references. Findings are advisory and may include false positives or miss novel threats; they are not a security certification.

Supported agent identifiers: `claude-code`, `codex`, `gemini-cli`, `cursor`, and `opencode`.

Discovery and inspection never execute skill scripts, invoke agent runtimes, install skills, or modify agent directories. Directory import/copy, archive extraction, installation, and agent precedence resolution are not implemented yet. The current project scan checks the supplied project root only; Codex ancestor traversal remains future work.

## Design principles

- **Local-first:** skill files remain on the user's machine.
- **Cross-platform:** Windows, macOS, and Linux.
- **Agent-aware:** adapters isolate each agent's skill layout and capabilities.
- **Security-first:** imported skill content is untrusted data. SkillDock must never execute imported scripts during discovery, preview, scanning, or installation.
- **Explicit changes:** show planned file operations and require confirmation before modifying agent directories.
- **Recoverable:** back up overwritten files and support rollback.

## Repository status

The Rust foundation, initial agent discovery, bounded manifest validation, and static text scanner are implemented. Archive import, installation, persistence, desktop UI, and comprehensive cross-platform fixture coverage remain future work. See [the roadmap](docs/ROADMAP.md).

## Workspace

- `crates/skilldock-core` — domain types, discovery, validation, and scanning.
- `apps/cli` — command-line entry point.
- `docs/` — architecture, security, and development notes.

## Development

Requires a current stable Rust toolchain.

```bash
cargo fmt --all -- --check
cargo test --workspace
cargo run -p skilldock-cli -- --help
```

## Security

Read [SECURITY.md](SECURITY.md) before contributing. Do not run scripts or commands contained in imported skills. Report vulnerabilities privately using the process in that file.

## Official integration references

- [Claude Code skills](https://code.claude.com/docs/en/skills)
- [OpenAI Agent Skills](https://developers.openai.com/api/docs/guides/tools-skills)
- [Gemini CLI Agent Skills](https://github.com/google-gemini/gemini-cli/blob/main/docs/cli/skills.md)
- [Cursor skills](https://cursor.com/changelog/2-4)
- [OpenCode skills](https://opencode.ai/docs/skills/)

## License

MIT. See [LICENSE](LICENSE).
