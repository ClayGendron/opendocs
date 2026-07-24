# opendocs: Development Proposal for an Open-Source, AI-Native Single-File HTML Office Suite

Title: opendocs development proposal — format, market, stack, and roadmap
Status: complete
Date: 2026-07-24
Owner: Clay Gendron
Summary: Full day-0 proposal — single-file HTML format thesis, prior art, market wedge, three-zone spec, CLI/MCP design, Rust stack, and phased roadmap.

## TL;DR
- **Build it, leading with the document type — format spec + CLI/MCP and the Svelte desktop app developed in parallel from day 0, sheets last.** The single-file semantic-HTML thesis is sound and directly validated by TiddlyWiki's 20-year track record, the AGENTS.md/SKILL.md convergence, and OfficeCLI (the closest prior art, which proves the agent-CLI verb model works). The wedge is developer/agent workflows, not general office users.
- **The three biggest weaknesses are real and must be designed around, not hidden:** (1) HTML token overhead for LLMs (mitigate with a markdown `read` verb and stable short block IDs so agents never round-trip full HTML); (2) webview rendering inconsistency across WebView2/WKWebView/WebKitGTK means pixel-identical rendering everywhere is not achievable without bundling a browser engine — which opendocs explicitly refuses to do (no Chromium, small bundle). The promise is therefore "viewable anywhere, minor per-engine differences accepted": the semantic HTML + theme tokens + `@page` CSS are the fidelity contract, and verification screenshots come from the app's OS webview (or an optional system-installed browser), never a bundled one; (3) spreadsheet scaling — HTML `<table>` cannot stay both greppable and performant past a few thousand rows, forcing a hybrid (canonical data in a JSON/CSV island + virtualized render).
- **Sequence: Phase 0 format spec + CLI/MCP and Phase 1 document editor (Tauri 2 + Svelte 5) run as parallel tracks from day 0 (~4 months together), Phase 2 slides (2 months), Phase 3 sheets (4–6 months, hardest).** Adopt Ironcalc (Rust, MIT/Apache) for formulas, lol_html for surgical edits, the OS webview for render-verification screenshots and print-to-PDF (no bundled Chromium), and the official `rmcp` Rust SDK for MCP. Recommend a public benefit corporation with an open-core model mirroring Typst (permissive core compiler/CLI + paid hosted sync/collaboration later).

## Key Findings

1. **The single-file HTML thesis has strong precedent.** TiddlyWiki has proven for ~20 years that a self-contained HTML file bundling runtime + data + styles is portable, durable, and offline-first. Its key lesson is also its key warning: bundling the full runtime in every save is inefficient (it re-serializes the entire core on each save and defeats browser caching), and saving-in-place is the hardest engineering problem (TiddlyWiki needed a parade of savers — TiddlyFox, Timimi, PutSaver/WebDAV, TiddlyDesktop — because browsers cannot write back to the file that loaded them). A desktop app with a Rust backend that owns the file solves the saving problem cleanly.

2. **OfficeCLI is the closest and most instructive prior art.** It is a single-binary, open-source CLI purpose-built for AI agents to read/edit/automate docx/xlsx/pptx, with a verb set (`create, view, get, query, set, add, remove, move, swap, validate, batch, raw, raw-set, help, load_skill`), a DOM-like path addressing model (`/slide[1]/shape[2]`, `/Sheet1/A1`), a progressive complexity model (L1 read-only views → L2 DOM ops → L3 raw XML fallback), deterministic `--json` output on every command, an in-memory "resident" for speed with an explicit flush model, a `watch` live-preview HTTP server, and — critically — a "delivery gate" that forces `validate` + content scan + screenshot visual audit before an agent declares a document done ("validate passing is NOT delivery"). Its MCP server exposes a single tool with one `command` param that shells out to the same CLI, guaranteeing CLI/MCP parity by construction. opendocs should copy this near-wholesale, differing mainly in canonical format (clean HTML vs. OOXML) and adding "protected zones."

