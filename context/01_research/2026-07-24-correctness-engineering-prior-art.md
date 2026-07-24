# Correctness engineering: how mature parsers avoid the defect classes the S-0002 reviews found

Title: Correctness-engineering prior art — executable specs, conformance corpora, fuzzing, and round-trip discipline
Status: complete
Date: 2026-07-24
Owner: five research agents in parallel (for Clay Gendron); synthesis by the session agent
Summary: The ten defects from S-0002's two adversarial reviews reduce to three classes (open-world validation, unbounded recursion, lossy grammar-to-grammar transform) plus one meta-cause (a one-file-per-rule conformance suite doing duty as a test suite). Every class has a standard defense in shipping projects: a carried recursion budget on the one struct all parsing flows through (serde_json), 3-line fuzz targets seeded from the existing fixtures and compile-checked in CI (lol-html, serde_json), exhaustive expected-findings lists that make absence assertions free (html5lib-tests), examples embedded in the normative spec and extracted into the test suite (CommonMark), and a vendored-corpus pass-count ratchet (pulldown-cmark-to-cmark). Notably, **none of the five repos uses property-based testing** — the observed industry stack is deterministic corpora + randomized chunking + fuzzing, not proptest.

Sources studied (all read-only; clones under `../00_prior_art/`):

| Clone | Commit | License | Caveat |
|---|---|---|---|
| `commonmark-spec` | `3da939428d80f146f270cd1765e4ba462e96bb1b` (spec 0.31.2) | CC-BY-SA 4.0 (spec.txt, DTD) | — |
| `html5lib-tests` | `224991ec10db04f056a89eed8b0bd8695fd2950e` | MIT | HEAD is the commit that **deleted** `tree-construction/` (moved to WPT); tree-construction facts verified against parent `9329e64…` over the network. Pin a pre-deletion commit if that half matters. |
| `pulldown-cmark-to-cmark` | `d04ad95564f332d3953325a74282f17f47988be9` (v22.0.0) | Apache-2.0 | Agent compiled it as a path dep from scratchpad and probed it empirically |
| `serde_json` | `de8500740cdcabffb9734f503e4889def823cf10` | MIT OR Apache-2.0 | — |
| `lol-html` (already cloned) | `02f139c4437b2da666a50d32e11d9158cbe0a393` | BSD-3-Clause | `tests/data/html5lib-tests` submodule empty in our shallow clone |

License note: everything below adopts *patterns*, not code. The one vendoring
candidate is CommonMark's `spec.txt` as a test corpus (§3d); it is CC-BY-SA 4.0
and would keep its own license and attribution alongside the Apache-2.0 repo —
acceptable for test data, but flag it at adoption time.

## Question

S-0002's two independent adversarial reviews found ten defects the test suite
missed — five open-world false negatives, four crashes on hostile input, and a
family of context-sensitive markdown-escaping bugs. Why do these classes recur,
how do mature projects in our exact problem domains defend against them, and
what should opendocs adopt?

## 1. The defect classes, restated as what the prior art calls them

- **Class A — open-world validation.** The validator checked what it could
  name; everything unnamed was implicitly allowed (zones in `<body>`, rogue
  `<script>`, `@import`, `#od-contentious`). Prior art treats this as a
  *design* property, not a testing gap: closed grammars where any unexpected
  byte is an error, and exhaustive error enums where a rejection reason that
  isn't a variant cannot exist.
- **Class B — unbounded recursion on untrusted input.** Two SIGABRTs, the
  second in the same class after the first was fixed — a gate check at load
  protected only inputs that pass the gate, and missed the second parser (CSS).
- **Class C — lossy transform between two grammars.** Context-sensitive
  escaping in the HTML→GFM projection; example-based tests sample the
  combinatorial failure space rather than cover it.
- **Meta-cause.** `spec/fixtures/invalid/` is one file per rule with minimal
  corruption, by construction. It cannot express rule combinations, absence
  assertions ("exactly this fires, nothing else"), hostile input, or density
  (hundreds of cases). Anchoring the test suite to the conformance suite made
  its structural limits our blind spots.

