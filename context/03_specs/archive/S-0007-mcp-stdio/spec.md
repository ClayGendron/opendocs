Title: One tool over stdio
ID: S-0007
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Share the CLI parser, dispatcher and envelope with MCP.
Decisions: D-0003, D-0008

## Scope and acceptance

Serve one opendocs tool through the official Rust SDK. Accept a string
(split on whitespace only) or literal argv array. Preserve the JSON
verdict and warnings. Reject recursive servers and document streams on
the transport. Verify discovery, create, edit, read, outcome parity
and recoverable errors with an independent SDK client.
