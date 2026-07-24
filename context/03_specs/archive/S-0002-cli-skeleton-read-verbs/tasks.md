# S-0002 tasks

- [x] Resolve [NEEDS CLARIFICATION]: markdown dialect → GFM (D-0006)
- [x] Cargo workspace: opendocs-core + opendocs-cli; CI (fmt, clippy, test)
- [x] opendocs-core::output — Envelope type, render chokepoint, exit-code wrapper, BrokenPipe→0
- [x] clap wiring: usage errors → exit 2; `--` support; `-` operand; global flags (--json, --plain, --color, -q)
- [x] TTY probe + NO_COLOR handling
- [x] opendocs-core::doc — zone locator + read-only block model (file and stdin)
      (built on opendocs-core::scan, a byte-level scanner — see plan.md step 3)
- [x] Verb: outline (+ --json)
- [x] Verb: validate (table-driven OD-R rules from S-0001)
- [x] Verb: read (GFM markdown default, --as html|json)
- [x] Golden tests per verb × fixture
- [x] Contract tests: exit ladder, SIGPIPE, one-JSON-value, piped==plain
- [x] Adversarial review pass 1 (2026-07-24) and fixes — see below
- [x] Adversarial review pass 2 (2026-07-24, independent) and fixes — see below
- [x] Fold-in from the correctness-engineering memo (owner-approved) — see below
- [x] Owner review of the delivered surface (walkthrough 2026-07-24;
      shapes accepted as delivered)
- [x] Owner call on the four deferred review items → D-0008; items 3–4
      implemented with regression tests
- [x] Residue gate + ledger close-out on landing (2026-07-24):
      Implemented-by filled on D-0001/D-0003/D-0004/D-0006; residue →
      D-0008 (contract calls), D-0010 proposed (shared DOM-free
      scanner), memo 2026-07-24-two-pass-adversarial-review.md, four
      parked entries in open-questions.md

## Review pass, 2026-07-24

An adversarial review of the delivered code found defects the fixture
suite structurally could not: `spec/fixtures/invalid/` is one file per
rule by construction, so it cannot express a *combination* that slips
past, and nothing in it is malformed enough to crash a reader.

Fixed, each with a regression test:

- **Two panics on multibyte UTF-8** — byte-offset `&str` slicing in the
  scanner's tag probes and in the entity decoder. `<é` and a bare `&`
  followed by a multibyte character both aborted with exit 101, outside
  the D-0003 ladder. Now byte comparisons throughout; the entity window
  is a derived constant (`MAX_ENTITY_BYTES`) rather than a guess.
- **Stack overflow (SIGABRT) on deep nesting** — the tree walkers recurse
  per level. Guarded by `MAX_NESTING_DEPTH`, checked once at load so
  every verb inherits it and pathological input becomes a reportable
  error instead of a killed process.
- **False negative: zones moved into `<body>` validated clean.** Order
  stayed canonical and the file still rendered, so nothing fired.
  OD-R002 now checks zone *containment* against §2's skeleton.
- **False negative: OD-R006 was three `starts_with` tests.**
  `#od-contentious`, `:root p` and `.od-lead p em` all passed — the last
  two smuggling in exactly the element selectors the rule exists to
  forbid. Replaced with a real check of §3.2's three shapes.
- **False positive: `content: "}"` in theme CSS** desynchronized brace
  matching and fired OD-R006 on a valid document.
- **Markdown could re-parse into different structure** — text after a
  `<br>` hard break skipped line-start escaping (so `# x` became a
  heading), `~` was never escaped (so `~~~` opened a code fence that
  swallowed the rest of the document), and `&` was never escaped (so
  source text rendering as `&lt;` came back as `<`). All three now
  escaped, and `<br>` counts as a word separator in block text.
- **Misparenting after an implied close** — implicitly closed blocks were
  left on the builder's stack, so `outline` printed a wrong tree for
  already-invalid documents.
- **`validate` suggested `opendocs repair`**, a verb that does not exist
  until the mutation spec. Suggestion removed rather than shipping a
  frozen surface that points at a usage error.
