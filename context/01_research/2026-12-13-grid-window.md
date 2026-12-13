Title: A bounded worksheet viewport
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: A local WebKit trial scrolled through 10,000 JSON records in 211 ms over 100 synchronous windows.

Measure before committing to the workbook. Load a single JSON island with
A1 through A10000 containing Record 1 through Record 10000, parse it,
then set scrollTop at 100 evenly spaced points over 320,000 CSS pixels.
Rebuild at most 30 rows from five rows above the 500px viewport, position
with translateY, and force a layout read per step. Playwright WebKit on
Linux took 211 ms from parse to final layout, with 21 nodes left at the
bottom including Record 10000. Single run, one column, no formula cost.
This is a browser proxy, not a measurement inside a native Tauri window.
Repeat with the actual multi-column runtime and verify the final cell
and bounded DOM on all three browser engines.

D-0001 requires an embedded formula engine. Use a small independent
arithmetic and aggregates interpreter for explicit what-if previews in
a browser. Recalculate the persisted workbook with native IronCalc on
each transaction. Show unsupported preview operations explicitly. This
keeps a full WASM payload out of each file and allows offline reading
of the full saved results. Keep named ranges inside the appropriate
canonical island so edits leave the protected manifest unchanged.
