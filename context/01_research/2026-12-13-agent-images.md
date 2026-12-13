Title: Pass image bytes to the host
Status: complete
Date: 2026-12-13
Owner: Codex
Summary: Separate a short text projection from lossless per-block image access via MCP and fresh local files.

The illustrated workload in the paired-edit-cost study spent 45,137
Markdown tokens including the inline PNG. The agent may need the
actual diagram to answer a question. Passing the URI as text cannot
tell the host to use its vision input path. The existing MCP screenshot
response already has an image channel. Use the same content type with
the original bytes and MIME type. Preserve the D-0006 default, offer
stable references for text reads, and let a client fetch just the
requested image or write it to a new local file. Handle the existing
SVG in web-article and raster images. Decoder support and vision token
costs vary by host. Neither delivery route implies a zero token cost.
Use the existing persistent lock and writer to embed images from disk.
