# D-0003. CLI surface, JSON contract, and single-tool MCP

ID: D-0003
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Adopt OfficeCLI's proven agent-CLI patterns — stable-ID-only mutations with a mutation guard, {success,data,warnings} envelope, single in-process MCP tool, three-layer delivery gate, no-bundled-browser render chain — under Unix filter discipline: Unix-aligned exit codes (0 incl. warnings / 1 error / 2 usage / 3 busy), strict stream separation, NDJSON query output, filter mode, git-style format stability, SIGPIPE-as-success, and advisory locking.
Informed-by: ../01_research/2026-07-24-officecli-study.md, ../01_research/2026-07-24-lol-html-capabilities.md, ../01_research/2026-07-24-unix-cli-conventions.md, ../01_research/2026-07-24-opendocs-proposal.md
Supersedes:
Superseded-by: D-0008 (scope of "--json = exactly one envelope" only: --help/--version exempt; all else stands)
Implemented-by: crates/opendocs-core/src/output.rs + crates/opendocs-cli (S-0002: exit ladder, envelope, stream split, SIGPIPE-as-success, piped==plain, --json usage-error envelope; contract-tested). PR #1 (S-0006, S-0007, S-0009, S-0010, S-0011, S-0012, S-0013). S-0015 (PR #1) S-0016 (PR #1) S-0017 (PR #1) S-0018 (PR #1) S-0020 (PR #1)

## Context

