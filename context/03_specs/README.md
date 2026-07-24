# /context/03_specs

The SPECIFY stage of the pipeline (research → decide → specify → code).
A spec is a small, scoped development effort — small enough to hand to a
single developer (human or agent) to complete, and self-contained enough
to serve as a handoff artifact.

## Naming

```
S-NNNN-kebab-case-slug/
```

- `S-NNNN` is the spec's stable ID: zero-padded, sequential across all
  specs, never reused — even after the folder is deleted, the ID lives on
  in `LOG.md` and in any `Implemented-by:` headers that cite it
- Slug is git-branch-friendly; the feature branch (when one exists) is
  named `S-NNNN-slug` as well

## Contents

Every spec folder has at minimum:

```
S-NNNN-slug/
  spec.md      # WHAT & WHY — intent, scope, acceptance criteria
  plan.md      # HOW — approach, trade-offs
  tasks.md     # DO — ordered executable task list
```

- **spec.md** is stable: if the spec changes, the work has changed
- **plan.md** is regenerable: can be rewritten if a better approach emerges
- **tasks.md** is disposable: it guides execution, nothing more

`spec.md` starts with a plain-text header:

```
Title: <title>
ID: S-NNNN
Status: open | landed | abandoned
Date: YYYY-MM-DD
Owner: <name>
Summary: <one line — what this spec delivers>
Decisions: <the D-NNNN records this implements>
```

Optional: `contracts/` (API shapes, schemas), `data/` (fixtures),
`spike/` (throwaway scripts and their result write-ups), `notes.md`
(scratch; delete on ship). Substantive research does **not** live here —
it goes to `../01_research/` as a dated memo, and the spec links to it.

A small fix can live as `spec.md` alone. The folder groups artifacts, it
doesn't require them.

## Lifecycle — specs are ephemeral

1. A spec is born from a decision (or directly from the roadmap for small
   work); its `Decisions:` header cites the D-records it stands on
2. Draft `spec.md` with `[NEEDS CLARIFICATION]` markers; review until
   markers are resolved and acceptance criteria are testable
3. Write `plan.md` against the spec, following `../04_code/`; generate
   `tasks.md` from the plan
4. Execute; update plan/spec if reality disagrees
5. On landing (or abandonment), run the **residue gate** below, then
   delete the folder. Git history is the archive.

## The residue gate — deletion is earned, not free

Nobody extracts residue voluntarily at spec #900, so it is a gate: the
commit/PR that deletes a spec folder MUST:

1. **Update `Implemented-by:`** on every decision listed in the spec's
   `Decisions:` header (this is how implementation status stays true)
2. **Flow durable residue backward** — decisions made during
   implementation → `../02_decision/`, research/benchmark results →
   `../01_research/` — or explicitly state "no durable residue" in the
   ledger line and commit message
3. **Append one line to `LOG.md`** (see below)

A spec-folder deletion that does none of these is an incomplete change.
(A CI check enforcing this is planned tooling.)

## LOG.md — the append-only spec ledger

One line per spec, appended when the spec is opened and completed when it
closes:

```
S-NNNN | title | opened YYYY-MM-DD | landed/abandoned YYYY-MM-DD | landing PR/commit | residue → D-NNNN / memo / none
```

The ledger is what makes deletion safe at scale: it preserves the number
space, answers "was there ever a spec about X?" in one file read (for
humans and agents alike), and gives archaeologists the commit to start
from in git history. ~1000 specs is still one readable, greppable file.
Append-only: never rewrite existing lines except to fill in a close-out.
