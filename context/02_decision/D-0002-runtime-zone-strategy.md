# D-0002. Runtime zone: trimmed Paged.js-derived paginator, hash-pinned

ID: D-0002
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: doc-type files (paged) embed a trimmed, manifest-driven paginator derived from Paged.js's chunker (~50-80 KB target, MIT-bannered, version+hash-pinned, crash-restoring); web-type files embed no runtime at all; full Paged.js only at authoring time; custom Rust/WASM paginator stays deferred.
Informed-by: ../01_research/2026-07-24-pagedjs-runtime-viability.md, ../01_research/2026-07-24-tiddlywiki-lessons.md
Supersedes:
Superseded-by:
Implemented-by: ../../spec/format-v0.1.md (S-0001; zone shape + pinning + crash-restore stub — the trimmed paginator itself is still pending its own spec)

## Context

Scope: this record covers the paginator — the runtime for **doc-type
files** (paged). Web-type files, the prose default per D-0001, embed
**no runtime zone at all**: flowing layout is native HTML, so their
fixed overhead is theme + manifest + agent prompt only. Slide and sheet
runtimes (present mode; virtualization + formula engine) are separate,
later decisions.

Every doc-type file embeds its own paginator, so runtime size
multiplies across every paged file a user ever saves. TiddlyWiki quantifies the
danger: 91% of an empty file is re-serialized runtime, so a one-character
edit rewrites 2.5 MB and defeats caching and diffing — their eventual
external-core fix is our pinned runtime zone in embryo. The Paged.js
study measured what naive embedding would cost: 516 KB minified
(101 KB gz), of which 72% is css-tree — a CSS parser needed only to read
arbitrary author stylesheets, which opendocs doesn't have (page config
lives in the manifest). The chunker alone is 44 KB minified with no
dependencies on the rest. Two further findings force design details: a
mid-run Paged.js crash leaves a blank page because it moves `<body>` into
a `<template>` before repaginating, and Vivliostyle — the main
alternative — is AGPL-3.0 and heavier still.

## Options considered

- **A. Embed full Paged.js** — fastest to ship, feature-complete; 516 KB
  per document betrays the small-file thesis, and 72% of the payload is
  dead weight for our use case.
- **B. Embed a trimmed Paged.js-derived runtime** — chunker + handler
  hook system, page numbers/running headers reimplemented as small
  manifest-driven handlers; ~50-80 KB estimated. We own a derived bundle
  and its maintenance.
- **C. No embedded runtime — bake pagination into the file at save time**
  — smallest files, but baked page breaks are wrong the moment a
  different engine/viewport/font renders the file, and stale layout
  masquerades as truth. Contradicts "viewable anywhere, differences
  accepted."
- **D. Vivliostyle as the base** — more spec-complete and healthier
  maintenance, but AGPL-3.0 is incompatible with embedding in every user
  document under an Apache-2.0 project, and it is larger (777 KB min).
- **E. Custom Rust/WASM paginator now** — cleanest long-term, but months
  of work before a single document renders; premature at day 0.

## Decision

We choose **B**:

- The runtime zone embeds a trimmed paginator derived from Paged.js's
  chunker and Handler/hook architecture; polisher and css-tree are
  dropped; running headers, page numbers, and page geometry are driven by
  the `od-manifest` JSON rather than parsed CSS. Size budget: **≤80 KB
  minified**; breach of that budget reopens this decision.
- The runtime is wrapped in a crash-restore guard: if pagination throws,
  the original content zone is restored (never a blank page). This is
  non-negotiable given the upstream failure mode.
- The runtime is pinned: `data-od-version` + `data-od-hash` (sha256) on
  the script tag; the CLI treats it as read-only and `repair` re-inlines
  the pinned build. Identical bytes per version mean identical runtimes
  dedupe in diffs and caches (TiddlyWiki's external-core lesson, kept
  self-contained).
- Paged.js's MIT license banner is retained in the embedded bundle; the
  derivation is documented.
- Full Paged.js may be used at authoring/print time inside the app;
  Vivliostyle serves only as an external reference renderer for
  divergence testing.
- The custom Rust/WASM paginator remains on the roadmap as a
  performance-driven successor (known upstream pain starts ~170-300
  pages), not accelerated.

## Consequences

- Easier: documents stay small and diff-friendly; pagination behavior is
  ours to version and test; no AGPL exposure; honest progressive
  enhancement (JS stripped → readable source, crash → restored source).
- Harder: we maintain a derived bundle and must track upstream fixes
  manually; manifest-driven handlers are new code we must write and test;
  trimming must be re-validated against real documents.
- Committed to: the ≤80 KB runtime budget; hash-pinned read-only runtime
  as a format invariant; crash-restore semantics; MIT attribution in
  every runtime-bearing file; no runtime zone in web-type files.
