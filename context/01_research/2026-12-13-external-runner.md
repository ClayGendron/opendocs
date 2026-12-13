Title: Checking public corpus behavior independently
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Compose the current 40 cases outside Rust and verify the actual CLI refusal for shs9t0.

D-0009 fixes exact-set semantics. The current Rust runner synthesizes
R001 for the one non-UTF-8 case. The CLI separately refuses non-UTF-8
before parsing. An external adapter can run every composed file on disk,
check the JSON, severity and exit status, and express that case as an
explicit refusal without changing any accepted record. Today 39 cases
are sidecars and one is embedded. Add an explicit budget check and
valid interactive examples to the separate tool checks.

The S-0004 review in the archive explains why key locations, version
grammar and cross-major interpretation still need ratification. Keep
that decision separate from testing the current implementation.
