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
  where every block has a stable unique `data-od` ID. Seven authoring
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
  markup ≤1.5× plain text; never a compressed container. (D-0004)

## Repo map

- `context/` — the project's durable memory and its **pipeline:
  research → decide → specify → code**. Read `context/README.md`
  first; it is the authoritative guide to conventions.
  - `00_prior_art/` — git-ignored shallow clones under study; the
    README's registry table says what to clone and why (re-clone on a
    fresh machine)
  - `01_research/` — dated memos (proposal + seven studies so far)
  - `02_decision/` — D-NNNN records, append-only once accepted
  - `03_specs/` — S-NNNN work packages, ephemeral; `LOG.md` is the
    permanent ledger
  - `04_code/` — contribution/review/quality standards (mostly TBD)
  - `open-questions.md` — parked unknowns and undecided calls
- `spec/` — (created by S-0001) normative format spec + fixtures
- `crates/` — (created by S-0002) `opendocs-core` + `opendocs-cli`

## Working rules

- Code is a build artifact of `context/`. Substantive choices need a
  decision record citing research memos; drafts are `Status: proposed`
  until the owner accepts them; accepted records change only by
  supersession (bidirectional, same commit).
- **Never treat a superseded/obsolete document as current.**
- Mark uncertainty `[NEEDS CLARIFICATION: …]` — never silently guess.
- Specs are deleted when they land, but only after the residue gate in
  `context/03_specs/README.md` (backward-flow of durable knowledge,
  `Implemented-by:` updates, ledger close-out).
- Commit only when Clay asks. Keep prior-art clones read-only.

## State at last session (2026-07-24, day 0)

Format/CLI decisions D-0001..D-0004 accepted. Specs open:
**S-0001** (format spec + fixtures — start here; blocks S-0002),
**S-0002** (CLI skeleton + read verbs), **S-0003** (context index
tooling). Two `[NEEDS CLARIFICATION]` markers await the owner:
`data-od` ID length/collision policy, and `read`'s markdown dialect.
The desktop-app track is committed but not yet specified — see
`context/open-questions.md`.
