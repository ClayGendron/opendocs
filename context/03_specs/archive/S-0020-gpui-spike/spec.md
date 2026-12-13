Title: Test a native Rust window against opendocs-core
ID: S-0020
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Evaluate production fit with a working, independent GPUI client on Linux.
Decisions: D-0003, D-0013, D-0016

## Scope and acceptance

- Open local web, doc, slide and sheet files in a GPUI application.
  Edit plain text by stable id and cell inputs by sheet address. Save
  explicitly through core and verify edits by reopening the file.
- Test formula recalculation, advisory locking and stale snapshots.
  Exercise the actual native window on a disposable file.
- Measure a stripped, packaged Linux build. Report its scope, platform
  limits, missing product features and recommendation in research.
- Keep production app, release artifacts and document format unchanged.

D-0013 and D-0016 are proposed. Deleting the experiment directory
removes the client and its entire dependency graph from the checkout.
