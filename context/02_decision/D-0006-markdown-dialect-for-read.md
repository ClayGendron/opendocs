# D-0006. Markdown dialect for `read`: GitHub Flavored Markdown

ID: D-0006
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human
Summary: `opendocs read` emits GitHub Flavored Markdown (GFM); the dialect is declared now and frozen as part of the CLI's stable output surface, even though the v0.1 content model exercises only its CommonMark subset.
Informed-by: ../01_research/2026-07-24-opendocs-proposal.md, ../01_research/2026-07-24-unix-cli-conventions.md
Supersedes:
Superseded-by:
Implemented-by: crates/opendocs-core/src/markdown.rs (S-0002; round-trip-tested against pulldown-cmark in both GFM and CommonMark modes). PR #1 (S-0013). S-0015 (PR #1)

## Context

The markdown projection is the reason the format survives its own
verbosity: the proposal names HTML token overhead as one of the three
structural weaknesses and answers it with "agents read markdown, edit
by stable ID, and never round-trip full HTML" — so `read` is the
mitigation, not a convenience verb. D-0003 froze `--json` and `--plain`
as stable across versions; the default markdown stream deserves the
same treatment, because agents will diff it, pipe it, and cache it.

S-0002 could not state its acceptance criteria without naming a
dialect, so the spec carried it as `[NEEDS CLARIFICATION]` and
`open-questions.md` listed it as blocking.

The v0.1 content model does not force the answer either way:
`spec/format-v0.1.md` §7 defers tables from the content zone, and
sheets keep canonical data in a JSON island rather than markdown rows
(proposal, sheets section). Nothing shippable in v0.1 needs a GFM
construct. The question is therefore about what we promise, not about
what we can currently emit.

## Options considered

- **A. Strict CommonMark, permanently** — smallest contract; forces an
  awkward answer when doc tables land (HTML passthrough, or a
  non-markdown `--as` target for something markdown already solved).
- **B. CommonMark now, GFM extensions added when the content model
  needs them** — minimal surface today, and the later move is a
  superset rather than a break; costs a second, quieter decision at the
  moment tables arrive, and until then leaves consumers guessing
  whether a pipe-table in their prose will survive.
- **C. GFM declared now** — the contract never changes when tables,
  strikethrough, or task lists arrive; parser choice on the consuming
  side is settled from day one. Publishes a promise wider than v0.1 can
  exercise, so parts of it stay untested until the content model grows.

## Decision

**C.** GFM is the declared dialect of `read`'s default output, and of
`--as markdown` wherever it appears later.

Scope of the promise, to keep C's untested surface honest:

- Output is a **subset** of GFM, always valid CommonMark where no
  GFM-only construct is involved. v0.1 emits only CommonMark
  constructs, because that is all the content model has.
- GFM-only constructs are emitted **only** when the content model gains
  the corresponding block or inline (tables first, per
  `spec/format-v0.1.md` §7's deferral). Adding one is a spec change to
  the format, not a change to this decision.
- Consumers may assume a GFM parser suffices, forever. That is the
  entire point of declaring it early.
- The projection is hand-rolled over the block model (S-0002 plan),
  not delegated to a markdown crate; GFM here names the *output*
  contract, not an implementation dependency.

## Consequences

- Easier: agent-side tooling picks a parser once (`pulldown-cmark`,
  `marked`, `markdown-it` with GFM on) and never revisits it; tables
  and task lists land later as content-model work with no CLI contract
  churn; `read`'s output joins `--json`/`--plain` on the stable list.
- Harder: we are advertising constructs v0.1 cannot produce, so the
  golden tests cover only the CommonMark subset until tables exist —
  the GFM half of the promise is unverified by construction. The
  tables-in-docs spec inherits the obligation to make it real.
- Committed to: `read`'s markdown output is a stable public surface.
  Changes to it follow D-0003's format-stability rule — additive only,
  and a dialect change would be a new decision superseding this one.
