# /context/00_prior_art

Local workspace for studying prior art: shallow clones of repositories we
want to read as part of research. This is a scratch area, not memory —
every directory in here is git-ignored, so clones are local to your
machine and can be deleted at any time.

## Usage

```
git clone --depth 1 <url> context/00_prior_art/<clone-as-name>
```

Pick the repo from the registry table below (or add it there if it's
new), using the `Clone as` name as the directory name so clones are
consistent across machines.

Use `--depth 1` — we study the code as it is today, not its history. If
history matters for a question, deepen the specific clone
(`git fetch --deepen <n>` or `--unshallow`) rather than cloning full
repos by default.

## Repo registry

Clones are git-ignored and local to each machine, so this table is the
shared record of which repos are worth cloning and why. **If you clone a
repo and it proves relevant, add a row. If a repo turns out to be a dead
end, say so in the Why column rather than deleting the row** — that saves
the next developer from re-studying it. Clone into the directory name in
the first column.

| Clone as | Repo | Why study it |
|---|---|---|
| `tiddlywiki` | https://github.com/TiddlyWiki/TiddlyWiki5 | 20 years of single-file HTML architecture; runtime bundling and save-in-place lessons |
| `pagedjs` | https://github.com/pagedjs/pagedjs | The paginator we plan to vendor in the runtime zone; W3C Paged Media polyfill internals |
| `rscode` | https://github.com/rokartur/rscode | Rust editor rendering, workbench layout and preview isolation |
| `vivliostyle` | https://github.com/vivliostyle/vivliostyle.js | Paged.js alternative; compare pagination approach and performance |
| `typst` | https://github.com/typst/typst | Rust layout engine + the open-core model we're mirroring; CLI/compiler structure |
| `ironcalc` | https://github.com/ironcalc/IronCalc | Our planned formula engine; `Model` API, WASM build, xlsx interop |
| `lol-html` | https://github.com/cloudflare/lol-html | Our planned surgical HTML rewriter; streaming rewrite semantics and selector API |
| `marimo` | https://github.com/marimo-team/marimo | Plain-file-as-source-of-truth philosophy; how a file format serves humans, agents, and an app at once |
| `singlefile` | https://github.com/gildas-lormeau/SingleFile | Asset inlining into one HTML file; what faithful single-file capture requires |
| `revealjs` | https://github.com/hakimel/reveal.js | Slide-per-`<section>` model, fragments, speaker notes — the pattern our slides zone adopts |
| `marp` | https://github.com/marp-team/marp | Markdown-to-deck pipeline; the developer-slides ecosystem we compete with |
| `rust-mcp-sdk` | https://github.com/modelcontextprotocol/rust-sdk | Official `rmcp` SDK we'll build the MCP server on; `#[tool]` macro patterns |
| `tauri` | https://github.com/tauri-apps/tauri | Our app shell; command/IPC patterns, bundling, plugin architecture |
| `wry` | https://github.com/tauri-apps/wry | The OS-webview layer under Tauri; per-platform capabilities we lean on for render/print-to-PDF |
| `ripgrep` | https://github.com/BurntSushi/ripgrep | Exemplary Rust CLI: crate layout, flag/UX design, performance discipline — the bar for the opendocs CLI |
| `cli-guidelines` | https://github.com/cli-guidelines/cli-guidelines | clig.dev source — the modern synthesis of Unix CLI design conventions |
| `jq` | https://github.com/jqlang/jq | Reference JSON filter: stdin→stdout, streaming, composability |
| `git` | https://github.com/git/git | Porcelain vs. plumbing split; stable scripting interfaces that never break |
| `sqlite` | https://github.com/sqlite/sqlite | Closest structural analog: a CLI owning a single file — safe in-place mutation, locking, one-shot + interactive |
| `gh` | https://github.com/cli/cli | Machine output done right: --json field selection, built-in --jq, TTY detection |
| `pandoc` | https://github.com/jgm/pandoc | Document-tool CLI conventions: stdin/stdout defaults, format inference, -o semantics |
| `bat` | https://github.com/sharkdp/bat | TTY awareness: pretty for humans, plain bytes when piped; NO_COLOR handling |
| `officecli` | https://github.com/iOfficeAI/OfficeCLI | Closest prior art: agent-first office CLI; verb taxonomy, MCP parity pattern, "validate is not delivery" gate. NB: the similarly-named `officecli/officecli` on GitHub is a different (npm-based) project — iOfficeAI is the single-binary suite our study covers |
| `commonmark-spec` | https://github.com/commonmark/commonmark-spec | Executable normative spec: embedded examples auto-extracted into a conformance runner — the model for making `spec/format-v0.1.md` executable instead of hand-mirrored in fixtures |
| `html5lib-tests` | https://github.com/html5lib/html5lib-tests | Language-agnostic conformance corpus shared across HTML parser implementations; the pattern for a fixture set denser than one-file-per-rule |
| `pulldown-cmark-to-cmark` | https://github.com/Byron/pulldown-cmark-to-cmark | Markdown serializer facing our exact escaping problem; round-trip testing as the core strategy for the `read` projection |
| `serde_json` | https://github.com/serde-rs/json | Untrusted-input hardening: codebase-wide recursion limit, closed-world deserialization, fuzz targets — the discipline our scanner/validator needs |

## Rules

- **Nothing durable lives here.** Findings from studying a clone go into
  `../01_research/` as a dated memo that names the repo, the commit
  studied (`git rev-parse HEAD` in the clone), and what question the
  study set out to answer. The clone is disposable; the memo is the
  record.
- Never edit code inside a clone — read only. Experiments belong in a
  spec's `spike/` folder (`../03_specs/`).
- Respect licenses: these clones are for study. Anything we adapt from
  them must be license-compatible and credited, which the research memo
  should note.
- Delete clones when you're done with them; re-cloning is cheap.

## Why git-ignored

Vendoring whole third-party repos would bloat the opendocs repo and
confuse licensing. Keeping them ignored makes this directory safe to use
freely: clone anything, study it, distill it into a memo, throw it away.
