# Interactive formats under review

D-0014 proposes two explicit extensions. Old files that only declare
a reserved type keep the unsupported-type warning and write refusal.
The four zones, HTML envelope, lowercase six-character block ids,
self-contained assets and lock protocol apply unchanged. Pin each
runtime independently in `runtime/office-versions.json`.

## Slide

Set `type` to `slide` and `deck` to `16:9` or `4:3`. The content root
holds one or more sibling sections. A section has a stable id, starts
with an identified h1 and can include text and embedded image blocks
plus at most one identified aside for speaker notes. The projected
view hides notes and reveals children with the odoc-fragment class in
document order. With scripts off the entire sequence remains readable.
Printing includes all fragments and omits notes and controls. Author to
fit the slide. Recheck layout after changing the browser or fonts.
The file in [examples](examples/estuary-slides.html) exercises both
the slide and child identities.

## Sheet

Use `type: "sheet"` and `workbook: 1`. Each tab is a section with a
stable data-odoc id and data-odoc-tab name. A single inert JSON script
of class odoc-sheet-data stores the canonical object. Its keys are
cells (address to raw input), id, name, names (workbook-scoped names
to local ranges), numbers (unformatted numeric results for scratch
calculations) and results (formula values and any other display text
that differs from the input). A text-only tab has an empty numbers
object. Earlier files can omit it until the first recalculation. Use sorted keys, LF, two spaces
per level and escaped less-than signs. A1 coordinates are uppercase,
from A1 through IV10000. Empty cells are absent. Names live with their
tab so the manifest stays immutable.

The table following the script shows at most 200 rows and 16 columns.
Validation regenerates the table from stored results and checks the
whole section. It checks structure and consistency, without recalculating
formula caches. Each native write rebuilds and evaluates the model
in English and UTC with IronCalc 0.9.1. Browser calculations over saved
numbers are temporary. Browser controls and open tabs never serialize
into the file. The [sample workbook](examples/estuary-sheets.html)
includes two tabs and a named range.

For this proposed profile, §11 counts the literal text of data islands
as content when stripping markup. Small or sparse workbooks can still
trip the advisory 2× warning because they duplicate a table. The
profile makes no change to the web and doc measurements.

## Earlier embedded readers

The editor recognizes registered runtime version and digest pairs.
A normal save preserves those pinned bytes. The EARLIER_READER
warning flags files with the older presentation counter or scratch
calculator. Use saved IronCalc results for calculations on those files
and verify slide numbers before sharing. The proposal keeps runtime
migration separate from content edits.
