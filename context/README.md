# /context

The durable memory of this project. Everything an AI agent or a new human
contributor needs to understand **what** we're building, **why**, and **how
we build it** — separated from the code itself.

Code is a build artifact of this context. When code and context disagree,
fix the code (unless the context is demonstrably wrong, in which case fix
the context first).

## The pipeline

We work **research → decide → specify → code**. Each directory is one
stage:

```
context/
  README.md          # this map
  open-questions.md  # intake: unknowns, undecided calls, parked ideas
  00_prior_art/    # scratch: shallow clones of repos under study (git-ignored)
  01_research/     # RESEARCH — dated memos: study done before changing opendocs
  02_decision/     # DECIDE — decision records: point-in-time choices, append-only
  03_specs/        # SPECIFY — small, scoped development efforts
  04_code/         # CODE — how we contribute, review, and evaluate code
```

## Lifecycle rules

The directory names matter less than the flow contract between them:

- **`00_prior_art/`** — not a pipeline stage; a git-ignored scratch area
  for shallow clones of repos we study. Clones are disposable — what we
  learn from them lands in `01_research/` as dated memos.
- **`01_research/`** — append-mostly, date-prefixed (`YYYY-MM-DD-slug.md`),
  never edited after the fact (supersede with a newer memo). Raw study of
  precedent, benchmarks, landscape. A research memo commits us to nothing.
- **`02_decision/`** — append-only decision records. Each cites the
  research it stands on and names what it supersedes. Where "we studied X"
  becomes "we will do Y."
- **`03_specs/`** — working documents, not durable memory. Born from
  decisions, small enough for one developer (human or agent),
  self-contained enough to hand off. Open specs live in `active/`. When
  a spec lands, its durable residue flows *backward* — decisions made
  during implementation → `02_decision/`, research done along the way
  → `01_research/` — and then the folder moves to `archive/`, which is
  historical record only, never current guidance.
- **`04_code/`** — versioned, rarely changed, and the directory the other
  three must obey when work turns into code. Holds how to make strong
  contributions, how to conduct code reviews, and how we evaluate our code.

The backward-flow rule is the key design point: it is what lets specs
retire without taking knowledge with them, and keeps `02_decision/` and
`01_research/` as the permanent memory — an archived spec is never the
place to learn the current position.

## Clarification over guessing

When authoring any document here, mark uncertainty explicitly:

```
[NEEDS CLARIFICATION: which selector syntax — CSS-ish, block IDs only, or both?]
```

Never silently guess. The marker is a first-class citizen and should be
surfaced in reviews.

## Document headers and IDs

Every document starts with a plain-text header block (PEP-style, no YAML)
with a **closed** status vocabulary — each directory's README defines its
exact fields and enum. Two rules apply everywhere:

- **Stable IDs are grep-able tokens.** Decisions are `D-NNNN`, specs are
  `S-NNNN` — zero-padded so lexical sort equals numeric sort, and used
  verbatim in filenames, headers, and every cross-reference, so
  `grep -r "D-0042"` finds the record and everything that cites it.
- **Every document carries a one-line `Summary:`** near the top so grep
  hits and generated indexes get a human-readable gloss.

## Indexes — the entry point, especially for agents

Each pipeline directory gets a generated index (`INDEX.md` in
`01_research/` and `02_decision/`; the append-only ledger `LOG.md` in
`03_specs/`) listing ID, title, status, owner, superseded-by, and the
one-line summary. Indexes are **never hand-edited** — they are built from
document headers, so they cannot drift from the files. (The generator +
CI checks are planned tooling; until they exist, regenerate by hand as
part of the change that adds or restatuses a document.)

Readers — human or agent — start at the index, not by scanning the
corpus. The iron rule for agents: **never treat a superseded, obsolete,
or withdrawn document as current.** Status banners in the index and
`Superseded-by:` headers exist precisely so a search hit on an old
document cannot be mistaken for the current position.

## Maintenance

- **Quarterly true-up** (owner: whoever tends `context/`, agent-assisted):
  expire `proposed` decisions and `open` specs that have gone stale
  (→ withdrawn / abandoned, never silent rot); sample accepted decisions
  against the code for silent reversals; mark obsolete research memos
  with a status change + pointer instead of deleting them.
- **CI checks, in priority order** (to be built; the contract holds
  regardless): header-schema lint incl. bidirectional supersession links,
  index regeneration fail-if-dirty, internal link check, spec-archival
  residue gate. See `04_code/context-maintenance.md` (planned) for the
  procedures.

These practices come from studying systems that survived decades at the
scale we expect (PEPs, IETF RFCs, KEPs, Oxide RFDs) — see
`01_research/2026-07-24-maintaining-context-systems-at-scale.md`.

## Conventions

- Plain Markdown, no proprietary formats
- Cross-reference liberally with relative links, always naming IDs in text
- Prefer small, focused documents over monoliths
- `01_research/` is append-mostly; `02_decision/` is append-only
  (supersede, don't rewrite)
- Records live here, in git, next to the code they govern — never in a
  wiki
