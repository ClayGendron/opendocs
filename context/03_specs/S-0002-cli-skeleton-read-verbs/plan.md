# S-0002 plan

1. Workspace + CI first (fmt, clippy, test on push). Dependencies:
   `clap` (derive), `scraper` for reads (per the lol-html memo: DOM
   parsing is right for read/analysis; lol_html is the write engine
   and enters with the mutation spec), `serde`/`serde_json` for the
   envelope.
2. Build the contract layer as `opendocs-core::output`: an
   `Envelope` type, a `render(result, mode)` chokepoint every verb
   returns through — this is what makes stream discipline and
   one-JSON-value structurally guaranteed rather than per-verb
   discipline. Exit codes owned by one `main()` wrapper that also
   catches BrokenPipe.
3. Parse layer: `opendocs-core::doc` — load file/stdin, locate zones
   by their IDs, expose blocks (id, tag, depth, text) — read-only
   model, no mutation API yet.
4. Verbs in order: `outline` (proves the model), `validate` (proves
   the rules; table-driven off OD-R rule IDs so S-0001's spec and this
   code share vocabulary), `read` (markdown projection last — most
   rendering decisions).
5. Golden tests: `tests/golden/` with expected stdout per
   (verb, fixture); contract tests in `tests/contract.rs` spawning the
   built binary (assert_cmd) for exit codes, SIGPIPE, JSON-value
   count, piped-vs-plain.

Trade-offs: scraper re-parses per invocation (no resident, per
D-0003 v1) — fine for read verbs; measure before optimizing. Markdown
rendering hand-rolled over the block model rather than pulling a
markdown crate in reverse — our content model is small and the
projection must stay exact.
