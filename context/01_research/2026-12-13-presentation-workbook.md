Title: Extending the four-type model
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: The owner added both slides and sheets. Separate opt-in profiles preserve legacy unsupported files and the web and doc readers.

Clay explicitly requested full slide and sheet implementations on
2026-12-13. Use the first-release lists in the founding proposal,
including notes, fragments, presentation, PNG and PDF for decks, and
multiple tabs, formulas, named ranges, A1, 10k rows and CSV for sheets.
The existing guards deliberately reject writes on reserved type names
alone. Use an explicit profile declaration in addition to the type.
Keep old unsupported cases as tests. D-0001 already describes runtime
zones for both types.

Use heading, paragraph and image editing inside stable section ids.
Slide controls belong to the runtime. Printing hides notes and presents
every fragment. A standalone workbook should open immediately from
saved calculated values. IronCalc 0.9.1 is dual licensed MIT or Apache
2.0 and exposes a native model that can calculate across named tabs.
Simulate the 10,000-row grid before finalizing its viewport. Keep
browser preview independent of native editing. Prior art and scope
come from the founding proposal and RSCode workbench review.
