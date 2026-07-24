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
  markup ≤2× plain text (D-0007 raised from 1.5×; spec/code still say
  1.5 until S-0005 lands); never a compressed container. (D-0004)

## Repo map

- `context/` — the project's durable memory and its **pipeline:
  research → decide → specify → code**. Read `context/README.md`
  first; it is the authoritative guide to conventions.
  - `00_prior_art/` — git-ignored shallow clones under study; the
    README's registry table says what to clone and why (re-clone on a
    fresh machine)
  - `01_research/` — dated memos (proposal + seven studies so far)
  - `02_decision/` — D-NNNN records, append-only once accepted
  - `03_specs/` — S-NNNN work packages: open ones in `active/`,
    landed/abandoned ones in `archive/` (historical record only);
    `LOG.md` is the permanent ledger
  - `04_code/` — contribution/review/quality standards (mostly TBD)
  - `open-questions.md` — parked unknowns and undecided calls
- `spec/` — (created by S-0001) normative format spec + fixtures
- `crates/` — (created by S-0002) `opendocs-core` + `opendocs-cli`

## Naming

- **The prefix is `odoc`, not `od` — everywhere** (D-0007, accepted
  2026-07-24): `data-odoc`, `odoc-*` zone ids, `--odoc-*` tokens,
  `ODOC-R` rule ids; markup-ratio ceiling raised to 2× as part of
  the same decision (measured collision: the rename moves web-article
  1.484 → 1.508; 2× chosen over a minimal bump so the next feature
  doesn't re-arm the trap). **The rename is decided but not yet executed** — 
  S-0005 performs it after S-0002 archives; until then the tree still
  spells `od` and must stay internally consistent (don't mix spellings
  ahead of S-0005). The CLI binary stays `opendocs` (`odoc` collides
  with OCaml's odoc on PATH).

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

## State at last session (2026-07-24, day 1)

Decisions D-0001..D-0008 accepted (D-0006: GFM for `read`; D-0007:
odoc prefix rename + 2× ratio ceiling, partially superseding
D-0001/D-0004/D-0005 spellings; D-0008: four CLI contract calls from
the owner review — D-0009 is reserved for S-0004's corpus format). **S-0001 landed** (format spec v0.1 +
fixtures). **S-0002 code-complete**: `opendocs` CLI with
outline/read/validate on a DOM-free byte scanner; two independent
adversarial review passes fixed 10 defects; fold-in added the
parse-time depth cap (`Document.depth_exceeded`) and the `fuzz/`
harness (3 targets, smoke-run clean, CI compile-checks it). 108 tests
green; awaiting owner review of output shapes + 4 deferred contract
calls (S-0002 tasks.md), then residue gate. Research memo
`2026-07-24-correctness-engineering-prior-art.md` (5 repos studied)
drove the fold-in and **S-0004** (executable conformance corpus; first
task drafts D-0008, blocked on S-0005). **S-0005** (od → odoc rename,
blocked on S-0002 archiving) is specced with the measured budget
numbers. S-0003 (context index tooling) still open. Desktop-app track
still unspecified — see `context/open-questions.md`. Nothing committed
this session yet.