## 2. What each project actually does

### 2a. CommonMark: the spec is the test suite

`spec.txt` embeds 655 conformance cases as 32-backtick fences with info string
`example`; a line holding only `.` separates input from expected output. A
~40-line 3-state line scanner (`test/spec_tests.py:88-131`) extracts them with
`start_line`/`end_line`, so every failure cites the exact spec lines. The same
fenced block is rendered into the human spec by `tools/make_spec.lua` (which
warns on a malformed example, breaking the spec build) — **the example is the
prose**, so there is no fixture directory to drift. Any implementation reading
stdin→stdout is testable via `--program`; `--dump-tests` emits the suite as
JSON; `--track` gives a per-example regression ratchet.

Honest limits observed in the repo itself: only the executable part stays
honest (prose cites a tool that no longer exists; README says "over 500"
examples when there are 655); sequential example numbers churn on insertion;
the spec repo has **no CI at all** — implementations vendor the runner. And
the pattern solves hand-mirroring and combinations, *not* hostile input: there
is no "invalid markdown", so robustness lives in implementations' fuzzers.

### 2b. html5lib-tests: exhaustive findings lists at ~150–300 bytes/case

Tokenizer corpus: 14 JSON `.test` files, **6,806 cases**, ~148 bytes/case net.
Each case: `input`, complete expected `output` token list, and `errors` as
`{code, line, col}` objects. Three format generations are visible — count-only
errors (weakest), then standardized codes with positions, then the key
insight: **the errors list is exhaustive, so "exactly one rule fires and
nothing else" and "nothing fires" are the same mechanism** — set equality
against the list, no special machinery. Density comes from generating the long
tail (`namedEntities.test` is 4,210 generated cases); `initialStates` fans one
case out over N configurations; `doubleEscaped` smuggles JSON-hostile bytes in.
The corpus ships **no runner** — the contract is the documented data format,
each implementation writes a thin native harness — but it does ship a linter
for the corpus itself (`lint_lib/lint.py`) and reverse-CI that runs parse5,
html5gum, and nokogiri against every corpus PR.

What does not transfer: pure fragments. html5lib's tokenizer has no
document-global invariants; most OD-R rules are structural (zone order, hash
pin, ID uniqueness). An opendocs corpus needs a **template/splice mechanism**
(case declares a skeleton + zone-targeted fragment), which html5lib never had
to design — that part is ours, and it is the riskiest part (a skeleton change
can rot expected-findings lists; mitigate by having the corpus linter run the
real validator on each unspliced skeleton and assert zero findings). JSON also
cannot hold invalid UTF-8, so hostile-byte cases need a base64/hex variant.

### 2c. serde_json: the recursion budget and the closed world

The recursion limit is **not a load-time gate**. It is `remaining_depth: u8`
(init 128) carried on the single `Deserializer` struct that every parse flows
through, decremented/restored by a `check_recursion!` macro (`src/de.rs:1372`)
wrapped around the only entry points that can recurse (`[` and `{` arms). One
invariant, no second parser to miss — precisely the failure mode our CSS
scanner hit. Where serde_json controls the whole loop (skipping unknown
fields, `ignore_value`, `src/de.rs:1102`), it doesn't recurse at all: an
explicit heap stack of frames. Depth overflow is classified as just another
syntax error, tested at exactly the boundary (127 nested arrays → error at
"line 1 column 128").

Closed world: `#[serde(deny_unknown_fields)]` flips a struct from open to
closed in one line (implemented in serde_derive; caveats: forecloses forward
compatibility — correct for a validator — and doesn't compose with
`#[serde(flatten)]`). Deeper pattern: the error enum is a complete enumeration
of every way input can be wrong (~25 variants), with a coarse `classify()`
into four categories — exactly the shape an exit ladder consumes. Test suite:
tables of `(malformed_input, exact_error_string_with_line_and_col)` run
through every entry point, one regression file per fixed bug, positions
computed lazily only on error (two `memchr` scans). Fuzzing: **one** 4-line
target (`from_slice::<Value>`), kept alive by `cargo fuzz check` in CI on
every push; the fuzzing compute lives in OSS-Fuzz, not the repo.

