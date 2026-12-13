# D-0010. The read and edit engines share one DOM-free byte scanner

ID: D-0010
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human (accepted 2026-07-24; implemented in S-0002 after the
scraper pivot — this record promotes the plan-note to a decision)
Summary: opendocs tools never take an HTML-library dependency in the read path: `opendocs-core::scan` is a purpose-built byte-level scanner that preserves source shape exactly, because DOM parsers structurally cannot validate what the format's authoring constraints forbid; lol_html remains the planned write engine, and both engines lean on the same constraints.
Informed-by: ../03_specs/active/S-0002-cli-skeleton-read-verbs/plan.md at landing (the pivot record); ../01_research/2026-07-24-lol-html-capabilities.md
Supersedes:
Superseded-by:
Implemented-by: crates/opendocs-core/src/scan.rs (S-0002). PR #1 (S-0006).

## Context

The original plan split reads (scraper/html5ever DOM) from writes
(lol_html streaming). Implementation proved the read half wrong:
html5ever *normalizes away* exactly what three rules exist to detect —
implied closes (OD-R010), single-quoted attributes (OD-R011), and void
self-closing slashes (OD-R014) vanish before a validator built on it
could see them. A conformance validator for a source-shape-strict
format cannot be built on a parser whose job is to repair source shape.

## Decision

`opendocs-core::scan` — a byte-level tokenizer that keeps spans, quote
styles, and entity spellings exactly as written — is the single
foundation for every read-path verb (outline, read, validate) and for
any future tool that must *see* the file as authored. It is possible
precisely because D-0001's authoring constraints make strict scanning
tractable; this is the concrete proof that format and engine are
co-designed. lol_html stays the write engine (D-0001/D-0003 plans
unchanged); whether mutations verify against `scan` after rewriting is
S-000N (mutation spec) territory.

## Consequences

- No html5ever/scraper dependency, ever, in the read path; the
  dependency tree stays small and the scanner stays co-evolved with
  the spec.
- The scanner is security-relevant surface: it is fuzzed (fuzz/) and
  its recursion is bounded at parse time (MAX_NESTING_DEPTH).
- Cost accepted: we maintain our own tokenizer instead of borrowing a
  battle-tested one — mitigated by the format's strictness (the
  grammar it must accept is far smaller than HTML) and the fuzz/corpus
  defenses adopted from the correctness-engineering memo.
