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

- **Three small spec-amendment candidates from S-0002** (each edits
  normative text, so each is a decision; S-0005 edits the spec anyway
  and could carry them if decided): (1) §3.2 says "selectors beginning
  with `#od-content`", which literally permits `#od-contentious` — the
  code reads it as "`#od-content` + end/combinator/whitespace/pseudo";
  tighten wording or loosen code. (2) Non-rule diagnostic codes
  (`BUDGET`, `UNSUPPORTED_TYPE`) are a public surface with no spec
  line documenting the namespace split. (3) `MAX_NESTING_DEPTH = 256`
  is a tool-side limit with no spec basis (now enforced at parse
  time); either the spec grows a nesting bound or documents the tool
  limit. D-0009 (S-0004's corpus-format record) is a natural home for
  all three.

- **`04_code` review policy is unwritten.** The two-pass evidence memo
  (01_research/2026-07-24-two-pass-adversarial-review.md) recommends:
  parser/validator specs need two independent adversarial passes, or
  one pass plus structural defenses (fuzzing, corpus). Codify when
  `04_code/` standards are written.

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