3. **Agent-instruction conventions have converged on AGENTS.md/SKILL.md.** Per the Linux Foundation press release (December 9, 2025), AGENTS.md was "Released by OpenAI in August 2025" and had "already been adopted by more than 60,000 open source projects and agent frameworks including Amp, Codex, Cursor, Devin, Factory, Gemini CLI, GitHub Copilot, Jules and VS Code," and was donated as a founding contribution to the Agentic AI Foundation (AAIF) alongside MCP and Block's goose; the foundation's platinum members include AWS, Anthropic, Block, Bloomberg, Cloudflare, Google, Microsoft and OpenAI. llms.txt (Jeremy Howard, late 2024) is the companion "what is this" convention. Anthropic's Skills use a `SKILL.md` with YAML frontmatter. This directly validates opendocs's "documents carry an embedded agent prompt" requirement — the format should embed an AGENTS.md-style block.

4. **The AI-native office market is real, well-funded, and format-agnostic — leaving the "plain-file, agent-native, open-source" niche open.** Context (per its July 8, 2025 Business Wire release: founded 2024 by Thiel Fellow Joseph Semrai, "$11 million seed round at a $70 million valuation led by Lux Capital, with participation from Qualcomm Ventures, General Catalyst," a "Context Engine... capable of handling contexts exceeding 50 million tokens," 60,000+ professionals on the waitlist, ~$15.75M total raised per TechCrunch) and Neo (per TechCrunch July 1, 2026 and Business Standard July 2, 2026: Turakhia committed $30M of his own capital; the Bengaluru startup has "about 45 people, of whom 18 are engineers," was "developed in three months," "launched internally in April," and is model-agnostic) are the two clearest "AI-native office suite" plays, both closed-source and cloud/enterprise-oriented. Turakhia's thesis — "If you want to build an iPhone, you can't take the parts of a Nokia and somehow convert it into an iPhone" — is exactly opendocs's, but neither Neo nor Context commits to an open, greppable, single-file format. This is the gap.

5. **The tech stack is viable; the biggest architectural decision is refusing to bundle a browser engine.** Tauri 2.x uses the OS webview (WebView2/WKWebView/WebKitGTK via wry), and these render differently — WebKitGTK is widely reported as slow and buggy, and there is an open Tauri issue requesting a bundled Chromium precisely because per-platform webviews break QA consistency. opendocs deliberately rejects the bundled-Chromium mitigation to keep the app and CLI small: pixel-identical rendering everywhere is a non-goal, stated openly. Instead, the format itself — semantic HTML + theme tokens + `@page` CSS — is the fidelity contract; verification screenshots and print-to-PDF use the app's OS webview (or, from the standalone CLI, a system-installed browser when one is present); and cross-engine divergence is measured, documented, and bounded rather than eliminated.

## Details

### Prior Art — findings and lessons adopted

**TiddlyWiki (single-file architecture).** Packs data + JS + CSS + HTML into one file; content is stored as small semantic chunks ("tiddlers"). Lessons adopted: (a) bundle a *versioned, read-only* runtime but keep it small and cache-friendly — opendocs's runtime zone should be a pinned, hash-identified script so multiple docs can share a cached copy in the app; (b) never rely on the browser to save in place — the desktop app's Rust backend owns writes; (c) semantic chunking with stable IDs is the right granularity for edits.

**Paged.js and CSS Paged Media (2025–2026).** Paged.js is an open-source polyfill (core team Adam Hyde, Julie Blanc, Fred Chasen, Julien Taquet) for the W3C Paged Media + Generated Content modules — running headers via `string-set()`/`string()`, footnotes, cross-reference page numbers, margin boxes. The state of the art has shifted: per Doppio's analysis, native CSS `@page` now covers "80–90% of real-world document generation use cases" (invoices, contracts, reports), and Paged.js is only needed for dynamic running headers from content, footnotes, and live paginated preview. Limitation: Paged.js is JS-based, still described as "experimental," and slow on very long documents. Lesson adopted: vendor Paged.js in the runtime zone initially for live pagination, but rely on native `@page` for print/PDF fidelity, and plan a custom Rust/WASM paginator only if long-doc performance becomes a real bottleneck. Alternatives noted: WeasyPrint (Python, print-focused), Vivliostyle (JS, Paged.js competitor), and Typst's own Rust layout engine (fast, but not HTML/CSS-based).

