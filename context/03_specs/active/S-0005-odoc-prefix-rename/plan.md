# S-0005 plan

A rename is mechanically simple and easy to botch silently — the failure
mode is a missed surface that keeps working (HTML attributes are
free-form, so `data-od` left behind in a fixture is not a compile
error). The plan is therefore grep-driven and test-gated rather than
edit-driven:

1. **Inventory first.** Build the complete token list before editing:
   `data-od`, `od-runtime|od-theme|od-manifest|od-agent-prompt|od-content`,
   `--od-`, `class="od-`, `OD-R[0-9]{3}`, `od-r[0-9]{3}` (fixture
   filenames), plus lowercase prose uses in spec/. Record the inventory
   in tasks.md so "done" is checkable against it.
2. **Spec + fixtures before code.** Rename `spec/format-v0.1.md` and
   `spec/fixtures/` first, run the test suite, and let every failure be
   a to-do item — the tests enumerate the code surfaces for us
   (constants, rule table, goldens, budget pins). This inverts the
   usual order deliberately: the spec is normative, code follows it.
3. **Re-pin, don't recompute by hand.** Budget numbers come from running
   the budget tests and reading the actual values; Appendix A records
   them with the pre-rename numbers alongside (the 1.484 → ~1.508 move
   is part of D-0007's evidence trail).
4. **Goldens regenerate last** (`UPDATE_GOLDEN=1`), after all assertions
   pass, then the CI reproducibility check locally
   (`UPDATE_GOLDEN=1 cargo test && git diff --exit-code`).
5. **One commit** (when Clay asks): spec, fixtures, code, goldens, fuzz
   assets move together — a half-renamed tree on main would make every
   grep in the acceptance criteria ambiguous.

Risk noted: the invalid-fixture filenames encode rule ids
(`od-r006-...html`); tests reference them by name. Renaming files and
references must happen in the same pass or the "exactly one rule per
fixture" test goes blind.
