# Security Policy

## Scope

SkillDock manages skill packages for AI coding agents. Skill files may contain instructions, links, metadata, and scripts. Treat all imported content as untrusted, regardless of source.

## Non-negotiable safeguards

1. Never execute scripts, shell commands, hooks, or binaries included in an imported skill during import, preview, scanning, or installation.
2. Resolve and validate paths before writing. Reject absolute paths, parent traversal, and paths escaping the selected destination.
3. Detect and safely handle symbolic links; do not follow links outside an approved root.
4. Preview every planned create, replace, and delete operation.
5. Require explicit user confirmation before filesystem modifications.
6. Back up replaced files and provide rollback.
7. Limit archive entry count, expanded size, nesting, and compression ratio.
8. Parse metadata as data; never evaluate embedded expressions.
9. Keep logs free of secrets and environment-variable values.
10. Apply least-privilege filesystem permissions.

## Current scanner behavior

The current scanner is a bounded, static heuristic tool. It does not execute files or invoke external programs. It checks selected text formats for a limited set of suspicious patterns and reports line-numbered findings. A clean scan does not establish that a skill is safe; findings can be false positives or false negatives. Review skill content and its source before use.

Current inspection limits: 2,000 files, 256 KiB per file, 10 MiB total text, and 16 KiB YAML frontmatter (within a 64 KiB manifest cap). Symbolic links and non-UTF-8/binary files are skipped. Archive extraction and filesystem installation are not yet implemented.

## Reporting

Please do not publish exploitable vulnerability details in a public issue. Contact the repository maintainer through GitHub's private vulnerability reporting feature where available.
