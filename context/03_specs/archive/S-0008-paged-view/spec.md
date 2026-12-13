Title: Pinned pages and cross-engine breaks
ID: S-0008
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Ship a manifest-driven, crash-restoring paginator and a three-engine fixture check.
Decisions: D-0001, D-0002, D-0004, D-0007, D-0012

## Scope and acceptance

Pin the source and SHA-256 and retain the MIT notice. Keep page furniture
out of the file's semantic content. Check unmodified and script-stripped
references in Chromium, Firefox and WebKit. Compare every text line and
page assignment in WebKit and Chromium, including a multipage stress
document. Measure fixed overhead, runtime bytes and markup ratio.
D-0012 is proposed. Revert by removing the optional reader font and
profile checks. No format or grammar change depends on approval.
