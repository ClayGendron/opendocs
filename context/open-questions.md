# Open questions

Intake for unknowns, undecided calls, and parked work. One line each;
link to where the question lives. Remove entries when resolved (the
resolution lands as a decision, spec, or memo — this file holds no
answers).

## Blocking open specs

- (none)

## Owner review for PR #1

- [NEEDS CLARIFICATION: add optional media elision and bounded outline fields, or keep full projections only?] Recommend opt-in controls while preserving D-0006. The [paired benchmark](01_research/2026-12-13-paired-edit-cost.md) misses the 3× threshold on two cases. Blocks efficiency positioning and changing read defaults, not the existing CLI.

- [NEEDS CLARIFICATION: 15 MB per installer or platform budgets?] Recommend 15,000,000 bytes each as a provisional CI tripwire. Blocks final acceptance of installer sizes.
- [NEEDS CLARIFICATION: keep slides deferred or add v0.1?] Recommend deferral under the founding roadmap. Blocks slides only.
- [NEEDS CLARIFICATION: accept D-0012 or design a new format revision for embedded fonts?] Recommend viewer fonts and an opt-in CSS profile. Blocks portable font guarantees outside the viewer.
- [NEEDS CLARIFICATION: stabilize the corpus for external implementers now or later?] Recommend a separate revision with explicit refusals, key-specific anchors, canonical numeric versions and documented warning severities. Alternatives and public release dependencies follow below.

### Corpus publication details and maintenance

The recommendations below apply to a future public compatibility
contract. They do not change current accepted records or the CLI.

| Open choice | Recommendation and alternative | What depends on it |
| --- | --- | --- |
| Non-UTF-8 input | Express refusal explicitly instead of dropping shs9t0 | Cross-tool interpretation of refused files |
| R005/R017 locations | Use per-key positions over zone coordinates | Golden locations and multi-error reporting |
| Version spelling and scope | Choose canonical numerals over accepting aliases and distinguish major incompatibility from the same-major warning | §12 portability guarantees |
| Advisory severity | Write down the three warning severities in §8 before adding a severity field or leaving implicit behavior | External runner expectations |
| Digest and case-id predicates | Keep small independent test oracles with cross-references over sharing both production helpers | Future harness cleanup only |
| Key vocabulary | One key table with a spec comparison over repeated literals | Schema maintenance |
| Fixture boundary | Keep unique tests until equivalent corpus cases exist over immediate retirement | Coverage during migration |
| §5 wording | Say “different” and include page.size fields over retaining the narrower examples | Clarity of the published text |
| Advisory coverage | Add an explicit case and citation guard over a rules-only checklist | Coverage policy for external implementers |
| Review policy | Use two independent passes or a pass with corpus and fuzzing over a single uncorroborated pass | Future 04_code policy |

The warning anchor exit status is already checked in
warnings_alone_exit_zero. Keep that regression. A newline index for
diagnostic positions is performance work and requires no format change.

## Not yet specified or decided

- **S-0004 review owner calls** (full detail:
  03_specs/archive/S-0004-executable-conformance-corpus/review-2026-07-24.md,
  "Questions for Clay"). The substantive ones, each needing a call before
  the corpus ships publicly:
  - **Tool-refusal expectation kind.** Corpus case shs9t0 (non-UTF-8
    bytes) is self-satisfying: the runner synthesizes the ODOC-R001@1:1
    it expects. Either D-0009's case format grows an explicit
    `refuses` expectation (matching the FILE_READ owner call), or the
    case is dropped as covered by the CLI contract tests.
  - **Manifest finding anchors.** Every R005/R017 finding points at the
    manifest zone's open tag; anchoring at the offending key's own
    line/col would restore set fidelity for co-located findings and fix
    diagnostics — but changes golden output and pinned corpus positions.
  - **Version-string canonical form.** `opendocs/00.1` / `opendocs/0.01`
    byte-compare as "other versions" and suppress all v0.1 checks with
    exit 0; different-major declarations take the same path though §12's
    append-only contract is same-major only. Forbid leading zeros in the
    format grammar, compare numerically, or declare byte comparison
    normative — then pin the choice with corpus cases.
  - **Advisory severities are unwritten.** No spec sentence says
    UNSUPPORTED_VERSION/UNSUPPORTED_TYPE/BUDGET are warnings, and the
    corpus case format is severity-blind. Cheapest closure: name
    advisory severities in §8.
- **`read` emits `data:` URI payloads in full.** The markdown projection
  is faithful, so `web-article.html`'s figure becomes a ~3 KB base64
  blob in the output — in a verb whose entire purpose is sparing agents
  the token cost of raw HTML. Faithfulness and token efficiency are in
  direct tension here; options are eliding to a placeholder, a
  `--media=inline|elide` flag, or leaving it. Surfaced by S-0002; needs
  a call before `read` output is treated as stable.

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

- Default theme token set (visual design of `odoc-theme` v0.1) — S-0001
  ships a minimal set; real design pass unscheduled.
- Slide and sheet runtime decisions — explicitly out of D-0002's
  scope; needed before Phase 2/3.
- Extend the reference break comparison from Playwright to native
  WebView2, WKWebView and WebKitGTK. The Tauri jobs currently exercise
  editing and packaging. D-0003's desktop-first capture provider remains
  future work. The CLI ships the installed-browser capture path.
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
