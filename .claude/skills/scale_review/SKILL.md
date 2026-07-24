---
name: scale_review
description: Review a commit set (or a named code area) for correctness and boundedness on hostile and oversized input — multi-MB documents, thousands of blocks, pathological nesting, multibyte boundaries, pipe discipline. Use when the user asks to "scale review", "check this at scale", "will this survive a huge/hostile document", "audit memory growth", or after landing any change that touches the scanner, the parser, validation walkers, or a loop over document content.
---

# Scale review — bounded on hostile and oversized input

The unit of review is a **commit set** — one commit or a contiguous
range — or an explicitly named code area; the diff of that set is the
surface, read whole at the tip commit. When invoked standalone with no
scope handed in, default to the latest commit (widened to the whole
landing when the tip commits are one change split into pieces) and
state the resolved SHAs in the report. "The diff" below means this
resolved surface.

One question, asked of every touched loop, scan, and collection:
**does this stay correct and bounded when the document is multi-MB,
holds thousands of blocks, embeds data-URI payloads, nests at the tool
limit, and arrives hostile or truncated?** opendocs files are opened
by agents on documents they did not author — hostile input is the
contract, not an edge case. A crash, hang, or quadratic blow-up on any
byte sequence is a bug, not a style issue; the S-0002 reviews found
two SIGABRTs this lens now exists to prevent.

The declared bounds live in the code and spec: the parse-time nesting
cap (`MAX_NESTING_DEPTH`, 256 — a documented tool limit, spec §6, that
makes deeper trees unconstructible so downstream walkers need no check
of their own), the §11 budgets in `opendocs-core::budget`
(overhead ceilings, markup ratio ≤ 2), and D-0003's pipe discipline
(SIGPIPE is success; NDJSON streams; `--json` is exactly one
envelope). Review against those, not against intuition.

## Process

### 1. Inventory what grows

List every loop over document bytes/tokens/blocks the diff touches or
adds, every recursive or stack-driven walk (block tree, CSS, JSON),
and every collection populated from document content. For each, name
**the variable that scales with the input**: bytes of the file, count
of tokens/blocks/attributes, nesting depth, entity or data-URI payload
length. Anything with no input-scaled variable is out of scope;
everything else gets audited. This inventory is the skeleton of the
report.

### 2. Recursion and depth audit

For each walk, ask who bounds its depth:

- The parse-time cap makes content-tree depth ≤ 256 **only for walks
  over `Document` blocks** — a new parser or scanner (CSS, JSON,
  markdown projection, selector grammar) gets no protection from it
  and must be iterative or carry its own budget. The S-0002 lesson:
  the second SIGABRT was in the *second* parser, after the first was
  fixed.
- A budget must be carried on the one path everything flows through,
  not checked at a gate that a second entry point can bypass
  (serde_json's carried-`remaining_depth` pattern — see the 2026-07-24
  correctness-engineering memo).
- Depth overflow must be a reported error or a truncation flag, never
  an abort — the exit ladder has no lane for SIGABRT.

### 3. Byte-arithmetic and boundary audit

The scanner is byte-oriented over UTF-8 text; every span computation
is a placer of potential panics:

- **Slicing at computed offsets** (`&src[a..b]`) panics off a char
  boundary — check every offset derivation touched by the diff against
  multibyte content (`é`, emoji, combining marks) at exactly the
  boundary position.
- **Index arithmetic** — `+1`/`-1` on byte positions near token edges,
  `saturating_sub` vs raw subtraction, offsets carried across
  zone-relative and document-absolute frames.
- **Truncated input** — every state machine must terminate on EOF in
  every state (unterminated tag, unterminated string, half an entity);
  "the loop ends because the input ends" needs to be visibly true.

### 4. Complexity-shape review

- **Rescans in loops**: any `find`/`grep`-style scan of the whole
  source inside a per-token or per-block loop is O(n²) on a document
  with thousands of blocks. Point-wise rescans must become a single
  pass or an index built once.
- **Quadratic accumulation**: repeated `String`/`Vec` concatenation
  that reallocates per item, membership tests against a `Vec` instead
  of a set, per-item clones of whole-document state.
- **Token/attribute fan-out**: iterating all tokens to answer a
  question about one span, times every span asked about.

### 5. Memory-growth audit

Trace each input-scaled collection to its high-water mark: token
vectors, decoded-entity copies, cloned sources, findings lists,
composed outputs. Holding one full copy of the document plus its
token/block model is the accepted baseline; building *additional*
whole-document intermediates (a second decoded copy per query, cloned
source per zone) is a finding. Watch data-URI payloads specially: a
multi-MB base64 image must not be decoded, cloned, or entity-scanned
more than the operation requires.

### 6. Pipe and process discipline

D-0003 makes the CLI a Unix filter; every touched output path must
keep it one:

- **SIGPIPE is success** — a consumer that stops reading (`| head`)
  must end the process cleanly, not with a panic or a broken-pipe
  error on the diagnostics stream.
- **Streams stay disciplined at scale** — stdout carries data only,
  stderr diagnostics only, and neither buffers the whole output when
  it could stream (NDJSON from `query` especially).
- **Exit ladder** — resource-guard refusals (depth cap, size guards)
  must land on the documented error lane (exit 1 with a coded error),
  never a crash or a silent exit 0.

### 7. Evidence standard

Every finding names three things: **the loop, walk, or statement**
(file, function, the construct itself), **the variable that grows with
input**, and **the specific bound or resource it can exceed** (stack
depth, a char-boundary panic site, O(n²) time at N blocks, resident
memory, the exit-ladder contract). "This looks slow" is not a finding.
If a bound exists, verify it is the declared one and correctly
applied — a finding may equally be "capped, but only on one of two
entry points" or "iterative, but accumulates an unbounded frame Vec".
Prefer empirical evidence: compose the pathological document under the
scratchpad and run the real CLI or a scratch harness against it.

### 8. Deliverable

Report findings ordered by severity, each with the violated bound:

- **Blocker** — crash, abort, hang, or unbounded growth reachable from
  the public surface on any input (panic at a multibyte boundary,
  stack overflow in an unbudgeted walk, O(n²) that hangs at multi-MB).
- **Major** — survives but degrades badly or is one caller away from a
  blocker (quadratic shape at realistic size, whole-document
  intermediates per query, a budget enforced at one entry point only,
  pipe-discipline breach).
- **Minor** — bounded but wasteful (avoidable clones, overfetch-style
  decoding, redundant rescans with small constants).

Close with what was checked and found clean, so a clean audit is
distinguishable from an unfinished one.
