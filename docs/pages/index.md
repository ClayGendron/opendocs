# Introduction

An opendocs document is one HTML file. Edit it by hand or with an AI agent, review each change in Git, and open it in any browser.

<!-- example -->

## What makes it editable?

Each heading, paragraph and list item has a short, stable ID. In the example above, the count lives in block `n7nah1`. Move the paragraph anywhere in the report and the same command still finds it.

```sh
opendocs edit report.html n7nah1 --text "We counted 22 nesting pairs along the north bank at low tide."
```

The editor replaces the text inside that paragraph. It leaves the surrounding blocks in place. You can review the change as a one-line Git diff. Inline formatting inside the edited block is replaced with plain text.

## Four formats

| Format | Best for | What the reader sees |
| --- | --- | --- |
| **web** | Notes, articles and guides | One continuous page, with no layout script |
| **doc** | Reports and letters | Paper-sized pages, with a small built-in paginator |
| [**slide**](slides.md) | Presentations and briefings | A deck with notes, staged reveals and keyboard controls |
| [**sheet**](sheets.md) | Tables, calculations and logs | A grid with tabs, saved formulas and CSV export |

Web and doc store the same semantic HTML. With scripts disabled, a paged report flows down the screen. Open the [finished example](../report.html) to see the file that the demo produces.

## Start here

- [Write your first report](first-report.md) from an empty folder.
- [Connect an agent](mcp.md) to the same commands over MCP.
- [Explore the file format](format.md) to build a reader or writer.
