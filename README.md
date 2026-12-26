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

The Rust core includes an initial read-only discovery engine for user and project skill directories, with a CLI command:

```bash
# Discover skills in the current user's agent directories
cargo run -p skilldock-cli -- discover claude-code

# Discover project skills (the project root must be explicit)
cargo run -p skilldock-cli -- discover cursor --scope project --project-root .
```

Supported identifiers: `claude-code`, `codex`, `gemini-cli`, `cursor`, and `opencode`.

Discovery reads bounded `SKILL.md` manifest metadata only. It does not execute scripts, invoke agent runtimes, install skills, or modify agent directories. The initial front-matter reader handles simple single-line `name` and `description` values; full format validation is a later milestone. The current project scan checks the supplied project root only; Codex ancestor traversal and agent precedence resolution remain future work.

## Design principles

- **Local-first:** skill files remain on the user's machine.
- **Cross-platform:** Windows, macOS, and Linux.
- **Agent-aware:** adapters isolate each agent's skill layout and capabilities.
- **Security-first:** imported skill content is untrusted data. SkillDock must never execute imported scripts during discovery, preview, scanning, or installation.
- **Explicit changes:** show planned file operations and require confirmation before modifying agent directories.
- **Recoverable:** back up overwritten files and support rollback.

## Repository status

The initial foundation and first read-only discovery implementation are published. Importers, complete metadata validation, the installation engine, static security scanner, persistence layer, desktop application, and verified cross-platform CI are not yet complete. See [the roadmap](docs/ROADMAP.md).

## Workspace

- `crates/skilldock-core` — shared domain types and discovery engine.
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
