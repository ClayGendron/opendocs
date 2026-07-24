# lol_html capability envelope for the opendocs CLI

Title: lol_html capability and limitation envelope for opendocs surgical edits
Status: complete
Date: 2026-07-24
Owner: research agent (for Clay Gendron)
Summary: lol_html covers every opendocs write verb (edit/insert/remove/restyle/JSON-island replace natively; move via a verified two-pass source_location byte-splice) with true byte-identical pass-through of untouched markup — provided the format mandates explicit end tags, unique open-tag `data-od` IDs, and a selector surface without sibling combinators.

Sources studied: clone at `/Users/claygendron/Git/Repos/opendocs/context/00_prior_art/lol-html`, commit `02f139c4437b2da666a50d32e11d9158cbe0a393` (Cargo.toml version 3.0.0, unreleased head). Empirical tests ran against **lol_html v2.9.0 from crates.io** (latest published at test time; the 3.0 changelog shows only API-shape and bail-out additions, no behavioral changes to the mechanics tested — `CHANGELOG.md`). Test crate: `.../scratchpad/lolprobe` (`src/main.rs` = 14 probes T1–T14, `src/mem.rs` = memory probes A–C). Evidence classes used below: **[test]** = verified by running code, **[src]** = observed in clone source, **[docs]** = doc-comment/README claim, **[inference]** = reasoned but not directly exercised.

## Question

What exactly can lol_html do for each opendocs CLI verb, with what caveats, and what constraints does that impose on the opendocs format spec — given that the format and the edit engine are co-designed and untouched bytes must pass through verbatim for clean git diffs?

## Capability table

| CLI verb | Supported? | Mechanism | Caveats |
|---|---|---|---|
| `edit <id>` (inner) | Yes, native | `Element::set_inner_content(html, ContentType::Html)` on `[data-od="…"]` | No-op on void elements; nested blocks' pending edits silently discarded; inserted HTML is not validated |
| `edit <id>` (whole element) | Yes, native | `Element::replace(...)` | Same; CLI must re-emit the `data-od` attribute itself |
| `insert --before <id>` | Yes, native | `Element::before(...)` (start-tag anchored) | None significant |
| `insert --after <id>` | Yes, native | `Element::after(...)` (internally routed to end-tag mutations) | **Requires an explicit end tag on the anchor**; misplaced after ancestor's close tag if implicitly closed; silently dropped if unclosed at EOF |
| `remove <id>` | Yes, native | `Element::remove()` | Streams/drops content, no buffering; removes to EOF if end tag missing |
| `move <id> --to <id>` | No native op; **verified two-pass pattern** | Pass 1: capture byte range via `source_location()` (start tag) + end-tag handler (end tag), slice original file bytes; Pass 2: `remove()` + `after(bytes, Html)` | Byte-exact subtree preservation; needs explicit end tags; whitespace hygiene is CLI's job; text-chunk accumulation is NOT a substitute (strips tags) |
| `restyle <id>` | Yes, native | `get_attribute("class")` + `set_attribute(...)` | Reads return raw (entity-undecoded) values; modified attr re-quoted to `"…"`; `set_attribute` escapes `"` but not `&`; stray tag junk dropped when tag is modified |
| `outline`/`read`/`get` | Partially — reads should use a DOM parser | lol_html can do a cheap streaming `outline` (start tags + attrs + byte ranges + depth), but has no DOM, no innerHTML getter, fragmented entity-raw text | Proposal's split (lol_html writes, scraper reads) is correct |
| JSON islands | Yes, native | `set_inner_content(json, ContentType::Html)` on `script` — script content is `ScriptData` raw text, replaced wholesale verbatim | Must escape `</script` (e.g. `<` → `\u003C`) in serialized JSON — lol_html does not protect; `ContentType::Text` would entity-escape and corrupt JSON |
| Byte-identical pass-through | **Yes — verified** | Non-captured content emitted as raw input slices; captured-but-unmodified tokens serialize original raw bytes | Only the mutated token itself is re-serialized |

## Detailed findings

### 1. `edit` — replace inner content or whole element [test, src]

`Element` (`src/rewritable_units/element.rs`) provides `set_inner_content` (line ~469), `replace` (~524), plus `prepend`/`append`, and streaming variants of each.

