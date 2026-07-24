Title: Rename every `od` surface to `odoc`
ID: S-0005
Status: landed
Date: 2026-07-24
Owner: Clay Gendron
Summary: Execute D-0007 — rename the prefix on every format and tool surface (`data-odoc`, `odoc-*` zone ids, `--odoc-*` tokens, `odoc-*` classes, `ODOC-R` rule ids), raise the §11 markup-ratio ceiling to 2×, re-measure Appendix A, and regenerate every byte-pinned artifact.
Decisions: D-0007 (which partially supersedes D-0001/D-0004/D-0005 spellings and the ratio ceiling); D-0011 (three spec clarifications riding this change: §3.2 strict selector wording, advisory-code namespace paragraph, depth cap as documented tool limit)

## Why

D-0007: `od` collides with coreutils `od(1)` and doesn't read as
"opendocs". Renaming is cheapest now — nothing is published externally
and only one spec (S-0002, review-pending) has landed code.

## Scope — what renames

1. **`spec/format-v0.1.md`** (in place, stays v0.1 per D-0007):
   - rule ids `OD-R001`..`OD-R016` → `ODOC-R001`..`ODOC-R016`
   - `data-od` → `data-odoc`; zone ids `od-*` → `odoc-*`;
     `--od-*` → `--odoc-*`; `od-` classes → `odoc-`
   - §11 markup-ratio ceiling 1.5 → 2 (and `MARKUP_RATIO_CEILING` in
     `opendocs-core::budget` with it — code follows spec, same change)
   - the three D-0011 clarifications: §3.2 strict selector wording,
     an advisory-code namespace paragraph in the rules section, and a
     non-normative note documenting the 256-level tool limit
   - Appendix A re-measured; all published numbers replaced with the
     re-measured values (every fixture grows by its renamed-token count)
2. **`spec/fixtures/`** — all 18 files + README prose; invalid fixture
   filenames (`od-r00N-*.html` → `odoc-r00N-*.html`)
3. **`crates/`** — zone-id and attribute constants, the OD-R rules
   table, findings `code` values, CLI messages/suggestions, golden
   files (regenerate via `UPDATE_GOLDEN=1`), budget test pins, all test
   assertions
4. **`fuzz/`** — `od.dict` (rename file to `odoc.dict`, update entries),
   `seeds/*.html`, README run lines
5. **Context docs that describe the current surface** — CLAUDE.md hard
   constraints, `context/README.md` if it names tokens
6. **NOT renamed**: historical documents (research memos, decision-record
   prose, archived specs, LOG.md lines, `open-questions.md` history) —
   they record what was true when written. The `opendocs` binary name
   (D-0007: `odoc` on PATH would collide with OCaml's odoc).

## Sequencing

- **After S-0002 archives** (renaming under its review would churn its
  goldens mid-review).
- **Before S-0004 authors corpus cases** (new conformance cases must be
  born with `odoc` spellings; S-0004's format design should assume them).

## Acceptance criteria

- `grep -rn 'data-od"' spec/ crates/ fuzz/` and
  `grep -rnE 'OD-R[0-9]{3}' spec/ crates/ fuzz/` return nothing;
  `grep -rn 'id="od-' spec/ crates/ fuzz/` returns nothing
  (define the full grep list in plan.md; context/ is checked file-by-file
  per the NOT-renamed rule)
- `cargo test --all-features` passes; goldens regenerated and reproducible
- Appendix A re-measured by `opendocs-core::budget` tests: every fixture's
  ratio ≤ 2, and the new web-article number (expected ≈1.508) is
  pinned and recorded in Appendix A with the old number noted
- The three valid fixtures still validate clean; the 15 invalid fixtures
  still each report exactly their own (renamed) rule
- Fuzz smoke run (`-max_total_time=60` per target) still crash-free with
  renamed seeds and dictionary
- D-0007 and D-0011 `Implemented-by:` filled at landing
