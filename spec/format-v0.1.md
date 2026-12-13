# opendocs format specification, v0.1

Status: normative (landed with S-0001, 2026-07-24)
Format version string: `opendocs/0.1`
Governing decisions: D-0001 (zones, types, authoring constraints),
D-0002 (runtime zone), D-0004 (size budgets), D-0005 (ID scheme)
Fixtures: `fixtures/` (valid; also the corpus skeletons).
Conformance suite: `corpus/` plus the executable `odoc-case` examples
embedded in this document (D-0009)

An opendocs document is a single `.html` file that any browser renders
with no toolchain, that humans and agents can grep, diff, and read raw,
and that the opendocs CLI can edit surgically with byte-identical
pass-through of everything it does not touch. The format is co-designed
with its edit engine (a streaming rewriter, lol_html): every authoring
rule below exists so that a streaming, non-DOM rewriter can mutate one
block without re-serializing the rest of the file.

## 1. Conformance

- **MUST / MUST NOT** — violating this is a `validate` error. Every
  such requirement carries a stable rule ID (`ODOC-R001`…) that
  `validate` reports and that never changes meaning once published.
- **SHOULD** — deviation is a `validate` warning.
- **Canonical form** — the byte-level form tools emit. Documents are
  valid only in canonical form; `repair` rewrites what it can safely
  fix into canonical form (the per-rule table in §8 says what is
  repairable).

Rules constrain two things: **document state** (checkable on a file at
rest — these have fixtures) and **operations** (constraints on editing
tools — marked *op rule*, no fixture possible).

## 2. File shell

An opendocs file is a UTF-8-encoded HTML document with this exact
skeleton (`{…}` marks holes; zone contents are specified in §3):

```html
<!doctype html>
<html lang="{bcp47}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
{runtime zone — doc/slide/sheet types only}
{theme zone: style + manifest}
{agent-prompt zone}
</head>
<body>
{content zone}
</body>
</html>
```

**ODOC-R001 — document shell.** The file MUST be UTF-8 with LF newlines,
start with lowercase `<!doctype html>`, and contain explicit
`<html lang="…">`, `<head>`, `<body>` elements with explicit end tags.
`<head>` MUST begin with `<meta charset="utf-8">`, the viewport meta,
and a non-empty `<title>`, in that order, before the zones.

Comments (`<!-- … -->`) are permitted anywhere except inside JSON
islands; they pass through edits byte-identical, are not blocks, and
carry no IDs. (Reserved for future annotation features.)

## 3. The four zones

**ODOC-R002 — zone order and identity.** The zones MUST appear in this
fixed order, each at most once, with exactly these element names, `id`
values, and `type` attributes. Zones 2–3 MUST be present in every file;
zone 1's presence is governed by ODOC-R003.

| # | Zone | Markup |
|---|------|--------|
| 1 | Runtime | `<script id="odoc-runtime" data-odoc-version="…" data-odoc-hash="sha256-…">…</script>` |
| 2 | Theme | `<style id="odoc-theme">…</style>` then `<script type="application/json" id="odoc-manifest">…</script>` |
| 3 | Agent prompt | `<script type="text/llms" id="odoc-agent-prompt">…</script>` |
| 4 | Content | `<main id="odoc-content">…</main>` (the only zone in `<body>`) |

### 3.1 Runtime zone

**ODOC-R003 — runtime presence matches type.** The runtime zone MUST be
present when `manifest.type` is `doc`, `slide`, or `sheet`, and MUST be
absent when it is `web`. (Web files are pageless; flowing layout is
native HTML — D-0001. This is what puts web-type fixed overhead at
≤20 KB — D-0004.)

