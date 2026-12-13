Title: Browser capture and the delivery gate
ID: S-0009
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Capture installed-browser PNGs from CLI and MCP and report absence explicitly.
Decisions: D-0002, D-0003

## Scope and acceptance

Capture a full-page PNG with an installed Chromium-family browser over
CDP. No downloads. Return image content via MCP. Surface 'not visually
verified' for an unavailable renderer, and distinguish capture from
human inspection. Pin all three instruction surfaces. Never overwrite
a document with a screenshot.
