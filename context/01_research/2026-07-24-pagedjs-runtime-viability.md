# Paged.js as the embedded per-file runtime for opendocs — viability assessment

Title: Paged.js runtime viability for the opendocs runtime zone
Status: complete
Date: 2026-07-24
Owner: research agent (for Clay Gendron)
Summary: Viable as architecture and license, not as-is by size — embed a trimmed subset (chunker + manifest-driven handlers, drop the polisher/css-tree), keep full Paged.js as an authoring-time tool.

## Question

Is Paged.js viable as the pinned, hash-identified paginator embedded in the runtime zone of every opendocs file — judged by size, browser compatibility, degradation behavior, and architecture — and if only partially viable, which parts should we take?

Commits studied (observed, `git rev-parse HEAD`):

- Paged.js clone: `/Users/claygendron/Git/Repos/opendocs/context/00_prior_art/pagedjs` at `6b0ff8089f472a17247e44671da93d2d931e656e` (commit dated 2026-03-20, "Merge pull request #315 ... bugfix-marginalia"). Note: the clone is **shallow (depth 1)** — `git rev-list --count HEAD` = 1 and `.git/shallow` exists — so local history beyond HEAD is unavailable; repo-history claims below are web-sourced.
- Vivliostyle clone: `/Users/claygendron/Git/Repos/opendocs/context/00_prior_art/vivliostyle` at `b6502336a402350d0185c59d8381cb5a575a8377` (commit dated 2026-07-24).

## 1. Size (measured — the decisive constraint)

No `dist/` is committed in the clone. I copied the repo to the scratchpad, ran `npm install` and `npx rollup -c` (one build fix needed: Node 22 rejects `assert { type: "json" }` in `rollup.config.js`; changed to `with` in the scratch copy only). Measured with `wc -c` and `gzip -c | wc -c`:

| Artifact | Raw bytes | Gzipped |
|---|---|---|
| dist/paged.polyfill.js (unminified UMD) | 1,043,186 (~1.04 MB) | 191,192 (~187 KB) |
| **dist/paged.polyfill.min.js** | **516,192 (~504 KB)** | **101,069 (~99 KB)** |
| dist/paged.min.js (lib, no auto-run) | 515,618 | 100,977 |
| Chunker-only bundle (custom rollup of `src/chunker/chunker.js`, minified) | **45,366 (~44 KB)** | **13,031 (~13 KB)** |
| css-tree v1.1.3 alone (bundled standalone, minified) | 369,700 (~361 KB) | 64,493 (~63 KB) |

Key measured fact: **css-tree is ~72% of the minified bundle** (it ships the full CSS grammar/lexer data). Paged.js's own code — chunker, polisher logic, all handlers — is roughly 145 KB minified on top of it, and the fragmentation engine (chunker) alone is only 44 KB min / 13 KB gzip.

Context for "embedded per file": the file on disk carries the raw minified bytes (~504 KB) inside every document, since inline `<script>` in an .html file gets no transport gzip on disk. A one-page memo would be >0.5 MB before any content. As-is embedding fails the small-file constraint.

External (labeled, npm registry lookups): published `pagedjs` package is 5.9 MB unpacked; latest stable 0.4.3 (2023-07-06), latest publish 0.5.0-beta.2 (2024-10-04). The clone's package.json says version 0.5.0-beta.2 — i.e., HEAD is ahead of anything published.

## 2. Architecture (observed from source)

Three cleanly separated modules, wired only by an event/hook system — this is the genuinely good news:

- **Chunker** (`src/chunker/`: chunker.js, layout.js, overflow.js, breaktoken.js, page.js, parser.js — ~4,300 lines): the fragmentation engine. `Chunker.flow(content, renderTo)` parses content (`ContentParser` assigns `data-ref` UUIDs), then an async generator (`layout()` in chunker.js:517) clones source nodes into a page template (`.pagedjs_page` > `.pagedjs_pagebox` > `.pagedjs_page_content`, chunker.js:12–74), measures overflow with `getBoundingClientRect` and DOM `Range` objects (layout.js:1097 `document.createRange()`), emits BreakTokens, and creates the next page. Work is queued via `requestIdleCallback` (falls back to `requestAnimationFrame`, utils.js:256–261).
- **Polisher** (`src/polisher/`): parses **all author CSS through css-tree** (`sheet.js:50 csstree.parse`), rewrites `@page` rules into `.pagedjs_page` class rules, and injects a 709-line base stylesheet (`base.js`) driven by CSS custom properties (`--pagedjs-width`, `--pagedjs-margin-top`, `--pagedjs-page-count`, ...). This is what drags in css-tree.
- **Previewer** (`src/polyfill/previewer.js`) + polyfill entry (`src/polyfill/polyfill.js`): orchestration — wraps body content, strips stylesheets, runs polisher then chunker, auto-runs on DOMContentLoaded unless `window.PagedConfig.auto === false`; `before`/`after` hooks.

