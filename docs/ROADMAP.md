# Roadmap

## Foundation (current)
- [x] Rust workspace and core domain types
- [x] CLI diagnostic shell
- [x] Security and architecture boundaries
- [ ] CI verification on Windows, macOS, and Linux

## Milestone 2 — Agent discovery
- [ ] Verify current official skill locations and formats for each supported agent
- [ ] Implement read-only discovery adapters
- [ ] Add fixture-based tests for all operating systems

## Milestone 3 — Import and validation
- [ ] Directory and archive import
- [ ] Metadata parsing and validation
- [ ] Archive bomb, traversal, and symlink defenses

## Milestone 4 — Safe installation
- [ ] Dry-run plans and human-readable diffs
- [ ] Explicit confirmation
- [ ] Atomic writes, backups, rollback

## Milestone 5 — Security scanner and persistence
- [ ] Static checks for suspicious instructions and risky file patterns
- [ ] Local metadata database
- [ ] Audit log

## Milestone 6 — Desktop application
- [ ] Tauri desktop shell
- [ ] Skill library, agent detection, install preview
- [ ] Accessibility and cross-platform packaging

Milestones are goals, not claims that these features are already implemented.
