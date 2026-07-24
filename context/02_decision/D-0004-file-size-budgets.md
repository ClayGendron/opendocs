# D-0004. File size budgets and honest docx positioning

ID: D-0004
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Budgets, not promises — fixed overhead ≤100 KB for doc-type files (≤20 KB web-type), content markup ≤1.5× plain text, never a compressed container; positioning is "within ~2× of docx for typical doc-type files, parity-to-winning for web-type," pending a benchmark spike to replace estimates with measurements.
Informed-by: ../01_research/2026-07-24-pagedjs-runtime-viability.md, ../01_research/2026-07-24-tiddlywiki-lessons.md, ../01_research/2026-07-24-opendocs-proposal.md
Supersedes:
Superseded-by: D-0007 (markup-ratio ceiling clause only: 1.5× → 2×; all other budgets in this record stand)
Implemented-by: ../../spec/format-v0.1.md (S-0001; §11 measurement contract + Appendix A first measurements — benchmark spike still pending); crates/opendocs-core/src/budget.rs (S-0002: §11 made executable, Appendix A numbers unit-pinned)

## Context

The natural target — "at least 50% smaller than docx" — is not winnable
on raw bytes for paged documents, and pretending otherwise would set the
project up to break a promise. docx is zip-compressed XML (text
compresses 3-5×; a blank Word document is ~15-25 KB), while an opendocs
file is deliberately uncompressed text — compression would destroy the
greppable/diffable thesis — and a doc-type file embeds a ≤80 KB runtime
(D-0002). Estimated comparisons (to be verified, see below): a 1-2 page
doc-type letter loses ~4-5× to docx because fixed overhead dominates; long
text documents converge toward ~1.5-2× because semantic HTML's markup
overhead (~1.2-1.5× plain text) is structurally leaner than OOXML's
run-splitting (~10× pre-compression) but zip claws it back; image-heavy
documents are worse still (base64 data URIs cost a fixed +33% vs. zip's
raw binary storage). The web type — the prose default per D-0001 —
changes the small-file math entirely: with no runtime zone, fixed
overhead is theme + manifest + agent prompt only, putting web-type files
at parity with docx at the small end and ahead as documents grow.

## Options considered

- **A. Chase "50% smaller than docx" as a headline target** — appealing,
  but unreachable for doc-type files without abandoning either the
  embedded runtime or uncompressed text; would force dishonest
  benchmarks or a broken promise.
- **B. Compress the container (zip/gzip on disk)** — wins every byte
  comparison and loses the entire thesis: no grep, no diff, no
  read-it-raw. Category error, not a size optimization.
- **C. Budgets we control + honest positioning** — commit to overhead
  ceilings and markup efficiency (the metrics where our architecture is
  structurally strong), state the docx comparison honestly, and let the
  web type win the comparisons that matter.

## Decision

We choose **C**:

- **Fixed overhead budgets** (everything except content):
  - Doc-type files (paged): **≤100 KB** total — runtime ≤80 KB
    (D-0002), theme + manifest + agent prompt ≤20 KB combined.
    Aspirational ~60 KB as the trimmed runtime matures.
  - Web-type files (the prose default): **≤20 KB** total.
- **Content markup efficiency: ≤1.5× the plain-text size** of the
  content. This doubles as the token-efficiency metric for agents — one
  benchmark serves both.
- **Never a compressed container.** On-disk bytes are uncompressed,
  greppable text, permanently. (Transport/backup layers may compress —
  HTML gzips ~4-5× — but that is outside the format.)
- **Positioning language:** "within ~2× of an equivalent docx for
  typical doc-type files, approaching parity as documents grow;
  web-type files at parity or smaller — and the difference buys a
  file that greps, diffs, renders in any browser, and edits itself."
  100 KB is a rounding error on modern storage; opacity is the
  expensive property.
- **Verification:** the numbers above are estimates. A benchmark spike
  (equivalent document pairs — letter, report, manual, image-heavy — as
  real Word docx vs. opendocs mockups, measuring bytes and tokens) must
  replace them with measurements; if measurements contradict the
  positioning language, this record gets superseded, not massaged.
- Budgets are tripwires: breaching one reopens the relevant decision
  (runtime budget → D-0002; overhead/markup → this record) rather than
  being quietly absorbed.
- Future size levers stay on the table, unforced: app-level dedup of
  identical hash-pinned runtimes across documents (TiddlyWiki's
  external-core lesson), and the web type already subsumes the "lean
  export profile" idea.

## Consequences

- Easier: no unwinnable promise to defend; benchmarks can be published
  honestly; the web-type default gives a true size win to lead with;
  size regressions are caught by explicit ceilings.
- Harder: doc-type files will lose small-file byte comparisons to docx
  and we must say so plainly; the ≤1.5× markup budget constrains how
  much structural decoration the format may accrue over time.
- Committed to: the ≤100 KB / ≤20 KB overhead ceilings; ≤1.5× markup
  overhead; uncompressed on-disk format forever; measurement before
  marketing.
