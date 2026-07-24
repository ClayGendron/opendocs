# /context/02_decision

The DECIDE stage of the pipeline (research → decide → specify → code).
Decision records: where "we studied X" becomes "we will do Y."

## What belongs here

- A choice that was non-obvious at the time it was made
- A trade-off a future reader would otherwise re-litigate
- A constraint we have committed to (e.g. "no bundled Chromium")

## What does not belong here

- Raw study and evidence (→ `../01_research/`)
- Implementation details (→ `../03_specs/`)
- Conventions that can evolve freely (→ `../04_code/`)

## Naming

```
NNN-short-slug.md
```

Numbered sequentially, zero-padded. Never renumbered, never reused.

## Template

```markdown
# NNN. <Title>

- **Status:** proposed | accepted | superseded by NNN | deprecated
- **Date:** YYYY-MM-DD
- **Deciders:** names
- **Decided by:** human | AI-with-approval

## Context
What forced the decision? What constraints were in play?
Cite the research memos this stands on.

## Options considered
- Option A — pros, cons
- Option B — pros, cons

## Decision
We chose <option> because <reason>.

## Consequences
- What becomes easier
- What becomes harder
- What we are now committed to
```

## Supersession

Never edit an accepted decision. If we change our mind, write a new record
that supersedes the old one and update the old one's status to
`superseded by NNN`.
