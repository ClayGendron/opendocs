Title: Demonstrate the first report and build release binaries
ID: S-0012
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Give a new user a working report with an inspectable Git edit and CI artifacts.
Decisions: D-0003, D-0008, D-0009

## Scope and acceptance

Install from source. Run the README demo from a clean folder with a real stdio MCP client. Verify a single replacement with unchanged id, check the result and open the file in the default browser. Exercise capture on CI and make a missing renderer explicit. Smoke all three fuzz harnesses and build versioned binaries for Linux, Windows and macOS without publishing a release.