### 2d. pulldown-cmark-to-cmark: the cautionary tale, plus two patterns to steal

This crate serializes markdown events back to markdown — our `read` verb's
problem domain. Its escaping is a character set (`#\_*<>`|[]`) plus four
narrow context axes, and its correctness rests on an **unstated input
invariant**: events come from pulldown-cmark parsing real markdown, so
hazardous characters never reach dangerous positions. HTML-sourced events
violate that constantly. The study agent probe-confirmed silent corruption on
adjacent `<strong>` spans (`**a****b**`), `~~~` at block start (becomes a
fence), `1.` / `-` (become lists), and `===` after a break (setext heading) —
our exact defect class, unhandled, in the ecosystem's dedicated tool. Its
CHANGELOG is ten years of one-character-at-a-time whack-a-mole, and it sits at
a silent ~90% (585/649) on the CommonMark corpus with the 64 failures
enumerated nowhere.

Worth adopting anyway:

- **Corpus + ratchet** (`tests/integrate/spec.rs`): vendor spec.txt, extract
  all ~650 examples, gate CI on a pass count that fails on decrease and
  demands a bump on increase. Usable long before 100%.
- **Event-level round-trip oracle** normalized through `TextMergeStream`
  (string equality is the wrong oracle; the parser may split text nodes
  differently on each side).
- **Length computation over escaping** for code delimiters: inline code
  delimiter = max internal backtick run + 1; fence length = whole-content
  pre-pass max run + 1. Eliminates the fence-injection class structurally.
- **Entity-escaping for leading whitespace** after block starts (`&#32;`)
  since backslash cannot escape a space.

### 2e. lol-html: fuzzing that costs almost nothing, and the chunking harness

The fuzz targets are genuinely 3 lines each over a shared harness crate; the
harness stacks the full mutation surface and picks one random selector +
encoding per iteration ("50× faster than iterating all per run"). Seed corpus
= **the deterministic test suite's own input files** (288 W3C selector-test
pages, checked in); dictionary = 125 HTML tag tokens, the highest-leverage
asset for reaching deep tokenizer states (though only their AFL script
actually passes it — an oversight not to copy). CI does **not** fuzz: it
compile-checks the fuzz harness so it never rots (`scripts/test.sh`), same as
serde_json. Three engines (libfuzzer/AFL/honggfuzz) share one harness; for a
small project, cargo-fuzz alone suffices.

The higher-value-per-line find: the deterministic suite feeds **every** test
input split at a random chunk size per run (`tests/harness/input.rs`,
reproducible via `CHUNK_SIZE` env, size printed in the failure message, a
drop-guard dumps the failing case on panic). Random byte-offset splits land
mid-codepoint constantly — this targets our UTF-8-boundary crash class
directly, with no fuzzer involved. No proptest anywhere in the repo.

## 3. Synthesis: the defense per defect class