**Extension mechanism** is exactly what opendocs needs: `src/modules/handler.js` defines a `Handler` base class that auto-registers any method matching a hook name (`beforeParsed`, `afterParsed`, `onDeclaration`, `onAtPage`, `renderNode`, `afterPageLayout`, `afterRendered`, ...); `src/utils/handlers.js` exports `registerHandlers()` and composes the built-in list from `modules/paged-media/index.js` (11 handlers), `modules/generated-content/index.js` (4), `modules/filters/index.js` (4). All features (footnotes, running headers, counters) are themselves just handlers — nothing is privileged.

**Separability (verified by building):** the chunker imports nothing from the polisher and bundles standalone at 44 KB min. The catch: the built-in handlers are written against css-tree ASTs (they hook `onDeclaration`/`onAtPage` with AST nodes), so you cannot take "chunker + a subset of stock handlers" without css-tree. But opendocs controls its own format — page size, margins, running-header strings live in the manifest JSON, not in arbitrary author CSS — so a trimmed runtime can drop the polisher entirely and reimplement the few needed handlers (page numbers, running headers, break hints) as small manifest-driven Handler subclasses against the chunker's hooks. Realistic trimmed-runtime budget: ~50–80 KB minified, ~15–25 KB gzipped (inference from the measured 44 KB chunker plus small custom handlers).

## 3. Browser/engine compatibility

Observed assumptions in code — all baseline-modern, nothing exotic: DOM `Range` (layout.js:1096–1097), `getBoundingClientRect`, `<template>` (previewer.js:109–124, chunker.js:167), `:scope` selectors, CSS custom properties (base.js:6–15, set dynamically e.g. layout.js:1061 `--pagedjs-pagebox-height`), `requestIdleCallback` with rAF fallback, async generators, `URLSearchParams`. Multi-column content is handled in fragmentation (layout.js:1549). Every one of these has been in WebKit/WKWebView for years; there is no Chromium-only API dependency.

External (labeled, GitHub issue search): no showstopper "broken on Safari" issue class, but open issues exist: #110 "Working on Opera but not on Chrome / Safari" (2022, open), #94 "Bleed different Chrome / Safari" (2022, open), #349 paragraph last-line formatting (2026, open). The real cross-engine risk is not API support but **measurement divergence**: pagination is driven by per-engine `getBoundingClientRect` results, so page-break positions will legitimately differ across WebView2/WKWebView/WebKitGTK. That matches opendocs's stated fidelity contract ("render acceptably, not identically") — but the runtime must treat page count as engine-dependent, never author-addressable.

## 4. Failure and degradation behavior (observed — the honesty test)

- **JS stripped / never runs:** the source document is untouched — Paged.js does nothing until its script executes. The polyfill's auto-run is a plain DOMContentLoaded hook (polyfill.js). "Runtime zone as progressive enhancement" is honest at this level: the content zone stays readable semantic HTML.
- **JS runs:** the transformation is drastic but non-destructive to the source. `Previewer.wrapContent()` (previewer.js:109–124) moves the entire `<body>` innerHTML into `<template data-ref="pagedjs-content">` and empties the body; `removeStyles()` (previewer.js:133) removes all stylesheets/`<style>` (except `media~="screen"` or `data-pagedjs-ignore`) and re-injects them transformed through css-tree; the chunker then **clones** nodes from the template into generated `.pagedjs_page` structures, tagging everything with `data-ref` UUIDs. Original content survives inside the inert `<template>` — recoverable, but hidden.
- **JS runs and fails midway:** this is the weak spot. If the chunker throws after `wrapContent()` emptied the body, the user sees a blank or partial document. External confirmation: issue #267 "Missing CSS stylesheets can break the page rendering" (blank page), #274 (a single element taller than the page area stops rendering), #197 (0.5.0-beta.1 stops rendering early). An opendocs runtime must wrap pagination in a try/catch that restores the template content on failure — Paged.js does not do this itself.
- **Interplay with opendocs zones:** `ScriptsFilter` (src/modules/filters/scripts.js) strips all `<script>` elements from the *cloned content* — fine for opendocs since runtime/manifest/agent-prompt scripts live outside the content zone, but it confirms cloned pages are not the canonical DOM. CLI edits must always target the source (template) content, never the rendered pages; `data-od` IDs survive cloning since attributes are copied.

