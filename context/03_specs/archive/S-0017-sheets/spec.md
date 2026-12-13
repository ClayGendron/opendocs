Title: Single-file workbooks
ID: S-0017
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Create and edit formula workbooks by tab and range, and read them offline.
Decisions: D-0001, D-0003, D-0014

## Scope and acceptance

Exercise CLI and MCP create, multi-tab edits, cross-tab formulas,
named ranges, range reads, data export and failed transactions. Require
deterministic JSON islands, escaped text, stable tab ids and a bounded
fallback. Check 10,000 rows, keyboard navigation, formulas and script-free
reading in the browser tests. Cover the desktop separately.
D-0014 is proposed. The explicit workbook marker and all associated operations can be removed without changing unmarked files.
