# Size and edit costs

Storage, tokens and tool calls measure different things. The reference files stay small. In a scripted edit comparison the two document formats used nearly the same number of tool tokens.

## File budgets

Fixed overhead is the file size minus the content zone. The web limit is 20 KB. The doc limit is 100 KB, including a runtime capped at 80 KB. Markup ratio divides content bytes, excluding embedded media payloads, by plain-text bytes. Its ceiling is 2×.

| Reference file | Total bytes | Fixed bytes | Markup |
| --- | ---: | ---: | ---: |
| web-minimal | 2,297 | 2,077 | 1.35× |
| web-article | 8,841 | 3,198 | 1.51× |
| doc-minimal | 6,490 | 6,194 | 1.24× |
| [Estuary deck](../../spec/examples/estuary-slides.html) | 10,224 | 7,658 | 1.65× |
| [Estuary workbook](../../spec/examples/estuary-sheets.html) | 18,358 | 15,067 | 1.51× |

The workbook measurement counts the literal JSON island as content under the [proposed profile](../../spec/interactive.md). Its table repeats up to 200 rows and 16 columns. Small and sparse sheets can exceed the markup target and still validate with a warning.

A title alone can exceed the markup ratio. Check the complete report again with `opendocs --fail-on-warning validate report.html`. Base64 images add storage and can dominate the Markdown projection.

## Paired edit benchmark

A scripted agent outlined, edited, inserted, moved, removed and outlined again. The DOCX adapter used python-docx and persistent paragraph IDs. Both sides made 24 calls with zero failures. The table counts serialized requests and responses using o200k_base.

| Document | opendocs tokens | DOCX tokens |
| --- | ---: | ---: |
| Letter | 716 | 751 |
| Report | 2,875 | 2,939 |
| Manual | 17,581 | 17,867 |
| Illustrated | 849 | 889 |
| **Total** | **22,021** | **22,446** |

The 1.9% difference covers four synthetic pairs and excludes model reasoning, client framing and tool descriptions. New IDs change token counts between runs. The manual and illustrated document missed the target of 3× fewer tokens from reading Markdown instead of full HTML. Their ratios were 1.68× and 1.04×.

## Repeat the experiment

Use a fresh Python environment with Node 22 or later and stable Rust in the checkout.

```sh
python -m pip install python-docx==1.2.0
npm ci
cargo build --locked
python benchmarks/edits.py target/debug/opendocs
```

See [recorded results](../../benchmarks/results.jsonl) and the [research memo](../../context/01_research/2026-12-13-paired-edit-cost.md) for workload details.

## Read images separately

The default Markdown output includes original image data. On the reference web article, replacing image payloads with IDs reduced the text from 1,627 to 782 tokens. The field briefing went from 754 to 257. These are o200k_base counts for the CLI's text output, including its final newline. A later vision request costs additional tokens that depend on the model and image.

Use `read FILE --image-refs`, then [fetch the original](images.md) by ID for visual inspection. For long sheets, `get FILE A1:F10` returns just one rectangle.
