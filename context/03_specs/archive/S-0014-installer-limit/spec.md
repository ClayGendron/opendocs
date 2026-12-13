Title: Enforce the owner’s five megabyte installer budget
ID: S-0014
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Test each native installer against a decimal 5 MB ceiling.
Decisions: D-0013

## Scope and acceptance

The native matrix must locate an installer and check every matching file before upload. Pass at 5,000,000 bytes and fail above it.
D-0013 is proposed. The owner selected this limit. Reversion changes only the CI threshold.