**docx/OOXML internals.** A .docx is a ZIP of XML parts under Open Packaging Conventions: `word/document.xml` (content), `word/styles.xml` (formatting defs), `word/numbering.xml` (list defs), `settings.xml`, headers/footers, relationship files. The crucial design principle to steal: **styles are stored separately and referenced by ID, so formatting can be changed in one place** — exactly the opendocs theme-zone model (content references `od-h1`, never inline styles). Numbering is indirected (content → numId → num instance → abstractNum) — powerful but complex; opendocs should adopt CSS counters instead. What to avoid: text split across arbitrary "runs" (never assume one word lives in one node), fragile RSID/field/cached-value machinery, and tracked-change metadata that survives careless edits and can leak deleted text. Lesson: keep the content model clean and semantic; defer tracked changes.

**Marimo.** Its `.py`-file-as-source-of-truth, reactive, Git-friendly design is the direct philosophical ancestor: a plain, diffable file that both humans and agents edit. Marimo (founded 2022, ~$5M raised per PitchBook) was acquired by CoreWeave on October 30, 2025. Per CoreWeave's press release (NASDAQ:CRWV), it announced "a definitive agreement to acquire Marimo Inc." (terms undisclosed) to "augment CoreWeave's existing Weights & Biases developer platform," and "The marimo notebook will remain freely available and permissively-licensed" (Apache-2.0), with CEO Akshay Agrawal citing the goal to "build the world's best programming environment for AI and data work." Lesson: a plain-file, agent-editable format with a permissive license is fundable and acquirable; the "source of truth is a readable file" principle is the moat.

**Spreadsheet engines.** Ironcalc (Rust, MIT/Apache-2.0, ~4,000 GitHub stars, backed by NLnet + Horizon Europe) is the standout: compiles to WASM, 300+ functions, xlsx import/export, embeddable, `Model` API with `set_user_input`/`evaluate`/`get_cell_value_by_index`. It explicitly lacks real-time collaboration and conditional formatting (roadmap), which is fine for a single-user MVP. HyperFormula is feature-rich but AGPL-3.0 (commercial license required to stay closed) — avoid for open-core. Formualizer (Rust, permissive, 320+ functions, Arrow-powered) and calamine (read-only) are alternatives. Univer/Luckysheet/FortuneSheet/x-spreadsheet are JS front-ends, not canonical-HTML formats. **None use HTML as canonical spreadsheet format** — opendocs would be novel here, which is both the opportunity and the risk.

**Single-file HTML movement.** SingleFile (Gildas Lormeau) proves a complete page + assets can be faithfully inlined into one HTML file and reopened offline in any browser; it even supports self-extracting ZIP-in-HTML tricks. htmx/"HTML is all you need"/MHTML/data-URI apps establish the cultural precedent. Lesson: inlining is a solved problem; the innovation is the *structured* three-zone layout + stable IDs.

**CRDT alternatives.** AFFiNE (OctoBase/Loro), Automerge, and Yjs enable real-time collaboration but store document state as opaque binary operation logs/tombstones — the antithesis of a greppable, agent-editable plain file. Loro (Rust, Fugue algorithm, 2–5× smaller encoding) and Yjs (~920K weekly downloads) are the leaders. Lesson: **plain file on disk is the canonical format; a CRDT is at most an optional post-MVP sync layer, never the source of truth.** This is a genuine differentiator — agents can `grep` and diff an opendocs file; they cannot meaningfully diff a Yjs update.

