Title: What passed for the editable HTML pilot
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Evidence from PR #1 covers stable writes, the MCP demo, rendering, distribution, documentation and the cost of a paired workload.

## How to reproduce the checks

The baseline Clippy failure was needless_range_loop in validate.rs
(run 49112410407). Iterating the children with original indices passed
49113866698. The implementation tip a0438cf on PR #1 has the following
independent entry points.

* [Core CI](https://github.com/ClayGendron/opendocs/actions/runs/49118683343)
  runs format, lint, 136 Rust tests including corpus cases, golden
  regeneration, the real stdio Python client and the two-section demo.
  Its nightly job runs 256 iterations each on scan, validate and read.
  The first installer action left cargo-fuzz absent in 49117103555.
  Direct installation fixed that. Keep the independent stable check.
* The [browser job](https://github.com/ClayGendron/opendocs/actions/runs/49118683343/job/151094763254)
  tests three fixtures and a 60-block example. Script stripping
  preserves the block sequence in three engines. The reader font at
  1,100 CSS px produces matching WebKit and Chromium line starts and
  page assignments. Playwright installation originally failed on the
  Ubuntu 26 image in 49115569494. Using supported Ubuntu 24.04 retains
  all three engines.
* [CLI release](https://github.com/ClayGendron/opendocs/actions/runs/49118683329)
  installs from source and runs a command in each of three environments.
  [Desktop](https://github.com/ClayGendron/opendocs/actions/runs/49118683332)
  runs native file tests before building installers. The separate
  keyboard test exercises compiled Svelte with a simulated Tauri
  transport. A packaged native GUI was not driven on each OS.
  Installer sizes before artifact compression were 2,591,814 bytes
  (DEB), 1,898,049 (DMG) and 1,439,115 (NSIS). The proposed cap of
  15,000,000 bytes per installer is awaiting Clay's confirmation.
* The 13-page docs site builds locally and as an offline Actions
  artifact. The first-run sample is a real MCP output with the latest
  reader pin. Its editable illustration downloads the same report with
  a one-line count change. The illustration's landscape is explanatory
  artwork and is not inserted into the report.

## Lessons that affect future implementations

The scanner owns identity, ancestry and spans. Running the rewriter
on one proven span avoids disagreement between parsers about where
a selector matches. Keep the persistent lock outside the file being
replaced. A non-cooperating writer can still race. A filter usage
error must keep JSON off the document stream even after a bad option.
The CLI and MCP use one dispatcher with different output sinks.

Capture uses an installed browser in a fresh profile. A system launcher
exited early in 49115853766. Try the remaining installed programs before
reporting NO_CAPTURE. The desktop OS view provides a preview. It has
no native screenshot bridge. Validate, render and inspect each result.
A PNG alone cannot establish that anyone inspected it.

The 3,041-byte paginator breaks between top-level blocks. An oversized
block expands a page. Avoid spreading a node array during recovery.
A fragment restored 65,536 paragraphs in a Chromium review experiment.
Full relayout still has a cost on large documents. The viewer now
centers the saved selection after layout, including the last paragraph
of a 4,000-block test. The registered 0.1.1 digest supersedes a
pre-release 0.1.0 digest. Preview only runs the current trusted bytes.
The standalone file still opens with its own runtime. See
[reader profile](../../spec/reader-profile.md) for the limits of
break equivalence and the proposal in D-0012.

[The paired study](2026-12-13-paired-edit-cost.md) reports 22,021 vs
22,446 tool tokens. A second run after checking every surviving id
reported 22,029 vs 22,446, 24 calls per side and zero failures. Each
case uses randomly generated HTML ids. This is not a model benchmark.
A missing-file probe after review counted the actual FILE_READ response.

## Review protocol

For S-0006 through S-0013 the repository checker validated the scope
and prompts. Codex reviewers and direct reproductions covered the
five lenses. The original Claude Workflow runtime and model-specific
verifier panel were unavailable. Some early reviewer attempts produced
only partial observations. A later independent exploratory pass covered
the corrections to earlier specs. See each archived review for the
experiments, dispositions and limits. The S-0004 review predates PR #1.
