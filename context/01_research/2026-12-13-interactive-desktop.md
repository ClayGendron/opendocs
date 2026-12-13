Title: One editor for four formats
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Share the workbook grid and the application save protocol, including conflict checks.

The 16-page offline site and the browser tests exercise the same
grid across the three engines. The desktop can mount that grid with
native save callbacks and keep its viewport bounded. Only parsed data
enters that grid. Deck previews continue using isolated iframes.

Keep a single source snapshot under the existing session mutex. Route
slides and sheets through the same lock and expected-source checks.
Reuse the installed-browser exporter and image loader. Count native
calculation and export dependencies against the owner's installer cap.
Use the desktop matrix for native tests and size evidence.
