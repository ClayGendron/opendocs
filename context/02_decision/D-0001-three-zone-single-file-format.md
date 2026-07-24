# D-0001. Three-zone single-file HTML format with stable block IDs

ID: D-0001
Status: proposed
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: opendocs documents are single .html files with four ordered zones (runtime, theme+manifest, agent-prompt, content) and stable data-od block IDs, authored under strict well-formedness constraints so a streaming rewriter can edit them surgically.
Informed-by: ../01_research/2026-07-24-opendocs-proposal.md, ../01_research/2026-07-24-lol-html-capabilities.md, ../01_research/2026-07-24-tiddlywiki-lessons.md
Supersedes:
Superseded-by:
Implemented-by:

## Context

The format is upstream of everything — CLI, MCP, and desktop app all
consume it, and both parallel tracks are blocked on its shape. The
proposal argued for single-file semantic HTML; the prior-art studies
now ground that in evidence: TiddlyWiki proves 20 years of single-file
durability (and shows the failure modes), and the lol-html study proves
our chosen edit engine can perform every planned verb with byte-identical
pass-through of untouched markup — but only if the format obeys specific
authoring constraints discovered in that study. Format and edit engine
must be co-designed; this record fixes both halves of that contract.

## Options considered

- **A. Three-zone single-file HTML** (proposal's design, constrained per
  the lol-html study) — viewable anywhere with no toolchain, greppable,
  diffable, agents can read it raw; requires strict authoring rules and
  a validator to keep it editable.
- **B. Markdown source + HTML export** — most token-efficient and
  developer-native, but the artifact users share is then a build product,
  not the source of truth; loses "the file itself is viewable and
  editable anywhere," which is the thesis. Markdown remains a *read
  projection* via `read --as markdown`, not the canonical format.
- **C. Zip/OPC container (docx model)** — clean separation of parts, but
  opaque to grep/diff/agents without tooling; this is exactly the
  property we exist to reject.
- **D. CRDT-native file (Yjs/Automerge/Loro)** — enables collaboration
  but stores state as opaque binary op logs; antithesis of a plain file.
  Already rejected in the proposal; recorded here for completeness.

## Decision

We choose **A**. An opendocs document is a single `.html` file with four
zones in fixed order:

1. **Runtime zone** — `<script id="od-runtime" data-od-version data-od-hash>`,
   pinned and read-only (strategy in D-0002).
2. **Theme zone** — `<style id="od-theme">` (named tokens only) plus
   `<script type="application/json" id="od-manifest">`.
3. **Agent-prompt zone** — `<script type="text/llms" id="od-agent-prompt">`.
4. **Content zone** — semantic HTML; every block carries a stable
   `data-od` ID.

The format commits to these authoring constraints (from the lol-html
capability study; `validate` enforces all of them, `repair` fixes what it
safely can):

1. `data-od` IDs live on the element's open tag, are short lowercase
   base-36 ASCII, and are **unique per document — duplicates are a
   `validate` hard error** (duplicate IDs cause multi-target edits in
   lol_html and silent last-write-wins was TiddlyWiki's failure mode).
2. **Every content-zone element has an explicit end tag.** No implied
   closes (`</p>`, `</li>` may not be omitted): implicit closes make
   sibling insertion land after the wrong end tag or silently drop.
3. Attributes are canonically double-quoted; markup is written in the
   form the rewriter re-serializes, so edits produce minimal diffs.
4. No inline styles in the content zone; appearance is expressed only
   through theme tokens (docx styles-by-reference lesson).
5. JSON islands (manifest, sheet data) are replaced wholesale on edit,
   serialized deterministically (sorted keys, stable layout), and escape
   `<` as `\u003C` — the rule TiddlyWiki converged on and the lol-html
   study independently required, since nothing else prevents
   `</script>` breakout.
6. Void elements (`<img>`, `<hr>`, …) are edited by whole-element
   replacement, never inner-content edits.
7. Batch operations reject any op whose target is nested inside another
   op's edit/remove target (nested mutations are silently discarded by
   the streaming rewriter).

Degradation contract: with JS stripped, the file is readable semantic
HTML (TiddlyWiki's `<noscript>`-title-list dead end is what we are
avoiding); pagination is progressive enhancement; print fidelity comes
from `@page` CSS.

## Consequences

- Easier: surgical ID-targeted edits with clean git diffs (verified
  byte-identical pass-through); agents can grep, diff, and read the file
  raw; any browser is a viewer.
- Harder: hand-authored or foreign HTML must be normalized through
  `repair` before it is editable; the validator carries real
  responsibility from day one; we maintain a format spec, not just code.
- Committed to: HTML as the canonical store (a CRDT may only ever be a
  sync layer, never the source of truth); the four-zone order; ID
  stability across edits as an invariant tools must preserve.
