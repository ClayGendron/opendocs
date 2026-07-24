# TiddlyWiki's 20-Year Single-File Architecture: Lessons for opendocs

Title: TiddlyWiki architectural lessons for opendocs — runtime embedding, save mechanics, store format, and versioning
Status: complete
Date: 2026-07-24
Owner: research agent (for Clay Gendron)
Summary: The runtime, not the data, is ~95% of every TiddlyWiki file and gets re-serialized on every save — opendocs's pinned, version-stamped runtime zone is the fix TiddlyWiki itself converged on (external core), and TiddlyWiki's other durable wins (JSON `<script>` store with `<` escaping, sorted deterministic serialization, dual-format readers with a save-time compatibility shim, in-file upgrade path) map directly onto our three zones.

Commit studied: `abf8ffdbca225798973ff6c56991484d5390e863` (2026-07-22, v5.5.0-prerelease) in the read-only clone at `/Users/claygendron/Git/Repos/opendocs/context/00_prior_art/tiddlywiki`. All file paths below are inside that clone unless noted. Evidence labels: **[code]** = observed in the clone, **[built]** = measured on artifacts I built from the clone into the scratchpad, **[docs]** = tiddlywiki.com / community knowledge, **[inference]** = my judgment.

## Question

What does TiddlyWiki's 20-year single-file architecture teach opendocs about runtime embedding, save mechanics, file structure, and versioning — both what to copy and what to avoid?

## 1. File anatomy

The saved file is produced by one master template, `core/templates/tiddlywiki5.html.tid` **[code]**. Order of zones in the emitted HTML:

