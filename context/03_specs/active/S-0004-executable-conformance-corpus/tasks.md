# S-0004 tasks

Blocked until: ~~S-0005 lands~~ (landed 2026-07-24).

- [x] Draft D-0009 (corpus format) per spec.md scope item 1; owner
      accepts before proceeding — accepted 2026-07-24 (four owner calls
      via structured Q&A: both placements, splice + full-document,
      ODOC-R017 as error + UNSUPPORTED_VERSION advisory, JSON with
      base64 hatch)
- [x] Corpus linter (incl. unspliced-skeleton validation and the
      SHA-256 skeleton pins in `spec/corpus/skeletons.json`)
- [x] Corpus runner with set-equality findings comparison (dumps the
      composed document on failure) + embedded `odoc-case` scanner
      over `spec/format-v0.1.md`
- [x] Rule-coverage meta-test (op rule ODOC-R016 exempt)
- [x] Author the five S-0002-review regression cases (zones-in-body,
      rogue script, @import masking, `#odoc-contentious`, deep @media)
- [x] Migrate/retire existing fixtures per D-0009's call: 34 corpus
      cases across shell/manifest/theme/content; 10 fixtures retired;
      5 kept as CLI presentation anchors + new warning anchor
      (`odoc-warn-unsupported-type.html`); valid fixtures now double
      as skeletons
- [x] ODOC-R017 + UNSUPPORTED_VERSION implemented in `opendocs-core`
      (rode this spec per D-0009 §6, incl. spec §5/§8 edits and the
      §11→§12 cross-reference fix)
- [x] Wire linter + runner into CI — they are `cargo test` tests;
      CI's `cargo test --all-features` runs them
- [x] Five-lens code review of the implementation commit (9c0b592) —
      see review-2026-07-24.md; 0 critical/major survived verification;
      mechanical gaps closed same day (mfk1l2 split + 5 new corpus
      cases, R017 gate narrowed to literal v0.1 declaration,
      `validate::ADVISORIES`, §8↔RULES parity meta-test, generated/
      recursion, README/§5 fixes, line-col memo, exit-0 assertion);
      owner questions lodged in ../../open-questions.md
- [ ] Residue gate + ledger close-out
