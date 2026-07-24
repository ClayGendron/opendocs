# S-0002 plan

Revised during execution (2026-07-24). The original plan named `scraper`
as the read-side parser; step 3 explains why that was replaced. `spec.md`
is unchanged — the work did not change, only the approach.

1. Workspace + CI first (fmt, clippy, test on push). Dependencies kept
   deliberately small: `clap` (derive), `serde`/`serde_json` for the
   envelope, `sha2` + `base64` for OD-R004's runtime hash. No HTML
   library — see step 3.
2. Build the contract layer as `opendocs-core::output`: an `Envelope`
   type and an `emit(response, mode, style, quiet)` chokepoint every
   verb returns through — this is what makes stream discipline and
   one-JSON-value structurally guaranteed rather than per-verb
   discipline. Exit codes owned by one `main()` wrapper that also
   catches `BrokenPipe`.
   - Refined during execution: the chokepoint takes a `Response<T>`
     whose `data` and `error` are **not** mutually exclusive. `validate`
     on a non-conforming file must exit 1 *and* return its findings —
     an agent that ran it needs the rule ids, not just a failure.
3. **Parse layer: a purpose-built source scanner, not a DOM parser.**
   The original plan's `scraper` cannot implement `validate`, and this
   is structural rather than a matter of taste: an HTML5 tree builder
   normalizes away exactly the deviations three rules exist to catch.
   `<p>` without its end tag is closed implicitly (OD-R010), the fact
   that an attribute was single-quoted is discarded (OD-R011), and the
   stray `/` in `<hr />` is dropped (OD-R014). All three invalid
   fixtures parse into perfectly valid trees. A validator built on a DOM
   would report them clean.
   - So `opendocs-core::scan` is a strict, lenient-by-construction
     byte-level tokenizer: it records quote style, self-closing slashes,
     stray junk, and raw-text zones, and hands every token a byte span
     (which is also what gives diagnostics `file:line:col`). It records
     deviations rather than rejecting them — judging is `validate`'s job.
   - `opendocs-core::doc` builds zones and the content-zone block tree
     on top, read-only, no mutation API. This is the layer the lol_html
     write engine will sit beside, not replace: DOM-free parsing is what
     the format's canonical form was co-designed for (D-0001).
4. Verbs in order: `outline` (proves the model), `validate` (proves the
   rules; table-driven off the OD-R ids so S-0001's spec and this code
   share vocabulary), `read` (markdown projection last — most rendering
   decisions).
5. Rule ownership is disjoint by construction. Every invalid fixture
   must report exactly one rule, so where two rules could both fire on
   the same markup (a `<style>` in the content zone is both off-model
   and forbidden decoration) ownership is assigned once in
   `validate.rs` and the other rule steps aside. `OD-R003` also stays
   silent when the manifest `type` is invalid, since without a known
   type there is no "iff" to check and OD-R005 already owns it.
6. Tests: golden files per (verb, fixture) under
   `crates/opendocs-cli/tests/golden/` (regenerate with
   `UPDATE_GOLDEN=1`, CI fails if the committed goldens drift);
   contract tests in `tests/contract.rs` spawning the built binary
   (`assert_cmd`) for the exit ladder, SIGPIPE, JSON-value count, and
   piped-vs-plain. Rich (TTY) rendering is unreachable from a pipe by
   design, so it is unit-tested at the `Render` impl instead.

Trade-offs:

- The scanner re-parses per invocation (no resident process, per
  D-0003 v1) — fine for read verbs; measure before optimizing.
- Markdown rendering is hand-rolled over the block model rather than
  pulling in a markdown crate backwards: the content model is small,
  and `read` is the answer to HTML's token overhead, so the projection
  must be exact rather than merely plausible.
- Writing our own scanner is more code than a library call, but it is
  ~450 lines for a format whose canonical form is a deliberately tiny
  subset of HTML, and it is the only way `validate` can see what the
  file actually says. It also means zero HTML dependencies in the
  read path.
- The §11 budget check landed here (as `opendocs-core::budget`) because
  the format spec says `validate` SHOULD warn on breaches. It reports
  as an `OD-R000` warning at exit 0; the `stats` verb that will also
  use it stays out of scope.
