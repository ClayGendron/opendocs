# D-0003. CLI surface, JSON contract, and single-tool MCP

ID: D-0003
Status: proposed
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Adopt OfficeCLI's proven agent-CLI patterns — stable-ID-only mutations with a mutation guard, {success,data,warnings} envelope, 0/1/2/3 exit ladder, single in-process MCP tool, three-layer delivery gate, no-bundled-browser render chain — with opendocs adaptations and a flush-every-mutation v1.
Informed-by: ../01_research/2026-07-24-officecli-study.md, ../01_research/2026-07-24-lol-html-capabilities.md, ../01_research/2026-07-24-opendocs-proposal.md
Supersedes:
Superseded-by:
Implemented-by:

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

- **Verbs (document type first):** read — `outline`, `read
  [--as markdown|html|json]`, `get`, `query`, `stats`, `issues`; write —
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
- **Output contract:** every verb supports `--json` returning
  `{success, data, warnings}` where `success` is the business verdict;
  errors carry `code`, `suggestion`, and `validValues`. Exit ladder:
  0 success, 1 error, 2 applied-with-caveats (stdout still valid),
  3 busy/locked.
- **MCP:** a single `opendocs` tool with one `command` parameter typed
  `string | string[]`, dispatched through the same in-process command
  tree as the CLI (parity by construction, no subprocess, no shell
  tokenization); `render` output returned as base64 image content.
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

## Consequences

- Easier: agents get deterministic machine-readable behavior from the
  first release; MCP and CLI cannot drift; delivery-gate language ships
  everywhere an agent might enter; render degradation is honest.
- Harder: the mutation guard and batch nesting checks need careful
  implementation and tests; flush-every-mutation may need revisiting for
  interactive-app latency (that data will come from the app track).
- Committed to: the JSON envelope and exit ladder as a stable public
  contract; single-tool MCP; stable-ID-only mutations; no bundled
  browser in any distributable, permanently.