- **T2a** `set_inner_content("new <em>inner</em>", Html)` on `[data-od="k7f2"]`: exactly the inner bytes changed; the element's own start/end tags and both siblings byte-identical.
- **T2b** `replace(r#"<h2 data-od="k7f2">…</h2>"#, Html)`: whole element swapped; surroundings untouched. The CLI must include the `data-od` attribute in the replacement itself (lol_html does nothing to preserve it).
- Mechanics [src]: `set_inner_content` pushes the new chunk into the start tag's `content_after` and sets `should_remove_content`; the original children are then *dropped as they stream* — no buffering (confirmed by memory probe B below).
- Void elements (`img`, `br`, …): `can_have_content()` is false and `set_inner_content`/`append`/`prepend` are silent no-ops [src: element.rs guards; docs example at line ~344]. `replace`/`before`/`after` still work.
- `ContentType::Html` inserts bytes verbatim, `ContentType::Text` entity-escapes (`<`→`&lt;`, `&`→`&amp;`) [src: `StringChunk::from_str`; test T7b].

### 2. `insert --before/--after` — sibling insertion and end-tag mechanics [test, src]

- `before()` appends to the start tag's `content_before` — anchored at the open tag, always safe (**T3a**).
- `after()` does **not** require you to write end-tag code yourself, but internally it routes through end-tag mutations: `after_chunk` pushes into `end_tag_mutations` when the element can have content (element.rs ~302), and `into_end_tag_handler()` (~697) registers a synthetic end-tag handler that delivers them when the real `</tag>` arrives. So **`after()` works iff the anchor's explicit end tag is parsed**.
- **T3b (critical)**: on `<div><p data-od="a">one<p data-od="b">two</div>`, `after()` on `p[data-od=a]` produced `…</div><p>AFTER-A</p>` — the insertion landed **after the ancestor `</div>`**, not after the paragraph. lol_html's token-stream model does not implement sibling-driven implied end tags; the element is only popped (and its deferred mutations flushed) at an ancestor's end tag. The 3.0 clone documents this as "currently end tag handlers are not invoked for implicitly-closed elements" (element.rs:661) — empirically in 2.9 the handler *does* eventually fire, but anchored to the wrong (ancestor) end tag, which is worse than not firing.
- **T3c**: `after()` on an element unclosed at EOF: content **silently lost** (output = input).
- `end_tag_handlers()` returns `Option<&mut Vec<EndTagHandler>>` (None for void elements); `on_end_tag` is the single-handler convenience. Handlers receive an `EndTag` with `before/after/remove/set_name/source_location`. **T3d** confirmed a registered end-tag handler fires even under implicit close (at the ancestor's end tag).

### 3. `remove <id>` [test, src]

- **T4**: `remove()` on an outer block removed it and all children; following sibling byte-identical.
- No buffering: memory probe **A** removed a ~20 MB element under a 1 MB `max_allowed_memory_usage` cap successfully (output 61 bytes) — content between the tags is dropped as it streams, never accumulated.
- **T13**: element unclosed at EOF → removal extends to EOF. Another reason `validate` must enforce explicit end tags.

### 4. `move <id> --to <id>` — no native op; two-pass byte-splice verified [test]

There is no move/reparent API and no innerHTML/outerHTML getter. Two honest options, both using only lol_html + the source bytes:

**Verified pattern (T5)** — capture-then-reinsert, two parses of the same in-memory file:
1. Pass 1 (read-only): on the source block, record `el.source_location().bytes().start`, and in an end-tag handler record `end.source_location().bytes().end`. Slice the original input: this yielded the exact original bytes `"<p data-od='bb'>second</p>"` including its nonstandard single-quoted attribute — **byte-perfect subtree extraction, no re-serialization**.
2. Pass 2 (rewrite): `remove()` the source block; `after(captured_bytes, ContentType::Html)` on the destination block. T5b output was correct with all other bytes verbatim.

`SourceLocation` exists on `Element`, `EndTag`, `TextChunk`, `Comment`, `Doctype` (2.9+; attribute-level locations added in 2.9 per CHANGELOG). The `Element` doc explicitly points at end-tag handlers to find the element's end (element.rs:727-729) [docs].

Alternatives assessed: pure byte splicing without a second rewrite pass also works once ranges are known (the second pass is just convenience/safety). **Text-chunk accumulation is not a substitute**: `text!` handlers see only text nodes, tags are gone and entities are raw (**T12**: `"Hello world &amp; co"` from `Hello <b>wor</b>ld &amp; co`). A second parse with a different tool is *not* needed.

Caveats: implicit close would make the captured end range point at an ancestor's end tag (see finding 2) — explicit end tags are a hard prerequisite; the CLI owns newline/indentation hygiene around the splice point (moved bytes are inserted exactly adjacent to the destination's end tag).

### 5. `restyle <id>` — read-modify-write attributes [test, src]

