# Research index

- [Correctness-engineering prior art — executable specs, conformance corpora, fuzzing, and round-trip discipline](2026-07-24-correctness-engineering-prior-art.md) · 2026-07-24 · complete · five research agents in parallel (for Clay Gendron); synthesis by the session agent
  The ten defects from S-0002's two adversarial reviews reduce to three classes (open-world validation, unbounded recursion, lossy grammar-to-grammar transform) plus one meta-cause (a one-file-per-rule conformance suite doing duty as a test suite). Every class has a standard defense in shipping projects: a carried recursion budget on the one struct all parsing flows through (serde_json), 3-line fuzz targets seeded from the existing fixtures and compile-checked in CI (lol-html, serde_json), exhaustive expected-findings lists that make absence assertions free (html5lib-tests), examples embedded in the normative spec and extracted into the test suite (CommonMark), and a vendored-corpus pass-count ratchet (pulldown-cmark-to-cmark). Notably, **none of the five repos uses property-based testing** — the observed industry stack is deterministic corpora + randomized chunking + fuzzing, not proptest.
- [lol_html capability and limitation envelope for opendocs surgical edits](2026-07-24-lol-html-capabilities.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  lol_html covers every opendocs write verb (edit/insert/remove/restyle/JSON-island replace natively; move via a verified two-pass source_location byte-splice) with true byte-identical pass-through of untouched markup — provided the format mandates explicit end tags, unique open-tag `data-od` IDs, and a selector surface without sibling combinators.
- [Maintaining context/knowledge pipeline systems at scale (research → decisions → specs)](2026-07-24-maintaining-context-systems-at-scale.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  How PEPs, RFCs, KEPs, RFDs, and ADR practice stay coherent for decades — generated validated indexes, bidirectional supersession, separate implementation tracking, delete-with-residue-gate; recommendations R1–R9.
- [OfficeCLI deep study — verb taxonomy, addressing, delivery gate, MCP, resident model, rendering](2026-07-24-officecli-study.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  OfficeCLI (Apache-2.0, C#/.NET, ~32 MB single binary at v1.0.141) validates nearly every element of the proposed opendocs CLI — single-tool MCP with one `command` param sharing the CLI's parser in-process, `{success,data,warnings}` JSON envelope with typed error codes + suggestions, named-pipe resident with adaptive flush, SKILL.md-enforced "validate passing is NOT delivery" gate, and screenshots via *system* browser fallback chain (playwright→Chrome→Firefox, "No embedded browser engine; binary stays small") — its weaknesses are positional-path fragility, shell-quoting traps, and enormous per-element property sprawl that a clean HTML format avoids by construction.
- [opendocs development proposal — format, market, stack, and roadmap](2026-07-24-opendocs-proposal.md) · 2026-07-24 · complete · Clay Gendron
  Full day-0 proposal — single-file HTML format thesis, prior art, market wedge, three-zone spec, CLI/MCP design, Rust stack, and phased roadmap.
- [Paged.js runtime viability for the opendocs runtime zone](2026-07-24-pagedjs-runtime-viability.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  Viable as architecture and license, not as-is by size — embed a trimmed subset (chunker + manifest-driven handlers, drop the polisher/css-tree), keep full Paged.js as an authoring-time tool.
- [TiddlyWiki architectural lessons for opendocs — runtime embedding, save mechanics, store format, and versioning](2026-07-24-tiddlywiki-lessons.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  The runtime, not the data, is ~95% of every TiddlyWiki file and gets re-serialized on every save — opendocs's pinned, version-stamped runtime zone is the fix TiddlyWiki itself converged on (external core), and TiddlyWiki's other durable wins (JSON `<script>` store with `<` escaping, sorted deterministic serialization, dual-format readers with a save-time compatibility shim, in-file upgrade path) map directly onto our three zones.
- [Two independent adversarial reviews found disjoint defect sets](2026-07-24-two-pass-adversarial-review.md) · 2026-07-24 · complete · session agent (for Clay Gendron)
  On identical briefs over identical code, two independent review passes found completely disjoint defects (10 and 4), and pass 2 found a crash of the same class pass 1 had already "fixed" — evidence that a single adversarial pass clears far less than it appears to, and that fixing an instance is not fixing a category.
- [Unix CLI conventions and exemplary modern CLIs — what they prescribe for opendocs, and the amendments D-0003 needs](2026-07-24-unix-cli-conventions.md) · 2026-07-24 · complete · research agent (for Clay Gendron)
  clig.dev, POSIX/GNU, and six exemplary CLIs (git, gh, jq, sqlite, pandoc, bat/ripgrep) validate most of D-0003 but demand one hard change — exit 2 must mean usage error, not applied-with-caveats — plus explicit stream discipline, NDJSON for query, `-`/`-o -` filter mode, a git-style stability statement with envelope versioning rules, SIGPIPE-as-success handling, and a defined TTY behavior matrix.
- [Pass image bytes to the host](2026-12-13-agent-images.md) · 2026-12-13 · complete · Codex
  Separate a short text projection from lossless per-block image access via MCP and fresh local files.
- [Teach the file through a real edit](2026-12-13-documentation.md) · 2026-12-13 · complete · Codex
  Readers can follow the demo offline and compare commands, file structure and the resulting page.
- [Checking public corpus behavior independently](2026-12-13-external-runner.md) · 2026-12-13 · complete · Codex
  Compose the current 40 cases outside Rust and verify the actual CLI refusal for shs9t0.
- [A reproducible first report](2026-12-13-first-run.md) · 2026-12-13 · complete · Codex
  Use the same stdio client as the contract test and stage a baseline in a fresh Git repository.
- [Could a Rust desktop call the document core directly?](2026-12-13-gpui-feasibility.md) · 2026-12-13 · complete · Codex
  Compare stock GPUI with RSCode’s fork, then test the parts that matter for a small HTML editor.
- [GPUI in production and the opendocs desktop](2026-12-13-gpui-results.md) · 2026-12-13 · complete · Codex
  A native Rust client edited all four profiles. Its minimal Linux package exceeded the installer cap before adding HTML preview.
- [A bounded worksheet viewport](2026-12-13-grid-window.md) · 2026-12-13 · complete · Codex
  A local WebKit trial scrolled through 10,000 JSON records in 211 ms over 100 synchronous windows.
- [What passed for the editable HTML pilot](2026-12-13-implementation-results.md) · 2026-12-13 · complete · Codex
  Evidence from PR #1 covers stable writes, the MCP demo, rendering, distribution, documentation and the cost of a paired workload.
- [One editor for four formats](2026-12-13-interactive-desktop.md) · 2026-12-13 · complete · Codex
  Share the workbook grid and the application save protocol, including conflict checks.
- [Evidence for slides, sheets and agent image delivery](2026-12-13-interactive-results.md) · 2026-12-13 · complete · Codex
  The desktop matrix stayed under 5 MB on three operating systems. The new examples pass strict validation and run offline.
- [How much does a stable-id edit cost?](2026-12-13-paired-edit-cost.md) · 2026-12-13 · complete · Codex
  Across four scripted pairs, opendocs took 22,021 tokens and DOCX took 22,446. Both needed 24 calls with zero observed failures.
- [Extending the four-type model](2026-12-13-presentation-workbook.md) · 2026-12-13 · complete · Codex
  The owner added both slides and sheets. Separate opt-in profiles preserve legacy unsupported files and the web and doc readers.
- [Owner follow-up for the first release](2026-12-13-release-scope.md) · 2026-12-13 · complete · Codex
  Clay set 5 MB per installer, required slides and conformance before release, and asked for actual image data for agent clients.
- [Where can fonts live under v0.1?](2026-12-13-rendering-direction.md) · 2026-12-13 · complete · Codex
  Clay confirmed the engine policy. The format currently excludes embedded font faces.
- [How RSCode draws a window](2026-12-13-rscode-workbench.md) · 2026-12-13 · complete · Codex
  One workbench owns the models. Cached parts redraw independently and OS views display HTML.