**ODOC-R004 — runtime pinning.** The runtime script MUST carry
`data-odoc-version` (a semver string) and `data-odoc-hash`, whose value is
`sha256-` followed by the standard-base64 SHA-256 digest of the UTF-8
bytes of the script element's text content, exactly as stored (including
any leading/trailing newlines between the tags). The stored hash MUST
match the content. The runtime is **read-only**: no tool may modify its
content or attributes except `repair`, which re-inlines the pinned build
for the file's format version wholesale. Identical bytes per version
mean identical runtimes dedupe in diffs and caches (D-0002).

The v0.1 doc-type runtime is a trimmed Paged.js-derived paginator
(≤80 KB minified, MIT banner retained, manifest-driven — D-0002),
described in [the runtime notes](../runtime/README.md). On failure it
restores the original content. The runtime MUST NOT contain the byte sequence `</script`.

### 3.2 Theme zone

The `<style id="odoc-theme">` element defines the document's entire
appearance as named tokens. Content markup never carries appearance
(ODOC-R012); it references tokens by class, or inherits element defaults
defined here.

**ODOC-R006 — theme selector discipline.** Every style rule in the theme
zone MUST use only these selector shapes:

- `:root` — custom-property tokens (`--odoc-*`) and page-level defaults;
- selectors whose first compound is exactly `#odoc-content` — that is,
  `#odoc-content` followed by end of selector, a combinator, whitespace,
  or a pseudo-class/pseudo-element — element defaults for content
  (e.g. `#odoc-content h1`, `#odoc-content blockquote`). A longer id
  merely *beginning* with those characters (`#odoc-contentious`) is not
  this shape and is a violation;
- classes with the `odoc-` prefix (`.odoc-lead`, `.odoc-note`) — the named
  tokens `restyle` operates on, optionally scoped under `#odoc-content`.

Permitted at-rules: `@page` and `@media` (wrapping the same selector
shapes). No other selectors or at-rules are permitted in v0.1 (element
selectors outside `#odoc-content`, `@import`, `@font-face` are all
violations). For doc-type files the `@page` rule mirrors
`manifest.page`; the manifest is the source of truth and tools keep the
two in sync.

### 3.3 Manifest

A JSON island (§7) holding the document's machine-readable
configuration. Schema in §5.

### 3.4 Agent-prompt zone

A `text/llms` script holding in-file instructions for AI agents — the
AGENTS.md/SKILL.md/llms.txt synthesis. Browsers ignore it; agents
reading the raw file see it before the content. Template in §9. The
content is free text (MUST NOT contain `</script`); the template is the
canonical default, and tools regenerate it on type conversion.

### 3.5 Content zone

`<main id="odoc-content">` holds the document's semantic content and is
the only zone in `<body>`. Its children are governed by the content
model (§6) and the authoring rules (§8). The wrapper itself is a zone
container, not a block: it carries no `data-odoc`.

## 4. Document types

**ODOC-R005 — manifest validity.** The manifest MUST be valid JSON
conforming to the v0.1 schema (§5); in particular `type` MUST be one of
`"web" | "doc" | "slide" | "sheet"`. The `type` field is the single
discriminator for everything type-dependent.

- **`web` — pageless; the prose default.** No runtime zone. Renders as
  a flowing web page; prints acceptably via browser pagination (plus
  any `@media print` rules in the theme).
- **`doc` — paged, print-faithful.** Embeds the pinned paginator
  (§3.1). Page geometry lives in `manifest.page`.
- **`slide`, `sheet` — reserved in v0.1.** The values are valid
  (ODOC-R005) so v0.1 readers don't reject future files, but their
  content models and runtimes are unspecified; v0.1 tools MUST refuse
  to mutate files of these types and SHOULD report them as
  valid-but-unsupported.

**web ↔ doc conversion never touches the content zone** (D-0001). The
two types share one content model; converting rewrites `manifest.type`,
adds or removes the runtime zone, updates the theme's `@page` rule and
the agent-prompt `type:` line — nothing else. Same blocks, same
`data-odoc` IDs, same tokens.

## 5. Manifest schema v0.1