The CLI is the primary interface for agents and the first shipped
artifact. OfficeCLI (Apache-2.0, so pattern adoption is clean) is direct
prior art with real-world mileage; its study separated what earned its
keep from what it had to retrofit or regrets. Two of its lessons are
structural confirmations: it retrofitted stable-ID addressing after
positional paths proved fragile, and its screenshot code embodies our
no-bundled-browser constraint verbatim ("No embedded browser engine;
binary stays small"). The lol-html study confirms every planned verb is
implementable and adds one batch-semantics requirement.

The CLI also serves humans in shells, not only agents — it must compose
with `|`, `xargs`, `jq`, and git workflows. The Unix CLI conventions
study (clig.dev, POSIX/GNU, and the git/gh/jq/sqlite/pandoc/bat/ripgrep
exemplars) stress-tested this draft and found one real collision: the
original exit ladder used 2 for "applied with caveats," while bash,
grep, jq, and clap (our likely argument parser, which exits 2 on any
parse error by default) all reserve 2 for usage errors — making
"nothing happened" indistinguishable from "the file changed." It also
supplied the composability requirements adopted below; no surveyed tool
encodes partial success in an exit code.

## Options considered

- **A. Adopt OfficeCLI's patterns with opendocs adaptations** — proven
  against real agent traffic; we inherit answers to problems we haven't
  hit yet; risk is cargo-culting its mistakes, mitigated by the study's
  explicit reject list.
- **B. Design the CLI surface from scratch** — maximum coherence with
  our format, but re-learns solved problems (error contracts, MCP parity,
  delivery-gate enforcement) on our users' time.
- **C. Library-first (Rust crate + thin bin, CLI later)** — best for
  eventual embedders, but the CLI is our adoption wedge and validation
  vehicle; a library API can be extracted once verbs stabilize.

## Decision

We choose **A**:

- **Verbs (document type first):** read — `outline`, `read` (markdown
  to stdout by default — the useful projection needs zero flags; `--as
  html|json` is the explicit escape), `get`, `query`, `stats`,
  `issues`; write —
  `insert --before/--after`, `edit`, `remove`, `move`, `restyle`; escape
  — `raw`, `raw-set --force`; safety — `validate`, `repair`, `render`;
  meta — `batch`, `help`, `load-skill`. Sheet verbs (`set`, `set-range`)
  are deferred with sheets. Later additions worth planning for: `dump`
  (document → replayable batch JSON, adopted from OfficeCLI) and
  `convert` (web ↔ doc type conversion per D-0001 — rewrites the
  manifest `type` and adds/removes the pinned runtime, never touching
  the content zone).
- **Addressing:** stable `data-od` IDs are the canonical handle.
  CSS-ish selectors are allowed on read verbs; **mutations require an
  unambiguous stable-ID target** — a mutation guard rejects bare or
  multi-match selectors on writes (OfficeCLI's asymmetric guard,
  adopted; its positional-first addressing and mixed index bases,
  rejected).
- **Output contract:** every verb supports `--json` returning exactly
  one JSON value on stdout — the `{success, data, warnings}` envelope,
  where `success` is the business verdict; errors carry `code`,
  `suggestion`, and `validValues`, and in `--json` mode the error
  envelope IS the data and goes to stdout (paired with a nonzero exit).
  Exit ladder (Unix-aligned): **0 success — including applied-with-
  caveats, with `warnings[]` as the caveat channel; 1 error; 2
  usage/parse error (clap/bash/grep convention — always means nothing
  was applied); 3 busy/locked.** `--fail-on-warning` upgrades warnings
  to exit 1 for CI (pandoc precedent). 64+ and 128+N stay untouched.
- **Stream discipline:** data on stdout; errors, progress, and chat on
  stderr — always, in text mode. Bare `query` emits NDJSON (one object
  per line, streamed — the jq/ripgrep filter shape, composing with
  `head`, `wc -l`, `xargs`, bare `jq`); `query --json` wraps the same
  objects as an array inside the single envelope. SIGPIPE is success:
  `BrokenPipe` is caught and exits 0 (ripgrep/bat pattern), so
  `opendocs query … | head -1` never errors.
- **Filter mode:** `-` as the document operand reads the document from
  stdin — mutation result to stdout, envelope/diagnostics to stderr,
  verdict in the exit code (in-place is impossible with stdin input).
  `-o FILE` writes aside instead of in-place; `-o -` forces the
  document to stdout past the TTY guard (pandoc's exact idiom).
  In-place temp + atomic-rename stays the default for file operands.
- **Format stability (git's three-part practice):** human/TTY output is
  explicitly unstable; `--json` and `--plain` are stable across
  versions **and regardless of user configuration** — config/env may
  never alter their bytes; envelope evolution is additive-only and
  consumers must ignore unknown keys; any breaking change requires an
  opt-in version selector (`--json=v2`) — bare `--json` is frozen at
  v1. `--plain` (line-oriented stable fields) ships alongside, and
  piped output is byte-identical to it; TTY prettiness (color, boxes,
  pager) is decoration only, never semantics, with explicit overrides
  both ways (`--color`, `--plain`, `NO_COLOR`).
- **Locking:** an advisory lock guards the read-mutate-rename cycle;
  on contention the CLI waits up to `--timeout MS` (env-configurable,
  sqlite's busy_timeout precedent) then exits 3 with
  `{code: "file_locked", suggestion: "retry with --timeout …"}`. The
  desktop app must respect the same lock.
- **MCP:** a single `opendocs` tool with one `command` parameter typed
  `string | string[]`, dispatched through the same in-process command
  tree as the CLI (parity by construction, no subprocess, no shell
  tokenization); `render` output returned as base64 image content.
  Exit-code mapping: 0 → success (warnings surfaced in the envelope);
  2 always means nothing was applied.
- **Render chain (no bundled browser, ever):** desktop-app OS webview
  when present → system-installed browser (attach-only CDP, auto-download
  disabled) → graceful degrade in which output and `--json` carry an
  explicit **"not visually verified"** flag rather than silently
  skipping.
- **Delivery gate, three layers:** the "validate passing is NOT
  delivery" rule is embedded (1) in the MCP tool description, (2) in
  every document's agent-prompt zone, and (3) in the shipped
  SKILL.md/AGENTS.md, which prescribe validate + render + inspect before
  declaring done. The theme-token model keeps our skill docs small —
  OfficeCLI's 6,117-line SKILL.md traces to its flat property
  namespace, which we reject.
- **Write semantics:** all mutations go through temp-file + atomic
  rename (mid-stream rewriter errors must never corrupt the file);
  `batch` is transactional and **rejects ops targeting a block nested
  inside another op's target** (lol-html requirement). v1 has no
  resident process: every mutation flushes; OfficeCLI's resident/watch
  machinery is deferred until latency data justifies it.
- **Accepted implementation constraints** (detail in the Unix CLI
  conventions memo, amendments 5-6 and 10-14): TTY probe once at
  startup with explicit overrides; `-0/--null` for ID/path lists;
  POSIX `--` end-of-options and GNU long names for every flag; clig's
  standard flag vocabulary (`-o`, `-q`, `-f`, `-n/--dry-run`,
  `--no-input`); help/man/completions generated from the clap
  definitions; gh-style valid-field listings on bad `--json` fields;
  XDG config dirs with flags > env > project > user precedence and
  `OPENDOCS_*` env names; prompting only when stdin and stdout are both
  TTYs, with exact-flags-to-pass errors otherwise.

## Consequences

- Easier: agents get deterministic machine-readable behavior from the
  first release; MCP and CLI cannot drift; delivery-gate language ships
  everywhere an agent might enter; render degradation is honest; the
  CLI is a first-class Unix citizen — pipelines, `jq`, `xargs`, and CI
  compose without surprises, and human output can evolve freely because
  the machine formats carry the compatibility burden.
- Harder: the mutation guard and batch nesting checks need careful
  implementation and tests; flush-every-mutation may need revisiting for
  interactive-app latency (that data will come from the app track);
  the stability contract makes every `--json`/`--plain` field a
  permanent commitment — additions need the same care as API design.
- Committed to: the JSON envelope, `--plain`, and the Unix-aligned exit
  ladder (0 incl. warnings / 1 error / 2 usage / 3 busy) as a stable
  public contract immune to config; NDJSON for bare `query`; SIGPIPE as
  success; filter mode via `-` and `-o`; advisory locking shared with
  the app; single-tool MCP; stable-ID-only mutations; no bundled
  browser in any distributable, permanently.
