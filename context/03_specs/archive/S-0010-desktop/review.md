# Review and disposition

Checked 26ab640..22bca02 (six commits), 22bca02..41d0b0a and
41d0b0a..a0438cf against Git with the workflow checker. Used separate
Codex reviewers for ownership, contract, scale, tests and exploratory
acceptance. Rechecked reported issues on the corrective commits.
The Claude Workflow runner and its model-specific verifier panels
were unavailable. This is a five-lens review with a different runner.

- Ownership. The core now owns the editable leaf predicate and
  preview policy. The editor supplies the font and selected id.
- Contract. Resolve named HTML references in the OS view, separately
  for each scanner token. Retain literal text split across a comment.
- Scale. Saving used to return to page one. Scroll to the selected
  block after layout. A separate reviewer measured y=363–389 in a
  752px frame after saving at the end of 4,000 blocks in Chromium.
  The full preview still reloads on a successful save.
- Tests. The UI suite selects the second paragraph, checks a dirty
  draft, discards, encounters a conflict and then saves. The native
  test checks lock contention, stale source and both ids on reopening.
- Exploratory. A count edit previously turned a dash into literal
  entity text. The web and doc tests now include Café, a dash and a
  split reference. The UI suite mocks Tauri transport. The three
  installer jobs test actual Rust IO separately.
