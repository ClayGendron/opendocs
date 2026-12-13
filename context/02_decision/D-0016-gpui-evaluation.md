# D-0016. Evaluate native editing without changing the release stack

ID: D-0016
Status: proposed
Date: 2026-12-13
Owner: Clay Gendron
Decided-by: AI-with-approval
Summary: Keep GPUI in a separate experiment and use real saves, installer size and preview fidelity to judge whether to revisit it.
Informed-by: ../01_research/2026-12-13-gpui-feasibility.md, ../01_research/2026-12-13-gpui-results.md
Supersedes:
Superseded-by:
Implemented-by: S-0020 (PR #1)

## Proposal

Try a native window against the same opendocs-core crate the CLI uses.
Keep the trial independently removable, outside the release workspaces,
installer matrix and file format. Preserve Tauri 2 with Svelte for v0.1.

A native UI could simplify state ownership and avoid serialization of
large views. It would also require a new preview integration or moving
preview to an external browser. Reconsider a change only with a measured
product benefit, fidelity on representative files, working input and
accessibility, and installers within the owner's budget on all three
platforms. No migration or budget change is authorized by the experiment.

The [Linux trial](../01_research/2026-12-13-gpui-results.md) exceeded
the cap before preview integration. Retain the experiment for comparison
and defer further platform work until there is a measured user benefit.
