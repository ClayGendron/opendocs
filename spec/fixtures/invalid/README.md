# CLI anchor fixtures

**This directory is no longer the conformance surface.** The per-rule
invalid fixture suite retired with S-0004; the conformance corpus
(`spec/corpus/`, embedded `odoc-case` examples in `spec/format-v0.1.md`,
runner in `crates/opendocs-core/tests/corpus.rs`) is where rule
violations are asserted now — exhaustively, with combinations and
absence assertions the one-file-per-rule model could not express.

What remains here are **anchors for CLI presentation tests only**: the
contract and golden suites in `crates/opendocs-cli/tests/` need stable
checked-in files whose paths appear in recorded output. The corpus tests
conformance *semantics*; these anchor the envelope, exit ladder, and
diagnostic *presentation*. Do not add per-rule fixtures here — add
corpus cases instead.

| File | Anchors (see `contract.rs` / `golden.rs`) |
|------|-------------------------------------------|
| `odoc-r007-missing-id.html` | `NO_COLOR` handling |
| `odoc-r008-bad-id-form.html` | stdout=data / stderr=diagnostics split |
| `odoc-r009-duplicate-id.html` | rule violations exit 1 |
| `odoc-r012-inline-style.html` | piped output byte-identical to plain |
| `odoc-r015-disallowed-element.html` | `--json` carries findings alongside the error |
| `odoc-warn-unsupported-type.html` | warning severity, exit 0 (valid but unsupported) |
