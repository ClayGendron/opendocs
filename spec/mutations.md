# Mutation contract

Use `opendocs create FILE --title TEXT [--type web|doc]` for a new file.
It refuses overwrite. The first id identifies the title heading. All
other verbs take FILE and address existing blocks by six-character id.

| Verb and arguments after FILE | Effect |
|---|---|
| insert with `--after ID --tag p --text TEXT` | Mint a sibling. Use --before instead to precede it. |
| edit with `ID --text TEXT` | Replace leaf contents including inline markup with escaped text. |
| remove with `ID` | Delete this subtree. |
| move with `ID --before OTHER` or `ID --after OTHER` | Move the original bytes. |
| restyle with `ID --token odoc-note` | Replace the class with one registered token. |
| batch with `--ops JSON` | Commit 1–256 ordered operations together. |

Batch items use the verb as `op` and the same names for fields, including
`id` and exactly one of `before` and `after` on placements. Supply `tag` on
batch insert. Text inserts support p, h1–h6, pre, li, figcaption and hr
(empty text). Target only the initial tree. Nesting across targeted ids,
including anchors, fails with ODOC-R016 for an edit/remove ancestor and NESTED_TARGET otherwise. Each operation sees preceding
changes. One failure leaves the destination unchanged.

    opendocs batch report.html --ops '[{"op":"edit","id":"a7k2mq","text":"Updated"}]'

Plain output lists one id per operation (use -0 for NUL delimiters). JSON returns data.ids in order.
Errors exit 1, usage exits 2, lock contention exits 3 (file_locked).
Warnings succeed unless --fail-on-warning rejects the result before
commit. Use --dry-run to preview ids (new random ids will change).
--timeout MS overrides OPENDOCS_TIMEOUT (default zero). Writers lock
persistent .NAME.odoc-lock siblings in canonical path order, read under
lock, validate and sync a same-directory temporary file before replacing
the destination. Leave lock files in place. Use regular files.

Use -o FILE for a separate destination. With input - or output - the
document travels over that stream. Output defaults to the input path.
A document on stdout moves the JSON receipt to stderr. Pass -o - for
explicit terminal output. No raw HTML, shell evaluation or implicit
repair is performed.
