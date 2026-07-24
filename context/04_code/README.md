# /context/04_code

The CODE stage of the pipeline (research → decide → specify → code).
How we turn specs into strong contributions: conventions for writing code,
conducting code reviews, and evaluating the code we ship. These documents
shape code without constraining what the code *is*.

## What belongs here

- How to make a strong contribution (branch, commit, PR conventions)
- How to conduct a code review (what to look for, how to give feedback)
- How we evaluate our code (quality rubric, testing expectations,
  performance budgets)
- Style and naming conventions (Rust, Svelte)
- Recurring patterns we have converged on, and procedural how-tos
  ("how to add a new CLI verb", "how to add a theme token")

## What does not belong here

- Historical choices and their rationale (→ `../02_decision/`)
- Spec-specific design (→ `../03_specs/`)
- Raw study (→ `../01_research/`)

## Organizing

Prefer one topic per file. Expected shape as the project grows:

```
04_code/
  contributing.md         # how to make a strong contribution
  code-review.md          # how we conduct reviews
  quality-rubric.md       # how we evaluate our code
  rust-style.md
  svelte-style.md
  testing.md
  commits-and-prs.md
  context-maintenance.md  # index generation, CI lint of headers/links,
                          # residue gate, quarterly true-up procedure
```

A convention that matters enough to write down matters enough to have its
own file. These documents are versioned and rarely changed — when one
changes, the change should be deliberate and visible in review.
