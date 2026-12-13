# D-0014. Opt-in deck and workbook profiles

ID: D-0014
Status: proposed
Date: 2026-12-13
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Implement both newly requested formats with explicit profiles, separate trusted runtimes and stable section ids.
Informed-by: ../01_research/2026-12-13-presentation-workbook.md, ../01_research/2026-07-24-opendocs-proposal.md
Supersedes:
Superseded-by:
Implemented-by: S-0016 (PR #1) S-0017 (PR #1) S-0018 (PR #1)

## Proposal

Reserve bare slide and sheet declarations as before. Offer separately
marked profiles to test the owner's requested scope. Use a top-level
deck aspect setting or workbook model version only on the corresponding
type. The current four zones, section ids, document runtime, default
web authoring and version checks remain intact.

## Options and consequences

Reinterpreting all files with a reserved type would remove the old
refusal guard. Requiring explicit opt-in keeps that guard and makes
the experiment reversible by removing the type-specific handlers,
assets and marker recognition. Keep the proposed grammar out of the
stable public conformance contract pending owner ratification.
[NEEDS CLARIFICATION: ratify these profiles for the v0.1 contract or
revise them before release?]

## Workbook implementation option

The [viewport trial](../01_research/2026-12-13-grid-window.md) informs
a two-axis virtual grid, with named ranges local to their data island
and global in scope. Use native IronCalc to commit saved values. Embed
an independent offline formula preview for a stated subset. A full
embedded WASM build would have a different size profile. The proposed
syntax and preview scope are reversible as part of the workbook opt-in.
