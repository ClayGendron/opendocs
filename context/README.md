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
  README.md        # this map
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
- **`03_specs/`** — **ephemeral by design.** Born from decisions, small
  enough for one developer (human or agent), self-contained enough to hand
  off. When a spec lands, its durable residue flows *backward* — decisions
  made during implementation → `02_decision/`, research done along the way
  → `01_research/` — and then the spec is deleted. Git history is the
  archive.
- **`04_code/`** — versioned, rarely changed, and the directory the other
  three must obey when work turns into code. Holds how to make strong
  contributions, how to conduct code reviews, and how we evaluate our code.

The backward-flow rule is the key design point: it is what makes specs
safely deletable and keeps `02_decision/` and `01_research/` as the
permanent memory.

## Clarification over guessing

When authoring any document here, mark uncertainty explicitly:

```
[NEEDS CLARIFICATION: which selector syntax — CSS-ish, block IDs only, or both?]
```

Never silently guess. The marker is a first-class citizen and should be
surfaced in reviews.

## Conventions

- Plain Markdown, no proprietary formats
- Each document has a simple header: title, status, date, owner
- Cross-reference liberally with relative links
- Prefer small, focused documents over monoliths
- `01_research/` is append-mostly; `02_decision/` is append-only
  (supersede, don't rewrite)
