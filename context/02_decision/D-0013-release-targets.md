# D-0013. First-release targets

ID: D-0013
Status: proposed
Date: 2026-12-13
Owner: Clay Gendron
Decided-by: human
Summary: Enforce 5 MB for each installer and include slide and workbook authoring, image delivery and an external conformance contract in v0.1.
Informed-by: ../01_research/2026-12-13-release-scope.md, ../01_research/2026-12-13-paired-edit-cost.md
Supersedes:
Superseded-by:
Implemented-by: S-0014 (PR #1) S-0015 (PR #1) S-0018 (PR #1) S-0019 (PR #1) S-0020 (PR #1)

## Scope

The owner's follow-up replaces the provisional 15 MB planning number.
Use 5,000,000 bytes for each installer on disk. Continue using OS views.
The owner also requires slides and resolution of the corpus questions
for v0.1, and a way for agents to consume images as images.
The subsequent request to fully build out sheets expands the original
scope. See [the workbook follow-up](../01_research/2026-12-13-presentation-workbook.md)
and proposed D-0014 for the implementation boundary.

## Trade-offs

A per-OS budget could accommodate runtime growth but would complicate
comparisons. The previous 15 MB target gave weaker feedback. Require a
successful job for each platform on every PR. Keep image exchange
additive so existing Markdown consumers can continue to use full data.
Record any format amendment separately. This record remains proposed
under the branch policy. The build check is a reversible CI setting.
