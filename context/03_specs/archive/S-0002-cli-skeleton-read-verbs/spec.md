# S-0002. CLI skeleton with read-only verbs

Title: CLI skeleton with read-only verbs
ID: S-0002
Status: landed
Date: 2026-07-24
Owner: Clay Gendron
Summary: Stand up the Rust workspace and the opendocs binary with the accepted output/exit/stream contracts and the read-only verbs (outline, read, validate) running against the S-0001 fixtures.
Decisions: D-0003, D-0001, D-0006

## What

1. Cargo workspace: `crates/opendocs-core` (library: parse, model,
   validate) and `crates/opendocs-cli` (thin clap binary) — the split
   that later serves embedders (D-0003 option C's concern, honored
   without library-first sequencing).
2. The cross-cutting contracts from D-0003, implemented once,
   centrally, before any verb logic:
   - Exit ladder 0/1/2/3 (clap wired so usage errors exit 2)
   - Stream discipline (data→stdout, diagnostics→stderr; `--json` =
     exactly one envelope on stdout including error envelopes)
   - `{success, data, warnings}` envelope types with `code`,
     `suggestion`, `validValues` on errors
   - SIGPIPE/BrokenPipe caught → exit 0
   - TTY probe once; `--plain`; piped output byte-identical to
     `--plain`; `--color=auto|always|never`; `NO_COLOR`
   - `-` stdin operand; `--` end-of-options
3. Verbs, against S-0001 fixtures:
   - `outline` — structure tree with data-od IDs, depth, block kind
   - `read` — GFM markdown to stdout by default (D-0006; v0.1 emits
     only the CommonMark subset, since the content model has no
     GFM-only construct yet); `--as html|json`
   - `validate` — checks the OD-R rules the fixtures encode; reports
     rule IDs; exit 1 on violations
4. Test suite: golden-file tests per verb per fixture (including the
   invalid fixtures for `validate`), plus contract tests (exit codes,
   SIGPIPE via piped `head -1`, single-JSON-value under `--json`,
   piped-equals-plain).

## Why

The contracts are the public surface D-0003 froze; implementing them
before mutation verbs exist means every later verb inherits them
instead of retrofitting. Read-only verbs prove the format is parseable
and give agents/humans immediate value (`outline` + `read` are the
daily drivers) with zero risk of corrupting files.

## Acceptance criteria

- `opendocs outline spec/fixtures/web-article.html` prints a correct
  tree; `--json` returns one envelope
- `opendocs read` prints clean markdown; content round-trips the
  fixture's text exactly (no lost/added text)
- `opendocs validate` passes every valid fixture and fails each
  invalid fixture with exactly its rule ID
- Contract tests pass: usage error exits 2 with clap message on
  stderr; `outline … | head -1` exits 0; `--json` output parses as
  exactly one JSON value; piped output is byte-identical to `--plain`
- `read` output parses under a GFM parser and, for every v0.1 fixture,
  is also valid CommonMark (no GFM-only construct emitted — D-0006)
- `cargo clippy` clean; CI runs fmt+clippy+test on push

## Out of scope

Mutation verbs (edit/insert/remove/move/restyle — next spec, needs
lol_html write plumbing); `get`/`query`/`stats`/`issues`; MCP server;
render; man pages/completions (tracked D-0003 constraints, land with
the mutation spec).