- **T6**: `get_attribute("class")` → `"od-h1 note"`; `set_attribute("class", "od-h2 note")` on `<p data-od=k1 class='od-h1 note' other=unquoted title="q&amp;a">` produced `<p data-od=k1 class="od-h2 note" other=unquoted title="q&amp;a">` — only the modified attribute re-serialized (normalized to double quotes); untouched attributes keep their exact original bytes including unquoted and single-quoted forms.
- **T11a**: attribute reads are **raw, entity-undecoded** (`"a &amp; b &lt;x&gt;"`). Documented: "The value may have HTML/XML entities" (element.rs:196) [docs]. CLI must entity-decode before comparing/reporting values.
- **T11b** + docs (element.rs:212-214): `set_attribute` escapes `"` (as `&quot;`) but **not `&`** — output contained `alt="5 < 6 & &quot;q&quot;"`. A value containing text that looks like an entity will be reinterpreted; the CLI should pre-escape `&` itself when writing arbitrary values.
- Clone serialization tests (element.rs `mod serialization`) show that once a start tag is modified, decorative junk inside it (e.g. a stray `/` between attributes) is dropped [src/test-in-clone].
- Attribute names are matched ASCII-case-insensitively [src: attribute_matcher.rs / start_tag].

### 6. Reading/querying — the write/read split [test, src, inference]

lol_html *can* serve `outline` in one streaming pass: element handlers see tag name, all attributes, namespace, and byte offsets; depth can be tracked with end-tag handlers; heading text can be accumulated from text chunks. It **cannot** serve general `get`/`query`/`read`: no DOM, no ancestor/sibling queries at handler time, no innerHTML getter (only source_location slicing), text fragmented at arbitrary points with raw entities, and the selector language is restricted (finding 8).

