# Open questions

Intake for unknowns, undecided calls, and parked work. One line each;
link to where the question lives. Remove entries when resolved (the
resolution lands as a decision, spec, or memo — this file holds no
answers).

## Blocking open specs

- (none)

## Not yet specified or decided

- **`read` emits `data:` URI payloads in full.** The markdown projection
  is faithful, so `web-article.html`'s figure becomes a ~3 KB base64
  blob in the output — in a verb whose entire purpose is sparing agents
  the token cost of raw HTML. Faithfulness and token efficiency are in
  direct tension here; options are eliding to a placeholder, a
  `--media=inline|elide` flag, or leaving it. Surfaced by S-0002; needs
  a call before `read` output is treated as stable.

- **Bare `opendocs` exits 0, `opendocs outline` exits 2.** D-0003 cites
  clap's "any parse error exits 2" approvingly, but a missing
  subcommand currently prints help and succeeds while a missing operand
  is a usage error. Also `--help --json` prints help text rather than an
  envelope. Both are contract calls on a frozen surface — decide and
  record before v1. (Surfaced by the S-0002 review.)

- **Rule attribution for two corruptions.** A `</script>` inside a
  manifest string reports OD-R005 (invalid JSON, not repairable) when
  the real defect is what OD-R013 exists to prevent (repairable); a
  non-UTF-8 file reports a generic read error rather than OD-R001, the
  rule it breaks. Both reject the file correctly; the rule id and repair
  advice are wrong. (Surfaced by the S-0002 review.)

- **Markdown projection hardening (memo item 5) has no spec yet.** The
  correctness-engineering memo (01_research/2026-07-24) recommends:
  vendor the CommonMark/GFM spec corpus + a pass-count ratchet with a
  checked-in known-failure manifest, restructure escaping into
  line-start vs inline rule sets (cmark-renderer style, not a character
  set), and consider merging adjacent identical inline spans at the
  model level instead of the `<!---->` joiner. Open a spec when `read`
  hardening is prioritized; the current round-trip suite is the interim
  guard.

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
  before size positioning is published anywhere public. Early data
  point from S-0001: list-heavy prose fixture measures a 1.48 markup
  ratio — 2% under the then-1.5× ceiling (spec/format-v0.1.md
  Appendix A; D-0007 has since raised the ceiling to 2×).
- Webview divergence audit (WebView2/WKWebView/WebKitGTK + browsers) —
  needs rendered documents, so it follows S-0001 fixtures + a runtime.
- Sheets JSON-island performance spike (10k+ rows virtualized in a
  Tauri webview) — required before committing to Phase 3 (proposal).
- Quarterly true-up cadence: first one due ~2026-10 (see
  context/README.md Maintenance); no owner/reminder mechanism set up.

## Parked ideas

- Fixture regeneration: `spec/fixtures/` is hand-authored (accepted
  trade-off at S-0001 landing), and the agent-prompt block is
  duplicated near-verbatim across the valid fixtures — a drift risk
  once the template evolves. When S-0002+ ships `new`/`repair`,
  regenerate fixtures from tooling and diff against the hand-authored
  versions.

- `dump` and `convert` verbs (recorded in D-0003 as later additions)
- Machine-readable index export (CSV/JSON per Oxide) once INDEX.md
  tooling (S-0003) lands
- Library API extraction from opendocs-core for embedders (post
  verb-stability)
