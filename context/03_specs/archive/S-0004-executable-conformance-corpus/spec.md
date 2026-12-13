Title: Executable conformance corpus for the format spec
ID: S-0004
Status: landed
Date: 2026-07-24
Owner: Clay Gendron
Summary: Replace the one-file-per-rule fixture model with a dense conformance corpus — fragment cases spliced into known-good skeletons, each asserting an exhaustive expected-findings set — extracted from or linked to `spec/format-v0.1.md` so spec and tests cannot drift, with a corpus linter and a rule-coverage meta-test.
Decisions: D-0009 (corpus format — to be drafted as this spec's first task, citing ../../01_research/2026-07-24-correctness-engineering-prior-art.md)

## Why

The S-0002 adversarial reviews found five open-world false negatives the
fixture suite structurally could not catch: `spec/fixtures/invalid/` is
one full HTML file per rule with minimal corruption, so it cannot
express rule combinations, absence assertions ("exactly this fires and
nothing else"), hostile input, or density. The prior-art memo
(2026-07-24-correctness-engineering-prior-art.md) found the defenses in
shipping projects:

- **html5lib-tests**: exhaustive expected-`{code, line, col}` lists make
  absence assertions and combinations fall out of set-equality for free,
  at ~150–300 bytes per case (6,806 tokenizer cases); the long tail is
  generated, not hand-written; the corpus ships a linter for itself.
- **CommonMark**: examples embedded in the spec, extracted by a ~40-line
  scanner; failures cite spec line numbers; the example *is* the prose,
  so there is no fixture directory to drift.

## Scope

1. **D-0009 (draft → owner accepts before implementation)**: the corpus
   format. Must decide at least:
   - case shape: fragment + zone-targeted splice into a declared
     skeleton (opendocs rules are document-global, so pure fragments
     can't work — the template mechanism is the design's riskiest part
     and has no prior art to copy)
   - findings semantics: **exhaustive set** — `findings: []` is a
     validity assertion; two entries on one input is a combination case
   - where cases live: embedded in `spec/format-v0.1.md` example blocks,
     a sidecar corpus directory, or both (the memo leans: embedded for
     normative examples, sidecar for the generated long tail and
     hostile-byte cases needing base64 escape hatches)
   - manifest closed-world semantics (unknown manifest key = finding?)
     — surfaced by the memo via serde_json's `deny_unknown_fields`; it
     changes what findings exist, so it belongs to this decision
2. **Corpus runner** in `opendocs-core/tests/`: set-equality on
   `{code, line, col}`, failure output citing the case description and
   (for embedded cases) spec line numbers
3. **Corpus linter**: validates corpus files against the format;
   runs the real validator over each unspliced skeleton and asserts
   zero findings (the anti-rot guard for the splice mechanism)
4. **Rule-coverage meta-test**: every rule id the spec declares is cited
   by ≥1 invalid case; every case's rule ids exist in the spec
5. **Migration**: the 18 existing fixtures become corpus cases or stay
   as end-to-end anchors (memo recommends keeping the 3 valid documents
   as anchors); either way the "exactly one rule per fixture" test's
   coverage must not shrink

## Out of scope

- Markdown-projection hardening (GFM corpus + ratchet — memo item 5;
  parked in open-questions.md until spec'd)
- Fuzzing (landed with S-0002's fold-in)

## Sequencing

**After S-0005 lands**: new cases must be born with `odoc` spellings
(D-0007); authoring hundreds of cases in `od` spelling and renaming
them next would be self-inflicted churn.

## Acceptance criteria

- D-0009 accepted by owner before any corpus file is authored
- The five S-0002 review false negatives (zones in body, rogue script,
  `@import` masking, `#od-contentious`-class selector smuggling, deep
  `@media`) each exist as corpus cases and fail against the pre-review
  validator's behavior (i.e., the corpus would have caught them)
- Rule-coverage meta-test green; corpus linter green and wired into CI
- Runner failures name the case and its expected-vs-actual finding sets
- No reduction in what the retired fixture tests asserted
