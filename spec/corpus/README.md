# Conformance corpus

The executable conformance suite for `spec/format-v0.1.md`, per D-0009
(S-0004). Cases live in two places:

- **Here** (`*.json` sidecar files): the dense set — combinations,
  hostile input, and eventually generated long tails.
- **Embedded in the spec** as ` ```odoc-case ` fenced blocks: teaching
  examples extracted by the runner so spec prose and suite cannot
  drift (CommonMark's pattern). Target: one per rule; one exists so
  far (D-0009 §5 states this as a target, not a fact).

The runner and linter are `crates/opendocs-core/tests/corpus.rs`; they
run under plain `cargo test`.

## Case format (sidecar)

Each `.json` file holds an array of case objects:

```json
{ "id": "k3x9m2",
  "desc": "unknown manifest type value",
  "skeleton": "web-minimal",
  "splice": { "zone": "manifest",
    "content": "\n{\n  \"format\": \"opendocs/0.1\",\n  \"type\": \"pdf\"\n}\n" },
  "findings": [ { "rule": "ODOC-R005", "line": 24, "col": 1 } ] }
```

- `id` — minted 6 chars of `[a-z0-9]` (D-0005's scheme), unique across
  the whole corpus including embedded cases, stable forever.
- Exactly one input variant:
  - `skeleton` + `splice` — the `content` bytes replace the **inner
    content** (between the open tag's `>` and the end tag's `<`),
    exactly, of the named zone (`runtime | theme | manifest |
    agent-prompt | content`) in the named skeleton. Composition is
    byte-exact, so positions are deterministic.
  - `document` — a complete file, for structural corruption a splice
    cannot express (zone order, missing/duplicate zones).
  - `document_base64` — a complete file as base64, for bytes JSON
    cannot hold. If the decoded bytes are not valid UTF-8, the runner
    treats the input as one synthesized `ODOC-R001` error at `1:1`
    (files are UTF-8 end to end; tools refuse earlier than parsing).
- `findings` — the **exhaustive** expected list; compared by set
  equality on `{rule, line, col}` against `validate` over the composed
  document (warnings and advisories included). `[]` asserts validity.
  Positions are absolute in the composed document.

## Skeletons

`skeletons.json` pins the SHA-256 (`sha256-` + base64, same idiom as
`data-odoc-hash`) of each skeleton in `spec/fixtures/`. The linter
asserts the pin matches and that each unspliced skeleton validates to
**zero findings**. Editing a skeleton is deliberate: update the pin,
re-run the corpus, fix the churn knowingly.

## Embedded case format

    ```odoc-case <id> splice <skeleton> <zone>
    <input lines>
    .
    ODOC-R005 24:1
    ```

or `odoc-case <id> document`. The line holding only `.` separates
input from findings (one `RULE line:col` per line; none = validity
assertion). A fence body is newline-bounded, so a splice body composes
as `"\n" + body + "\n"` — identical to the sidecar convention of
writing the wrapping newlines explicitly. Embedded cases are UTF-8 by
construction; hostile bytes belong here in the sidecar.

## Generated cases

Generated sweeps go in `generated/` with their generators checked into
`generators/`; the linter treats generated files identically. (None
yet.)

## External adapter

Build the CLI and run `python3 scripts/conformance.py target/debug/opendocs --json validate`.
Supply another command and its flags in place of the CLI. The adapter
appends a path to an exact, temporary HTML file. Expect one JSON object
with `success`, `data.valid` and `data.findings`, each finding carrying
`code`, `severity`, `line` and `column`. A tool refusing undecodable
bytes reports an error payload. The adapter checks the actual FILE_READ
refusal on shs9t0 and checks advisory severities and exit codes for
other cases. The in-process corpus still follows D-0009.

This checks the current implementation. Public ratification remains
open in [D-0015](../../context/02_decision/D-0015-external-conformance.md).
The proposed interactive formats have separate positive and negative
smoke cases, outside the normative sidecars.
