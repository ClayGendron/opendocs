Title: Agent image exchange
ID: S-0015
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Insert and replace embedded images, list metadata, deliver original bytes to MCP and disk, and offer a short Markdown projection.
Decisions: D-0003, D-0005, D-0006, D-0013

## Scope and acceptance

Verify a native image with the real client, image round trips to fresh
files, embedded SVG and raster images, alt escaping, stable ids,
rollback, no overwrite and unchanged default Markdown. Keep one MCP tool.
Validate reference-only reads without sending data URIs as text.
D-0013 is proposed. These additive options can be removed without
changing the grammar, the current read defaults or stored files.
