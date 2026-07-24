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

## State at last session (2026-07-24, day 1)

Decisions D-0001..D-0008, D-0010, D-0011 accepted (D-0007: odoc
rename + 2× ceiling; D-0008: four CLI contract calls; D-0010: shared
DOM-free scanner; D-0011: three spec clarifications; **D-0009 is
reserved** for S-0004's corpus format). **S-0001, S-0002, S-0005
landed**: `opendocs` CLI (outline/read/validate) on the byte scanner,
hardened by two adversarial passes + the correctness fold-in
(parse-time depth cap, `fuzz/` harness); the whole tree now spells
`odoc` (Appendix A re-measured: web-article 1.51 vs the 2× ceiling;
stub-runtime hashes re-pinned). 110 tests green. Memos:
correctness-engineering prior-art (5 repos),
two-pass-adversarial-review. Open specs: **S-0004** (conformance
corpus — now unblocked, next up; first task drafts D-0009 for owner
accept), S-0003 (context index tooling). Desktop-app track still
unspecified — see `context/open-questions.md`.
