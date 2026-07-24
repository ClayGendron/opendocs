---
name: adversarial_review
description: Attack a commit set (or a named code area) single-handedly by writing and executing throwaway scripts against it, with an executed-repros-only evidence standard. Use when the user asks to "adversarially review", "attack", "pressure test", or "try to break" a change or the commits that landed it.
---

# Adversarial review — one agent, executed evidence

Attack a change the way an exploratory tester runs a session: pick a
small set of chartered attack dimensions, time-box each one, and probe it
by **writing and executing scratch scripts** — never by reading alone.
The fault model: developers routinely fail to constrain inputs, outputs,
state, and computation, and those failures hide from example-based tests.
This is the work of a single agent — no subagents, no fan-out. Depth on
a few well-chosen dimensions beats shallow coverage of many.

**The evidence standard is absolute: a finding without a script that was
actually run, with its output quoted, is worthless.** Static suspicion is
at most a lead to chase with a script, never a finding.

## House rules (bind every step)

- **cargo project**: build with `cargo build -p opendocs-cli`, run
  suites with `cargo test --all-features`, drive the binary as
  `target/debug/opendocs <verb> <file> [--json]`. Scratch harnesses may
  be Python/shell driving the CLI, or a scratch Rust crate under the
  scratchpad using `opendocs-core` as a path dependency.
- **The repo is read-only.** Never modify, stash, checkout, or commit
  anything in it. **Never run `UPDATE_GOLDEN=1`** — it rewrites
  checked-in goldens. Scratch scripts and composed attack documents go
  ONLY under the scratchpad directory — the one given to you if you
  were invoked with a scratch path, otherwise the session scratchpad
  from the system prompt — in a subdirectory per dimension, e.g.
  `<scratchpad>/adversarial/<dimension>/`. If you run the fuzz targets,
  point their corpus/artifact dirs at the scratchpad
  (`cargo +nightly fuzz run <target> -- -runs=N <scratch-corpus-dir>`).
- **Read intent first.** Doc comments, the touched code's tests, the
  format spec (`spec/format-v0.1.md`), the governing spec in
  `context/03_specs/active/`, and the decision records in
  `context/02_decision/` (D-0003 is the CLI contract: exit ladder,
  stream discipline, SIGPIPE-is-success). Intended, documented, or
  test-pinned behavior is not a defect, and triage (step 4) is judged
  against these.

## Process

### 1. Scope the change under test

- **If you were given an explicit scope, that scope is the change under
  test** — do not re-derive a different one from git and quietly attack
  something else. Read it, and use git only to fill in detail (the
  actual hunks of the named commits, `git show <sha>` for each).
- Otherwise the unit is a **commit set**: default to the latest commit,
  widened to the whole landing when the tip commits are one change
  split into pieces, and say which SHAs you resolved to.
  `git log --oneline` and `git diff <base>..<tip>` define the surface;
  attack the behavior those commits introduced, running against the
  tip's committed state.
- Read every touched module in full, its tests, and its governing docs
  (see house rules). Write down a short intent sheet: what the change
  promises, its declared error channels, and its stated limits (depth
  cap, budgets, ceilings, exit codes). This sheet is the triage
  yardstick later.

### 2. Charter 4–8 attack dimensions

Derive a small, prioritized list tailored to *this* change — never a
stale generic list. Each dimension gets a one-line charter (mission: what
to attack and what "broken" would look like) and a time box: roughly a
handful of scripts, then move on. Shapes to draw from, picking what fits:

- **Adversarial inputs and boundary values** — empty/huge/multibyte/
  control bytes, off-by-one at every declared limit (depth 255/256/257,
  budget edges), values just inside and just outside each boundary,
  truncated documents, hostile bytes fed through the public surface.
- **Grammar-seam attacks** — the places two grammars meet: `</script>`
  inside JSON islands, HTML entities at span edges, CSS inside the
  theme zone, markdown-significant characters in content, base64
  payloads that decode to markup.
- **Lifecycle and pipe abuse** — SIGPIPE mid-stream (`| head -c 1`),
  stdin vs file vs `-`, empty stdin, refusing consumers, double-driving
  the same file, exit codes on every failure lane.
- **Structural abuse** — zones duplicated/reordered/relocated, shell
  violations, IDs colliding or malformed, documents that are almost
  valid in ways no fixture shows.
- **Property and invariant probes** — the highest-yield property shapes:
  round-trips (parse/compose, splice/validate), idempotence (twice
  equals once), order-independence, and model comparison against a
  trivially correct oracle (a hand-computed expected findings set, a
  reference JSON parser, wc/grep on the raw bytes).
- **Scale probes** — documents past every declared bound: thousands of
  blocks, multi-MB data URIs, pathological nesting, token-dense inputs;
  statements of linearity that a stopwatch can falsify.

### 3. Execute each charter

For each dimension, in priority order:

- Write a scratch script under `<scratchpad>/adversarial/<dimension>/`
  that drives the change **through its public surface** — the CLI verbs
  or `opendocs-core`'s public API; no reaching into internals to
  manufacture states the surface cannot produce.
- Run it. Record the exact command and the actual output. Let results
  steer the session: a suspicious output buys follow-up scripts against
  the same area; a clean sweep ends the charter at its time box.
- Keep notes as you go: what was probed, what held, what looked off.
  When the box is spent, note what was *not* covered and move on —
  bounded effort is the design, not a compromise.

### 4. Triage every observation against intent

Before anything becomes a finding, try to refute it yourself:

- Re-run the repro from a clean state; flaky evidence is no evidence.
- Check the intent sheet, tests, and doc comments. A designed error on
  the declared channel is the system working. The defect shape to keep
  is the **wrong channel**: a panic, hang, or silent corruption where a
  clean, coded error belongs — or an error where success belongs.
- API misuse outside the documented contract refutes the finding unless
  the failure mode is still unacceptable (crash, corruption, hang).
- Severity: `critical` (corruption, crash, wrong results), `major`
  (contract violated, wrong error channel), `minor` (rough edge within
  contract), `question` — allowed for demonstrated design smells where
  intent is genuinely ambiguous. When refutation and finding both seem
  plausible, present it as `question` with both readings.

### 5. Report

Lead with the verdict: findings by severity, and which dimensions were
attacked and held. Then, for each surviving finding:

- **Claim** — one sentence, plus severity.
- **Repro** — absolute script path, the exact command run.
- **Evidence** — quoted actual output, and expected vs actual.
- **Read** — why the intent sheet says this is (or may be) a defect.

Close with the coverage ledger: charters executed, time-box leftovers
(what was deliberately not probed), and refuted leads in one line each.

## Notes

- This is a deliberate spend — invoke it for substantive changes, not
  per edit.
- Scratch scripts are session-local and disposable. If a repro deserves
  to live on, propose porting it into the test suites or the corpus as
  a real case in a follow-up edit — never move scratch files into the
  repo yourself.
- One full `cargo test --all-features` run belongs somewhere in the
  session: a red suite is a finding in itself, and a green suite scopes
  what the attack scripts must reach beyond.