1. `<head>` with `<meta name="tiddlywiki-version" content="...">` and generator/application-name metas, plus "raw markup" injection points (tiddlers tagged `$:/tags/RawMarkup*` are inlined verbatim — TiddlyWiki's escape hatch for pre-boot CSS/JS).
2. `<div id="styleArea">` — boot CSS.
3. `<noscript><div id="splashArea">` — static fallback content (see §6).
4. The **store area** (`core/templates/store.area.template.html.tid`): a `<script class="tiddlywiki-tiddler-store" type="application/json">[ ... ]</script>` holding one JSON object per line per tiddler, followed by an **empty** `<div id="storeArea" style="display:none;"></div>` kept purely "for compatibility with v5.1.x tooling" (comment in the template) **[code]**.
5. `<div id="libraryModules">`, `<div id="bootKernelPrefix">` (`boot/bootprefix.js`, 3,795 B), `<div id="bootKernel">` (`boot/boot.js`, 90,962 B) — plain `<script type="text/javascript">` tags wrapped in hidden divs, each carrying its tiddler fields as `data-tiddler-*` attributes (`core/templates/javascript-tiddler.tid`) **[code]**.

Data-vs-runtime separation is real but inverted from what you'd expect: the boot *kernel* is a small script at the bottom, while the entire **core application ships as data** — the `$:/core` plugin is a single tiddler *inside the JSON store* whose text is a JSON bundle of ~1,500 sub-tiddlers (all core modules, templates, UI). The kernel evals those modules at boot.

Measurements **[built]** (`node tiddlywiki.js editions/empty --output <scratchpad> --build empty emptyexternalcore`):
- `empty.html`: **2,552,860 bytes** (~2.5 MB), 3,180 lines.
- The single line holding the `$:/core` plugin tiddler: **2,319,264 bytes — 91% of the file**. Boot kernel + prefix add ~95 KB. Actual user data in an empty wiki: a few KB.
- `empty-external-core.html`: **112,894 bytes**, plus a shared `tiddlywikicore-5.5.0-prerelease.js` of 2,390,741 bytes.

So an "empty document" costs 2.5 MB, ~95% of which is identical runtime bytes repeated in every file on disk. This is the number one structural cost of their design.

## 2. Runtime embedding and the external-core mitigation

Every save re-renders the whole file through the template: `SaverHandler.saveWiki()` calls `wiki.renderTiddler(...,"$:/core/save/all")` (`core/modules/saver-handler.js`) which re-emits boot kernel + `$:/core` + all tiddlers as one string **[code]**. Consequences **[inference + docs]**: every autosave rewrites ~2.5 MB even for a one-character edit; no browser/CDN caching of the runtime is possible; syncing N wikis stores N copies of the same core; and diffing two saves shows a 2.3 MB unchanged line.

Their mitigation, added in v5.2.x **[docs]** and present in the code **[code]**: the **external-core build**. `core/templates/external-js/tiddlywiki5-external-js.html.tid` emits the same file minus `$:/core`, ending with `<script src="tiddlywikicore-<version>.js" onerror="alert('Error: Cannot load ...')"></script>`. The companion artifact is built by `core/templates/external-js/tiddlywiki5.js.tid`: a self-contained JS file that defines a `_load(window, tiddler)` shim, pushes every core tiddler into `$tw.preloadTiddlers`, and `boot.js` picks those up at startup (`$tw.preloadTiddlers` handling around line 2547) **[code]**. The filename is version-stamped via the filter `[[tiddlywikicore-]addsuffix<version>addsuffix[.js]]` (`editions/empty/tiddlywiki.info`) — versions coexist side by side, and a wiki pins its core by filename. This is exactly opendocs's "pinned, hash-identified runtime zone," reached after ~15 years of shipping the fat variant. Note what they gave up: the external-core file is no longer single-file (the `onerror` alert exists because a mislaid core JS bricks the wiki), which is why it stayed opt-in.

Also relevant: `$tw.utils.checkVersions`/`compareVersions` (semver-ish major.minor.patch compare, `boot/boot.js` lines 516–543) is how the kernel and upgrader decide whether an incoming core/plugin is newer **[code]**.

## 3. Save mechanics — the saver parade

`core/modules/saver-handler.js` **[code]**: savers are modules of `module-type: saver`, each exposing `canSave(wiki)` (environment probe), `create()`, and `info = {name, priority, capabilities}` where capabilities ⊆ {`save`, `autosave`, `download`}. At save time the handler walks savers from **highest priority down** and uses the first one whose capabilities include the requested method and whose `save()` returns true. Catalog (priority — mechanism — problem it works around) **[code]**:

| Saver | Pri | Capabilities | Workaround for |
|---|---|---|---|
| `custom.js` | 4000 (default) | save, autosave | Host app injects `window.$tw.customSaver` (also probed on `window.parent` across iframe, with cross-origin try/catch) — the generic hook TiddlyDesktop-style wrappers use |
| `put.js` | 2000 | save, autosave | HTTP PUT to own URL (WebDAV); OPTIONS-probes for a `dav` header; **ETag + If-Match, maps 412 to an edit-conflict error** |
| `github.js`/`gitlab.js`/`gitea.js` | 2000 | save, autosave | Commit the file via Git-forge REST APIs (no local write possible) |
| `upload.js` | 2000 | save, autosave | POST to a PHP `store.php` with `backupDir` — server keeps backups |
| `andtidwiki.js` (1600), `twedit.js` (1600), `tiddlyie.js` (1500) | | | Per-platform native shims (Android app, iOS app, IE extension) |
| `tiddlyfox.js` | 1500 | save, autosave | DOM message-box protocol to the TiddlyFox Firefox XUL extension; contains ~25 lines of file:// URL → OS-path conversion for Windows/UNC/Mac quirks (killed when Mozilla dropped XUL **[docs]**) |
| `fsosaver.js` (120), `msdownload.js` (110) | | | IE ActiveX FileSystemObject / msSaveBlob |
| `download.js` | 100 | save, download (+autosave only if user opts in via `$:/config/DownloadSaver/AutoSave`) | HTML5 `<a download>` Blob — the universal fallback that makes the user re-download the whole file per save |
| `postmessage.js` | 100 | save, autosave | postMessage to an embedding page |
| `manualdownload.js` | 0 | save, download | Data-URI link the user right-click-saves — the absolute last resort |

Timimi (WebExtension + native-messaging host) and TiddlyDesktop are external projects, not in core; they hook in via the extension/custom-saver paths **[docs]**.

Residual lessons for a native-backend design:
- **Dirty tracking is store-level, not save-level** **[code]**: the handler counts changes matching a configurable filter (`$:/config/SaverFilter`), decrements to zero only on successful save, toggles a `tc-dirty` body class across all open windows, and registers a `beforeunload` confirm. Autosave is debounced against the tiddler event queue (`pendingAutoSave`) so a save never races a batch of changes mid-flight.
- **Conflict detection even when you "own" the file**: the PUT saver's ETag/If-Match/412 dance is the only optimistic-concurrency handling in core, and its own TODO comment ("in case of edit conflict... Merging would be ideal") admits it is unfinished. A native backend should do the equivalent (mtime/hash check before write) because files get synced by Dropbox/iCloud behind your back **[inference]**.
- **Backups are bolted on, not designed in**: only `upload.js`'s server script has a backup dir; the upgrade wizard resorts to telling users "keep a safe copy of your previous file" **[code]**. Atomic write + versioned backup should be a core guarantee in opendocs's Rust writer, not a per-transport accident.
- The whole-file-string save contract (`save(text, method, callback)`) is what makes the parade possible at all — every transport is trivially pluggable because the unit is one string **[inference]**: worth keeping even with a native backend (export, share, publish paths reuse it).

## 4. Upgrades and versioning — the part done best

The backward-compatibility contract has three layers, all observable in code:

1. **The reader accepts every historical store format.** `core/modules/deserializers.js` `text/html` handler recognizes: (a) TiddlyWiki *Classic* (2004-era) `<div id="storeArea">` with `text/x-tiddlywiki` tiddlers, (b) TW5 ≤5.1.x DIV/PRE store, (c) TW5 ≥5.2.x JSON `<script class="tiddlywiki-tiddler-store">` stores (plural — it loops over all matches), (d) encrypted store areas, and (e) falls back to importing an arbitrary HTML file as a single tiddler. `boot.js` `$tw.loadTiddlersBrowser` likewise probes seven legacy container IDs plus the new script class **[code]**. Old files just open in new cores — the reader carries the whole format history forever.
2. **The writer emits a compatibility shim.** The new JSON store is accompanied by an empty old-style `<div id="storeArea">` so v5.1.x-era *external tooling* that pattern-matches on the marker still recognizes the file (`core/templates/store.area.template.html.tid`), and a `storeAreaFormat` variable lets builds still emit the old DIV format entirely **[code]**. Format migrations were done marker-compatibly, not cleanly.
3. **Upgrading a file = importing its tiddlers into a fresh runtime.** The upgrade wizard (`editions/upgrade/`, `plugins/tiddlywiki/upgrade/UpgradeWizard.tid`) is itself a TiddlyWiki: you drag your old file onto upgrade.html (hosted or downloaded — "Your data will not leave your browser"), the deserializer extracts the tiddlers, `module-type: upgrader` modules filter them, and you save a new file wrapping your old data in the new core **[code]**. The upgraders (`core/modules/upgraders/`): `plugins.js` swaps embedded plugins for newer versions from a bundled `$:/UpgradeLibrary`, suppresses older-than-installed versions via `checkVersions`, and hard-blocks known-incompatible plugins; `system.js` refuses to import stale state (`$:/temp/*`, `$:/state/*`, `$:/StoryList`) and warns if a user has overridden core modules; `themetweaks.js` migrates renamed settings tiddlers **[code]**.

Key insight **[inference]**: because the runtime is data-addressed (tiddlers by title) rather than structurally coupled to the file, "upgrade" is just *re-wrapping the data in a new runtime*, and "open old file" is just *parsing an old store format*. The data model (titled key-value records) has been stable across 20 years even as the store encoding changed twice. The version number rides in `<meta name="tiddlywiki-version">` and in each plugin's `version` field; compatibility decisions are made per-plugin with semver compare, not per-file.

## 5. Data model — tiddlers vs. data-od blocks

A tiddler is a flat map of string fields with `title` as the primary key **[code]**. Addressing for edits is always by title. Relevant mechanics:

- **Ordering is data, not file position.** The save filter ends in `+[sort[title]]` (`core/templates/save-all.tid`), so the store is **alphabetically sorted and deterministic** — same content, same bytes, one tiddler per line (the JSON store joins entries with `,\n`) **[code]**. Display order (the "story") lives in a `$:/StoryList` list field (`core/modules/story.js`), and list fields generally hold ordered arrays of titles. This is a huge diff/merge win and directly transferable: opendocs's DOM order is our story order, but serialization should still be deterministic.
- **Volatile state is namespaced and excluded**: `$:/state/*`, `$:/temp/*`, `$:/HistoryList` are filtered out of every save (`save-all.tid`) and refused by the upgrader **[code]**. opendocs equivalent: never let selection/scroll/UI state leak into the saved file.
- **Renames are the weak point.** Titles are both identity and human-readable name, so renaming breaks references. Core's `renameTiddler` (`core/modules/wiki-bulkops.js`) relinks only via pluggable `relinker` modules, of which core ships exactly one (`core/modules/relinkers/tiddlers.js`, covering tags/list fields) — body-text links are not relinked in core; the community "Relink" plugin exists for that **[code + docs]**. opendocs's split — opaque stable ID (`data-od="k7f2"`) for identity, separate from any human-visible heading text — dodges this entire failure class. Keep IDs meaningless and never derived from content **[inference]**.
- Collisions: last-write-wins on title (`addTiddler` replaces); there is no duplicate detection in the store format itself — the deserializer happily returns duplicate titles and later ones overwrite earlier ones **[code]**. opendocs's `validate` verb should make duplicate `data-od` IDs a hard error instead.

## 6. Degradation with JS disabled

`tiddlywiki5.html.tid` wraps a `<noscript><div id="splashArea">` around `$:/core/templates/static.area` **[code]**. What it renders (`static.content.tid`): the comment says it plainly — "For Google, and people without JavaScript" — and the default output is a **bare `<ul>` of tiddler titles**, not content (wikis can add real content via `$:/tags/RawStaticContent`). Encrypted wikis show only "enable JavaScript and enter the password." There is a separate, much better *static render* path — `static.template.html.tid` / `static.tiddler.html.tid` and the `static` build target render full HTML per tiddler — but that produces *additional* files, not the single file itself **[code]**.

Honest contrast: TiddlyWiki is an app that carries its data; with JS off the single file is essentially opaque (a title listing atop 2.5 MB of hidden machinery). opendocs inverts this: the content zone *is* semantic HTML and the runtime is progressive enhancement — with JS stripped, an opendocs file remains the document. This is the single biggest philosophical divergence and it is the right one for documents meant to outlive their tooling **[inference]**. TiddlyWiki couldn't do it because its content is wikitext (a non-HTML source format needing the runtime to render); opendocs must protect this property by never letting canonical content require runtime transformation (the sheets JSON-island is a deliberate, bounded exception with the `<table>` fallback).

## 7. Encoding/escaping pitfalls of content inside HTML

Observed defenses, all of which opendocs's JSON islands will need **[code]**:

- **`</script>` termination**: the JSON store escapes every `<` as `<` — `json = json.replace(/</g,"\\u003C")` in `core/modules/widgets/jsontiddler.js` (enabled via `escapeUnsafeScriptChars="yes"` in `core/templates/html-json-tiddler.tid`). Escaping *all* `<` (not just `</script`) is the robust choice: it also kills `<!--` (which can open a script-data comment state) and any nested `<script` sequence, and is a no-op for JSON semantics. Copy this exactly.
- **Reader side**: the deserializer finds the store's end by regex `/<\/script>/gi` from the store start (`deserializeNewStoreArea` in `core/modules/deserializers.js`) — safe only because the writer guarantees no unescaped `</script>` inside. Writer discipline and reader assumption form a contract; opendocs's `validate` should check the invariant explicitly rather than trust the writer **[inference]**.
- **Old DIV store** needed full HTML entity encoding of text (`htmlTextEncode`: `&`, `<`, `>`; attribute values additionally `"` via `htmlEncode`, `core/modules/utils/utils.js` lines 580–594) plus escaped line breaks — an entire encode/decode layer (`entityDecode`, `unescapeLineBreaks`) that the JSON store made obsolete. Lesson: storing structured data as HTML markup costs you a bespoke escaping scheme *and* case-insensitive attribute names; a JSON `<script>` island with one escape rule is strictly simpler. TiddlyWiki's 5.2.0 move from DIV to JSON store **[docs]** is direct validation of opendocs's JSON-island choice.
- **Non-ASCII**: `$tw.utils.jsonStringify` escapes all chars ≥ 0x80 to `\uXXXX` unless `rawUnicode` is requested (`utils.js` line 667) — "for portability." With `<meta charset="utf-8">` at the very top of the file (their template emits it first in head) raw UTF-8 is fine; the belt-and-braces `\u` escaping guards against charset-mangling transports **[code + inference]**. Reasonable default for opendocs: raw UTF-8 with charset declared, escape only the control chars, `<`, and U+2028/U+2029.
- **MOTW**: `core/templates/MOTW.html.tid` emits a "Mark of the Web" comment (`<!-- saved from url=(0021)https://tiddlywiki.com -->` with literal CR LF entities) needed by IE-era local-file security **[code]** — a reminder that local single-file HTML lives inside browser security policy quirks that change over decades; keep such shims isolated in one template as they did.

## 8. Build system

`tiddlywiki.js <edition> --build <target>` runs named command sequences from the edition's `tiddlywiki.info` **[code]**. The `editions/empty/tiddlywiki.info` build map shows the pattern: every artifact — fat single file (`--render $:/core/save/all empty.html`), external-core pair (`--render $:/core/save/offline-external-js` + `--render $:/core/templates/tiddlywiki5.js tiddlywikicore-<version>.js`), image-externalized variant, static site — is **a render of a template tiddler over the same store, selected by a save filter**. Editions = store composition (plugin list); builds = template × filter. The runtime artifact itself is version-stamped by filename at build time.

Transferable **[inference]**: produce opendocs's runtime-zone artifact the same way — one canonical build (`opendocs-runtime-<version>.js`, plus content hash), and make every file flavor (full document, runtime-external app-cache variant, static export) a template over the same content model rather than separate code paths. Also worth copying: the deliberate `empty.html` build as the canonical "new document" artifact — the empty file *is* a build output with the exact bytes of the pinned runtime, not something assembled ad hoc by the app.

## Implications for opendocs

**Copy:**

1. **Runtime pinning (runtime zone).** TiddlyWiki paid ~2.3 MB per file per save for 15+ years before shipping the external-core escape hatch, whose design — version-stamped filename, preload-shim artifact, coexisting versions — is opendocs's runtime zone in embryo. Our improvement: keep the file single-file (runtime embedded) but make the zone byte-identical for a given `data-od-version`/`data-od-hash`, so (a) the app can dedupe/cache runtime bytes across documents, (b) diffs of two saves never touch the runtime line, and (c) `repair` can re-inline the pinned runtime from a trusted local registry by hash. Never re-generate the runtime during a content save — TiddlyWiki's single biggest structural cost was exactly that coupling.
2. **Store escaping (manifest/sheet JSON islands).** Adopt the `jsontiddler` rule verbatim: escape every `<` as `<` in JSON emitted into `<script>` elements; declare UTF-8 first in the file; escape U+2028/U+2029 and control chars; have `validate` assert no raw `</script`/`<!--` inside any island instead of trusting the writer.
3. **Versioning contract.** (a) Reader keeps every historical format forever — deserializers are append-only, cheap, and the reason a 2004 file opens in 2026. (b) When the format changes, the writer emits markers old tooling recognizes (their empty `<div id="storeArea">` shim). (c) Version stamps at two granularities: file (`<meta>` / `data-od-version`) and component (per-plugin `version` + semver compare) — upgrade decisions are per-component. (d) Ship an upgrade tool that is itself a document of the format, working by extract-data-and-rewrap, with upgrader hooks that filter volatile state and block known-bad components. opendocs's analog: `opendocs upgrade file.html` = parse content zone + manifest with the all-formats reader, re-emit under the new runtime/manifest schema, refuse to carry over UI state.
4. **Atomic saves & dirty state.** Copy the semantics even though our transport is trivial: store-level dirty counter driven by a change filter (not "a save happened"), debounced autosave that waits for the mutation queue to drain, unload guard, and — from the PUT saver's ETag/412 lesson — a preflight hash/mtime check in the Rust writer so cloud-sync races surface as conflicts, not silent clobbers. Add what they never had in core: temp-file + fsync + atomic rename and an automatic versioned backup on every schema-version-changing write.
5. **Deterministic serialization + volatile-state exclusion.** Sorted, one-record-per-line stores made TiddlyWiki files diffable despite their size; `$:/state`/`$:/temp` never hit disk. opendocs: canonical attribute order, stable formatting, and a hard rule that selection/scroll/session state never enters the file.
6. **Build-as-render.** The empty document is a build artifact; every export flavor is a template over the same model; the runtime artifact is version-stamped by the build.

**Avoid:**

1. **Runtime-in-data.** Their core ships *as content* (a plugin tiddler in the store), which is why every save re-serializes it and why users can override core modules per-file (the upgrader has a warning path for exactly that mess). opendocs's runtime is a sealed, CLI-immutable zone — keep it that way; no "plugins in the content zone."
2. **App-opaque degradation.** A `<noscript>` title listing is what app-in-file degrades to. Guard the invariant that the content zone renders as a real document with zero JS — treat any feature that would make canonical content depend on runtime transformation as a format regression (sheets' JSON island is the one negotiated exception, and its `<table>` fallback is mandatory, not optional).
3. **Meaningful identifiers.** Title-as-identity made renames a 20-year sore spot patched by a community plugin. `data-od` IDs must stay opaque, random, never content-derived, with duplicate IDs a `validate` hard error (their store silently last-write-wins).
4. **Data-as-markup encoding.** The DIV/PRE store's entity-encoding layer (and case-insensitive attribute field names) was retired for good reason; never encode structured data as HTML attributes/elements when a JSON island works.
5. **Unbounded saver proliferation.** Fourteen savers, each a monument to a browser API that died (XUL, ActiveX, msSaveBlob). The Rust backend eliminates the need — but keep their one good abstraction: saving is "hand the complete file string to a transport," so export/publish targets stay pluggable without touching the format.
