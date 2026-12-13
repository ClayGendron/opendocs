# D-0005. data-od ID scheme: fixed 6-char base-36, mint with re-roll

ID: D-0005
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: data-od IDs are exactly 6 lowercase base-36 characters, minted uniformly at random by the CLI with re-roll against the document's current ID set; duplicates (merge/paste) are an OD-R009 hard error repaired by re-minting later occurrences; removed IDs are not tombstoned.
Informed-by: ../01_research/2026-07-24-lol-html-capabilities.md, ../01_research/2026-07-24-tiddlywiki-lessons.md
Supersedes:
Superseded-by: D-0007 (attribute spelling only: `data-od` → `data-odoc`; the ID scheme itself stands)
Implemented-by: ../../spec/format-v0.1.md (§9; enforced by OD-R008/OD-R009). PR #1 (S-0006, S-0010, S-0013). S-0015 (PR #1) S-0016 (PR #1)

## Context

D-0001 committed to "short lowercase base-36" IDs unique per document
but left length and collision policy open; S-0001 marked it
`[NEEDS CLARIFICATION]` because the format spec cannot state OD-R008
without it. Within a single document any length is safe — the minter
checks the document's ID set and re-rolls. The real exposure is
*independent* generation meeting later: two git branches each inserting
blocks into the same file, or blocks copied between documents. A
duplicate then surfaces as a validate hard error whose repair reassigns
an ID that agents or external references may already hold.

## Options considered

- **A. 4 chars (36⁴ ≈ 1.7M)** — matches the proposal's `k7f2` examples;
  ~0.6% duplicate odds when two branches each add ~100 blocks — about
  1 in 170 such merges breaks an ID, a real workflow event at agent
  editing volumes.
- **B. 6 chars (36⁶ ≈ 2.2B)** — the same scenario drops to ~5×10⁻⁶;
  costs +2 bytes and roughly one extra token per block.
- **C. Variable 4–8 (hand-authors may use memorable slugs)** — two ID
  styles in the wild and a wider validator rule for marginal benefit.

## Decision

**B.** Exactly 6 characters of `[a-z0-9]`. Minting: uniform random,
checked against the document's current ID set, re-rolled on collision
(bounded retries). Agents never invent IDs — `insert` mints and returns
them. IDs are meaningless, stable for the block's life, and never
renumbered; the only sanctioned reassignment is `repair` resolving a
duplicate (first occurrence in document order keeps the ID; the old→new
mapping is reported). Removing a block frees its ID; no tombstones.

## Consequences

- Easier: cross-branch merges and cross-document copy effectively never
  collide; one fixed shape keeps OD-R008 and grep patterns trivial.
- Harder: IDs are not human-memorable; +2 bytes/block against the
  D-0004 markup budget (measured: still within 1.5× on the S-0001
  fixtures, at 1.48 on list-heavy prose).
- Committed to: the 6-char shape is part of the v0.1 format contract;
  changing it is a format version change, not a tooling choice.
