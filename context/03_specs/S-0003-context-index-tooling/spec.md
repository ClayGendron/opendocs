# S-0003. Context index generator and header lint

Title: Context index generator and header lint
ID: S-0003
Status: open
Date: 2026-07-24
Owner: Clay Gendron
Summary: Build the deferred context tooling — header-schema lint and INDEX.md generation for 01_research and 02_decision, plus ledger checks — so the "generated, never hand-edited" contract in context/README.md becomes real.
Decisions: —  (implements the documented context conventions; R1/R2/R8 of the maintaining-context-systems-at-scale memo)

## What

A single script, `scripts/context-tools.py` (Python 3, stdlib only),
with two subcommands:

1. `check` — validates every document in `context/01_research/` and
   `context/02_decision/` against its header schema (required fields,
   closed status enums, `Summary:` present, ID matches filename) and
   the cross-rules: every `Superseded-by:` target exists and
   back-links via `Supersedes:`; `Informed-by:`/`Decisions:` links
   resolve; `03_specs/LOG.md` lines match the ledger format. Nonzero
   exit with file/line diagnostics on any violation.
2. `index` — regenerates `context/01_research/INDEX.md` and
   `context/02_decision/INDEX.md` from headers (ID/date, title,
   status, owner, one-line summary; superseded records in their own
   section, struck through). Deterministic output; `--check` mode
   fails if the committed index differs from regenerated (CI
   fail-if-dirty).

Plus: `context/04_code/context-maintenance.md` documenting how to run
both, the quarterly true-up procedure (from context/README.md), and
the intent to wire `check` + `index --check` into CI when CI exists
(S-0002 creates it).

## Why

The context system's own research (R1/R2: PEP 0's build-validated
index) says generated-and-validated metadata is the one mechanic that
keeps a corpus coherent at the scale we expect. We documented the
contract; six memos and four decisions in, drift is already possible.
Cheapest moment to make it enforceable is now.

## Acceptance criteria

- `check` passes on the current corpus (after fixing anything it
  legitimately catches) and fails with precise diagnostics when a
  field is removed, a status is misspelled, or a supersession link is
  one-directional (test by mutation)
- `index` output is byte-stable across runs; `index --check` fails on
  a stale index
- INDEX.md files committed and current; context/README.md updated to
  drop the "planned tooling" caveats
- No dependencies beyond Python 3 stdlib

## Out of scope

CI wiring itself (lands with S-0002's CI); link-checking external
URLs (lychee, later); freshness scoring; spec-deletion residue gate
automation (needs specs to have landed first — revisit after S-0001/2
close).
