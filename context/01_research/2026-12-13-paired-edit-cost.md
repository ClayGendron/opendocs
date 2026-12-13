Title: How much does a stable-id edit cost?
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Across four scripted pairs, opendocs took 22,021 tokens and DOCX took 22,446. Both needed 24 calls with zero observed failures.

## Question and protocol

Does addressing a plain HTML file save agent-visible work when a DOCX
adapter offers the same operations? This measures tool traffic for a
deterministic scripted agent. It excludes reasoning, prompting, tool
schemas, SDK framing, elapsed time and retries beyond the observed calls.
It cannot predict what an autonomous model will choose or how often it
will choose the wrong target.

Reproduce on Linux at the code in this PR, with stable Rust, Node 22+
and Python 3.12. From the root run the following in a fresh environment.

    python -m pip install python-docx==1.2.0
    npm ci
    cargo build --locked
    python benchmarks/edits.py target/debug/opendocs

[Recorded JSONL](../../benchmarks/results.jsonl) came from the debug
CLI after 173cca8, Node 24 and js-tiktoken 1.0.21 (o200k_base).
Each request is a compact JSON argv array and each result is a compact
JSON envelope. Count UTF-8 text through the encoder separately for
each message. The same Python driver outlines, replaces the first
paragraph, inserts a new one, moves it before the first, deletes the
third original paragraph and outlines again. It checks final text
order and stable surviving ids. Each side gets six calls, without
batching. Setup is outside the measured edit. Title-only intermediate
HTML files triggered a 2.28× BUDGET warning. Every populated input passed
strict validation. opendocs mints random ids, so token totals vary.

The Word adapter uses python-docx with real ZIP/OOXML files, w14:paraId
and a comparable outline and receipt shape. It saves and reloads on each
operation. This is a deliberately capable comparator, with no cost
charged for writing either tool. Unknown real-world tooling and a single
run per case preclude a claim of general superiority.

## Results

| Pair | Web B | Doc B | DOCX B | Doc edit tokens | DOCX edit tokens | Calls each | Failures each | HTML / Markdown tokens |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| Letter, 4 paragraphs | 3,121 | 7,238 | 36,816 | 716 | 751 | 6 | 0 | 2,033 / 153 |
| Report, 24 | 7,204 | 11,321 | 37,114 | 2,875 | 2,939 | 6 | 0 | 3,012 / 873 |
| Manual, 160 | 35,073 | 39,190 | 38,811 | 17,581 | 17,867 | 6 | 0 | 9,683 / 5,769 |
| Illustrated, 5 | 69,217 | 73,334 | 86,620 | 849 | 889 | 6 | 0 | 47,044 / 45,137 |

The 425-token difference is 1.9% of the Word total. Two full outlines
dominate. Repeated survey prose favors ZIP, while python-docx's default
template adds fixed bytes. The image is a seeded noise PNG to exercise
incompressible payloads, identical on both sides. These are controlled
synthetic sizes, with no claim about files exported by Microsoft Word.

The founding proposal's 3× Markdown savings threshold failed on the
manual (1.68×) and illustrated case (1.04×). The base64 image is in the
Markdown but absent from both outlines. The letter and report cleared
the threshold (13.29× and 3.45×). Measure a bounded outline and opt-in
media elision before promoting cost savings. D-0006 freezes the current
default. A new surface needs Clay's decision.
