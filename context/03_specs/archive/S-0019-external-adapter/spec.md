Title: External validator smoke suite
ID: S-0019
Status: landed
Date: 2026-12-13
Owner: Codex
Summary: Run the existing corpus through a separate process, including actual pre-parse refusal.
Decisions: D-0009, D-0013, D-0015

## Scope and acceptance

Check pinned skeletons, sidecars and embedded examples. Verify the
response, exit and observed severity including an actual invalid UTF-8
file and a budget warning. Exercise both interactive profiles. Flag the
pending public decisions and avoid changing the accepted corpus.
D-0013 and D-0015 are proposed. Removing the optional adapter leaves production behavior and accepted rules unchanged.
