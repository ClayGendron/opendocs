# Interactive formats under review

D-0014 proposes two explicit extensions. Old files that only declare
a reserved type keep the unsupported-type warning and write refusal.
The four zones, HTML envelope, lowercase six-character block ids,
self-contained assets and lock protocol apply unchanged. Pin each
runtime independently in `runtime/office-versions.json`.

## Slide

Set `type` to `slide` and `deck` to `16:9` or `4:3`. The content root
holds one or more sibling sections. A section has a stable id, starts
with an identified h1 and can include text and embedded image blocks
plus at most one identified aside for speaker notes. The projected
view hides notes and reveals children with the odoc-fragment class in
document order. With scripts off the entire sequence remains readable.
Printing includes all fragments and omits notes and controls. Author to
fit the slide. Recheck layout after changing the browser or fonts.
The file in [examples](examples/estuary-slides.html) exercises both
the slide and child identities.
