# Review and disposition

The five lenses covered 389e949..7019ee5 (S-0014 through S-0018),
7019ee5..991daae (S-0019 and fixes) and 991daae..4d6227d (follow-up).
The workflow checker verified each scope against Git. Independent
read-only Codex reviewers checked ownership, contracts, scaling, tests
and ordinary exploratory use. The Claude Workflow runner and its
model-specific panels were unavailable. Corrections were verified
by direct reproduction, independent review and regression tests.
See [measured results](../../../01_research/2026-12-13-interactive-results.md).
The native matrix tests the session and builds installers. The browser
suite drives the compiled frontend with simulated native commands.

- Ownership. The CLI and desktop share signature recognition.
- Contract. MCP and disk return the same original image. Retained
  complete Markdown unless the caller requests references.
- Scale. Measured both Markdown projections separately from vision.
- Tests. Checked no-overwrite, failure rollback, type mismatch,
  escaped alt text, stable replacement and native content.
- Exploratory. Extracted the deck's SVG and round-tripped its bytes.
