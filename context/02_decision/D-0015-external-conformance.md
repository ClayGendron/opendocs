# D-0015. External conformance contract

ID: D-0015
Status: proposed
Date: 2026-12-13
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Exercise actual validator output through an independent adapter and propose stable refusal, location, version and severity semantics.
Informed-by: ../01_research/2026-12-13-external-runner.md
Supersedes:
Superseded-by:
Implemented-by: S-0019 (PR #1)

## Proposed rules for publication

1. Express non-UTF-8 as a refusal before parsing. Test FILE_READ with
   exit 1, no invented location and a reference to R001. Keep shs9t0.
2. For R005 and R017 use the opening quote of the offending key,
   including unknown nested keys. Use the containing object opening
   brace for missing keys and the parser position for syntax errors.
3. Require canonical decimal version components without leading zeros
   except zero itself. A malformed spelling gives R005. A different
   major is incompatible and gives an error. A same-major unsupported
   minor gives a warning and suppresses version-specific checks.
4. BUDGET, UNSUPPORTED_TYPE and same-major UNSUPPORTED_VERSION are
   warnings. Rule violations are errors. Preserve exact finding sets
   with explicit severity checks. Keep diagnostic wording non-normative.

## Boundary

Implement the independently removable adapter now against the current
published tree. This leaves D-0009, golden positions, major-version
handling and ordinary validation unchanged. An alternative is to
document today's zone-level locations and advisory behavior as final.
That loses co-located errors and gives weak compatibility signals.
[NEEDS CLARIFICATION: approve the above rules or retain that behavior
before declaring public compatibility?] Approval requires migrating
corpus expectations, the validator, §8 and §12 in the same revision.
