# D-0008. Four CLI contract clarifications from the S-0002 review

ID: D-0008
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human
Summary: Bare `opendocs` prints help and exits 0 (a discovery gesture, not a usage error); `--help`/`--version` are exempt from the one-envelope rule (bounding D-0003's claim); a `</script>` inside a manifest string is OD-R013's finding, not OD-R005's; non-UTF-8 files stay `FILE_READ` with a suggestion naming OD-R001.
Informed-by: the S-0002 adversarial reviews (deferred items 1–4 in the spec's tasks.md); ../01_research/2026-07-24-unix-cli-conventions.md
Supersedes: D-0003 (scope of "--json = exactly one envelope" only: --help/--version are exempt; the contract otherwise stands)
Superseded-by:
Implemented-by: crates/opendocs-cli (bare invoke via clap default; FILE_READ hint in verbs/mod.rs), crates/opendocs-core::validate (R013 truncation attribution) — regression-tested. PR #1 (S-0007, S-0012, S-0013).

## Context

Both S-0002 review passes flagged surface behaviors that were defensible
but undecided — dangerous on a frozen CLI surface, where an accident
today is a compatibility promise tomorrow. All four were put to the
owner with the trade-offs on 2026-07-24.

## Decisions

1. **Bare `opendocs` prints help and exits 0.** A bare command is how
   humans discover a tool; agents never invoke it bare. This matches
   gh/docker/cargo. The asymmetry with `opendocs outline` (no operand →
   exit 2) is intentional: there the intent to do work was clear and the
   request is malformed.
2. **`--help` and `--version` print human text even under `--json`.**
   Owner's direction: follow expected behavior, do as others do — no
   mainstream CLI envelope-wraps help, and agents don't parse it.
   D-0003's "exactly one envelope" is bounded accordingly (scoped
   supersession above): it governs verb output, not clap's terminal
   surfaces.
3. **A raw `</script>` inside a manifest JSON string reports OD-R013,
   not OD-R005.** The element ends early so the parser sees invalid
   JSON, but the author's mistake is the unescaped `<` that OD-R013
   exists for, and R013's repair advice (escape as `<`) is what
   fixes the file. Detection requires both truncation signals — island
   text ends inside a string *and* spilled junk follows the close tag —
   so a merely-forgotten closing quote still reports OD-R005 (escaping
   advice would be wrong there).
4. **A non-UTF-8 file stays `FILE_READ`, with a suggestion naming
   OD-R001.** Undecodable bytes cannot be scanned, so a rule finding
   with line/col would invent a location; the suggestion ("opendocs
   files are UTF-8 end to end (OD-R001); re-encode the file") keeps the
   rule connection visible without the theater.

## Consequences

- All four are now regression-tested (contract tests for 1, 2 implicit
  in existing help tests, and dedicated tests for 3 and 4); the golden
  and contract suites freeze them.
- The corresponding entries leave `open-questions.md` (resolved here).
- The corpus-format decision reserved for S-0004 becomes **D-0009**
  (this record took the D-0008 slot; S-0004's documents updated in the
  same change).
