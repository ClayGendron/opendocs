# S-0005 tasks

- [x] Build the rename inventory (token counts at pre-rename HEAD,
      across spec/ crates/ fuzz/ CLAUDE.md tracked files):
      `data-od` 505 · `OD-R` 205 · `--od-` 156 · `od-content` 102 ·
      `od-manifest` 47 · `od-theme` 28 · `od-note` 28 · `od-runtime` 26 ·
      `od-agent-prompt` 24 · `od-lead` 17 · plus 15 fixture filenames,
      `od.dict`, and `is_od_class_compound`
- [x] Rename in `spec/format-v0.1.md`; §11 ceiling → 2 (+
      `MARKUP_RATIO_CEILING` = 2.0 in budget.rs, same change)
- [x] D-0011 clarifications in the spec: §3.2 strict first-compound
      wording; §8 diagnostic-namespaces paragraph; §6 non-normative
      256-level tool-limit note
- [x] Rename `spec/fixtures/` contents + 15 invalid fixture filenames
      (`od-r0NN` → `odoc-r0NN`)
- [x] Fix each failing surface in crates/ — the suite enumerated them:
      budget pins, golden names, and the one real find: **the stub
      runtime's pinned hash** (the rename changed the runtime body's
      bytes, so `data-odoc-hash` was recomputed in doc-minimal and
      odoc-r003; odoc-r004 keeps its deliberately-wrong hash)
- [x] Re-pin budget tests from actual measurement; Appendix A gains an
      S-0005 verification block (2,310/1.35 · 8,854/1.51 · 3,591/1.22
      against the 2× ceiling); the S-0001 block stays as history
- [x] Regenerate goldens (22 files; stale `validate-od-r*` removed);
      double-regeneration reproducibility check clean
- [x] Rename fuzz assets (`od.dict` → `odoc.dict`, seeds, README);
      60s smoke run per target: 1.65M / 268k / 312k execs, no crashes
- [x] Update CLAUDE.md hard-constraints wording + naming note
- [x] Acceptance greps clean (`data-od"`, `OD-R[0-9]{3}`, `id="od-`
      all zero across spec/ crates/ fuzz/)
- [x] Residue gate (2026-07-24): D-0007 + D-0011 `Implemented-by:`
      filled; measurements flowed to spec Appendix A; ledger closed
