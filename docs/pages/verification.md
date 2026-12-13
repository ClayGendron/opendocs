# Visual verification

A valid document can still have a clipped title or an awkward page break. Check the saved file after the last edit.

## Validate the file

```sh
opendocs validate report.html
opendocs --json outline report.html
```

Review the findings, confirm the block order and check the edited text. Look up rule IDs in the [format specification](../../spec/format-v0.1.md). A warning can accompany exit code 0. Use `--fail-on-warning` when every warning should block delivery.

## Capture the result

```sh
opendocs --json render report.html --out check.png
```

Choose a fresh PNG path. The CLI defaults to `check.png` and refuses to overwrite a file. Capture launches an installed Chrome, Chromium or Edge in a fresh profile. The desktop app uses the OS web view for its interactive preview.

A successful capture sets `data.captured` to true. An unavailable browser yields `NO_CAPTURE`. Report **not visually verified** and include the reason. Do not infer that a saved PNG looks correct from the result code.

## Inspect every page

- Compare the first and last paragraphs against the expected text.
- Check headings, images, line wraps and page breaks at normal reading size.
- Look for accidental blank sheets, overlapping page numbers and clipped edges.
- Correct the source and repeat all checks after changes.

## Give an agent the same rules

The file carries a non-executing agent prompt. The repository includes `AGENTS.md` and `skills/opendocs/SKILL.md` for agent hosts. The MCP tool description repeats the check at the point of use. For clients that support images, inspect the returned PNG directly.
