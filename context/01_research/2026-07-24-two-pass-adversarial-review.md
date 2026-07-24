# One adversarial review is not a gate

Title: Two independent adversarial reviews found disjoint defect sets
Status: complete
Date: 2026-07-24
Owner: session agent (for Clay Gendron)
Summary: On identical briefs over identical code, two independent review passes found completely disjoint defects (10 and 4), and pass 2 found a crash of the same class pass 1 had already "fixed" — evidence that a single adversarial pass clears far less than it appears to, and that fixing an instance is not fixing a category.

## Question

S-0002's code was adversarially reviewed twice on 2026-07-24 — same
brief ("assess code quality, functionality, and adherence to project
goals"), same code, second reviewer given no knowledge of the first
pass. Should one such pass be treated as a clearing gate before a spec
lands?

## Observed facts

- **Pass 1**: ~10 defects — two multibyte-slicing panics, a block-tree
  stack overflow, two validator false negatives (zone containment,
  OD-R006 selector shapes), a CSS brace-matching false positive, three
  markdown-escaping bugs, plus surface/contract issues. All fixed with
  regression tests before pass 2 ran.
- **Pass 2**: 4 further defects, **all disjoint from pass 1's** — rogue
  elements outside zones invisible to `validate`; a stack overflow in
  the CSS scanner; statement at-rules invisible *and* masking the next
  selector; adjacent-emphasis corruption in `read`.
- The overlap between passes was **zero**. Neither pass found the
  other's bugs.
- Pass 2's crash (CSS recursion) was the **same class** as pass 1's
  (tree recursion), in the one place the pass-1 fix did not reach. The
  category was not fixed; an instance was.
- Pass 2's `@import` report came with a repro that didn't actually
  reproduce — chasing the discrepancy surfaced the *worse* masking bug.
  Verify-by-reproduction caught this; trusting the report as written
  would have "fixed" the wrong thing.

## Reading the evidence honestly

Two samples is not a distribution. What the disjointness *does*
establish: a single pass's empty-handed return (or its N findings)
says little about what remains, because two competent passes sampled
visibly different slices of the defect space. The
correctness-engineering memo (same date) reframes this: reviews find
*instances*; only structural defenses (parse-time invariants, fuzzing,
exhaustive corpora) close *categories*. After S-0002's fold-in, the
recursion category is closed by construction and the crash category is
fuzzed — the review's role shifts to what tooling can't see (contract
choices, misleading diagnostics, spec-code drift).

## Implications for practice (for ../04_code/ when it is written)

1. A spec touching parser/validator surface should get **at least two
   independent adversarial passes** — or one pass *plus* the structural
   defenses above, which is the cheaper and more reliable combination.
2. **Reviewer reports are claims, not facts**: every finding gets
   reproduced before it is fixed, and a repro that doesn't reproduce is
   itself a lead.
3. After fixing any crash-class defect, ask "where else does this
   category live?" — pass 2 exists because pass 1's fix didn't.
