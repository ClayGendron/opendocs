# opendocs

Write a report with an agent, edit a paragraph by hand and send one HTML file.
The recipient can read it in a browser, offline, even with JavaScript disabled.
A stable `data-odoc` ID on each block lets editors change just that block.

**[Documentation](docs/README.md)** · [Format v0.1](spec/format-v0.1.md) · [Mutation reference](spec/mutations.md) · [Agent guide](skills/opendocs/SKILL.md)

## Try it in two minutes

Download the **CLI release** artifact for your OS from the
[Actions runs](https://github.com/ClayGendron/opendocs/actions/workflows/release.yml).
Extract it to a directory on your PATH. On Unix, run `chmod +x opendocs`
in that directory. You can also build from this checkout with current stable Rust.

```sh
cargo install --locked --path crates/opendocs-cli
```

In a POSIX shell, create a paged report and edit one sentence.

```sh
title=$(opendocs create report.html --type doc --title "Estuary field notes")
line=$(opendocs insert report.html --after "$title" --tag p --text "We counted 18 nesting pairs along the north bank at low tide.")
opendocs edit report.html "$line" --text "We counted 21 nesting pairs along the north bank at low tide."
opendocs outline report.html
opendocs validate report.html
```

Open **report.html** in a browser. Omit `--type doc` for a scrolling web page.
A short heading alone can trigger a markup budget warning. Warnings go to
stderr and the ID still goes to stdout. Use a fresh path to repeat the example.

## Watch an agent write the report

From this checkout with Git, Python 3.11+ and the CLI on PATH, run the scripted MCP
client. It needs no model or API key. On Windows use `.venv\Scripts\python.exe`.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install mcp==1.26.0
.venv/bin/python scripts/demo.py
```

The client writes two sections over stdio, stages the file in a new local Git
repository, finds the survey paragraph by ID and updates the count.
It checks the one-line diff, validates, requests a PNG and opens
`opendocs-demo/report.html` in your default browser. Run
`git -C opendocs-demo diff` to see it again. IDs vary each time.

```diff
-<p data-odoc="n7nah1">We counted 18 nesting pairs along the north bank at low tide.</p>
+<p data-odoc="n7nah1">We counted 21 nesting pairs along the north bank at low tide.</p>
```

Inspect **check.png** for wrapping, clipping and page breaks before delivery.
Capture uses an installed Chrome, Chromium or Edge. Without one, report
**not visually verified**. Use `--no-open --output another-folder` on a server.
Run `opendocs mcp` from your own client to call the same commands as one tool.

## Edit with the desktop app

Download a DEB, DMG or Windows installer from the
[Desktop builds](https://github.com/ClayGendron/opendocs/actions/workflows/desktop.yml).
These are unsigned development builds. Open a file, select a text block,
edit, and save with Ctrl/⌘ S. The app uses the system web view. It shows
the saved file and warns before replacing inline formatting with text.

## Explore the implementation

- Run `cargo test --all-features` for the CLI contract and conformance corpus.
- Run `npm ci`, `npx playwright install --with-deps` and `npm test` for the
  three-browser suite. The [reader profile](spec/reader-profile.md) explains
  font fallback and the limits of page consistency.
- Read the [paired DOCX benchmark](context/01_research/2026-12-13-paired-edit-cost.md).
  The four scripts used 22,021 opendocs tool tokens and 22,446 DOCX tool tokens.
  Both took 24 calls. Two Markdown savings targets were missed.
- Read the [project decisions](context/02_decision/INDEX.md) and [license](LICENSE).
  The four formats include [slides](docs/pages/slides.md) and
  [sheets](docs/pages/sheets.md) under the [proposed profiles](spec/interactive.md).
  Open the [deck](spec/examples/estuary-slides.html) and
  [workbook](spec/examples/estuary-sheets.html) locally to try them.
