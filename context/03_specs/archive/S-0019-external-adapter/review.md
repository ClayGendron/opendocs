# Review and disposition

The five lenses covered 389e949..7019ee5 (S-0014 through S-0018),
7019ee5..991daae (S-0019 and fixes) and 991daae..4d6227d (follow-up).
The workflow checker verified each scope against Git. Independent
read-only Codex reviewers checked ownership, contracts, scaling, tests
and ordinary exploratory use. The Claude Workflow runner and its
model-specific panels were unavailable. Corrections were verified
by direct reproduction, independent review and regression tests.
See [measured results](../../../01_research/2026-12-13-interactive-results.md).
The native matrix tests the session and builds installers. The browser
suite drives the compiled frontend with simulated native commands.

- Ownership. An independent adapter composes inputs from pinned files.
- Contract. Explicit refusal verification supplements the accepted
  in-process corpus. No change to normative version or location rules.
- Scale. The adapter runs one exact file per invocation with a timeout.
- Tests. Repaired empty validity fences and rejected boolean coordinates.
  Both negative controls and all current external cases passed.
- Exploratory. Altered budget severity and exit status each made a
  test validator fail. Valid examples of both profiles also passed.