### Market Analysis

**TAM / wedge.** The office-productivity market is worth over $50B annually. Microsoft Copilot is priced at $30/user/month on top of existing Office subscriptions. But the opendocs wedge is not "replace Office for everyone" — it is **agent-generated document volume**. Evidence this is a real and fast-growing workflow: Anthropic ships pre-built docx/pptx/xlsx/pdf Skills that generate real downloadable files; ChatGPT canvas and Claude document creation are mainstream; the MCP ecosystem grew from ~50 servers at launch (Nov 2024) to ~9,400–10,000+ public servers by mid-2026 with ~97M monthly SDK downloads. Per Mintlify's April 2026 Cloudflare-header analysis (30 days across Mintlify-powered sites), "AI coding agents now account for 45.3% of all requests" — narrowly behind browsers at 45.8% — with "Claude Code alone produced 199.4M requests, ahead of Chrome on Windows at 119.4M," and Claude Code + Cursor accounting for 95.6% of AI-agent traffic. Per Adobe Analytics' Q1 2026 AI Traffic Report (April 16, 2026, based on 1T+ visits), "traffic from AI sources to U.S. retail sites grew 393% year over year," with the Nov–Dec 2025 holiday season up 693% YoY; Adobe's Vivek Pandya called AI "the primary interface between consumers and their favorite brands." Agents producing office artifacts is not speculative — it is here.

**Competitor table (mid-2026):**

| Player | Funding | Positioning | Format | Open? |
|---|---|---|---|---|
| **Neo** (Turakhia) | $30M self-funded | AI-native suite, enterprise/mid-market, autonomous agents; ~45 staff/18 engineers, built in 3 months, launched July 2 2026 | Proprietary cloud | No |
| **Context** (Semrai) | $11M seed, $70M val (~$15.75M total) | AI-native, long-context (>50M tokens), local-first, on-device (Qualcomm NPU) | Proprietary | No |
| **Microsoft Copilot/Word** | (MSFT) | AI layer on OOXML; $30/user/mo | docx/OOXML | No |
| **Google Gemini/Docs** | (GOOG) | AI layer on Docs | Proprietary cloud | No |
| **Notion AI** | (Notion) | Blocks + AI | Proprietary DB | No |
| **Grammarly Docs** | (Grammarly) | Writing assistance | Proprietary | No |
| **opendocs (proposed)** | Solo/PBC | Agent-native, single-file HTML, local-first, CLI-first | **Open single-file HTML** | **Yes** |

**Open-source landscape.** LibreOffice/Collabora and OnlyOffice are ODF/OOXML-native and not agent-first. AFFiNE/AppFlowy/Anytype are CRDT/block-based (opaque to agents). SilverBullet and the Obsidian ecosystem are markdown-first. Typst is the most relevant model: Apache-2.0 Rust compiler (open core) + proprietary typst.app hosted collaborative editor (paid), members of 3,500+ universities and 1,000+ businesses, stable release 0.14.2 (Dec 2025). This is the recommended monetization template.

**Honest wedge assessment.** Lead with developers and agent builders, not general office users. Risks, ranked: (1) **Microsoft/Google add first-class agent APIs to Office/Workspace**, collapsing the differentiation — but their formats stay opaque and cloud-bound, so the open/local/greppable angle survives; (2) **markdown ecosystem entrenchment** — Marp/Slidev/Quarto/pandoc already own "plain-text docs for developers," and markdown is far more token-efficient than HTML; (3) **HTML token overhead** — HTML is verbose, and every full-document round-trip burns tokens, which is why the CLI must expose markdown reads and ID-targeted edits; (4) **spreadsheet scaling** — the hardest technical risk.

### Format Specification Outline (three zones, three doc types)

