Title: Stable block edits and atomic saves
ID: S-0006
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Write web and doc files with one transaction shared by the editor and CLI.
Decisions: D-0001, D-0003, D-0005, D-0007, D-0009, D-0010

## Scope and acceptance

Create with a title and a minted heading. Insert text blocks, replace leaf
text, remove or move subtrees and apply registered tokens. Batch these
operations in order with a preflight against the initial tree. Pin all
seven verbs, R016, exact surrounding bytes, lock timeouts, failure
rollback, filters, warning escalation and unknown version refusal.
The pilot accepts plain text for inserts and edits, with no raw HTML.
See spec/mutations.md for the grammar.
