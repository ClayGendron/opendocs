# opendocs

An open document format: single-file HTML for docs, slides, and sheets
that is **editable by both AI agents and humans** (Rust CLI/MCP +
Tauri/Svelte desktop app) and **viewable anywhere** — any browser, no
toolchain, no install. Plain text on disk: greppable, diffable,
self-describing. Apache-2.0.

## Hard constraints — do not re-litigate; supersede instead

Accepted decision records in `context/02_decision/` govern. Highlights:

- **No bundled browser engine, ever** (no Chromium). Small app + CLI
  bundles. Pixel-identical cross-engine rendering is a stated non-goal.
- **Four file types** (`manifest.type`): `web` (pageless, the prose
  default) | `doc` (paged) | `slide` | `sheet`. web and doc share one
  content model; conversion never touches the content zone. (D-0001)
- **Four zones in fixed order**: pinned runtime (absent in web-type),
  theme tokens + JSON manifest, agent-prompt block, semantic content
  where every block has a stable unique `data-odoc` ID. Seven authoring
  constraints (explicit end tags, canonical quoting, `<` JSON
  escaping, …) exist because the lol_html streaming rewriter demands
  them — format and edit engine are co-designed. (D-0001)
- **Runtime**: trimmed Paged.js-derived paginator, ≤80 KB, hash-pinned,
  crash-restoring, doc-type only. (D-0002)
- **CLI**: Unix filter discipline — exit ladder 0 (incl. warnings) /
  1 error / 2 usage / 3 busy; stdout=data stderr=diagnostics; NDJSON
  from bare `query`; `--json` = exactly one envelope, stable across
  versions and immune to config; SIGPIPE is success; mutations are
  stable-ID-only, atomic, advisory-locked. Single-tool MCP dispatching
  through the same in-process command tree. (D-0003)
- **Size budgets**: fixed overhead ≤100 KB doc-type / ≤20 KB web-type;
  markup ≤2× plain text (D-0007 raised from 1.5×); never a compressed
  container. (D-0004)

## Repo map

- `context/` — the project's durable memory and its **pipeline:
  research → decide → specify → code**. Read `context/README.md`
  first; it is the authoritative guide to conventions.
  - `00_prior_art/` — git-ignored shallow clones under study; the
    README's registry table says what to clone and why (re-clone on a
    fresh machine)
  - `01_research/` — dated memos (proposal, studies and measurements)
  - `02_decision/` — D-NNNN records, append-only once accepted
  - `03_specs/` — S-NNNN work packages: open ones in `active/`,
    landed/abandoned ones in `archive/` (historical record only);
    `LOG.md` is the permanent ledger
  - `04_code/` — contribution/review/quality standards (mostly TBD)
  - `open-questions.md` — parked unknowns and undecided calls
- `spec/` — (created by S-0001) normative format spec + fixtures
- `crates/` — (created by S-0002) `opendocs-core` + `opendocs-cli`
- `runtime/` — Paged.js adaptation and versioned pins
- `desktop/` — Tauri 2 + Svelte 5, separate Cargo workspace
- `experiments/gpui-probe/` — independent native Rust trial, excluded from releases
- `docs/` — Markdown sources, downloadable report and static generator
- `scripts/` and `benchmarks/` — verification, demo and paired edit study

## Naming

- **The prefix is `odoc`, not `od` — everywhere** (D-0007, accepted
  2026-07-24): `data-odoc`, `odoc-*` zone ids, `--odoc-*` tokens,
  `ODOC-R` rule ids; markup-ratio ceiling raised to 2× as part of
  the same decision (measured collision: the rename moved web-article
  1.48 → 1.51; 2× chosen over a minimal bump so the next feature
  doesn't re-arm the trap). **Executed by S-0005** — the whole tree
  spells `odoc`; `od` survives only in historical documents (memos,
  decision prose, archived specs, ledger lines), which are never
  retro-edited. The CLI binary stays `opendocs` (`odoc` collides with
  OCaml's odoc on PATH).

## Working rules

- **No external session memory.** Do not read from or write to the
  Claude memory directory (`~/.claude/projects/...`) or any store
  outside this repo. Everything worth remembering lives in the repo:
  project state in this file's "State at last session" section,
  durable knowledge in `context/`, parked unknowns in
  `context/open-questions.md`. If it isn't in the repo, it didn't
  happen. Update those files instead of memory — they are versioned,
  reviewable, and shared with every contributor, human or agent.
- Working with Clay: challenge assumptions with real numbers (that is
  how "50% smaller than docx" was correctly killed in D-0004); when
  asked for input, voice an opinion from a user's perspective; on
  naming and product calls, offer options with a recommendation —
  Clay decides.

- Code is a build artifact of `context/`. Substantive choices need a
  decision record citing research memos; drafts are `Status: proposed`
  until the owner accepts them; accepted records change only by
  supersession (bidirectional, same commit).
- **Never treat a superseded/obsolete document as current.**
- Mark uncertainty `[NEEDS CLARIFICATION: …]` — never silently guess.
- Specs move to `context/03_specs/archive/` when they land, but only
  after the residue gate in `context/03_specs/README.md` (backward-flow
  of durable knowledge, `Implemented-by:` updates, ledger close-out).
  Archived specs are never current guidance.
- Commit only when Clay asks. Keep prior-art clones read-only.

## State at last session (2026-12-13)

PR #1 on agent/compelling-v0 closes S-0004 and S-0006 through S-0020
on the branch. S-0003 remains open. D-0001 through D-0011 are accepted.
D-0012 through D-0016 remain proposed. Clay set a decimal 5 MB cap per
installer, ruled out bundled browser engines and requested slides and
sheets. See context/open-questions.md for public conformance, profile
ratification and font packaging. Do not publish a release on that basis.

Rust CLI and MCP share transactions with the desktop editor. All four
formats have examples. See spec/interactive.md for explicit profile
markers and the distinction between native IronCalc and the embedded
scratch calculator. The CLI and app export with installed browsers.
The viewer bundles Source Sans 3. Standalone files use available fonts.
The paginator, slide and workbook scripts are independently pinned.
Append a new version for changed runtime bytes.

See the 2026-12-13 interactive-results, implementation-results and
paired-edit-cost memos. On 4d6227d CI passed 140 Rust tests, native
round trips, CLI and installer builds, the real MCP demo, cross-engine
checks, 48 external validator cases and three fuzz smoke targets. Use
npm ci and npm run docs to build the 16-page site in docs/dist/.

The 2026-12-13 gpui-results memo covers S-0020. A native GPUI
experiment built on all three platforms and edited each profile in
Linux window tests. The minimal DEB exceeded 5 MB. Keep Tauri for v0.1.
