# Atomic edits

A single write can change several blocks. Use a batch when a partial result would leave the report inconsistent.

## Apply a batch

Download [report.html](../report.html) and run this example in its directory. It creates a separate version with the corrected survey count and a styled follow-up.

```sh
opendocs batch report.html -o revised.html --ops '[
  {"op":"edit","id":"n7nah1","text":"We confirmed 22 nesting pairs along the north bank at low tide."},
  {"op":"restyle","id":"z0e23k","token":"odoc-note"},
  {"op":"insert","after":"z0e23k","tag":"p","text":"Take a second reading from the south bank before noon."}
]'
opendocs outline revised.html
```

Each item uses the same field names as the command without leading dashes. Include a tag on batch inserts and choose only one placement. The JSON array must contain 1 to 256 operations.

## Choose targets

Use IDs from the starting outline. Each step sees the result of prior steps, but a newly inserted ID cannot be a target in the same batch. Keep ancestors and descendants out of the same set of targets and anchors. A missing ID, a deleted anchor or an invalid result aborts the entire write.

`--json` returns `data.ids` in operation order. Use those receipts to plan the next batch.

## Write through a pipe

```sh
opendocs edit - n7nah1 --text "We counted 22 pairs in the estuary after the morning tide." -o - < report.html > draft.html
opendocs validate draft.html
```

Use a new destination for redirection. Shell redirection truncates the destination before opendocs starts. A dash in place of the input file reads stdin. When document bytes go to stdout, diagnostics and any JSON receipt go to stderr. Prefer in-place edits when you need atomic replacement.

## Coordinate writers

Writers take an advisory lock on a persistent sibling such as `.report.html.odoc-lock`. The presence of the file alone does not indicate contention. Leave it in place. The app and CLI cooperate on this lock.

The writer reads under lock, validates, syncs a temporary file in the destination directory and replaces the original. Use regular files. The default wait is zero. `--timeout` in milliseconds overrides `OPENDOCS_TIMEOUT`. A busy file exits with 3. External editors can ignore advisory locks.
