# Review and disposition

The workflow checker verified 915b0be..e924c73 and the follow-up
e924c73..f769ed8 against Git. Independent read-only Codex reviewers
covered all five lenses and returned for the fixes. Claude Workflow
and its model-specific verifier panels were unavailable.

- Ownership. The core owns validation, edits, locking and recalculation.
  The trial owns selection and drafts. Reviewers reproduced a mismatch
  between browser and core decoding of numeric references. Exclude
  these blocks until there is a lossless shared projection.
- Contract. Keep an unchanged file and the user's draft on a save
  conflict. Test the freshly opened file after explicit save.
- Scale. A closed inspection pipe now exits successfully. An actual
  output error still fails. Workbook validation and projection both
  parse the tabs. The list virtualizes rows while construction and
  saves stay synchronous. Document this cost before any product use.
- Tests. Verify a second text block changes without touching its
  neighbor, a dirty quit is refused and the full outline matches.
- Exploratory. Adjacent text tokens now preserve a literal less-than
  sign in a comparison. Check literal and escaped input on save.
  Verify sparse addressing and a fully populated 10,000-row case
  separately.

See the [evaluation](../../../01_research/2026-12-13-gpui-results.md)
for the package measurement and platform limits.
