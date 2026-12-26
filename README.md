# SkillDock

**A universal, cross-platform AI skills manager.**

SkillDock is an open-source, local-first workspace for discovering, organizing, reviewing, and managing reusable skills across AI coding agents.

## Initial targets

- Claude Code
- OpenAI Codex
- Gemini CLI
- Cursor
- OpenCode

## Design principles

- **Local-first:** skill files remain on the user's machine.
- **Cross-platform:** Windows, macOS, and Linux.
- **Agent-aware:** adapters isolate each agent's skill layout and capabilities.
- **Security-first:** imported skill content is untrusted data. SkillDock must never execute imported scripts during discovery, preview, scanning, or installation.
- **Explicit changes:** show planned file operations and require confirmation before modifying agent directories.
- **Recoverable:** back up overwritten files and support rollback.

## Repository status

This repository is the initial foundation. Agent integrations, importers, the installation engine, static security scanner, persistence layer, and desktop application are planned milestones and are not yet implemented.

## Workspace

- `crates/skilldock-core` — shared domain types and adapter contracts.
- `apps/cli` — command-line entry point.
- `docs/` — architecture, security, and development notes.

## Development

Requires a current stable Rust toolchain.

```bash
cargo test --workspace
cargo run -p skilldock-cli -- --help
```

## Security

Read [SECURITY.md](SECURITY.md) before contributing. Do not run scripts or commands contained in imported skills. Report vulnerabilities privately using the process in that file.

## License

MIT. See [LICENSE](LICENSE).
