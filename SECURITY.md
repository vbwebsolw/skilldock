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

## Reporting

Please do not publish exploitable vulnerability details in a public issue. Contact the repository maintainer through GitHub's private vulnerability reporting feature where available.
