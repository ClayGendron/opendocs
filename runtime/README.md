# Paginator 0.1.1

Derived from [Paged.js](https://github.com/pagedjs/pagedjs/blob/bf38cd7f573d3b78dcdba9d6a81e00126decf16e/src/chunker/chunker.js#L517-L594)
under the included MIT license. The upstream chunker advances a break
token through addPage, beforePageLayout, Page.layout and afterPageLayout.
This adaptation folds the page class and the two hooks into functions.
The token indexes the first unplaced block. A page always takes at least
one block, so an oversized list or paragraph expands its page. No
intra-block fragmentation, CSS parser or arbitrary running content.
Page size, orientation and margins come from the manifest. The header
uses the document title. A failure reattaches the original nodes.

When changing the paginator, append a new semver and its digest to
`versions.json`. The build prints the expected digest on mismatch.
Do not edit previous entries. Only the last entry is shipped.
Run `npm ci && npm run runtime` to rebuild the pinned reader, embed it in
the doc skeleton and refresh fixture digests. Review corpus coordinates
and size assertions whenever fixtures change. Published runtime bytes
are immutable per version. A matching file hash proves integrity against
that field only. Only execute the locally trusted build in the editor.
