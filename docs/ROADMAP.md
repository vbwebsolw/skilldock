# Roadmap

## Foundation
- [x] Rust workspace and core domain types
- [x] CLI diagnostic shell
- [x] Security and architecture boundaries
- [x] CI verification on Windows, macOS, and Linux (Milestone 2 CI)

## Milestone 2 — Agent discovery
- [x] Verify initial official skill locations and formats for each supported agent
- [x] Implement initial read-only discovery engine and CLI command
- [x] Add bounded traversal, manifest-size limits, and symlink skipping
- [ ] Expand fixture-based tests for all agents and operating systems
- [ ] Complete path precedence, duplicate reporting, and ancestor traversal

## Milestone 3 — Import and validation (in progress)
- [x] Bounded YAML frontmatter parsing and required-field validation
- [x] Validate skill name and description constraints
- [x] Read-only local directory inspection pipeline
- [x] Static heuristic scanner for suspicious commands and credential references
- [x] Bounded text-file scanning; skip symlinks and binary files
- [ ] Directory import/copy workflow with source provenance
- [ ] Archive import with entry-count, expanded-size, nesting, and compression-ratio limits
- [ ] Archive traversal and symlink defenses with adversarial fixtures
- [ ] Broader metadata compatibility fixtures and false-positive tuning

## Milestone 4 — Safe installation
- [ ] Dry-run plans and human-readable diffs
- [ ] Explicit confirmation
- [ ] Atomic writes, backups, rollback
- [ ] Destination path containment and race-resistant filesystem operations

## Milestone 5 — Persistence and audit
- [ ] Local metadata database
- [ ] Audit log
- [ ] Scan history and finding review workflow

## Milestone 6 — Desktop application
- [ ] Tauri desktop shell
- [ ] Skill library, agent detection, install preview
- [ ] Accessibility and cross-platform packaging

Milestones are goals, not claims that these features are already implemented.
