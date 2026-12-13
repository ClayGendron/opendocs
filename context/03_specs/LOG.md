# Spec ledger

Append-only. One line per spec, ever. See README.md for the format and
the residue gate that must run before a spec folder is archived.

```
S-NNNN | title | opened YYYY-MM-DD | landed/abandoned YYYY-MM-DD | landing PR/commit | residue → D-NNNN / memo / none
```

<!-- ledger begins -->
S-0001 | Format spec v0.1 and reference fixtures | opened 2026-07-24 | landed 2026-07-24 | affb6c8 | residue → D-0005 (ID scheme); measurements in spec/format-v0.1.md Appendix A (markup ratio 1.48 — near the 1.5 ceiling)
S-0002 | CLI skeleton with read-only verbs | opened 2026-07-24 | landed 2026-07-24 | a6da6ea | residue → D-0008; D-0010 (proposed); memo 2026-07-24-two-pass-adversarial-review; spec-amendment candidates parked in open-questions.md
S-0003 | Context index generator and header lint | opened 2026-07-24 | — | — | —
S-0004 | Executable conformance corpus for the format spec | opened 2026-07-24 | landed 2026-12-13 | PR #1 (9c0b592, bc2520f, fb12e3a) | residue → D-0009, §5/§8, corpus and review questions in open-questions.md
S-0005 | Rename every od surface to odoc | opened 2026-07-24 | landed 2026-07-24 | 925d6b1 | residue → measurements in spec Appendix A (S-0005 block; ratio 1.48→1.51 vs 2× ceiling); D-0007/D-0011 Implemented-by filled; no new records
S-0006 | Stable block edits and atomic saves | opened 2026-12-13 | landed 2026-12-13 | PR #1 (f41afab, 0db4165, a0438cf) | residue → D-0003, spec/mutations.md and implementation results
S-0007 | One tool over stdio | opened 2026-12-13 | landed 2026-12-13 | PR #1 (272acd8, 173cca8) | residue → D-0003, D-0008 and implementation results
S-0008 | Pinned pages and cross-engine breaks | opened 2026-12-13 | landed 2026-12-13 | PR #1 (56ca7dc, 173cca8, 41d0b0a) | residue → D-0002, proposed D-0012, §11 and Appendix A, implementation results
S-0009 | Browser capture and the delivery gate | opened 2026-12-13 | landed 2026-12-13 | PR #1 (227d22c, 26ab640, 173cca8) | residue → D-0003, delivery checks and implementation results
S-0010 | Desktop editor v0.1 | opened 2026-12-13 | landed 2026-12-13 | PR #1 (6dc13e2, 41d0b0a, a0438cf) | residue → RSCode study, proposed D-0012 and implementation results
S-0011 | Measure a paired editing workload | opened 2026-12-13 | landed 2026-12-13 | PR #1 (902af29, 41d0b0a) | residue → D-0004 and 2026-12-13-paired-edit-cost
S-0012 | Demonstrate the first report and build release binaries | opened 2026-12-13 | landed 2026-12-13 | PR #1 (37c2697, 265c1b0) | residue → 2026-12-13-first-run and implementation results
S-0013 | Explain the format and workflows with a complete documentation site | opened 2026-12-13 | landed 2026-12-13 | PR #1 (22bca02, 41d0b0a) | residue → 2026-12-13-documentation and implementation results
S-0014 | Enforce the owner’s five megabyte installer budget | opened 2026-12-13 | landed 2026-12-13 | PR #1 (5da4cf1) | residue → D-0013 and interactive-results memo
S-0015 | Agent image exchange | opened 2026-12-13 | landed 2026-12-13 | PR #1 (eb43a75) | residue → D-0013 and interactive-results memo
S-0016 | Single-file presentations | opened 2026-12-13 | landed 2026-12-13 | PR #1 (2101e54, 991daae, 4d6227d) | residue → D-0014 and interactive-results memo
S-0017 | Single-file workbooks | opened 2026-12-13 | landed 2026-12-13 | PR #1 (340d787, 991daae, 4d6227d) | residue → D-0014, grid-window and interactive-results memos
S-0018 | Slide and sheet desktop editing | opened 2026-12-13 | landed 2026-12-13 | PR #1 (7019ee5, 991daae, 4d6227d) | residue → D-0014 and interactive-desktop memo
S-0019 | External validator smoke suite | opened 2026-12-13 | landed 2026-12-13 | PR #1 (9f4110c, 991daae, 4d6227d) | residue → D-0015 and external-runner memo
S-0020 | Test a native Rust window against opendocs-core | opened 2026-12-13 | landed 2026-12-13 | PR #1 (c062353, e924c73, f769ed8) | residue → D-0016 and 2026-12-13-gpui-results memo
