# S-0001. Format spec v0.1 and reference fixtures

Title: Format spec v0.1 and reference fixtures
ID: S-0001
Status: landed
Date: 2026-07-24
Owner: Clay Gendron
Summary: Write the normative opendocs format specification from D-0001/D-0002 and hand-author reference files (web + doc types) that double as the first test fixtures.
Decisions: D-0001, D-0002, D-0004

## What

1. `spec/format-v0.1.md` — the normative format specification:
   - The four zones, their fixed order, and their exact markup
     (`od-runtime`, `od-theme`, `od-manifest`, `od-agent-prompt`,
     content zone)
   - The `type` discriminator (`web | doc | slide | sheet`) and what
     each type requires/omits; slide and sheet marked reserved (spec'd
     in later versions)
   - The seven authoring constraints from D-0001, each stated as a
     testable rule with a stable rule ID (`OD-R001`…) that `validate`
     will report
   - The manifest JSON schema for v0.1 (type, format version, page
     geometry for doc type, style registry)
   - The `data-od` ID scheme: charset, length, generation, uniqueness
   - The agent-prompt block template (proposal's spec, updated to the
     accepted verb set and web/doc types)
   - The versioning contract: append-only readers, extract-and-rewrap
     upgrades (TiddlyWiki lesson)
2. `spec/fixtures/web-minimal.html` — smallest valid web-type file
3. `spec/fixtures/web-article.html` — realistic web-type document
   (headings, lists, quote, figure) exercising every constraint
4. `spec/fixtures/doc-minimal.html` — smallest valid doc-type file,
   with a placeholder pinned runtime stub (the real trimmed paginator
   is a later spec; the stub satisfies the format shape: pinned hash,
   crash-restore wrapper skeleton, no-op pagination)
5. `spec/fixtures/invalid/` — one file per violated rule
   (duplicate ID, implied close, inline style, unescaped JSON island,
   …) for future validator tests

## Why

Everything downstream — CLI, validator, app — consumes the format.
D-0001/D-0002 fixed the decisions; this spec turns them into a
normative document and executable examples. The fixtures are the
contract made concrete: S-0002's read verbs run against them.

## Acceptance criteria

- Spec document covers every committed point in D-0001 and the runtime
  zone shape from D-0002; every constraint has a rule ID
- All valid fixtures open and read correctly in a browser, degrade to
  readable HTML with JS disabled, and stay within D-0004 budgets
  (web fixtures ≤20 KB fixed overhead)
- Each invalid fixture violates exactly one named rule
- A reader who has only `spec/format-v0.1.md` can hand-author a valid
  web-type file
- Resolved 2026-07-24 (owner): `data-od` IDs are fixed 6-char lowercase
  base-36, randomly minted by the CLI with re-roll against the
  document's ID set. Rationale: cross-branch/cross-document independent
  generation at 4 chars gives ~0.6% duplicate odds per 100-block merge;
  6 chars (36^6 ≈ 2.2B) makes it negligible for +2 bytes/block.

## Out of scope

Slide/sheet zone details; the real trimmed paginator (own spec);
validator implementation (S-0002+); theme design beyond a minimal
default token set.
