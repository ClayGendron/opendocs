# File format

An opendocs file is UTF-8 HTML. A browser can display the content directly. Editors recognize a small set of named zones and stable block IDs.

## Four zones in order

1. **Runtime** — the pinned pagination script for doc files. A web file omits it. A [deck or workbook](../../spec/interactive.md) includes its own pinned reader.
2. **Theme and manifest** — CSS tokens followed by JSON describing the format, type, registered styles and optional page settings. The document title lives in the HTML head.
3. **Agent prompt** — non-executing `text/llms` instructions about safe edits and verification.
4. **Content** — a single semantic `main` in the body. Headings, paragraphs and lists here are the actual document.

Look at the [complete example](../report.html) using View Source. The following excerpt shows only the start of its content.

```html
<main id="odoc-content">
<h1 data-odoc="hg05k6">Estuary field notes</h1>
<h2 data-odoc="6z2hv9">Morning survey</h2>
<p data-odoc="n7nah1">We counted 21 nesting pairs along the north bank at low tide.</p>
</main>
```

## Stable IDs

Each block carries a unique six-character ID drawn from lowercase letters and digits. IDs survive edits, reordering and restyling. Only new blocks need new IDs. Use the returned ID instead of a paragraph number. Inline spans share their enclosing block as the edit target.

## Writing a compatible file

Start with `opendocs create`. Keep tags explicit, quote attributes with double quotes, escape literal text and encode less-than signs in JSON as `\u003C`. Register style tokens in the manifest and define their CSS in the theme. Keep media inline and provide alternative text. Changing runtime bytes breaks the pin.

The scanner records byte spans before a write. A targeted mutation can preserve the rest of the file, including whitespace. The validator checks source structure, which may expose errors that a browser silently corrects.

## Implementer references

Read the [v0.1 specification](../../spec/format-v0.1.md), [mutation contract](../../spec/mutations.md) and [reader profile](../../spec/reader-profile.md). The implementation supports web and doc. The normative rules and the optional reference rendering profile have different scopes.