- **`OD-R000` was an invented rule id.** §1 says a rule id never changes
  meaning once published, so advisories must not squat on that
  namespace: budget and unsupported-type findings now carry `BUDGET` /
  `UNSUPPORTED_TYPE`, and the envelope field is `code`, not `rule`.
- **Slide/sheet files reported nothing.** §4 says tools SHOULD report
  them valid-but-unsupported; they now warn.
- Dead code (`finding_span`, `Outcome::with_warnings`, the unused
  `thiserror` dependency), a vacuous `--quiet` test, a generator emitting
  7-character ids past 999, a CI step that could never fail, and a false
  "byte for byte" claim on `--as html`.

**New test suite:** `crates/opendocs-core/tests/markdown_roundtrip.rs`
re-parses `read` output with a real GFM parser (`pulldown-cmark`, a dev
dependency only) and compares text and structure back to the source.
This is the acceptance criterion "output parses under a GFM parser",
which had no test; it is what catches escaping bugs, since golden files
pin bytes and cannot tell you those bytes changed meaning.

## Review pass 2, 2026-07-24 (independent)

A second reviewer, given the same brief and no knowledge of the first
pass, found four more defects. Worth recording *that* it did: one
adversarial pass is not a clearing gate, and the two passes failed in
different directions rather than converging.

- **Rogue elements outside the zones were invisible.** `validate`
  inspected the zones and the content tree, never the space between
  them — so `<script>fetch("//evil")</script>` after `</main>`, a
  `<script>` in `<head>`, a stray `<p>` in `<body>`, and a second
  `<main>` all passed clean. In a *web-type* file, which D-0001 and
  D-0004 say contains no script at all. OD-R001 now checks the direct
  element children of `<head>` and `<body>` against §2's skeleton;
  comments are still permitted anywhere (§2), and a misplaced *zone*
  stays OD-R002's finding so the two rules remain disjoint.
- **Stack overflow in the CSS scanner.** `MAX_NESTING_DEPTH` guarded the
  block tree but not the theme: deeply nested `@media` aborted
  `validate` with SIGABRT. The same crash class as pass 1's finding, in
  the one place the earlier fix did not reach — the scanner is now
  iterative.
- **Statement at-rules were invisible *and* masked the next selector.**
  `@import url(…);` has no block, so it merged into the following
  prelude: the `@import` went unreported (an external resource load, in
  a single-file format), and `@charset "utf-8"; p { }` reported neither
  the at-rule nor the illegal `p` selector behind it.
- **`read` corrupted text on adjacent emphasis.**
  `<strong>a</strong><strong>b</strong>` emitted `**a****b**`, which
  CommonMark re-reads as the literal text `a****b`. Text *and*
  structure changed — in the verb whose reason to exist is fidelity,
  and past a round-trip suite built to catch exactly this. Its blind
  spot: every fixture separates emphasis with text, so no case ever put
  two spans back to back. Fixed with an empty-HTML-comment separator,
  emitted only when two delimiter runs would touch.

The reviewer also reported `@import` passing clean via a repro that
actually exits 1 — it was caught by accident, through the prelude bug
above. Chasing the discrepancy is what surfaced the masking behaviour,
which was the more serious half.

## Fold-in, 2026-07-24 (after the correctness-engineering memo)

Owner approved folding the two engineering-hygiene items from
`../../01_research/2026-07-24-correctness-engineering-prior-art.md`
into this spec before landing:

- **Depth cap moved from the CLI gate into `Document::parse`**
  (serde_json's pattern: the limit lives at the single choke point, so
  a too-deep tree is *unconstructible* and every recursive consumer —
  markdown projection, `outline`, serde serialization, library callers,
  fuzz targets — is bounded by construction, not by callers remembering
  a check). `Document.depth_exceeded` records the truncation; the CLI
  reports it as `NESTING_TOO_DEEP`. Boundary tests at the cap and past
  it; a contract test now covers the error path (the old gate had no
  test at all).