| Class | Defense | Prior art | Cost |
|---|---|---|---|
| B (crashes) | One fuzz target per surface (scan/validate/markdown), seeds = `spec/fixtures/` + the four review crash inputs, one dictionary file actually passed via `-dict=`; CI runs `cargo fuzz check` only; bounded local runs | lol-html, serde_json | Hours; near-zero maintenance |
| B (crashes) | Random-chunk-split harness over all fixtures with `CHUNK_SIZE` repro | lol-html | Hours |
| B (recursion) | Replace the load-time `MAX_NESTING_DEPTH` gate with a carried `DepthBudget` passed `&mut` into every walker (block tree *and* CSS), macro- or guard-enforced; iterative with an explicit frame stack where we control the loop | serde_json | Small refactor |
| A (open world) | `deny_unknown_fields` on the manifest struct; an exhaustive error/finding enum as a design rule ("allowing something means not having a variant — visible in review") | serde_json | One line + a convention |
| A (open world) | Corpus cases with **exhaustive** expected-findings lists (set equality on `{code, line, col}`) — absence assertions and combinations fall out for free | html5lib-tests | The corpus format design (see §4) |
| Meta (drift) | Examples embedded in `spec/format-v0.1.md`, extracted by a small scanner into the Rust test suite; failures cite spec line numbers; meta-test: every OD-R rule cited by ≥1 invalid example, every cited rule exists | CommonMark | Moderate; the spec becomes load-bearing source |
| C (escaping) | Vendored CommonMark/GFM spec corpus + pass-count ratchet with a checked-in manifest of known failures; event-equality oracle via TextMergeStream; length-computation for code delimiters; line-start vs inline escaping rule sets (cmark's own renderer approach), not a character set | pulldown-cmark-to-cmark (adopt+avoid) | Moderate |

Cross-cutting empirical finding: **zero of five repos use property-based
testing.** The observed stack is corpora + generation of long tails +
randomized chunking + fuzzing + ratchets. Proptest for the projection remains
defensible (the 90% plateau of pulldown-cmark-to-cmark is arguably the cost of
not having it), but it would be us going beyond the prior art, not following
it — worth saying honestly in any decision record.

Also honest: mutation testing (cargo-mutants) appears nowhere in the prior art
and would not have caught the Class A defects — it measures tests against code
that exists, not checks never written.

## 4. Options for how opendocs moves forward (owner decides)

The pieces are separable; roughly in order of value per effort:

1. **Fuzz + chunking harness** (Class B, both crashes classes). Smallest,
   near-free, no design decisions required. Could land inside S-0002's
   close-out or immediately after as a micro-spec.
2. **Recursion budget refactor** (Class B). Small, but touches the scanner's
   core types; also resolves the parked "`MAX_NESTING_DEPTH` has no spec
   basis" question — the budget stays a documented tool limit, or the spec
   grows a bound.
3. **Manifest `deny_unknown_fields` + finding-enum convention** (Class A,
   cheap half). One line plus a `04_code/` convention. Note: makes an unknown
   manifest key invalid — that is a *spec semantics* call (v0.2 forward
   compatibility) and needs a decision record, not a quiet change.
4. **Corpus format + executable spec examples** (Class A structural half +
   meta-cause). The substantive design work: fragment cases + skeleton splice
   + exhaustive findings lists, embedded in or extracted alongside
   `spec/format-v0.1.md`, with a corpus linter and the rule-coverage
   meta-test. This changes what the fixture suite *is* and warrants its own
   D-record and spec (candidate S-0004).
5. **Markdown projection hardening** (Class C). Vendor the GFM/CommonMark
   spec corpus + ratchet + failure manifest; restructure escaping into
   line-start/inline rule sets; keep or replace the comment-joiner for
   adjacent emphasis (prior art offers nothing better — merging adjacent
   identical inline spans at the model level is the cleaner option the study
   suggested).

Items 1–2 are engineering hygiene consistent with existing decisions. Items
3–5 each contain at least one normative call (manifest semantics; what the
conformance suite is; `read`'s stability promises) and so need D-records per
the pipeline.

## Residue

- Registry updated with the four new rows (same commit as this memo).
- `html5lib-tests` should be re-pinned to a pre-deletion commit in the
  registry if the tree-construction corpus is wanted; the row currently
  points at a HEAD whose `tree-construction/` is gone.
- The lol-html clone's html5lib submodule is empty in shallow clones —
  re-clone with `--recurse-submodules` if its harness is studied further.
- The four crash inputs from the S-0002 reviews should be preserved as seed
  corpus entries whenever option 1 is taken (currently they exist only as
  regression tests).
