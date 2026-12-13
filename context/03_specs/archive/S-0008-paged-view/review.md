# Review of f41afab..227d22c and corrective checks

Checked the six-commit scope with the repository checker. Used Codex
reviewers for ownership, contract, scale and tests. The separate fifth
reviewer did not return a ledger. The implementing agent performed the
exploratory checks against real files and clients. This differs from
the Claude workflow and independent verifier panel in the repo skill.

Ownership and contract found a missing empty-layout signal, plus
overlapping running text at 5mm and on a 240-item list. Center within
the computed margin and hide decoration if it cannot fit. Scale checks
found a spread argument limit at 65,536 paragraphs on recovery. Use a
fragment and append individually. Synchronous geometry reads remain
a performance limit on long reports. Browser tests pin stripped text,
reader lines and page membership, crash restoration, empty pages and
tight margins. The first CI install failed on Ubuntu 26.04 in
49115569494. Keeping all three engines on 24.04 passed 49115776337.

## Follow-up checks

The later scale pass restored 65,536 paragraphs after an induced
layout failure. The independent exploratory pass recovered all blocks
of a five-block report. Ownership review identified two different
script hashes labeled 0.1.0 during development. The corrected reader
uses 0.1.1 and runtime/versions.json now binds it to its hash. The
build rejects a mismatch. A reviewer checked both digests, fixture and
report. Preview accepts only the current trusted script.