The proposal's split — **lol_html for writes, scraper for reads** — is right. Two refinements: (a) `outline` and `get <id> --raw` are actually cheap in lol_html (source_location slicing gives exact raw HTML — better than scraper for `raw` reads because scraper re-serializes); (b) scraper's html5ever does spec tree-building (implied tags, foster parenting), so on malformed input scraper's view and lol_html's token-stream view can *disagree* — `validate` requiring well-formed markup keeps the two engines consistent [inference from the two parsers' designs].

### 7. JSON islands — `<script type="application/json">` [test, src]

- Script content is parsed in **ScriptData** raw-text state (**T7c**); no entities, no child tags (src/html/text_type.rs).
- **T7a**: `set_inner_content(json, ContentType::Html)` replaces the island wholesale and verbatim — `{"note":"x < y & z"}` came through untouched. This is the correct verb mechanism.
- **T7b**: `ContentType::Text` entity-escaped the payload (`x &lt; y &amp; z`) — corrupts JSON; never use Text for islands.
- **T7d (hazard)**: a payload containing literal `</script>` is inserted raw and prematurely closes the element — lol_html offers no protection (its own TextType docs warn: "must not contain any text that looks like a closing tag" [docs]). The CLI's JSON serializer must escape — the standard trick is `<` → `\u003C` (or minimally `</` → `<\/`), both JSON-legal.
- Reading islands: accumulate `text!("script#od-manifest", …)` chunks until `last_in_text_node()` — chunks are raw so the JSON string reassembles exactly [src: text_chunk.rs docs; T12 mechanics].

### 8. Selector support [test = T8 on 2.9.0, src = selectors_vm/parser.rs in clone — identical envelope]

**Supported** (`validate_component`, parser.rs:120-185): tag names, `*`, `#id`, `.class`, attribute selectors `[a]`, `[a=v]`, `[a~=v]`, `[a|=v]`, `[a^=v]`, `[a$=v]`, `[a*=v]`, case-insensitivity flag `[a=v i]`, `:nth-child(An+B)`, `:first-child`, `:nth-of-type(An+B)`, `:first-of-type`, `:not(…)` (simple selectors only — no combinators inside), child `>`, descendant (space), selector lists `a, b`.

**Not supported** (parse error): `+` and `~` sibling combinators, `:last-child`, `:last-of-type`, `:only-child`, `:only-of-type`, `:nth-last-*`, `:has()`, `:is()`, `:where()`, `:empty`, `:root`, `:scope`, all pseudo-elements, namespaced selectors, `:nth-child(n of S)`. All confirmed by T8 output (e.g. ``Unsupported combinator `+` in selector``).

Note: attribute-value matching compares the **raw undecoded** bytes and is case-sensitive by default [src: attribute_matcher.rs] — harmless for lowercase base-36 IDs, but `[title="a & b"]` would not match `title="a &amp; b"` [inference from src].

### 9. Untouched-byte pass-through — the git-diff guarantee [test, src]

**Verified byte-identical** on a deliberately gnarly document (mixed-case tags, unquoted/single-quoted attributes, stray junk, named/numeric/invalid entities, CRLF, unclosed `<b><i>`, comment, SVG CDATA, JSON script, implied tbody, `< notatag >`, unclosed trailing `<p>`):
- **T1a** no selector match → identical; **T1b** selectors match `[data-od]` and `script` with reads but no mutation → identical; **T1c** read-only text handler → identical; **T9** same input fed in 7-byte chunks through the streaming `HtmlRewriter` → identical.

Mechanism [src]: the dispatcher emits everything between tokens as raw input ranges (`emit_chunk_before_lexeme`, transform_stream/dispatcher.rs:132-166), and even *captured* tokens serialize their original raw bytes when unmodified (`serialize_self` emits `self.raw.original()`, tokens/start_tag.rs:232-239). There is no normalization pass, no `<head>` injection, no entity or whitespace rewriting. The only re-serialization is the specific token you mutate (see finding 5 for what that entails). Encoding: `rewrite_str` is UTF-8 in/out; opendocs mandating UTF-8 makes decode/re-encode a non-issue [src + inference].

### 10. Error handling, memory model, document size [test, src, docs]

- **Errors**: any handler returning `Err` aborts with `RewritingError::ContentHandlerError`; unsupported selectors fail at settings-build time; memory cap exceedance yields `MemoryLimitExceededError`. After an error the rewriter cannot be resumed (3.0 adds opt-in graceful bail-out that flushes remaining input raw — CHANGELOG). For a CLI this dictates: rewrite into a buffer/temp file and atomically rename only on `Ok` — which the proposal already plans.
- **Strict mode** (default `true`): bails on markup that puts the parser in an ambiguous state it can't resolve without a DOM (e.g. `<select><xmp>…`) — settings.rs:1167-1198 [docs]. Keep it on; `validate` should treat a strict-mode bail as a corrupt document.
- **Memory**: `MemorySettings { preallocated_parsing_buffer_size: 1024, max_allowed_memory_usage: usize::MAX }` (settings.rs:848-850). What buffers: a single token split across `write()` chunk boundaries; a whole start tag with its attributes; a whole comment ("The entire content of the comment will be buffered", settings.rs:24) [docs]; the selector VM stack. What does **not** buffer: element content under remove/set_inner_content/end-tag handlers — memory probes **A/B/C** processed a ~20 MB element under a 1 MB cap (pass-through with an active end-tag handler emitted all 19,888,968 bytes). Whole-file single-`write()` is fine and is the natural CLI mode; there is no practical document-size ceiling for opendocs-scale files.

### 11. Nested/self-referential edge cases [test, src]

- **Nested `data-od` blocks inside an edited/removed block**: the inner element's handler **still runs**, but all its mutations are **silently discarded** (**T4**, **T10**; also the clone's own `inner-remove-me` test fixture, element.rs:781-791). A `batch` that edits both an ancestor and its descendant loses the descendant edit with no error — the CLI must reject or reorder ops whose target lies inside another op's removed/replaced range.
- **Duplicate IDs**: the handler fires once per match (**T14**: 2 hits) — an `edit` against a duplicated ID would rewrite every occurrence. `validate` must enforce uniqueness.
- **Comments**: pass through byte-identical (T1); fully editable via `comments!` handlers (`text/set_text/replace/remove/before/after`, tokens/comment.rs); 3.0 hardens `set_text` against `--!>`-style breakouts (CHANGELOG). Usable later for tracked-changes-style annotations.
- **CDATA**: `<![CDATA[…]]>` in foreign content (svg/math) passes through verbatily (T1) and surfaces as `TextType::CDataSection`; in plain HTML content CDATA is a bogus comment per spec — don't use CDATA in the format [src + inference].
- **Raw-text contexts**: the clone's sanitizer-bypass test suite (element.rs tests: `sanitizer_bypass*`, `noscript_mode`, `foreignobject*`) shows lol_html correctly tracks `<style>/<textarea>/<noscript>`/foreign-content parsing states — tag-lookalike text inside them is not matched as elements [src/test-in-clone].
- **`DocumentEnd::append`** exists for end-of-document insertion (document_end.rs:48); `Doctype` is read/remove-only [src].

## Implications for opendocs

Format-spec constraints (each traces to a finding above):

