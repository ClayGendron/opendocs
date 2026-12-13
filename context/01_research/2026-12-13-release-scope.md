Title: Owner follow-up for the first release
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Clay set 5 MB per installer, required slides and conformance before release, and asked for actual image data for agent clients.

## Scope on 2026-12-13

Clay selected 5 MB per installer. At 389e949 the Linux installer was
2,591,824 bytes, macOS 1,898,050 and Windows 1,439,578. The 5,000,000
byte check leaves 2,408,176 bytes of headroom on the largest. Use
uncompressed installer file length before the CI archive is created.

Clay requires slides and resolution of the external conformance rules
before v0.1 ships. Use the founding proposal for the deck design. Keep
the other deferred formats out of scope. Clay requested images as MCP
image content or local files so agent hosts can process them visually.
Long base64 text costs are documented in the paired-edit-cost study.

## Why font packaging matters

Tested with the PR Playwright build on Linux using doc-minimal at
1,100 CSS pixels. The 60-paragraph reference took five pages in
Chromium and WebKit with either font setting. A second 60-paragraph
test alternated one, two and three repetitions of the survey paragraph
below, prefixed with “Station N. ”. The repeated sentence ended in a
space. Without the reader face, Chromium fit 8, 7, 8, 7, 8, 7, 8, 7
paragraphs per sheet. WebKit used ten sheets of six. Both produced
the same eight sheets with Source Sans 3. The Latin variable WOFF2
is 28,740 bytes, 38,320 as base64 before metadata and licensing.
That exceeds the web overhead limit by itself. Different operating
systems, scripts and fonts can produce different results.

> The survey team inspected the riverbank after the spring flood. They recorded damaged markers, photographed each access path and sent the map to the county office.