- **Fuzz harness** (`fuzz/`): three 3-line libFuzzer targets
  (`fuzz_scan`, `fuzz_validate`, `fuzz_read`), curated hostile seeds in
  `fuzz/seeds/` derived from the four review crashes, an `od.dict`
  token dictionary (passed explicitly — lol-html ships one and forgets
  to), CI compile-check only (the lol-html/serde_json split). Smoke
  runs on all three targets: 1.27M/265k/230k execs, zero crashes.
- **Random-chunk-split harness: not applicable, deliberately.** The
  lol-html pattern targets streaming parsers; our scanner is
  whole-buffer, so there is no chunk seam to exercise. Becomes relevant
  when the lol_html write path (streaming) arrives — noted so it isn't
  re-litigated.

### Deferred — owner calls made 2026-07-24, recorded as D-0008

1. **Bare `opendocs` = help, exit 0** — kept (discovery gesture;
   gh/docker/cargo precedent). No code change.
2. **`--help`/`--version` exempt from the one-envelope rule** — kept
   ("do as others do"); D-0003's claim bounded by scoped supersession.
   No code change.
3. **`</script>` in a manifest string → OD-R013**, implemented: both
   truncation signals required (island ends inside a string *and* junk
   spills after the close tag) so a forgotten quote still reports
   OD-R005. Regression test in fixtures.rs.
4. **Non-UTF-8 → `FILE_READ` + suggestion naming OD-R001**,
   implemented. Regression test in contract.rs.

## Residue to flow backward at landing

Drafted here so the gate is a checklist, not an archaeology exercise:

- **D-0001** `Implemented-by:` — the seven authoring constraints are now
  enforced in code (`opendocs-core::validate`).
- **D-0003** `Implemented-by:` — exit ladder, envelope, stream split,
  SIGPIPE-as-success, `--json`/`--plain` stability all live in
  `opendocs-core::output`.
- **D-0006** `Implemented-by:` — `opendocs-core::markdown`.
- **Candidate decision record:** "the edit engine and the read engine
  share one DOM-free scanner." Not merely an implementation detail —
  it means the project never takes an HTML-library dependency in the
  read path, and it is the concrete proof of D-0001's claim that format
  and engine are co-designed. Worth a D-record rather than a plan note.
- **Measurement:** `opendocs-core::budget` reproduces every Appendix A
  number from S-0001 (unit-tested), so the §11 contract is now
  executable rather than documentary.
- **Candidate spec amendment (S-0001 is normative, so this is a decision,
  not an edit):** §3.2 says "selectors beginning with `#od-content`",
  which literally permits `#od-contentious`. The implementation reads it
  as "`#od-content` followed by end, combinator, whitespace, or pseudo".
  Either the spec wording tightens to match, or the code loosens.
- **Non-rule diagnostic codes are now a public surface** (`BUDGET`,
  `UNSUPPORTED_TYPE`). The spec's rule table does not cover them; §11's
  "validate SHOULD warn" is their only warrant. Worth a line in the spec
  at landing so the namespace split is documented, not folklore.
- **Candidate research memo: "one adversarial review is not a gate."**
  Two independent passes over the same code found disjoint defect sets,
  and pass 2 found a crash of the *same class* pass 1 had already fixed,
  in a place the earlier fix did not reach. The fixture set is
  structurally one-file-per-rule, so neither rule *combinations* nor
  crashes can live there. If review-by-agent becomes standard practice,
  that evidence belongs in `../../01_research/`, and `../../04_code/`
  should say how many passes a spec needs before it may land.
- **`MAX_NESTING_DEPTH = 256` is a tool-side limit with no spec basis.**
  A deeper file is still conforming; we refuse it to avoid a stack
  overflow. Now enforced at parse time (the tree cannot be built
  deeper — see the fold-in above), which changes the mechanics but not
  the question: either the spec grows a nesting bound or this stays a
  documented tool limit — it should not stay silent. S-0004's D-0008
  is a natural place to settle it.
