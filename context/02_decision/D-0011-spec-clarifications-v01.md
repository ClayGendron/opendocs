# D-0011. Three v0.1 spec clarifications, executed by S-0005

ID: D-0011
Status: accepted
Date: 2026-07-24
Owner: Clay Gendron
Decided-by: human
Summary: §3.2's theme-selector rule is tightened to the strict reading the validator already enforces (`#odoc-content` followed by end, combinator, whitespace, or pseudo — prefix-matching was a drafting accident); the advisory-code namespace (`BUDGET`, `UNSUPPORTED_TYPE` — unprefixed, distinct from rule ids) is documented in the spec; the 256-level nesting cap is documented as a non-normative tool limit (conforming tools MAY refuse deeper files as a resource guard; the format itself stays unbounded).
Informed-by: the S-0002 adversarial reviews (which found `#od-contentious` passing and flagged the undocumented surfaces); ../01_research/2026-07-24-correctness-engineering-prior-art.md (closed-world framing)
Supersedes:
Superseded-by:
Implemented-by: S-0005 (2026-07-24) — spec/format-v0.1.md §3.2 (strict first-compound wording), §8 (diagnostic-namespaces paragraph), §6 (non-normative tool-limit note); the validator already enforced all three

## Context

Three gaps between `spec/format-v0.1.md` and shipped behavior were
parked at S-0002's landing, each too small for its own cycle but each
an edit to normative text — so each needed an owner call. S-0005 edits
the spec anyway (D-0007 rename); all three ride that change. Decided
2026-07-24 with options and trade-offs presented.

## Decisions

1. **§3.2 tightens to match the code.** "Selectors beginning with
   `#odoc-content`" becomes the strict form: `#odoc-content` followed
   by end-of-selector, a combinator, whitespace, or a pseudo-class/
   element. The literal prefix reading permitted `#odoc-contentious` —
   exactly the smuggling the rule exists to prevent. No code change.
2. **Advisory codes get a spec paragraph.** Rule ids (`ODOC-R…`) never
   change meaning once published; advisory codes are a separate,
   unprefixed namespace (`BUDGET`, `UNSUPPORTED_TYPE`, …) that tools
   may extend without touching the rule table. Freezes what agents
   already see on the stable surface.
3. **The depth cap is a documented tool limit, not a format rule.**
   The format sets no nesting bound; the spec gains a non-normative
   note that conforming tools MAY refuse documents nesting deeper than
   256 levels as a resource guard (opendocs tools do, at parse time).
   A deeper file remains conforming; making it invalid would have been
   a new format restriction decided ad hoc.