**Common structure (all three types).** A single `.html` file with, in order:
1. **Runtime zone** — one `<script id="od-runtime" data-od-version="1.2.0" data-od-hash="sha256-…">` containing the pinned, read-only paginator/layout engine (Paged.js-derived initially). Immutable to the CLI.
2. **Theme zone** — a `<style id="od-theme">` of named tokens/classes (`od-h1`, `od-body`, `od-quote`) plus a `<script type="application/json" id="od-manifest">` (page size, margins, style registry, doc type, named ranges for sheets, slide aspect ratio).
3. **Agent-prompt zone** — `<script type="text/llms" id="od-agent-prompt">` (see spec below).
4. **Content zone** — clean semantic HTML, every block carrying `data-od="k7f2"` (stable short base-36 ID). Degrades gracefully: readable semantic HTML with JS stripped; pagination is progressive enhancement; print fidelity via `@page`.

**Document (.html).** Content zone is `<article>` with `<h1>/<h2>/<p>/<ul>/<blockquote>/<figure>` etc., each with a `data-od` ID. Pagination and running headers/footers via `@page` + Paged.js. This is the simplest and should ship first.

**Slides.** Represent each slide as `<section class="od-slide" data-od="…">` within `<main class="od-deck">` (the reveal.js/Marp-validated model). Fragments as child elements with `class="od-fragment"` (reveal.js pattern). Speaker notes as `<aside class="od-notes">` inside each slide (hidden in print/present, visible to agents). Aspect ratio (16:9/4:3) in the manifest; slide size via `@page` for PDF export. Slide index addressing: `slide[3]`.

**Sheets (hardest — hybrid model recommended).** HTML `<table>` cannot be both greppable and performant beyond a few thousand rows: browsers choke rendering tens of thousands of `<tr>` in the DOM, and virtualization libraries (TanStack Virtual, Material React Table, etc.) render only ~35 visible rows plus an overscan buffer — which means the *rendered* DOM is no longer a complete greppable representation. **Resolution: canonical data lives in a JSON island, not in `<table>` rows.** Each sheet tab is a `<section class="od-sheet" data-od-tab="Sheet1">` containing (a) a `<script type="application/json" class="od-sheet-data">` with the authoritative cell/formula/format data (greppable, diffable, the source of truth), and (b) a `<table>` rendered fallback of a bounded region (e.g. first 200 rows) for no-JS readability. The runtime hydrates and virtualizes from the JSON island; the formula engine (Ironcalc/WASM) evaluates. Formulas stored as `{"A1": {"f": "=SUM(B1:B10)", "v": 55}}` (formula + cached value). Named ranges in the manifest. This keeps the file greppable (JSON is text) while allowing 10k+ rows via virtualization — at the cost of the `<table>` no longer being the canonical store. This tradeoff must be stated openly.

### MVP Requirements (ruthlessly scoped)

**Document editor v0.1 (IN):** open/render/edit a single opendocs document; theme tokens (headings, body, lists, quotes); live Paged.js pagination; PDF export via `@page`; block-ID stability on edit; CLI + MCP parity; render-screenshot verification via the OS webview. **DEFERRED:** tracked changes, comments, footnotes, tables inside docs, images beyond inline, real-time collaboration, docx import.

**Slide editor v0.1 (IN):** slide-per-section model; text + image blocks; theme tokens; speaker notes; present mode; PDF/PNG export; fragments. **DEFERRED:** transitions/animations, embedded video, pptx import, live-coding blocks.

**Sheet editor v0.1 (IN):** single/multi-tab; cell values + formulas via Ironcalc; JSON-island canonical store with bounded `<table>` fallback; A1 addressing; named ranges; up to ~10k rows virtualized; CSV export. **DEFERRED:** charts, conditional formatting, pivot tables, xlsx import, >100k rows, real-time collaboration.

### Full CLI Design

