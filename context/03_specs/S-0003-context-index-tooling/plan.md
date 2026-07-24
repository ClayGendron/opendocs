# S-0003 plan

1. One parser for the plain-text header block (contiguous `Key: value`
   lines after the H1), shared by both subcommands. Schemas as data:
   per-directory dicts of {field: required?, enum?}.
2. `check` first — running it on the real corpus is the acid test and
   will surface any drift already present (fix the corpus, not the
   checker, unless the convention itself was wrong — then fix the
   README in the same change).
3. `index` renders a fixed-order table sorted by ID/date; superseded
   section separated. Byte-stability: no timestamps in output, stable
   sort keys, single trailing newline.
4. Ledger check: regex per line against the documented format; ignore
   the header/comment block.
5. `context-maintenance.md` written last, from the working tool's
   actual behavior.

Trade-offs: Python-stdlib over Rust keeps the tool runnable anywhere
with zero build; if it ever needs to ship to users it graduates into
opendocs-core. Hand-run until CI exists — acceptable because
`index --check` makes staleness loud the moment CI arrives.
