# Fuzzing opendocs-core

Three libFuzzer targets, one invariant: **opendocs-core is a total
function over bytes** — any input yields a value or an `Err`, never a
panic, abort, or stack overflow. The four crashes the S-0002 adversarial
reviews found (two multibyte-slicing panics, two recursion overflows)
are exactly the class these targets exist to catch first.

| Target | Exercises |
|---|---|
| `fuzz_scan` | the byte-level scanner alone (UTF-8 boundary handling) |
| `fuzz_validate` | `Document::parse` + the full ODOC-R rule table |
| `fuzz_read` | `Document::parse` + the GFM projection (recursive tree walk) |

## Running (local, ad hoc)

Needs nightly and cargo-fuzz (`cargo install cargo-fuzz`). From the repo
root:

```sh
# Seed with the spec fixtures (extra corpus dirs are read-only inputs;
# the first dir is where libFuzzer writes what it discovers):
cargo +nightly fuzz run fuzz_validate \
  fuzz/corpus/fuzz_validate fuzz/seeds spec/fixtures spec/fixtures/invalid \
  -- -dict=fuzz/odoc.dict -max_total_time=300
```

Same shape for `fuzz_scan` and `fuzz_read`. The dictionary matters:
coverage-guided mutation takes a long time to synthesize `<script
id="odoc-manifest"` from bit flips; the dictionary splices whole tokens.

`fuzz/seeds/` is checked in — hand-made hostile inputs, including
minimized forms of every crash a review or fuzzer has found. When a run
finds a crash: `cargo +nightly fuzz tmin <target> <artifact>`, add the
minimized input to `fuzz/seeds/`, and add a regression test to the
normal suite. Grown corpus (`fuzz/corpus/`) and crash artifacts
(`fuzz/artifacts/`) stay untracked.

## CI

The stable check compiles every harness. A separate nightly smoke job
runs 256 iterations per target with the seeds, fixtures and dictionary.
Use longer local runs to explore beyond the initial corpus.
