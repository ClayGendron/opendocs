# D-0009. Conformance corpus format: spliced fragments, exhaustive findings, closed-world manifest

ID: D-0009
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human
Summary: The conformance corpus replaces one-file-per-rule fixtures with dense cases asserting **exhaustive** expected-findings sets (set equality on `{code, line, col}` — html5lib's mechanism, where absence assertions and rule combinations are free). Cases live in **both** places the prior art proved: normative teaching examples embedded in `spec/format-v0.1.md` as extractable fenced blocks (CommonMark's mechanism), and a JSON sidecar corpus for the long tail, combinations, and hostile bytes. A case is either a **fragment spliced into one zone of a hash-pinned known-good skeleton** or, for the ~15 structural corruptions splicing cannot express, a **whole document**. The manifest becomes **closed-world for the version a file declares**: an unknown key under `"opendocs/0.1"` is a new rule violation (ODOC-R017); files declaring a newer version take a new `UNSUPPORTED_VERSION` advisory path instead, preserving §12's append-only reader contract.
Informed-by: ../01_research/2026-07-24-correctness-engineering-prior-art.md (html5lib exhaustive findings lists + corpus linter; CommonMark embedded examples; serde_json `deny_unknown_fields`); the S-0002 adversarial reviews (five open-world false negatives the fixture model structurally could not catch)
Supersedes:
Superseded-by:
Implemented-by: S-0004 (spec/corpus, embedded cases, corpus.rs and ODOC-R017). PR #1 (S-0006, S-0012). S-0019 (PR #1)

## Context

S-0002's two adversarial reviews found five false negatives with one
meta-cause: `spec/fixtures/invalid/` is one full HTML file per rule with
minimal corruption, so it cannot express rule combinations, absence
assertions ("exactly this fires and nothing else"), hostile input, or
density. The prior-art memo found the shipping defenses; S-0004 adopts
them, and this record fixes the corpus *format* — the part that becomes
a public contract if the corpus ever ships as the format's conformance
suite. Four owner calls decided 2026-07-24 with options and trade-offs
presented: placement (both), case shape (splice + full-document),
manifest semantics (closed-world rule, error), file format (JSON with a
base64 hatch).

One constraint has no prior art to copy: html5lib's cases are pure
fragments because its tokenizer rules are local, but most ODOC rules
are document-global (zone order, hash pins, ID uniqueness across the
file) — a violation only exists inside a whole document. The splice
mechanism below is the answer, and its named risk (a skeleton edit
silently rotting expected-findings lists) gets a structural guard, not
a convention.

## Decisions

### 1. Findings semantics: exhaustive, compared as sets

Every case carries the **complete** list of expected findings as
`{rule, line, col}`; the runner compares by set equality against what
`validate` produces on the composed document.

- `findings: []` is a validity assertion.
- Two entries on one input is a combination case.
- "Nothing else fires" needs no machinery — it falls out of equality.
- Positions are absolute in the composed document (html5lib pins
  absolutes too). Line churn from skeleton edits is made *loud*, not
  prevented — see the hash pin in §3.

### 2. Two case kinds: splice and document

A **splice case** names a skeleton and one zone; its `content` replaces
the zone element's inner content (the bytes between the open tag's `>`
and its end tag's `<`), exactly, so composition is byte-deterministic
and line/col positions are reproducible. Zones are addressed by their
§3 names: `runtime | theme | manifest | agent-prompt | content`.

A **document case** carries a complete file. It exists for structural
corruption a splice cannot express: zone order, missing or duplicated
zones, zones in `<body>`, shell violations. Expected population: ~15
cases; everything else splices.

### 3. Skeletons: the three valid fixtures, hash-pinned

The skeleton set is `web-minimal`, `web-article`, `doc-minimal` —
referenced by basename, resolved to `spec/fixtures/`. The corpus ships
`spec/corpus/skeletons.json` recording each skeleton's SHA-256; the
corpus linter asserts (a) the on-disk skeleton matches its recorded
hash and (b) the unspliced skeleton validates to **zero findings**.

Editing a skeleton is therefore an explicit act — update the pin,
re-run the corpus, fix the churn knowingly — the same pattern that
caught S-0005's stub-runtime rename via `data-odoc-hash`. Silent rot
is converted into a loud, gated change. The linter lands **before**
mass case authoring (S-0004 plan constraint).

### 4. Sidecar format: JSON, one input variant, minted ids

Sidecar cases live in `spec/corpus/*.json` (html5lib-style, an array of
case objects per themed file). Each case:

```json
{ "id": "k3x9m2",
  "desc": "unknown manifest type value",
  "skeleton": "web-minimal",
  "splice": { "zone": "manifest",
    "content": "{\"format\":\"opendocs/0.1\",\"type\":\"pdf\"}" },
  "findings": [ {"rule": "ODOC-R005", "line": 9, "col": 3} ] }
```

- Exactly one input variant per case: `splice.content` (string),
  `document` (string), or `document_base64` (bytes). JSON cannot hold
  invalid UTF-8 and our inputs are bytes, so the base64 hatch exists
  from day one — html5lib never solved this (its inputs are code
  points).
- `id` is a minted 6-char base-36 string, unique across the whole
  corpus (sidecar + embedded), stable forever — D-0005's scheme.
  CommonMark's sequential example numbers churn on every insertion;
  ours must not.