## 5. Performance on long documents

Observed from code: layout is inherently serial and measurement-driven — one page at a time, each page appended to the live DOM and measured (`getBoundingClientRect` per candidate break, per-word and even per-letter probing in layout.js:1657/1686 for text-level breaks). Cost is O(pages) forced layouts at minimum; `requestIdleCallback` chunking keeps the UI alive but doesn't reduce total work. There is no incremental re-layout: any content change means re-running `flow()` from scratch (a commented-out `handleOverset` stub in chunker.js:321 hints at abandoned incremental work).

External (labeled): rstudio/pagedown#173 reports a ~170-page / ~14 MB standalone HTML book as a practical performance problem with no hard timings; HN and community reports consistently describe slowdowns in the hundreds-of-pages range. No authoritative benchmark exists in the repo (specs are correctness snapshots, not perf tests). The proposal's "slow on very long documents" claim is directionally right; expect roughly seconds for tens of pages and tens of seconds+ for hundreds, engine-dependent (inference). Mitigations available to opendocs: paginate only on demand (view/print time), cache page-break maps per engine, and cap live-preview scope.

## 6. Paged Media feature coverage (observed — implemented, not stubbed)

Genuinely implemented, with substantial code behind each:

- `@page` with `size`, margins, `bleed`, crop/cross `marks`, borders/padding — `src/modules/paged-media/atpage.js` (2,656 lines); pseudo-selectors `:left/:right/:first/:blank` and `:nth()` (atpage.js:238–334); named pages.
- All 16 margin boxes (`@top-left-corner` ... `@bottom-right-corner`) — polisher/base.js + atpage.js marginalia handling (the HEAD commit itself is a marginalia bugfix).
- Running headers: both `string-set`/`string()` (`generated-content/string-sets.js`, 217 lines) and `position: running()`/`content: element()` (`running-headers.js`, 256 lines).
- Footnotes: `float: footnote`, `::footnote-call`/`::footnote-marker`, `footnote-policy`, `@footnote` area — `paged-media/footnotes.js` (809 lines).
- Page numbers/cross-refs: `counter(page)`, `counter(pages)`, `target-counter()`, `target-text()` — `paged-media/counters.js` (518), `page-counter-increment.js`, `generated-content/target-counters.js` (223), `target-text.js` (184).
- Break control: `break-before/after/inside`, page groups — `breaks.js`, `splits.js`.

Caveat observed: the polisher pins **css-tree v1.1.3** (package.json; released ~2021), which predates CSS nesting and newer syntax — modern author CSS can fail to parse (matches external reports). Irrelevant if opendocs drops the polisher; a serious fragility if embedding as-is.

## 7. Licensing (observed)

`LICENSE.md`: **MIT**, Copyright 2018 Adam Hyde. package.json confirms `"license": "MIT"`. Runtime deps (css-tree MIT, event-emitter MIT, clear-cut MIT, @babel/runtime MIT) are all permissive. MIT is Apache-2.0-compatible: embedding a Paged.js-derived runtime in every user document requires only preserving the copyright/permission notice — the build already emits an `@license` banner comment (rollup.config.js license plugin), which satisfies this if kept in the embedded blob. User documents impose no copyleft obligations on anyone. No problem.

## 8. Maintenance health

