# Reference reader profile

This optional subset implements proposed D-0012 for the reference
writers. The v0.1 grammar still applies, including the prohibition
on @font-face in files. The viewer supplies Source Sans 3 (Latin
variable, OFL, Fontsource 5.2.8). Readers without it fall back to
Georgia and serif. Standalone pages remain useful without that font.

Use a single flow, explicit margins, rem or px text measures, named
style tokens, geometricPrecision text rendering, and mm or in page
geometry. Keep tables, floats, columns, automatic hyphenation,
transforms, generated content and remote resources out of the
reference themes. The paginator adds screen-only sheet decoration.
The document stays the input to native print layout.

Run npm test after installing Playwright's three test browsers. The
test opens each original, strips scripts, and repeats with the reader
font. It compares the start offset of every nonempty rendered text
line and the sheet containing every block between the two profiled
engines at 1100 CSS pixels. It also checks page count and content
against a longer document. Fonts outside Latin, third-party themes
and different viewport sizes can change breaks.
