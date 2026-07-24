# S-0001 plan

1. Draft `spec/format-v0.1.md` section by section, transcribing from
   D-0001/D-0002 — the decisions are the source; the spec adds
   precision (exact attribute names, manifest schema, rule IDs), never
   new policy. Where precision forces a choice the decisions didn't
   make (ID length, manifest field names), mark it
   `[NEEDS CLARIFICATION]` and resolve with the owner before v0.1 is
   tagged.
2. Write `web-minimal.html` first — it is the format's floor and the
   fastest feedback on whether the zone markup feels right.
3. Write `web-article.html` with content copied from a real prose
   source so it reads like an actual document; exercise every block
   kind the v0.1 content model allows.
4. Write the runtime stub for `doc-minimal.html`: an IIFE that (a)
   snapshots the content zone, (b) wraps pagination in try/catch with
   restore-on-failure, (c) no-ops the actual pagination with a TODO
   pointing at the future paginator spec. Hash it, pin it in the
   script tag.
5. Generate the invalid fixtures by minimally corrupting
   `web-minimal.html`, one rule each.
6. Verify budgets (wc -c), browser rendering (open each fixture), and
   JS-off degradation; record results in the spec's appendix.

Trade-offs: hand-authoring fixtures before tooling exists means
maintaining them by hand until `repair`/`new` can regenerate them —
acceptable at 4 files; revisit if fixture count grows.