1. **`data-od` must be an attribute on the element's open tag.** Matching happens on start tags only; there is no other place an ID can live. (Findings 1, 8.)
2. **Every content-zone element must have an explicit end tag — implicit closing is forbidden.** `insert --after`, end-tag handlers, and `move`'s range capture all anchor on the real `</tag>`; with implicit close, content lands after the *ancestor's* end tag (T3b) or is lost (T3c). `validate` must enforce this, and `repair` should close unclosed tags. This also means the spec should simply ban markup that *relies* on HTML's implied-end-tag rules (`<p>` runs, `<li>` runs, implied `</td>`).
3. **IDs must be unique per document (validate-enforced), lowercase base-36 ASCII, entity-free.** Duplicates cause multi-target edits (T14); selector attribute matching is raw-byte and case-sensitive (finding 8).
4. **Block IDs on void elements (`img`, `hr`) need CLI special-casing**: `edit <id>` must use `replace` (inner-content ops are silent no-ops), and the CLI should re-attach the `data-od` in the replacement.
5. **`move` = documented two-pass pattern**: pass 1 capture `[start_tag.source_location().start .. end_tag.source_location().end]` and slice the original bytes (byte-perfect, verified T5); pass 2 `remove()` + `after(bytes)`. No second parser needed; the CLI owns whitespace hygiene at the splice point.
6. **CLI selector surface must be restricted to what compiles**: IDs, tag/class/attr selectors, `>`, descendant, `:nth-child`/`:nth-of-type`/`:first-*`, `:not(simple)`. No `+`/`~`, `:has()`, `:is()`, `:last-child` — so "last slide" style addressing must resolve via the ID index or a read pass, not a selector. `slide[3]` → `section.od-slide:nth-of-type(3)` works (T8).
7. **JSON islands are replaced wholesale with `set_inner_content(…, ContentType::Html)`**, and the format must mandate that serialized island JSON never contains literal `</` (escape `<` as `\u003C`). `ContentType::Text` must never be used for islands. (Finding 7.)
8. **Reads: `outline`/`raw` via lol_html (source_location slicing gives exact raw HTML), `read`/`get`/`query` via scraper** — and `validate` requiring well-formed HTML is what keeps the two parsers' views consistent. The proposal's split was correct; the one thing it under-claimed is that lol_html handles `raw` reads *better* than scraper (no re-serialization).
9. **Canonical style: double-quoted attributes, no stray junk in tags.** Modifying any attribute re-serializes that start tag with the modified attr double-quoted and drops decorative junk — canonicalizing up front keeps `restyle` diffs to exactly one attribute value. (Finding 5.)
10. **`batch` must topologically check ops**: any op targeting a block nested inside another op's `remove`/`replace`/`edit`-inner target is silently discarded by lol_html — the CLI must error on (or explicitly order) such combinations. (Finding 11.)
11. **Atomicity**: handler/parse errors abort mid-stream with partial output — rewrite to temp + atomic rename (already planned) is mandatory, and strict-mode bail = corrupt document surfaced through `validate`.
12. **The clean-git-diff promise is real**: byte-identical pass-through of all untouched markup — including invalid HTML, entities, weird quoting, CRLF, comments, CDATA — is verified at both the API and mechanism level (T1/T9; raw-range emission + raw-token serialization). Memory is O(largest token), not O(document); a 20 MB element streams under a 1 MB cap.

No verb needs redesign; only `move` needs the two-pass pattern, and `insert --after`/`move` impose the explicit-end-tag rule on the spec.

## Appendix: empirical setup

- Crate: `/private/tmp/claude-501/-Users-claygendron-Git-Repos-opendocs/8e2df83d-5139-4a58-93d5-1f84f36d80d7/scratchpad/lolprobe` (`lol_html = "2"` → resolved **2.9.0**).
- `src/main.rs`: T1a–c/T9 pass-through identity (all `true`), T2 edit, T3 insert + implicit-close behavior, T4 remove + nested handler, T5 move capture/splice, T6 restyle quoting, T7 JSON island (`ScriptData`, escape hazards), T8 selector matrix, T10 nested-edit discard, T11 attribute entities/escaping, T12 text accumulation, T13 remove-at-EOF, T14 duplicate IDs.
- `src/mem.rs`: probes A/B/C — 19.9 MB element removed / inner-replaced / end-tag-handled under `max_allowed_memory_usage: 1_000_000`, all `Ok`.
- Clone files most cited: `src/rewritable_units/element.rs`, `src/rewritable_units/tokens/{text_chunk,comment,start_tag,end_tag}.rs`, `src/selectors_vm/parser.rs`, `src/selectors_vm/attribute_matcher.rs`, `src/transform_stream/dispatcher.rs`, `src/rewriter/settings.rs`, `src/html/text_type.rs`, `CHANGELOG.md`.
