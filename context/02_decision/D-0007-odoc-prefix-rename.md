# D-0007. Project prefix is `odoc`, not `od` — full rename, ceiling raised

ID: D-0007
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human
Summary: Every `od` surface renames to `odoc` — `data-odoc`, `odoc-*` zone ids, `--odoc-*` theme tokens, `odoc-*` utility classes, `ODOC-R` rule ids — and the D-0004 markup-ratio ceiling rises from 1.5× to 2×, because the rename measurably moves the web-article fixture from 1.484 to 1.508 and a ceiling that spelling can breach was set too tight. Executed by S-0005.
Informed-by: the measurement recorded in this file (2026-07-24, against spec/fixtures/web-article.html, §11 formula)
Supersedes: D-0004 (markup-ratio ceiling clause only: 1.5× → 2×); the literal `od` spellings quoted in D-0001 and D-0005 (their substance — zones, constraints, ID scheme — stands unchanged)
Superseded-by:
Implemented-by: S-0005 (2026-07-24) — spec/format-v0.1.md, all fixtures (incl. re-pinned stub-runtime hashes), crates, goldens, fuzz assets; re-measured numbers in spec Appendix A (S-0005 verification block: web-article 1.48 → 1.51 against the 2× ceiling). PR #1 (S-0006, S-0008, S-0011, S-0013).

## Context

`od` was the working shorthand from the proposal onward: `data-od`,
`od-content`, `--od-*`, `OD-R001`. It has two problems. It does not read
as "opendocs" to anyone who wasn't in the room, and it collides with
`od(1)` — the coreutils octal-dump tool that has owned those two letters
in Unix muscle memory since Version 1. A format whose CLI lives in pipes
should not brand itself with another pipe tool's name. `odoc` is still
short, reads as "open doc", and is unambiguous. (It is also the name of
OCaml's documentation generator; judged an acceptable, far-smaller
collision — different ecosystem, not a coreutils binary.)

Decided while S-0002 is active but unlanded and nothing has been
published externally: the rename will never again be this cheap.

## The budget collision, measured

Renaming `data-od` → `data-odoc` adds 2 bytes per block element — the
one place where bytes multiply by frequency. Measured on the fixtures
(formula: §11 of spec/format-v0.1.md — content-zone bytes minus data-URI
payloads, over decoded plain text):

- web-article today: 5575 content bytes, 1294 media, 2884 text →
  **ratio 1.484**
- after the rename (31× `data-od`, 1× `od-content`, 2× `class="od-*"` →
  +68 bytes): **ratio 1.508** — over D-0004's 1.5× ceiling.

Three options were put to the owner with the numbers: (a) full rename
and raise the ceiling; (b) rename everything except `data-od`; (c) full
rename and let the fixture trip the warning. **Clay chose (a)**: uniform
naming is worth ~1.6% more markup bytes per block element, and a ceiling
that a two-byte attribute rename can breach was set with less headroom
than the measurement noise it guards against. Clay then set the new
ceiling at **2×** rather than a minimal bump: 1.55 would leave the same
trap re-armed for the next attribute or feature (tables will add
markup), while 2× still catches what the tripwire exists to catch —
structural bloat (OOXML-style run-splitting measures ~10×
pre-compression) — and aligns with D-0004's own external positioning,
which was always "within ~2× of docx." The trade-off, stated plainly:
the ceiling no longer enforces the "semantic HTML markup ≈1.2–1.5×
plain text" narrative; that becomes a measured observation (Appendix A)
rather than a budgeted promise.

## Decision

1. All format and tool surfaces spell the prefix `odoc`:
   - block ID attribute: `data-odoc` (D-0005's scheme — 6-char base-36,
     mint-with-re-roll — is unchanged)
   - zone ids: `odoc-runtime`, `odoc-theme`, `odoc-manifest`,
     `odoc-agent-prompt`, `odoc-content`
   - theme tokens: `--odoc-*`; utility classes: `odoc-*`
   - rule ids: `ODOC-R001`..`ODOC-R016`, same numbers, same meanings
     (the "an id never changes meaning" rule in §1 is about meaning;
     nothing has been published outside this repo)
2. D-0004's markup-ratio ceiling is 2× (that clause superseded here;
   every other D-0004 budget — 20 KB/100 KB overhead, no compression,
   docx positioning — stands).
3. `spec/format-v0.1.md` is edited in place, staying v0.1: the spec has
   never shipped beyond this repo, so a version bump would imply an
   external audience that does not exist. Appendix A is re-measured in
   the same change.
4. Historical documents (research memos, accepted decision prose,
   archived specs, the ledger) are **not** rewritten — they correctly
   record what the spellings were when written.

## Consequences

- S-0005 executes the rename across spec, fixtures, crates, goldens,
  and fuzz assets; it must land before S-0004 authors any new corpus
  cases, and after S-0002 archives (renaming under an active spec's
  review would churn its goldens mid-review).
- Every byte-pinned number in Appendix A and `opendocs-core::budget`
  tests changes; re-pinning them against re-measurement is part of the
  rename, not drift.
- The CLI binary stays `opendocs`. `odoc` as a *binary or alias* would
  collide with OCaml's odoc on PATH; shorthand in prose and format
  tokens does not.
