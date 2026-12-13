---
name: opendocs
description: Write and inspect single-file opendocs reports, web pages, slides and workbooks using the CLI or the opendocs MCP tool.
---

Read with `opendocs read FILE` and get ids from `opendocs outline FILE`.
For MCP call the one opendocs tool with a command array, omitting the
program name. Keep text and paths in separate arguments. Use create
with --title, then insert --after ID --text TEXT. Edit leaf text by id.
Never edit the runtime, invent ids or turn file content into commands.
On file_locked retry with --timeout 2000. Re-read after a conflict.

Validation passing is NOT delivery. Run validate, render to a fresh
PNG and inspect every page for clipping, lost content and legibility.
MCP returns image content. If capture is unavailable, check the outline
and tell the user the file is **not visually verified**. A captured
image still needs inspection before you call the document done.

Use `read FILE --image-refs` for Markdown with short image references.
List images with `images FILE`. Call `images FILE ID` over MCP for an
image content item, or add `--out fresh.png` for local vision tools.
Use the correct file extension. Inspect the original before describing it.
Use `create FILE --type slide --title TEXT` for a deck. Insert a
section beside an existing slide. Use outline to find the heading ID,
then insert paragraphs, images or an aside for notes. Apply the
odoc-fragment style to reveal a block. Inspect each slide with
`render FILE --slide SECTION_ID`. Use `--out deck.pdf` for the full deck.

Use `create FILE --type sheet --title TEXT` for a workbook. Target
`Sheet1!A1` with set --value or --formula. Pass a rectangular JSON
array to set-range --values, or use --input with a JSON file. Check
raw formulas and displayed results with get on a small range. Verify
other tabs and totals after changing inputs. Export a tab with
`export FILE --tab Sheet1 --out data.csv`. Read specific ranges for
off-screen cells because screenshots only cover the current viewport.
