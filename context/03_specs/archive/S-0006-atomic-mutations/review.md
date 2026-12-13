# Review of 95d1577..f41afab

The repository checker passed for the single commit and 19 paths.
The five Codex reviewers used the checked scope and a saved binary.
The Claude Workflow runner and its Fable/Opus panels were unavailable.
Two reviewers returned observations without final ledgers. Follow-up
checks below supply the missing coverage. No claim of a full panel vote.

| Lens | Evidence and disposition |
|---|---|
| Ownership | Scanner and selector disagreed on encoded ids. Resolve only via scanner and rewrite one span. Storage owns regular-file checks. |
| Contract | Preserve comments (§2), attribute spacing (§8), NUL receipts and filter streams. Distinguish R016 from broader D-0003 nesting. Probe TTY once. |
| Scale | Repeated selector matches multiplied output. A separate verifier measured two insertions for one action. Restrict lol_html to the scanner fragment and a single hit. Batches are capped at 256 passes, each traversing the document. |
| Tests | Added exact class/annotation, subtree, stale snapshot, timeout, output lock, batch boundary, plain and JSON checks in mutations.rs. |
| Adversarial | Trailing slash normalization could replace a held lock. Check final basename and recheck regular files after waiting. Resolve competing target errors in sorted order. A model comparison covered 40 batches of 25 operations. |

Regression runs caught a test incorrectly replacing initial-scale and
a tuple receipt changing JSON shape. Corrected the test input and used
transparent serialization. All eight mutation tests and seven corpus
tests passed locally, as did the independent client. Remaining limits
include cooperating writers only, no power-loss or RNG fault injection,
and no claim that hostile filesystem races are isolated.

## Follow-up checks

Independent exploratory and test reviewers reproduced a partial
parse routing error after invalid timeouts and unknown flags. At
a0438cf the failed-command path walks the clap option schema and
honors explicit destinations. Both exit-2 probes emitted only on
stderr. File output and literal dash text regressions pin the other
direction. The edit guard and the desktop list now share the same
editable_text predicate.
