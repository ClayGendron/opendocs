# D-0012. Rendering profile for the reference writers

ID: D-0012
Status: proposed
Date: 2026-12-13
Owner: Clay Gendron
Decided-by: human
Summary: Package fonts with the viewer and test a conservative authoring profile in two engines.
Informed-by: ../01_research/2026-12-13-rendering-direction.md, ../01_research/2026-07-24-opendocs-proposal.md
Supersedes:
Superseded-by:
Implemented-by: PR #1 (S-0008, S-0010). S-0018 (PR #1)

## Context and options

Clay's engine and size direction is settled. The packaging boundary
remains open. Per-document font data would need approval to supersede
the §3.2 restriction implementing D-0001, plus fresh D-0004 measurements.
System fonts alone vary across platforms.

## Proposal and consequences

Keep the existing file grammar. Bundle a licensed font in the editor
and browser tests. Document a restricted, opt-in CSS profile for the
writers. Compare real breaks in both engines, also test unmodified
files without script. This can be reverted by removing the viewer
stylesheet, asset, test configuration and profile. No document migration.
[NEEDS CLARIFICATION: should a future format allow self-contained font
faces under a new version?] This proposal does not authorize them.
