# /context/03_specs

The SPECIFY stage of the pipeline (research → decide → specify → code).
A spec is a small, scoped development effort — small enough to hand to a
single developer (human or agent) to complete, and self-contained enough
to serve as a handoff artifact.

## Naming

```
NNN-kebab-case-slug/
```

- `NNN` is a zero-padded number, sequential across all specs, never reused
- Slug is git-branch-friendly; the feature branch (when one exists) should
  be named `NNN-slug` as well

## Contents

Every spec folder has at minimum:

```
NNN-slug/
  spec.md      # WHAT & WHY — intent, scope, acceptance criteria
  plan.md      # HOW — approach, trade-offs
  tasks.md     # DO — ordered executable task list
```

- **spec.md** is stable: if the spec changes, the work has changed
- **plan.md** is regenerable: can be rewritten if a better approach emerges
- **tasks.md** is disposable: it guides execution, nothing more

Optional: `contracts/` (API shapes, schemas), `data/` (fixtures),
`spike/` (throwaway scripts and their result write-ups), `notes.md`
(scratch; delete on ship). Substantive research does **not** live here —
it goes to `../01_research/` as a dated memo, and the spec links to it.

A small fix can live as `spec.md` alone. The folder groups artifacts, it
doesn't require them.

## Lifecycle — specs are ephemeral

1. A spec is born from a decision (or directly from the roadmap for small
   work); it cites the decisions and research it stands on
2. Draft `spec.md` with `[NEEDS CLARIFICATION]` markers; review until
   markers are resolved and acceptance criteria are testable
3. Write `plan.md` against the spec, following `../04_code/`; generate
   `tasks.md` from the plan
4. Execute; update plan/spec if reality disagrees
5. **On landing, durable residue flows backward**: decisions made during
   implementation → `../02_decision/`, research and benchmark results →
   `../01_research/` — then delete the folder. Git history is the archive.
