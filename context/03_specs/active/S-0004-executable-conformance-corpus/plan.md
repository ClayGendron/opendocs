# S-0004 plan

Not started — S-0004 is blocked on S-0005 (odoc rename) landing, and its
first task is drafting D-0008, whose acceptance gates everything else.

Planning constraints already known (from the memo, recorded here so the
eventual plan doesn't rediscover them):

- The splice mechanism must be designed so a skeleton change cannot
  silently rot expected-findings lists — the linter's
  validate-the-unspliced-skeleton check is the guard, and it should be
  built *before* mass case authoring, not after.
- JSON cannot hold invalid UTF-8; hostile-byte cases need a
  base64/hex input variant from day one of the format design
  (html5lib never solved this — its inputs are code points, ours are
  bytes).
- Case ids should be stable (D-0005-style), not sequential — CommonMark's
  sequential example numbers churn on every insertion.
- Generated sweeps (ID charset, quoting, escaping) belong in the sidecar
  corpus with their generator checked in, html5lib
  `namedEntities.test`-style.
