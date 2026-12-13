Title: Desktop editor v0.1
ID: S-0010
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Open, preview, edit and save web and paged HTML in Tauri 2 and Svelte 5.
Decisions: D-0001, D-0003, D-0005, D-0012

## Scope and acceptance

Use the native picker and keep one file open. Isolate document
HTML, select text by stable id, save through the CLI transaction with
conflict checks. Preserve unsaved edits on failure. Build all three
platform installers on this PR and measure every output against
15,000,000 bytes provisionally. No embedded engine.
[NEEDS CLARIFICATION: final installer limit.] D-0012 is proposed.
The bundled font is a removable preview stylesheet. Removing it does
not alter stored files. Do not distribute installers as a release.
