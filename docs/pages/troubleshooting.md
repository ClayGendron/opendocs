# Troubleshooting

Start with `opendocs --json validate FILE`. Check the exit code, error and warnings before trying another write.

## The file is busy

Exit 3 indicates a writer already holds the advisory lock. Retry the same command with `--timeout 2000` and read the latest outline. Leave the lock file alone. If the desktop editor reports a changed file, save a copy of your draft text before reopening.

## An ID is missing

Run `opendocs outline report.html` on the current version. IDs in a newly generated report differ from the examples. An ID removed by a previous step cannot anchor another operation. Split a batch if the next step needs a newly minted ID.

## A short file has a budget warning

The content wrapper and heading can outweigh a few words. Check the final report after adding the intended text. If a complete report still exceeds the ceiling, inspect repeated wrappers and unused theme rules. See [size budgets](performance.md).

## The page looks different

A web file scrolls. A doc file also scrolls when scripts are disabled or the runtime restores the original content. Confirm the file type, check for runtime hash findings and compare the available fonts with the [reference profile](pagination.md). Restore modified runtime bytes from the original file.

## No screenshot appears

Inspect `data.captured` and `warnings`. Confirm an installed supported browser can launch locally. Choose an unused path ending in `.png`. An MCP render without an output path returns image content to the client. When capture is unavailable, label the file **not visually verified**.

## An MCP command fails

Pass a command array without a leading `opendocs`. Check the server working directory and use absolute paths if needed. Put every multiword argument in one array item. A raw dash stream or a nested server request returns `MCP_TRANSPORT`.
