# S-0004 plan

Executed 2026-07-24, in D-0009's order: guard rails before mass
authoring.

1. **D-0009 first** — all four format calls collected from the owner
   before any file existed; the record also fixed five supporting
   details (hash-pinned skeletons, absolute positions, embedded fence
   syntax, UNSUPPORTED_VERSION, anchor-set migration).
2. **Core rule before corpus** — ODOC-R017/UNSUPPORTED_VERSION landed
   with unit + regression tests while the fixture suite still existed,
   so the corpus was authored against a complete rule table.
3. **Linter before cases** — `skeletons.json` pins + the
   unspliced-skeleton zero-findings check existed before case
   authoring, per the known splice-rot risk.
4. **Cases pinned from reviewed output** — a scratch composer
   (`author_corpus.py`, session scratchpad) built each composition
   exactly as the Rust runner does, ran the real validator, and the
   findings were human-reviewed against each corruption before
   pinning. The Rust runner's first pass over the generated corpus
   was green — composer parity confirmed.
5. **Retirement last** — fixtures retired only after the coverage
   meta-test proved the corpus cites every document-state rule.

Constraints honored from the original plan sketch:

- Splice-rot guard built before mass authoring (skeleton hash pins +
  zero-findings lint).
- Hostile bytes representable from day one (`document_base64`; the
  runner maps invalid UTF-8 to a synthesized ODOC-R001 at 1:1).
- Case ids are minted 6-char base-36, not sequential.
- Generated-sweep layout reserved (`spec/corpus/generated/` +
  `generators/`), none authored yet — the long tail is future work,
  the format supports it.

Deliberate scope note: content-splice cases carry the skeleton's
original paragraph as ballast so the markup-ratio BUDGET warning stays
out of their findings sets — cases assert their corruption, not the
budget formula, which D-0007 showed can legitimately change.
