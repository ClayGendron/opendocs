# Open questions

Intake for unknowns, undecided calls, and parked work. One line each;
link to where the question lives. Remove entries when resolved (the
resolution lands as a decision, spec, or memo — this file holds no
answers).

## Blocking open specs

- `data-od` ID length (4 vs 6 chars base-36) and collision-on-insert
  policy — blocks S-0001 execution (`[NEEDS CLARIFICATION]` in its
  spec.md)
- Markdown dialect for `read` — CommonMark vs GFM (tables matter once
  sheets exist) — blocks S-0002's `read` verb

## Not yet specified or decided

- **App track has no spec yet.** Tauri 2 + Svelte 5 + shadcn-svelte
  desktop app is a committed parallel track (proposal), but no
  S-record exists for the scaffold. Open one when app work starts;
  its first job is file-open + render of S-0001 fixtures.
- Default theme token set (visual design of `od-theme` v0.1) — S-0001
  ships a minimal set; real design pass unscheduled.
- Slide and sheet runtime decisions — explicitly out of D-0002's
  scope; needed before Phase 2/3.
- D-0004 benchmark spike: real docx-vs-opendocs pairs (bytes + tokens,
  incl. the proposal's markdown-read ≥3×-cheaper tripwire). Must run
  before size positioning is published anywhere public.
- Webview divergence audit (WebView2/WKWebView/WebKitGTK + browsers) —
  needs rendered documents, so it follows S-0001 fixtures + a runtime.
- Sheets JSON-island performance spike (10k+ rows virtualized in a
  Tauri webview) — required before committing to Phase 3 (proposal).
- Quarterly true-up cadence: first one due ~2026-10 (see
  context/README.md Maintenance); no owner/reminder mechanism set up.

## Parked ideas

- `dump` and `convert` verbs (recorded in D-0003 as later additions)
- Machine-readable index export (CSV/JSON per Oxide) once INDEX.md
  tooling (S-0003) lands
- Library API extraction from opendocs-core for embedders (post
  verb-stability)
