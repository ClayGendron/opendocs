# /context/02_decision

The DECIDE stage of the pipeline (research → decide → specify → code).
Decision records: where "we studied X" becomes "we will do Y."

## What belongs here

- A choice that was non-obvious at the time it was made
- A trade-off a future reader would otherwise re-litigate
- A constraint we have committed to (e.g. "no bundled Chromium")

**Significance test:** a decision record is warranted only when the
choice materially affects architecture, operations, or long-term
maintainability. Anything below that bar is a code-review comment or a
line in `../04_code/` — sprawl from trivial records buries the signal.

## What does not belong here

- Raw study and evidence (→ `../01_research/`)
- Implementation details (→ `../03_specs/`)
- Conventions that can evolve freely (→ `../04_code/`)

## Naming

```
D-NNNN-short-slug.md
```

`D-NNNN` is the decision's stable ID: zero-padded, sequential, never
renumbered, never reused. Use the ID verbatim in every cross-reference
(`per D-0042 …`) so grep finds the record and all its citations.

## Template

```markdown
# D-NNNN. <Title>

ID: D-NNNN
Status: proposed | accepted | superseded | rejected | withdrawn
Date: YYYY-MM-DD
Owner: <name>
Decided-by: human | AI-with-approval
Summary: <one line — the decision itself>
Informed-by: <research memo links>
Supersedes: D-NNNN          (when replacing an earlier decision)
Superseded-by: D-NNNN       (set on the old record, same commit)
Implemented-by: <S-NNNN / PR links, filled in as specs land — or empty>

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

`INDEX.md` is generated from these headers; superseded records are
listed in their own section so no reader mistakes them for current.
Never hand-edit the index.

## Decision status vs. implementation status

These are **separate state machines** (Rust's RFC process is the cautionary
tale — accepted RFCs whose implementation status was unknowable). `Status:`
tracks only the decision. `Implemented-by:` tracks reality: it is filled in
when a spec lands (part of the spec's residue gate, see `../03_specs/`).
An *accepted* decision with an empty `Implemented-by:` after a few months
is either stalled (note it) or being silently ignored (supersede it) —
the quarterly true-up checks for these.

## Supersession

Never edit an accepted decision's substance. If we change our mind, write
a new record. Supersession is **bidirectional and atomic**: the commit
that adds the new record with `Supersedes: D-NNNN` also updates the old
record's `Status:` to superseded and sets its `Superseded-by:`. Half-linked
supersession chains are the most common way ADR collections rot.