**Verb taxonomy (verbs mirror OfficeCLI's proven set):**
- Read: `outline` (structure tree), `read [--as markdown|html|json]`, `get <selector>`, `query <selector>`, `stats`, `issues`
- Write: `insert --after/--before <id>`, `edit <id>`, `remove <id>`, `move <id> --to <id>`, `restyle <id> --token od-h2` (theme tokens only)
- Sheets: `set A1 --value / --formula`, `set-range A1:C10`
- Raw/escape: `raw <selector>` (read raw HTML), `raw-set <selector> --html '…' --force`
- Verify/safety: `validate`, `repair`, `render [--selector <id>] --out shot.png`
- Batch/meta: `batch <file.json>` (atomic), `help`, `load-skill`

**Selector/addressing model:** block IDs (`k7f2`), CSS-ish selectors (`section.od-slide:nth-of-type(3)`), slide indices (`slide[3]`), sheet ranges (`Sheet1!A1:C10`), tab names. All read verbs accept `--json` for deterministic output (no stdout scraping).

**Raw-HTML edit mode with guardrails.** `raw-set` allows arbitrary HTML injection but: (a) runs schema validation (block must have/keep a `data-od` ID; no `<script>` injection into content zone); (b) refuses to touch **protected zones** — the runtime `<script id="od-runtime">`, structural pagination containers, the manifest, and sheet-tab container elements — unless `--force` is passed; (c) `validate` checks invariants (unique IDs, valid theme references, well-formed JSON islands, runtime hash unchanged); (d) `repair` regenerates missing IDs, re-sorts, and re-inlines the pinned runtime.

**Atomicity/batch.** `batch` applies an ordered list of ops in a single transaction — all succeed or the file is rolled back (write to temp, validate, atomic rename). The Rust backend owns the file (solving TiddlyWiki's saving problem) with a resident in-memory model and explicit flush, mirroring OfficeCLI.

**Render-verification loop.** `render` screenshots the paginated output so the agent can visually confirm — this is the "agents aren't blind" requirement and enforces OfficeCLI's "validate passing is NOT delivery" delivery gate. No browser is ever bundled (no Chromium — small-bundle is a hard constraint). When the desktop app is installed, `render` captures via the app's OS webview — the same engine the user actually sees, which makes the screenshot honest about what will be displayed. From the standalone CLI, `render` attaches to a system-installed browser in headless mode if one is available; if none is, it degrades gracefully and `validate` + `outline` remain the delivery gate, with the limitation reported explicitly in `--json` output rather than silently skipped.

**MCP mapping.** A single MCP tool `opendocs` with one `command` string param that shells to the same CLI engine (OfficeCLI's parity-by-construction pattern), implemented with the official Rust `rmcp` SDK (v0.16+, `#[tool]`/`#[tool_router]` macros, stdio transport). Alternatively a TS/Python sidecar, but Rust `rmcp` keeps it single-binary.

### Embedded Agent Prompt Spec

Proposed block, embedded in every opendocs file:

```html
<script type="text/llms" id="od-agent-prompt">
# opendocs Agent Instructions (v1)
doc_type: document        # document | slides | sheet
format: opendocs/1.2
## How to edit this file
- Do NOT edit raw HTML by hand. Use the `opendocs` CLI or MCP tool.
- Read with: `opendocs read <file> --as markdown`
- Every editable block has a stable id: data-od="XXXX". Target edits by id.
- Change appearance ONLY via theme tokens: `opendocs restyle <id> --token od-h2`.
## Invariants (never violate)
- Never modify the #od-runtime script or the #od-manifest.
- Never inline styles; reference theme tokens only.
- Keep every content block's data-od id stable across edits.
- For sheets, the JSON island (.od-sheet-data) is canonical; the <table> is a fallback.
## Verify before declaring done
- Run `opendocs validate <file>` AND `opendocs render <file> --out check.png`.
- Validation passing is NOT delivery — inspect the screenshot.
## Available verbs
outline, read, get, query, insert, edit, remove, move, restyle, set, render, validate, repair, batch
</script>
```

This fuses the AGENTS.md convention (build/edit rules, invariants), SKILL.md (verb list, workflow), and llms.txt (self-description) into an in-file block — a novel but well-precedented synthesis.

### Recommended Rust Implementation Stack

- **HTML surgical edits:** `lol_html` (Cloudflare, BSD, v2.5.0) — a streaming CSS-selector rewriter whose docs describe it as "a Low Output Latency streaming HTML rewriter/parser with CSS-selector based API… designed to modify HTML on the fly with minimal buffering." Because it streams original bytes through and rewrites only matched elements, non-targeted content passes through essentially verbatim — ideal for `[data-od="k7f2"]` targeting without reformatting the whole document. Use `scraper` (rust-scraper) for read/query/analysis. **Avoid DOM-tree crates (scraper/kuchikiki) for writes** because re-serialization normalizes untouched markup (injects `<head>`, rewrites attribute quoting/whitespace).
- **Screenshots / render-verification (no bundled browser — hard constraint):** primary path is the desktop app's OS webview via Tauri/wry (WebView2 `PrintToPdf`/capture, WKWebView `takeSnapshot`/`createPDF`, WebKitGTK snapshot APIs). For the standalone CLI, `headless_chrome` (MIT, v1.0.21) or `chromiumoxide` (MIT/Apache, v0.9.1) can drive a *system-installed* browser over CDP — configured to attach to an existing binary only, with auto-download disabled; nothing is ever bundled, and absence of a browser is a reported, graceful degradation. **wkhtmltoimage/wkhtmltopdf is archived (repo read-only since Jan 2, 2023; last release 0.12.6 in 2020; EOL Qt WebKit; unpatched CVE-2022-35583 at CVSS 9.8) — do not use.**
- **App state:** `rusqlite` (v0.40.1, MIT, ~82M downloads) for relational state; if a pure-Rust KV store is wanted, prefer `redb` (cberner, stable 2.6.1, "A simple, portable, high-performance, ACID, embedded key-value store… written in pure Rust and loosely inspired by lmdb") over `sled` (still pre-1.0 beta — its README warns the "on-disk format is going to change in ways that require manual migrations before the 1.0.0 release," last release 0.34.7 in 2021, slow maintenance).
- **File watching:** `notify` (notify-rs, v6+, used by rust-analyzer, zed, mdBook, watchexec) + `notify-debouncer-full` to avoid re-processing mid-save.
- **Formula engine:** Ironcalc (Rust, MIT/Apache).
- **MCP:** official `rmcp` (v0.16+).

### Phased Roadmap (solo, nights-and-weekends)

- **Phase 0 — Format spec + CLI/MCP (2–3 months), in parallel with Phase 1 from day 0.** Nail the three-zone spec, block-ID scheme, protected zones, validate/repair, the agent-prompt block, and the CLI/MCP with document-only verbs. Ship the CLI as a standalone open-source tool as soon as it's usable — it remains the cheapest way to test agent-workflow demand, even with the app in flight.
- **Phase 1 — Document editor desktop app (started day 0, ~4 months to v0.1).** Tauri 2 + Svelte 5 + shadcn-svelte shell, Paged.js runtime, PDF export via OS-webview print-to-PDF, render-verification. Built alongside Phase 0 rather than gated on it: the app and CLI share the same Rust core, so building both at once forces the format and edit engine to serve two consumers from the start. The document type comes first because it is simplest and the pagination/theme model generalizes to slides.
- **Phase 2 — Slides (2 months).** Reuses the theme/pagination/render infrastructure; slide-per-section is a small delta over documents.
- **Phase 3 — Sheets (4–6 months).** Hardest: JSON-island canonical model, Ironcalc/WASM integration, virtualization, formula addressing. Deliberately last because it stresses the "greppable single file" thesis most and benefits from a mature CLI/validate layer.

### Open Questions & Next Validation Steps

1. **Ship the CLI early and measure.** Publish the format spec + CLI + MCP server and an AGENTS.md/SKILL.md as soon as they're usable, even while the app is still in development. Success threshold: meaningful organic install/usage from agent builders (Claude Code/Cursor/Codex users) within ~3 months of CLI release. If agents don't adopt the CLI, the desktop app won't save the thesis — so keep watching this signal even though app development isn't gated on it.
2. **Token-overhead benchmark.** Measure tokens for `read --as markdown` vs. raw HTML on real documents; if the markdown read + ID-targeted edit loop isn't dramatically cheaper than sending full HTML, reconsider.
3. **Webview divergence audit.** Render the same opendocs file across WebView2/WKWebView/WebKitGTK and common browsers; quantify and document the divergence. The goal is not to eliminate differences (per-engine variation is accepted by design) but to know where they are, keep the theme/runtime CSS on well-supported features, and publish honest guidance on what may look different where.
4. **Spreadsheet scaling spike.** Prove 10k+ row virtualization from a JSON island in a Tauri webview at acceptable performance before committing to Phase 3.
5. **Licensing decision.** Recommend Apache-2.0 or MIT core (CLI + format + desktop app) under a PBC, with future revenue from a hosted sync/collaboration service (the Typst model), explicitly avoiding AGPL dependencies like HyperFormula.

## Recommendations

1. **Now → 4 months: build the format spec + CLI/MCP and the Svelte document editor as parallel tracks over a shared Rust core.** Ship the CLI as soon as it's usable and instrument installs and agent usage — the CLI remains the cheapest validation signal even though the app isn't gated on it.
2. **Let the token benchmark steer the interface, not the schedule.** **Benchmark to change course:** if markdown-read tokens aren't ≥3× cheaper than full-HTML round-trips, redesign the read/edit interface before it ossifies in both the CLI and the app.
3. **Make the format the fidelity contract — never a bundled browser.** No Chromium ships with the app or CLI; small bundle is a hard constraint. Semantic HTML + theme tokens + `@page` CSS define correctness; per-engine rendering differences are accepted and documented. Ship `render` verification from day one via the app's OS webview (or an optional system-installed browser from the standalone CLI).
4. **Adopt permissive licensing under a PBC and mirror Typst's open-core path.** Keep the core open (Apache-2.0), monetize later via hosted sync/collaboration. Avoid AGPL formula engines — use Ironcalc.
5. **Defer sheets and collaboration.** Sheets are the hardest and most thesis-stressing; real-time collaboration (CRDT) is explicitly out of scope for MVP and, if ever added, must be an optional sync layer over the canonical plain file — never the source of truth.

## Caveats

- **Several market/funding facts describe launches and valuations reported by press, some very recent** (Neo launched July 2, 2026; Context's $70M valuation dates to May 2025 with the release circulated July 8, 2025) — treat traction claims (waitlist sizes, "first/world's-first AI-native suite") as company self-reporting.
- **MCP server counts vary widely by source (~9,400 to 23,000+ depending on registry and dedup method)** and several 2026 figures are explicitly self-reported or forecast, not audited. The direction (rapid growth) is robust; specific totals are directional. The ~97M monthly SDK-download and 10,000+ public-server figures come from ecosystem write-ups citing Anthropic's December 2025 update.
- **Performance descriptors for lol_html ("low latency," "handles very large documents") and redb ("similar to lmdb/rocksdb") are maintainer claims, not independent benchmarks.** sled's "slow maintenance / effectively dormant" characterization is drawn from its 2021 last-release date plus community discussion, not an official deprecation.
- **The single-file HTML thesis is unproven for spreadsheets specifically** — no prior art uses HTML as a canonical spreadsheet format, so the JSON-island hybrid is a novel bet that needs a performance spike before commitment.
- **Paged.js is still described as "experimental" by its own maintainers** and may not scale to very long documents without the eventual custom Rust/WASM paginator.
- **The Mintlify 45.3% agent-traffic figure is specific to documentation sites** and should not be generalized to all web traffic; it nonetheless strongly signals that agents are now first-class consumers of technical content.