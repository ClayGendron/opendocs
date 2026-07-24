---
name: test_review
description: Review the tests of a commit set (or a named code area) — not the code — asking whether they actually pin the contract the code declares. Use when the user asks to "review the tests", "check test coverage" of a change, asks "would a test catch this", wants to know if a contract is pinned, or after landing a change whose tests were written alongside it.
---

# Test review — do the tests pin the contract?

A procedure for reviewing the **tests** of a change, not the code. The
unit of review is a **commit set** — one commit or a contiguous range —
or an explicitly named code area: the promises the set's code changes
introduce, and the tests the set added or changed to pin them, both
read at the tip commit. When invoked standalone with no scope handed
in, default to the latest commit (widened to the whole landing when the
tip commits are one change split into pieces) and state the resolved
SHAs in the report.

The question is never "is there a test near this code" or "is coverage
high" — executing a line proves nothing about detecting a bug in it.
The question is: **for each promise the code makes, which test fails
when that promise breaks?** A promise with no failing-test is an
unpinned contract, and unpinned contracts drift silently.

Ground rules for this repo: the live suites run with `cargo test
--all-features` — unit tests in each module, integration suites under
`crates/*/tests/` (contract, golden, fixtures, corpus), and the
conformance corpus in `spec/corpus/` plus `odoc-case` blocks embedded
in `spec/format-v0.1.md`. Contracts live in the format spec, decision
records (`context/02_decision/`), the active S-spec, and doc comments.
Goldens regenerate with `UPDATE_GOLDEN=1` — reviewers never run that
(it writes the tree); judge the committed goldens as they stand.

## Process

### 1. Trace contracts to tests

List every behavioral clause the changed code declares: spec rules and
doc-comment promises, findings/error codes it can emit, ordering
guarantees, exit-code claims, boundary values (depth cap, budgets,
ceilings), and S-spec acceptance criteria the change claims to meet.
For each clause, find the specific test that would fail if the clause
broke — name it, don't gesture at a file. Build a table:

| Clause (code file:line) | Pinning test (test file:line) or UNPINNED |

A clause is pinned only if some assertion *distinguishes* the promised
behavior from a plausible wrong one. "A test calls this function" is
not pinning.

### 2. Think in mutations

For each key changed line, ask: if I flipped this condition, off-by-
one'd this bound, swapped `<` for `<=`, reordered these two calls, or
deleted this call entirely — **which test fails?** Name the test. If
you cannot name one, that surviving mutation is a finding: the line is
executed but unchecked. Prioritize mutations on branches (finding
classification, version/type gates, depth and budget boundaries) and
on calls whose effect is only visible later (span arithmetic, ordering,
truncation flags). Do not run a mutation tool; reason it out and cite
the lines.

### 3. Audit error paths

Untested error handling is where catastrophic failures live. Every
classified error the changed code can emit (each `ODOC-R` rule, each
advisory code, each CLI error code and exit-ladder lane) must be
*produced* by at least one test or corpus case — one that constructs
the offending input and asserts the exact classification, not just
"an error happened". List each emitter and the test that triggers it;
an emitter with no trigger is a finding. Check hostile-input paths
specially: an error tested only on well-formed input may be classified
differently (or become a panic) on truncated or multibyte input.

### 4. Check surface parity

The same semantics surface in more than one place; behavior promised
everywhere but tested in one place is a parity gap. For each clause
from step 1, decide where its test lives:

- **Conformance semantics belong in the corpus** (`spec/corpus/` or an
  embedded `odoc-case`), where the exhaustive expected-findings set
  pins presence *and* absence. A rule behavior pinned only by a unit
  test is a finding once the corpus exists — the corpus is the
  conformance surface.
- **Presentation belongs in the golden/contract suites**: plain output
  and `--json` envelope must agree on the underlying findings (piped
  output byte-identical, envelope carrying the same codes). A change
  tested only through one output format leaves the other free to
  drift.
- **Core vs CLI**: a semantic pinned only through the CLI binary can
  drift in `opendocs-core`'s public API for embedders, and vice versa.
- The corpus's own guards count: cases citing a rule the spec no
  longer declares, or skeleton edits, must fail the corpus linter —
  if a change could rot the corpus silently, that is a parity finding
  against the linter.

The second surface is the strongest oracle available — use it.

### 5. Scan for test smells

Weak tests pass review while pinning nothing. Flag:

- **Assertions that cannot fail** — asserting a value the test itself
  just set, tautologies, `assert!(x.is_some())` on a constructor.
- **Over-broad assertions** — checking success while leaving findings,
  codes, positions, or ordering unchecked; a test's power lives in its
  assertions, not its coverage.
- **Conditional test logic** — `if`/`for` guarding assertions, so a
  path through the test can pass without asserting anything.
- **Assertion roulette** — long unexplained assertion runs where a
  failure won't say which promise broke.
- **Fragile coupling** — assertions on incidental facts (ordering not
  promised, exact message prose where only the code is the contract,
  byte counts that lawful edits will move), which fail on lawful
  change and train people to ignore them. Byte-pinned budget numbers
  are the deliberate exception here: they are tripwires by design.
- **Missed properties** — a pile of near-identical examples where one
  invariant (round-trip, idempotence, order-independence, double
  regeneration) would pin the whole family; suggest the property.

### 6. Evidence standard

Every finding names the untested clause or the surviving mutation,
with `file:line` for the code **and** for the test that should have
caught it (or the file where the missing test belongs). "Coverage
seems thin" is not a finding. Verify before reporting: read the test
you claim is missing a check — it may pin the clause indirectly (via
the corpus, a golden, or a meta-test). A finding that a test *would
not fail* must survive you actually tracing the assertion.

### 7. Deliver findings

Report a severity-ordered list. Severity: **high** — unpinned
spec/doc-comment clause, unproduced error classification, or parity
gap on shared semantics; **medium** — surviving mutation on a key
line, over-broad assertion on a changed path; **low** — smells and
fragile couplings. For **each** finding, include the one-sentence test
that should exist ("a corpus case that nests exactly at the cap and
asserts zero findings"), and say which file it belongs in. Close with
the clauses that *are* well pinned, so the strong parts of the suite
are visible too.
