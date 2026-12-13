Title: Evidence for slides, sheets and agent image delivery
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: The desktop matrix stayed under 5 MB on three operating systems. The new examples pass strict validation and run offline.

## Scope and evidence

The owner added both slides and sheets to the first release. The
implementation follows the founding proposal's v0.1 lists. Explicit
profile markers preserve the existing unsupported-file behavior. D-0012
through D-0015 remain proposed. See [pending decisions](../open-questions.md).

At 4d6227d all nine jobs passed on PR #1.

* [Native matrix](https://github.com/ClayGendron/opendocs/actions/runs/49129233445)
  measured 4,084,578 bytes for Linux DEB, 3,182,209 bytes for macOS DMG
  and 2,330,384 bytes for Windows NSIS before Actions archive compression.
  Both native round-trip tests passed on all three systems. Each
  installer must be at most 5,000,000 bytes. These are unsigned builds.
* [CLI matrix](https://github.com/ClayGendron/opendocs/actions/runs/49129233503)
  ran cargo install --locked and a validation command on each platform.
* [Core and browser CI](https://github.com/ClayGendron/opendocs/actions/runs/49129233443)
  ran formatting, Clippy, 140 Rust tests, corpus and golden regeneration,
  the real MCP client, the demo, 48 external checks and two adapter
  tests. Fuzz smoke covered scan, validate and read, 256 runs each.
  Browser tests ran the samples with and without JavaScript in
  Chromium, Firefox and WebKit. Check the desktop matrix separately
  from the Svelte controls with simulated transport.

## Measurements

Use `cargo test -p opendocs-core --test interactive -- --nocapture`.
The deck is 10,224 bytes, with 7,658 bytes fixed and a 1.65× ratio.
The workbook is 18,358 bytes, 15,067 fixed and 1.51×. Its proposed
measurement counts literal JSON island text as content. Both pass
strict validation. An empty workbook, tiny practice deck or sparse
fallback can exceed the ratio. The guard still warns. Slide and sheet
runtimes 0.1.1 are 3,344 and 10,834 bytes.

The 10,000-row test imports a two-column matrix, reopens the saved
HTML, checks a SUM of 50,005,000 and exports all rows. Only 200 data
rows appear in the fallback. The browser exercises the same grid used
by the desktop including the far corner IV10000 with fewer than 350
mounted data cells in the test viewport. A Linux plain read of the
full blank rectangle fell from 141,744 KiB peak RSS to 18,476 KiB
after eliminating the two dense matrices and output copy. These are
single-run observations. Native web view performance remains unmeasured.

Using js-tiktoken o200k_base over exact stdout for `read` versus
`read --image-refs`, web-article used 1,627 versus 782 tokens and
estuary-slides used 754 versus 257. The subsequent native image costs
are model-dependent and excluded. The paired comparison of reports
in the earlier benchmark remains unchanged. MCP image content and
original-byte extraction both passed round-trip tests.

The field briefing printed three pages of 1152 × 648 points. Text
extraction confirmed staged content is present and notes are hidden.
Visual inspection confirmed the chart on the second page and slide
number 02 in the selected PNG. The paired workbook's named range
produced 22, and the documentation exercise recalculated to 20 after
the bridge value changed. The CSV contained the revised measurement.

## Publication boundary

The adapter runs the current 39 sidecars, one embedded case, three
skeletons, a budget check and four interactive checks. It verifies an
actual FILE_READ refusal for shs9t0. D-0015's proposed public semantics
require owner approval before migration. The current Rust corpus still
synthesizes R001 for undecodable bytes. No v0.1 release was published.
