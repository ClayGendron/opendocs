# /context/01_research

The RESEARCH stage of the pipeline (research → decide → specify → code).
Research we do **before** updating opendocs: study of precedent, prior art,
libraries, benchmarks, and the landscape. A research memo commits us to
nothing — it exists so decisions can cite evidence instead of vibes.

## Naming

```
YYYY-MM-DD-kebab-case-slug.md
```

Date is the date the research was completed, not started.

## Header block

Every memo starts with a plain-text header (no YAML):

```
Title: <title>
Status: draft | complete | superseded | obsolete
Date: YYYY-MM-DD
Owner: <name>
Summary: <one line — what this memo found>
Superseded-by: <memo filename>   (only when status is superseded)
```

`INDEX.md` is generated from these headers — keep them accurate; never
hand-edit the index.

## Rules

- **Append-mostly.** Never edit a memo after the fact — if the picture
  changes, write a newer memo that supersedes it and link back. The only
  post-hoc edits allowed are header-status changes (superseded/obsolete)
  with a pointer to what replaced it — "this no longer holds, see X"
  beats silence.
- Every memo states what question it set out to answer.
- Distinguish observed facts (with sources) from maintainer claims and from
  our own speculation. Press releases and vendor docs are self-reporting.
- Benchmarks include enough method detail to be rerun.
- Studying a repo? Shallow-clone it into `../00_prior_art/` (git-ignored,
  disposable) and record findings here, naming the repo and the commit
  studied.
- A memo that leads to a choice should end up cited by a record in
  `../02_decision/`.

## What does not belong here

- Choices ("we will use X") — that is a decision record (`../02_decision/`)
- Implementation planning (→ `../03_specs/`)
- Scratch notes for an active spec (keep those in the spec folder; promote
  anything durable here as a dated memo when the spec lands)
