# Pagination

A web file relies on the browser’s normal flow. A doc file stores the same kind of content alongside page settings and a small, pinned script.

## From HTML to pages

1. The browser lays out semantic HTML and loads fonts.
2. The paginator reads paper dimensions and margins from the manifest.
3. It moves top-level blocks onto a sheet in source order. When the next block exceeds the available height, that block starts the next sheet.
4. The reader adds a running title and page number where the margins have room.

The 3,041-byte runtime adapts the page and chunking logic of Paged.js. The file pins the version and SHA-256 digest of its exact script text, including newlines. Ordinary edits preserve it byte for byte.

## What can change a break?

The reference viewer supplies Source Sans 3 for Latin text. In a standalone file the theme falls back to Georgia or the system serif. The v0.1 theme grammar excludes `@font-face`. A different font, screen width or writing system can change line breaks.

Keep reference themes to a single flow with explicit margins, named tokens and fixed page measurements. Avoid automatic hyphenation, columns, transforms and remote resources. See the [reader profile](../../spec/reader-profile.md).

## Failure and overflow

The paginator restores the original nodes if layout fails. With JavaScript disabled, all the words remain in one continuous flow. A single block taller than a page extends the sheet. Split long lists and paragraphs at natural boundaries when page length matters. Printing uses the browser’s print engine and may repaginate.

## Reproduce the comparison

The browser suite opens the reference fixtures in Chromium, Firefox and WebKit with and without scripts. With the reader font, it compares line-start offsets and the page of each block in Chromium and WebKit at 1,100 CSS pixels. A longer report exercises page transitions. See [contributing](contributing.md) for the commands.
