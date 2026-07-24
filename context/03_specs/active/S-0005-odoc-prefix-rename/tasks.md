# S-0005 tasks

Blocked until: S-0002 archives (see spec.md Sequencing).

- [ ] Build the rename inventory (grep list + counts per file class);
      paste it here
- [ ] Rename in `spec/format-v0.1.md`; raise §11 ceiling to 2×
      (+ `MARKUP_RATIO_CEILING` in budget.rs, same change)
- [ ] Rename `spec/fixtures/` contents + invalid fixture filenames
- [ ] Run suite; fix each failing surface in crates/ (constants, rule
      table, finding codes, CLI messages, tests)
- [ ] Re-pin budget tests from actual measurement; update Appendix A
      with new numbers (old numbers noted alongside)
- [ ] Regenerate goldens; verify reproducibility check
- [ ] Rename fuzz assets (`od.dict` → `odoc.dict`, seeds, README);
      60s smoke run per target
- [ ] Update CLAUDE.md hard-constraints wording + naming note
- [ ] Acceptance greps from spec.md all return clean
- [ ] Residue gate: fill D-0007 `Implemented-by:`, ledger close-out
