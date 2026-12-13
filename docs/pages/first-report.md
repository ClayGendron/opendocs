# Your first report

Create a two-section survey in a POSIX shell. Start in an empty directory with [opendocs installed](install.md). Run these commands in the same shell so the ID variables remain available.

## Create a file

```sh
title=$(opendocs create report.html --type doc --title "Estuary field notes")
```

This writes the page settings, style, agent instructions and first heading. The command prints the heading ID. A short file may warn that markup exceeds twice the length of the text. The warning appears on stderr, so `$title` contains just the ID.

## Add two sections

```sh
survey=$(opendocs insert report.html --after "$title" --tag h2 --text "Morning survey")
count=$(opendocs insert report.html --after "$survey" --tag p --text "We counted 18 nesting pairs along the north bank at low tide.")
visit=$(opendocs insert report.html --after "$count" --tag h2 --text "Next visit")
opendocs insert report.html --after "$visit" --tag p --text "Repeat the count from the footbridge on Friday morning. Bring the tide chart."
opendocs outline report.html
```

Five IDs should appear in the outline. Keep the one for the first paragraph. If you start a new shell, copy its current ID from the outline.

## Correct the count

In this new directory, stage the original file as a local Git baseline. No commit or remote is needed.

```sh
git init -q
git add report.html
opendocs edit report.html "$count" --text "We counted 21 nesting pairs along the north bank at low tide."
git diff -- report.html
```

You should see a single line change and an unchanged ID. Your IDs will differ from this example.

```diff
-<p data-odoc="n7nah1">We counted 18 nesting pairs along the north bank at low tide.</p>
+<p data-odoc="n7nah1">We counted 21 nesting pairs along the north bank at low tide.</p>
```

## Check the page

```sh
opendocs validate report.html
opendocs render report.html --out check.png
```

Open `report.html` in a browser. Inspect the screenshot for both section headings, the corrected count, the running title and the page number. See [visual verification](verification.md) if capture is unavailable.

## Run the full demo

From the repository root, run the scripted agent. It uses a real MCP client, creates its own folder, checks the diff and opens the report. On Windows use `.venv\Scripts\python.exe` for the last two commands.

```sh
python3 -m venv .venv
.venv/bin/python -m pip install mcp==1.26.0
.venv/bin/python scripts/demo.py
```

Use `--no-open` on a headless machine and `--output another-folder` for a second run. Use `--require-capture` to make an unavailable screenshot fail the script.