- Generated sweeps (ID charset, quoting, escaping — the html5lib
  `namedEntities` pattern) live under `spec/corpus/generated/` with
  their generators checked in under `spec/corpus/generators/`; the
  linter treats generated files identically.
- `serde_json` is already an `opendocs-core` dependency; the runner
  costs zero new ones.

### 5. Embedded examples: fenced blocks in the spec, extracted

Normative teaching examples embed in `spec/format-v0.1.md` as fenced
code blocks the corpus runner extracts (CommonMark's ~40-line scanner
pattern; failures cite the fence's spec line number). Format — info
string carries id and kind, a line holding only `.` separates input
from findings, one finding per line:

    ```odoc-case k3x9m2 splice web-minimal manifest
    {"format":"opendocs/0.1","type":"pdf"}
    .
    ODOC-R005 9:3
    ```

Document cases use `odoc-case <id> document`. An empty findings
section asserts validity. Embedded cases are UTF-8 by construction —
hostile bytes stay in the sidecar. The example *is* the prose: spec
and suite cannot drift. Target: each ODOC rule's spec section carries
at least one embedded example; density lives in the sidecar.

### 6. Manifest closed world: ODOC-R017 + UNSUPPORTED_VERSION

**ODOC-R017 (new rule, error):** in a file declaring
`"format": "opendocs/0.1"`, every manifest key MUST be one §5 defines,
at every level of the schema (top level, `page.*`, and the reserved
`{}` values in `styles`). An unknown key is a violation — §5 already
says writers MUST NOT emit undefined keys; this rule makes `validate`
enforce it. Implementation is serde_json's `deny_unknown_fields`
posture in `manifest::schema_errors`, which today deliberately skips
unknown keys.

**Forward compatibility survives via the `format` field.** A file
declaring a *different* version (e.g. `opendocs/0.2`) gets the new
unprefixed advisory `UNSUPPORTED_VERSION` (the exact analog of
`UNSUPPORTED_TYPE` for slide/sheet — D-0011's advisory namespace), and
ODOC-R017 plus §5 detail checks are suppressed for it: a v0.1 tool
cannot know v0.2's key table. This is §12's append-only reader
contract, kept: readers ignore unknown keys **in files declaring newer
versions**; a file that claims v0.1 and carries undefined keys was
written by a broken writer, and a typo'd key (`pages` for `page`) no
longer validates clean while silently doing nothing.

Spec edits executed by S-0004: R017 row in the §8 rule table; §5's
"Readers MUST ignore unknown keys" sentence rewritten to scope to
newer-declared versions (its cross-reference also fixed — it cites
§11, the budgets section; the contract lives in §12);
`UNSUPPORTED_VERSION` added to §8's advisory-namespace paragraph.

### 7. Linter, runner, and coverage contracts

The corpus linter (CI-gating) asserts: case files parse against the
case schema; exactly one input variant per case; ids unique across
sidecar and embedded cases; skeleton hashes match `skeletons.json`;
unspliced skeletons validate to zero findings; every cited rule id
exists in the spec's rule table. The rule-coverage meta-test asserts
every ODOC rule the spec declares is cited by ≥1 invalid case. The
runner's failure output names the case id, its description, expected
vs actual finding sets, and (embedded cases) the spec line; on
failure it dumps the composed document (lol-html's drop-guard
pattern), so splice indirection costs nothing at debug time.

### 8. Fixture migration

The three valid fixtures stay where they are and take on skeleton duty.
The 15 `invalid/` fixtures convert to corpus cases and retire, except a
small anchor set (roughly one error and one warning case) kept solely
as CLI golden inputs — the goldens test envelope *presentation*, the
corpus tests conformance *semantics*, and the two surfaces should not
share a fixture model again. The retired fixtures' "exactly one rule
fires" assertions are strictly subsumed: every converted case asserts
an exhaustive set.

## Options considered and rejected

- **Full documents only** (no splice): simplest runner, but ~2 KB of
  95%-identical boilerplate per case kills the density that makes
  exhaustive corpora work (html5lib nets ~148 bytes/case), review
  degrades to spotting one corruption in 60 lines, and skeleton-level
  fixes multiply across every case.
- **Richer splice ops** (zone move/duplicate/delete directives): a
  second grammar to specify, implement, and lint, replacing only the
  ~15 structural cases the document kind handles by just writing the
  file out.
- **Advisory-only or silent unknown manifest keys**: "the validator
  checked what it could name and allowed the rest" is the exact defect
  class the corpus exists to close.
- **TOML sidecar**: nicer multi-line strings, but a new dependency,
  the same binary-bytes problem, and a break from the format's own
  JSON-island idiom. **Directory-per-case**: raw bytes need no
  escaping, but hundreds of two-file folders forfeit density in git
  and review.

## Consequences

- S-0004 implements: linter first, then runner + extraction scanner,
  then the five S-0002-review regression cases, then migration; the
  corpus becomes the format's conformance surface and the seed of a
  public suite for other implementations.
- `opendocs-core` gains ODOC-R017 (closed-world manifest under the
  declared version) and the `UNSUPPORTED_VERSION` advisory; `validate`
  findings gain a corpus that can assert their absence.
- `spec/format-v0.1.md` becomes load-bearing test source (embedded
  examples); a malformed example breaks the build, CommonMark-style.
- The §5/§12 cross-reference fix and §8 additions ride S-0004's spec
  edit, like D-0011's rode S-0005's.
