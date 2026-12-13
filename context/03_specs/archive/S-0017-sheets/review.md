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

- Ownership. IronCalc saves typed numeric data, including a known-empty
  cache. The browser calculator never changes saved results.
- Contract. Text resembling numbers stays text. Multiline values,
  percentages, invalid ranges, division by zero and case-insensitive
  name removal all received direct checks.
- Scale. Verified 10,000 rows. Plain reads no longer allocate dense
  formula and value matrices. Markdown parses the workbook just once.
- Tests. Added exact TSV quoting and final blank row checks. The
  external adapter checks a mismatched fallback's R015 location.
- Exploratory. Rechecked renames across tabs, named formulas, CSV,
  text-only SUM and COUNT, and script-free sample tables.