```json
{
  "format": "opendocs/0.1",
  "page": {
    "margins": "25mm",
    "orientation": "portrait",
    "size": "a4"
  },
  "styles": {
    "odoc-lead": {},
    "odoc-note": {}
  },
  "type": "doc"
}
```

| Key | Required | Value |
|-----|----------|-------|
| `format` | yes | `"opendocs/<major>.<minor>"`; this spec is `"opendocs/0.1"` |
| `type` | yes | `"web" \| "doc" \| "slide" \| "sheet"` |
| `page` | doc type only (MUST be absent for web) | object, below |
| `page.size` | yes (within `page`) | `"a4" \| "letter" \| "legal"` or `{"height": "<css-length>", "width": "<css-length>"}` |
| `page.margins` | yes (within `page`) | CSS margin shorthand string (1–4 CSS lengths) |
| `page.orientation` | no | `"portrait"` (default) `\| "landscape"` |
| `styles` | no | the style registry: map of token name → `{}` (object reserved for future per-token metadata). Keys MUST match `^odoc-[a-z0-9-]+$`. Tokens listed here are what `restyle` may apply; the theme zone SHOULD define each. |

Writers MUST NOT emit keys not defined by the format version they
declare; in a file declaring `"opendocs/0.1"`, a manifest key this
table does not define — at any level of the schema (top level,
`page.*`, `page.size.*`, or inside a `styles` entry's reserved `{}`
value) — is a
violation (ODOC-R017). Readers MUST still ignore unknown keys in files
declaring a **newer** format version (§12's append-only contract): a
v0.1 tool cannot know v0.2's key table, so it reports such files with
the `UNSUPPORTED_VERSION` advisory (§8) instead of applying ODOC-R017.
(D-0009: a file that claims v0.1 and carries undefined keys was
written by a broken writer — a typo'd key like `pages` must not
validate clean while silently doing nothing.)

This example is executable — the conformance runner extracts every
`odoc-case` fence in this document and asserts its findings exactly
(spliced here into the `web-minimal` skeleton's manifest zone;
`spec/corpus/README.md` documents the form):

```odoc-case spc5r7 splice web-minimal manifest
{
  "columns": 2,
  "format": "opendocs/0.1",
  "styles": {},
  "type": "web"
}
.
ODOC-R017 24:1
```

## 6. Content model v0.1

Two element sets, both append-only across minor versions:

- **Block elements** — carry a `data-odoc` ID (ODOC-R007):
  `h1 h2 h3 h4 h5 h6 p ul ol li blockquote figure figcaption img hr pre`
- **Inline elements** — never carry a `data-odoc` ID:
  `a br cite code em span strong sub sup`

**ODOC-R015 — content-model whitelist.** Every element in the content
zone MUST be from these two sets. (Notably absent in v0.1: `div`,
`section`, `table` — document structure comes from headings, as in
markdown; `section` is reserved for the slide type; tables are deferred
with sheets.)

Nesting: `li` only inside `ul`/`ol`; `figcaption` and `img` inside
`figure` (`img` may also stand alone); `blockquote` contains block
elements (typically `p`); `pre` contains text and inline `code`; all
other blocks contain text and inline elements. Nested blocks (`li`,
`figcaption`, a `p` inside a `blockquote`, an `img` inside a `figure`)
each carry their own `data-odoc` ID — they are individually addressable.

*Non-normative (tool limit):* the format sets no nesting depth bound,
but conforming tools MAY refuse documents whose blocks nest deeper
than 256 levels as a resource guard against pathological input; a
refusal MUST be a reported error, never a crash. The opendocs tools do
exactly this, at parse time. Real v0.1 documents nest a handful of
levels; a file deeper than 256 remains conforming even where tools
decline it. (D-0011)

Appearance is attached by referencing style-registry tokens in `class`
attributes (blocks or `span`s); ODOC-R012 forbids every other mechanism.

Images are embedded as `data:` URIs (single-file constraint). The +33%
base64 cost is a known, accepted trade-off (D-0004).

## 7. JSON islands

A JSON island is a `<script type="application/json">` zone element (in
v0.1: the manifest; sheet data islands come later). Browsers treat
script content as raw text, so islands are greppable JSON in a plain
file — but nothing except escaping prevents a literal `</script>`
inside a string from truncating the element, and the streaming rewriter
replaces island content verbatim without protecting it.

**ODOC-R013 — island serialization.** Island content MUST be the
canonical serialization of its JSON value: LF newlines, two-space
indent, object keys sorted by Unicode code point at every level,
minimal JSON string escaping **plus `<` escaped as `\u003C`**, UTF-8
(non-ASCII characters raw, not `\u`-escaped), a single LF after the
opening tag and before the closing tag. Consequently the byte sequence
`</` never appears inside an island. *(Op rule half: tools MUST replace
island content wholesale — never patch it textually.)*

## 8. Authoring rules

The rules table. "Repair" = `repair` can fix it mechanically without
judgment calls; everything else is report-only. D-0001 column maps each
rule to the decision's seven authoring constraints.

| Rule | Statement (testable form) | Repair | D-0001 |
|------|---------------------------|--------|--------|
| ODOC-R001 | Document shell exactly as §2 | partial (meta/doctype) | — |
| ODOC-R002 | Zones in fixed order with exact identity markup | no | — |
| ODOC-R003 | Runtime present iff type requires it | yes (add/remove pinned build) | — |
| ODOC-R004 | Runtime hash matches content; runtime read-only | yes (re-inline pinned build) | — |
| ODOC-R005 | Manifest valid against §5 schema | no | — |
| ODOC-R006 | Theme selectors: `:root`, `#odoc-content …`, `.odoc-*` only | no | — |
| ODOC-R007 | Every block element carries `data-odoc` on its open tag; inline elements carry none | yes (mint missing IDs) | C1 |
| ODOC-R008 | `data-odoc` value is exactly 6 chars of `[a-z0-9]` | yes (re-mint) | C1 |
| ODOC-R009 | `data-odoc` values unique per document — **hard error** | yes (first occurrence keeps the ID; later duplicates re-minted, mapping reported) | C1 |
| ODOC-R010 | Every non-void content-zone element has an explicit end tag; markup never relies on HTML's implied-close rules | yes (close tags) | C2 |
| ODOC-R011 | All attribute values double-quoted; no stray junk inside tags | yes (re-quote) | C3 |
| ODOC-R012 | No `style` attributes, `<style>`, `<script>`, or presentational markup in the content zone; appearance via theme tokens only | no (judgment) | C4 |
| ODOC-R013 | JSON islands in canonical serialization with `<` escaping (§7) | yes (re-serialize) | C5 |
| ODOC-R014 | Void elements (`img`, `hr`, `br`) written with no end tag and no trailing `/` | yes (strip `/`) | C6 |
| ODOC-R015 | Content-zone elements only from the §6 whitelist | no | — |
| ODOC-R016 | *(op rule)* A batch MUST reject any op whose target is nested inside another op's edit/remove/replace target | n/a | C7 |
| ODOC-R017 | In a file declaring `"opendocs/0.1"`, every manifest key is one §5 defines, at every schema level | no | — |

Why the load-bearing ones exist (each traces to measured rewriter
behavior in the lol-html capability study):

- **R009 (unique IDs):** the rewriter fires once per match — a
  duplicated ID turns one edit into a multi-target rewrite. Silent
  last-write-wins was TiddlyWiki's data-loss failure mode; hence hard
  error.
- **R010 (explicit end tags):** sibling insertion (`insert --after`)
  and `move`'s byte-range capture anchor on the real end tag. Under an
  implied close, inserted content lands after the *ancestor's* end tag,
  and content after an unclosed element at EOF is silently lost.
- **R011 (canonical quoting):** when a start tag is modified, the
  rewriter re-emits the modified attribute double-quoted and drops
  stray junk. Canonical form up front keeps a `restyle` diff to exactly
  one attribute value.
- **R013 (`\u003C`):** the rewriter inserts island content raw; a
  literal `</script>` inside a JSON string prematurely closes the
  element. `\u003C` is the JSON-legal escape TiddlyWiki converged on
  independently.
- **R014 (void form):** inner-content edits are silent no-ops on void
  elements; they are edited only by whole-element replacement, and the
  canonical no-slash form is what the rewriter emits.
- **R016 (batch nesting):** the streaming rewriter silently discards
  mutations pending on an element nested inside another op's
  removed/replaced range — the batch layer must reject the combination
  rather than lose the edit.

Also op rules, for tool implementers: mutations address blocks by
`data-odoc` ID only (D-0003's mutation guard); whole-element replacements
must re-emit the block's existing `data-odoc` themselves (the rewriter
does not preserve it); all writes go through temp-file + atomic rename.

**Diagnostic namespaces.** Rule ids (`ODOC-RNNN`) are the only codes in
this table's namespace, and a rule id never changes meaning once
published (§1). Tools also emit **advisory codes** — unprefixed
identifiers such as `BUDGET` (§11 tripwires), `UNSUPPORTED_TYPE`
(§4), and `UNSUPPORTED_VERSION` (§5: the file declares a format
version this tool does not implement; version-scoped checks like
ODOC-R017 are suppressed) — for findings that are not conformance
rules. Advisory codes MUST NOT use the `ODOC-R` prefix, and tools MAY
add new ones without a spec change; only the rule table is frozen.

## 9. The `data-odoc` ID scheme

- **Form:** exactly 6 characters from `[a-z0-9]` (lowercase base-36),
  e.g. `data-odoc="a7k2mq"`. ID space 36⁶ ≈ 2.18 billion.
- **Scope:** uniqueness is per document (ODOC-R009). IDs carry no
  meaning, no ordering, and no cross-document identity.
- **Minting:** tools mint IDs by drawing 6 characters uniformly at
  random, checking against the set of IDs currently in the document,
  and re-rolling on collision (a bounded retry limit of 32 is
  unreachable in practice). Cryptographic randomness is not required;
  uniformity matters, predictability doesn't. Hand-authors may choose
  any conforming ID, but agents MUST let the CLI mint (`insert` returns
  the new ID in its envelope) — invented IDs are how collisions happen.
- **Stability:** an ID never changes for the life of its block — not on
  edit, move, restyle, or type conversion. Tools MUST NOT renumber.
  The only sanctioned reassignment is `repair` resolving an ODOC-R009
  duplicate (first occurrence in document order keeps the ID; the
  report includes the old→new mapping).
- **Removal:** removing a block frees its ID; it may later be re-minted
  by chance. Tools and agents MUST NOT treat removed IDs as tombstones.
- **Why 6:** within one document the re-roll makes any length safe; the
  risk is *independent* generation meeting later (two git branches each
  inserting ~100 blocks, or blocks copied between files). At 4 chars
  that's ~0.6% duplicate odds per such merge — a real workflow event;
  at 6 chars it is ~5×10⁻⁶ — negligible, for +2 bytes per block.
  (D-0005.)

## 10. Agent-prompt template

The canonical v0.1 template. The `type:` line matches `manifest.type`;
tools update it on conversion. Documents MAY append document-specific
instructions below the verb list.

```text
# opendocs agent instructions
format: opendocs/0.1
type: web
## Editing this file
- Do not hand-edit the HTML. Use the opendocs CLI (the opendocs MCP
  tool runs the same commands).
- Read content:  opendocs read FILE     (markdown projection)
- See structure: opendocs outline FILE
- Every block has a stable id: data-odoc="a7k2mq". All mutations target
  ids: opendocs edit FILE ID / remove / move / insert --after ID.
- New blocks get their ids from the CLI — never invent one.
- Appearance changes only via theme tokens:
  opendocs restyle FILE ID --token odoc-note
## Invariants — never violate
- Never modify the odoc-runtime script or its hash; never hand-edit the
  odoc-manifest (tools replace JSON islands whole).
- No inline styles in the content zone; no elements outside the
  content model.
- data-odoc ids are stable: never renumber, reuse, or invent them.
- Every non-void element keeps its explicit end tag.
## Before declaring the document done
- Run: opendocs validate FILE
- Then: opendocs render FILE --out check.png — and inspect it.
- Validation passing is NOT delivery. If render is unavailable, say so
  explicitly instead of skipping the check silently.
## Verbs
create outline read insert edit remove move restyle
validate render batch mcp
```

## 11. Size budgets (measurement contract)

Budget definitions for D-0004's ceilings, so every tool measures the
same way:

- **Content-zone bytes** — byte length of `<main id="odoc-content">`
  through `</main>` inclusive.
- **Fixed overhead** — total file bytes minus content-zone bytes.
  Ceilings: **≤20 KB** for web type, **≤100 KB** for doc type
  (runtime ≤80 KB within it).
- **Markup ratio** — content-zone bytes **excluding embedded media
  payloads** (the byte length of `data:` URI attribute values) ÷
  plain-text bytes of the content zone (tags stripped, entities
  decoded, whitespace kept). Ceiling: **≤2** (D-0007 raised this from
  1.5: the `odoc` prefix rename measurably moved the reference article
  fixture from 1.48 to 1.51, and a ceiling breachable by a two-byte
  spelling change guarded noise, not structure — OOXML-style bloat
  measures ~10×). Media payloads are excluded because D-0004 accounts
  for the base64 cost separately (a fixed +33% over raw binary); this
  metric measures structural markup overhead, which is the property
  the budget protects.

`stats` reports all three. Budget breaches are project tripwires that
reopen D-0004/D-0002 — not per-file validation errors; `validate`
SHOULD warn. The on-disk format is never compressed.

## 12. Versioning contract

- **Version string:** `manifest.format` = `"opendocs/<major>.<minor>"`.
  Minor versions are strictly additive: new manifest keys, new content
  model elements, new tokens. Nothing existing changes meaning.
- **Append-only readers:** a reader for `opendocs/M.x` MUST accept any
  `M.y` file, ignoring unknown manifest keys, unknown `odoc-*` classes,
  and unknown `data-odoc-*` attributes. Rejecting a same-major file
  because of an unknown addition is a reader bug.
- **Extract-and-rewrap upgrades:** crossing a major version (or
  refreshing the shell within one) is performed by extracting the
  manifest and content zone and rebuilding the shell — runtime, theme
  scaffold, agent prompt — from the target version's templates. Tools
  MUST NOT patch a shell in place across versions. (TiddlyWiki's
  lesson: in-place-upgraded files accumulate every generation's scar
  tissue; extraction keeps the content, which is the part that matters,
  byte-stable.)
- **Runtime upgrades:** a runtime change is a version change —
  `repair` swaps the whole pinned build and its
  `data-odoc-version`/`data-odoc-hash` pair; there is no partial patching
  (ODOC-R004).

## Appendix A — fixtures and verification

| File | Type | Purpose |
|------|------|---------|
| `fixtures/web-minimal.html` | web | smallest valid file; the hand-authoring floor |
| `fixtures/web-article.html` | web | realistic prose exercising every v0.1 block kind |
| `fixtures/doc-minimal.html` | doc | smallest valid paged file, paginator (§3.1), hash-pinned |
| `corpus/*.json` + embedded `odoc-case` blocks | — | the conformance corpus (D-0009): exhaustive expected-findings cases, spliced into the valid fixtures as hash-pinned skeletons (see `corpus/README.md`) |
| `fixtures/invalid/*.html` | — | CLI presentation anchors only — no longer the conformance surface (see `fixtures/invalid/README.md`) |

Verification results are appended below when fixtures change.

### Verification 2026-12-13 (S-0008)

Measured with opendocs-core::budget and wc -c runtime/pinned.js.
The 2,758-byte runtime includes the full MIT license.

| Fixture | Bytes | Fixed overhead | Markup ratio |
|---|---:|---:|---:|
| web-minimal | 2,297 | 2,077 | 1.35 |
| web-article | 8,841 | 3,198 | 1.51 |
| doc-minimal | 6,148 | 5,852 | 1.24 |

See [reference reader profile](reader-profile.md) for the scope of
the browser comparisons.

### Verification 2026-07-24 (S-0005 odoc rename)

Same fixtures re-measured after the D-0007 prefix rename (`data-odoc`
adds 2 bytes per block element) and against the 2× ceiling D-0007 set:

| File | Total | Fixed overhead | Ceiling | Markup ratio | Ceiling |
|------|-------|----------------|---------|--------------|---------|
| `web-minimal.html` | 2,310 B | 2,090 B | 20 KB | 1.35 | 2 |
| `web-article.html` | 8,854 B | 3,211 B | 20 KB | 1.51 | 2 |
| `doc-minimal.html` | 3,591 B | 3,276 B | 100 KB | 1.22 | 2 |

The article fixture's 1.48 → 1.51 move is the measured cost of the
rename D-0007 records; it is what showed the old 1.5 ceiling was
falsifiable by spelling. Structural-bloat detection is unaffected —
the gap between semantic HTML (~1.2–1.5) and run-splitting XML (~10)
is two orders of magnitude, not two hundredths.

### Verification 2026-07-24 (S-0001 landing set — pre-rename spellings)

Budgets (§11 definitions; `wc -c` equivalents, LF, UTF-8):

| File | Total | Fixed overhead | Ceiling | Markup ratio | Ceiling |
|------|-------|----------------|---------|--------------|---------|
| `web-minimal.html` | 2,272 B | 2,056 B | 20 KB | 1.33 | 1.5 |
| `web-article.html` | 8,706 B | 3,131 B | 20 KB | 1.48 | 1.5 |
| `doc-minimal.html` | 3,539 B | 3,228 B | 100 KB | 1.21 | 1.5 |

- All fixed overhead is ≤3.3 KB — an order of magnitude inside the
  web-type ceiling. doc-minimal's overhead will rise toward ~83 KB when
  the real ≤80 KB paginator replaces the stub; still inside 100 KB.
- **The 1.48 on web-article is a genuine early warning:** realistic
  prose with dense inline markup (`em`/`strong` substitution lists) and
  6-char IDs on every block sits within 2% of the 1.5× budget. The
  budget holds, but there is near-zero headroom for future structural
  decoration — exactly the pressure D-0004 intended the ceiling to
  exert. The D-0004 benchmark spike should confirm on longer documents
  (ratio improves as paragraphs lengthen; this fixture is list-heavy).
- Checked programmatically: zone order/identity, runtime presence per
  type, ID form/uniqueness/coverage (every block element, no inline
  element, carries an ID), manifest JSON validity + sorted keys + no
  unescaped `<`, and runtime hash recomputation (`doc-minimal`'s
  pinned hash round-trips).
- Rendering: all three valid fixtures screenshotted in headless Chrome
  150 (900 px viewport) — typography, blockquote, both list kinds,
  data-URI SVG figure, hr, and pre all render correctly.
- JS-off degradation: the stub paginator is a no-op that only touches
  the DOM in its crash-restore path, so JS-off output is identical to
  JS-on by construction; web-type files contain no script at all.
  (A JS-disabled headless screenshot was not obtainable from this
  Chrome build; re-verify visually when the real paginator lands —
  that is the point at which JS-on and JS-off genuinely diverge.)