- Observed: clone HEAD is a merge dated 2026-03-20 (shallow clone — no further local history).
- External (labeled): GitHub pagedjs/pagedjs ~735 commits, ~1.4k stars, ~202 open issues; npm: last **stable** release 0.4.3 in July 2023, last publish (0.5.0-beta.2) October 2024 — i.e., **no npm release in ~21 months and no stable in 3 years**, while the repo still merges occasional PRs. npm downloads remain high (~144k/week, npm API 2026-07-23), reflecting entrenched PDF-generation usage. Verdict: alive but slow-moving, version 0.x "experimental" by its own labeling. Fine as a source to vendor and pin (opendocs pins by hash anyway); not something to depend on for upstream fixes.

## 9. Comparison: Vivliostyle (clone at `context/00_prior_art/vivliostyle`, HEAD b6502336, 2026-07-24)

- **License (observed, decisive): AGPL-3.0** (`LICENSE` in repo root; @vivliostyle/core). Embedding an AGPL engine inside every user document is a non-starter for an Apache-2.0 project — it would attach copyleft conditions to redistribution of the runtime blob every document carries. This alone disqualifies it as the embedded runtime.
- **Size (measured from the npm tarball of @vivliostyle/core 2.44.1):** `package/lib/vivliostyle.js` is 777,281 bytes minified, 216,818 gzipped — ~1.5× Paged.js and worse for per-file embedding.
- **Architecture:** a full CSS cascade/layout implementation in TypeScript (2.2 MB of source, monolithic core) — far more spec-complete and more consistent cross-engine (it does its own cascade rather than trusting the host engine's measurements), but not separable into a small chunker-like module.
- **Maintenance (observed/external):** far healthier — HEAD dated today (2026-07-24), regular releases (v2.44.1), active changelog; ~14.8k npm downloads/week.
- Verdict: better engineering and maintenance, wrong license and wrong size for embedding. Useful as authoring-time/CI reference renderer only, and even that with license care (AGPL is fine to *use* as a tool; it never touches shipped files).

## Implications for opendocs

**Verdict: embed a trimmed subset.** Specifically:

1. **Do not embed paged.polyfill.min.js as-is.** ~504 KB on disk per document (99 KB gz) fails the small-file constraint, and 72% of it (css-tree) exists only to parse arbitrary author CSS — a problem opendocs does not have, because page geometry and running-header config live in the od-manifest, not in free-form `@page` CSS.
2. **Take the chunker** (`src/chunker/`, MIT, 44 KB min / 13 KB gz standalone — measured) plus the `Handler`/hook system (`src/modules/handler.js`, `src/utils/handlers.js`, `src/utils/hook.js`). This is the hard, debugged part: DOM fragmentation with Range-based overflow, break tokens, break-avoid logic.
3. **Drop the polisher and css-tree.** Reimplement the needed features — page numbers, running headers from manifest strings, break hints, and (later) footnotes — as small custom Handler subclasses driven by the JSON manifest. Port logic freely from `counters.js`, `string-sets.js`, `footnotes.js` (MIT). Target: 50–80 KB min (~15–25 KB gz) runtime zone (inference from measurements).
4. **Fix the failure mode Paged.js leaves open:** wrap pagination so any mid-run exception restores the original content from the `<template>` — only then is "progressive enhancement" honest for the JS-enabled-but-failing case. With JS stripped, degradation is already perfect (the source DOM is untouched until the script runs).
5. **Keep full Paged.js (and native `@page`) at authoring/print time**, not in the file: the app/CLI can use the full polyfill in the OS webview for print preview parity while the embedded runtime stays minimal. Native `@page` remains the print-fidelity path per the proposal.
6. **Treat pagination as engine-relative:** break positions come from live `getBoundingClientRect` measurement and will differ across WebView2/WKWebView/WebKitGTK. Never store or address page numbers in the canonical content; compute them per render.
7. **Plan the custom paginator on the existing schedule, not sooner.** The chunker's serial full-relayout design has no incremental path (confirmed in code), so very long documents will eventually force the Rust/WASM paginator the proposal already contemplates — but the trimmed chunker comfortably covers the document-editor MVP scale.
8. **Vivliostyle: rejected as base** (AGPL-3.0, 777 KB min), acceptable as an external reference renderer.

License note for the runtime zone: retain the MIT banner (`@license Paged.js ... | MIT`) inside the embedded script; that fully satisfies MIT attribution inside an Apache-2.0 project.
