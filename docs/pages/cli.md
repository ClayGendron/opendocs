# CLI reference

Use `opendocs COMMAND --help` for the installed syntax. Examples here use IDs from the [downloadable report](../report.html). Get the IDs in your own file with `outline`.

## Read and inspect

```sh
opendocs outline report.html
opendocs read report.html
opendocs read report.html --as html
opendocs read report.html --as json
opendocs validate report.html
opendocs render report.html --out check.png
```

`outline` lists block IDs, depth and tags. `read` defaults to Markdown. Its HTML projection contains content markup. Use the original file to retain the theme and manifest. The JSON projection selects a representation, while the global `--json` flag requests a response envelope. Use a new PNG path each time.

## Write blocks

Each row shows the arguments after `opendocs`. Replace capitalized operands. Text is literal. Use shell quoting for spaces.

| Command | Effect |
| --- | --- |
| `create FILE --title TEXT [--type web\|doc\|slide\|sheet]` | Create a new file. The default is web. Returns the first heading, slide or tab ID. |
| `insert FILE --after ID --tag p --text TEXT` | Add a sibling. Use `--before` for the other side. |
| `edit FILE ID --text TEXT` | Replace all inline content in a leaf with escaped text. |
| `remove FILE ID` | Delete the block and its descendants. |
| `move FILE ID --before OTHER` | Move existing markup. Also accepts `--after`. |
| `restyle FILE ID --token TOKEN` | Replace the class with a style from the manifest. |
| `batch FILE --ops JSON` | Commit up to 256 operations together. |

Insert accepts `p` (default), `h1` through `h6`, `pre`, `li`, `figcaption` and `hr` with empty text. Use a position valid for that tag. A list item needs a list parent.

```sh
opendocs restyle report.html n7nah1 --token odoc-note --dry-run
opendocs move report.html z0e23k --before wramza --dry-run
opendocs remove report.html 6z2hv9 --dry-run
```

## Work with decks and workbooks

Use [slides](slides.md) for section insertion, images, speaker notes, fragments, and PDF or PNG export. The slide section and heading have separate IDs.

Use [sheets](sheets.md) for cell and range commands. Plain get output uses tab-separated fields with CSV-style quoting and one record terminator per row. JSON also contains raw inputs and defined names. Add or rename a tab with `tab`, remove it with `drop-tab`, and manage named ranges with `define` and `undefine`. Use `set-range` for a single atomic matrix write.

## Control a write

Mutations print one ID per operation. Use `-0` for NUL separators, `--dry-run` for a preview, `--timeout 2000` to wait two seconds, or `-o FILE` to write a separate result. A dry run may mint different IDs from the final write. See [transactions](transactions.md).

## Parse results

```sh
opendocs --json outline report.html
opendocs --fail-on-warning validate report.html
```

Success includes `success`, `data` and `warnings`. Check `error.code` on failure. Help and version are plain text. Use `--plain` for line-oriented output, `--color auto|always|never` to choose color and `--quiet` to suppress warning diagnostics. `--fail-on-warning` turns a warning into failure before a mutation commits.

| Exit | Meaning | Response |
| --- | --- | --- |
| 0 | Success, possibly with warnings | Check the warnings array |
| 1 | Operation failed | Inspect the error and correct its cause |
| 2 | Usage error | Check arguments with `--help` |
| 3 | File busy | Retry with a bounded timeout |

## Images

Use [image exchange](images.md) to embed, retrieve and replace images. `opendocs images report.html` lists IDs and types. `read --image-refs` emits short references in Markdown.

## Serve a client

`opendocs mcp` serves one tool over stdio. The [MCP guide](mcp.md) shows how to pass arguments and read the response.
