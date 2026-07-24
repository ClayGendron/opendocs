# Maintaining Context/Knowledge Pipeline Systems at Scale

Title: Maintaining context/knowledge pipeline systems at scale (research → decisions → specs)
Status: complete
Date: 2026-07-24
Owner: research agent (for Clay Gendron)
Summary: How PEPs, RFCs, KEPs, RFDs, and ADR practice stay coherent for decades — generated validated indexes, bidirectional supersession, separate implementation tracking, delete-with-residue-gate; recommendations R1–R9.

## Question

How do software teams keep long-lived "knowledge pipeline" systems — research memos, decision records (ADRs), and spec/work-package collections — navigable, trustworthy, and maintainable over years and at scale (hundreds of decisions, thousands of specs), for both humans and AI agents? What mechanics (numbering, statuses, metadata, index generation, CI checks, retention policy, ownership) actually survive contact with time, and what breaks down?

Method note: findings below come from web research on 2026-07-24. Claims are labeled where it matters: **[observed]** = documented process/artifact I could verify in the source; **[self-reported]** = maintainer or vendor describing their own system's benefits; **[inference]** = my synthesis.

---

## 1. ADR practice at scale

### The canonical pattern and its built-in maintenance rules

Michael Nygard's original 2011 pattern (the root of all of this) already contains the two load-bearing maintenance rules: ADRs are **numbered sequentially and never modified in substance** — "if a decision is reversed, we will keep the old one around, but mark it as superseded" — and status is the only mutable field (proposed → accepted → deprecated/superseded). Source: https://cognitect.com/blog/2011/11/15/documenting-architecture-decisions **[observed — the pattern text itself]**. Thoughtworks put "Lightweight Architecture Decision Records" in the Adopt ring of the Tech Radar in November 2017, with the specific recommendation to store them **in source control next to the code**, not in a wiki, so they stay in sync with the system they describe: https://www.thoughtworks.com/en-us/radar/techniques/lightweight-architecture-decision-records **[observed]**.

The ecosystem hub is https://adr.github.io/ (templates + tools). The dominant modern template is **MADR** (https://adr.github.io/madr/, https://github.com/adr/madr), active since 2017, now at 3.x ("Markdown **Any** Decision Records"). MADR 3.x supports an optional YAML metadata block (status, date, deciders/decision-makers) precisely so tooling can parse collections — this metadata is what downstream tools key on. **[observed]**

### What teams report after years of use

- **Spotify** (2020, engineering blog): a "handful of teams" use ADRs; reported benefits are onboarding speed, surviving ownership handovers during reorgs, and cross-office reuse (a New York team's "adopt React Hooks" ADR was read and adopted by Stockholm teams). Their trigger rule: write an ADR "whenever a decision of significant impact is made," with each team defining "significant." Notably they also recommend **backfilling**: when a peer review reveals an undocumented established practice, write the ADR retroactively. https://engineering.atspotify.com/2020/04/when-should-i-write-an-architecture-decision-record (summary: https://www.infoq.com/news/2020/04/architecture-decision-records/) **[self-reported]**
- **IBM Watson Discovery (WIRE team)**: used ADRs for ~2 years building microservices; the Agile Alliance experience report frames ADRs as a way to *distribute design authority* across the team, and reports improved inter-team cooperation. https://agilealliance.org/resources/experience-reports/distribute-design-authority-with-architecture-decision-records/ **[self-reported]**
- **AWS Prescriptive Guidance** (their formal ADR guide): every team member should be empowered to create/own an ADR; ADRs live in one central location referenced from the main project docs page; establish a **regular ADR review cadence** (they suggest tying it to standup until the practice stabilizes, ~2–3 sprints). https://docs.aws.amazon.com/prescriptive-guidance/latest/architectural-decision-records/welcome.html and https://docs.aws.amazon.com/prescriptive-guidance/latest/architectural-decision-records/best-practices.html **[observed — published guidance; benefits claims are self-reported]**
- **Academic action research** (ECSA 2024, "Architecture Decision Records in Practice: An Action Research Study"): practitioners' persistent challenges cluster around documentation culture, knowledge transfer, and *prioritizing what to document*; ADRs address the first three challenge types well but documenting decisions in distributed systems remains an open problem. https://link.springer.com/chapter/10.1007/978-3-031-70797-1_22 **[observed — peer-reviewed study]**
- **Recurring failure mode across practitioner writeups**: sprawl from writing ADRs for trivial changes, which "buries the signal under noise" — the fix is reserving ADRs for decisions that materially affect architecture, operations, or long-term maintainability (e.g., https://www.architectviewmaster.com/blog/building-architecture-decision-record-adr-library/, https://hidekazu-konishi.com/entry/architecture_decision_records_templates_and_operations.html) **[practitioner claims]**. The other recurring failures are stale `Status:` fields (accepted ADRs whose decision was quietly reversed in code) and broken supersession chains where the new ADR links back but nobody edits the old one's status. **[inference from multiple practitioner posts; no single team publishes hard numbers on this]**

### Indexing and tooling for large ADR collections

- **adr-tools** (Nat Pryce, https://github.com/npryce/adr-tools): CLI that creates numbered ADRs and — critically — automates supersession: `adr new -s 9 <title>` both links the new ADR and rewrites the old ADR's status to "Superseded by." Also generates a table of contents and a Graphviz link graph. **[observed]**
- **adr-log** (https://github.com/adr/adr-log): regenerates an index of all ADRs into an `index.md`, or *injects* it into any Markdown file at a `<!-- adrlog -->` placeholder — designed to run in CI so the index can never drift from the files. **[observed]**
- **log4brains** (https://github.com/thomvaill/log4brains): turns an ADR folder into a searchable static website ("architecture knowledge base") published to GitHub Pages/S3, with an ADR creation CLI. Used publicly by e.g. AWS ParallelCluster UI and Lullabot (https://architecture.lullabot.com/adr/). **[observed]** Caveat: project activity has been intermittent since ~2021; treat it as a pattern to copy (generated static knowledge base) rather than a dependency to adopt. **[inference]**
- **Backstage ADR plugin** (Spotify's developer portal; now https://www.npmjs.com/package/@backstage-community/plugin-adr): parses MADR 2.x/3.x files from a repo, shows title/status/date per component, and — the important part — **indexes ADR contents into Backstage's global search**, so decisions are findable from the same portal as services and docs. **[observed]**

Takeaway **[inference]**: every tool that survives does the same three things — (1) parse a small metadata header, (2) generate an index/site from it, (3) automate the supersession back-link. None of them solve staleness of *content*; that only gets solved by review cadence and ownership (see §5).

---

## 2. Proposal systems that survived decades

### Python PEPs — the gold standard for machine-readable metadata

- Every PEP begins with **RFC-2822-style plain-text headers** (PEP, Title, Author, Status, Type, Created, plus optional `Replaces:`, `Superseded-By:`, `Requires:`, `Resolution:` — the Resolution header must be a direct link to the post where the decision was made). https://peps.python.org/pep-0001/ **[observed]**
- **PEP 0, the index of all PEPs, is auto-generated from those headers at build time and is not committed to the repo.** The build pipeline parses every PEP, validates that required headers exist and have correct types, and fails otherwise. https://peps.python.org/pep-0000/ and https://peps.python.org/docs/rendering_system/ **[observed]**. This is the single most important mechanic in this memo: the index cannot rot because it does not exist as a hand-edited artifact, and metadata cannot rot because the build rejects invalid headers.
- Status taxonomy (closed set): Draft, Active, Accepted, Provisional, Deferred, Rejected, Withdrawn, Final, Superseded. Numbering conventions carry meaning (numbers below 100 are meta/process PEPs; number must match filename `pep-NNNN.rst`). **[observed]**
- **Archival policy**: once a Standards Track PEP is Final it becomes a *historical record*, not a living spec — the actual behavior documentation migrates to the Language/Library Reference. PEPs are the record of the decision; canonical truth lives elsewhere. **[observed]** This division (decision record ≠ current-state documentation) is exactly the residue-flows-elsewhere model. **[inference]**

### Rust RFCs — the best-documented failure story

Rust's RFC repo has 3000+ numbered RFCs and two decades-worth of postmortems in one decade:

- Nick Cameron ("We need to talk about RFCs," Rust core contributor): **54 open RFCs from 2020 or older** at time of writing; strong cultural reluctance to close stalled RFCs (closing feels unwelcoming, and authors sank real effort in); and the killer tracking gap — *"It is impossible to tell from reading an accepted RFC whether it was implemented or stabilised, and if it was, whether the implementation matched the RFC or if it changed."* https://www.ncameron.org/blog/the-problem-with-rfcs/ **[observed — insider retrospective]**
- Aaron Turon's 2016 refinement post identified the same shape earlier: the process doesn't scale communication, RFCs get closed as "postponed" in ways that terminate rather than redirect discussion, and pipeline status is opaque. http://aturon.github.io/tech/2016/07/05/rfc-refinement/ **[observed]**
- Rust's partial mitigations: every accepted RFC gets a **tracking issue** in rust-lang/rust that carries post-acceptance state (implementation, stabilization) separately from the RFC text (https://internals.rust-lang.org/t/tracking-issues/3950), and the RFC book renders all merged RFCs as a searchable site (https://rust-lang.github.io/rfcs/). **[observed]**
- Lesson **[inference]**: *decision status and implementation status are different state machines and must be tracked separately.* Merging them into one document guarantees the document lies about one of them.

### Kubernetes KEPs — richest metadata schema

- Each KEP directory contains a **`kep.yaml`** with: title, status (`provisional | implementable | implemented | deferred | rejected | withdrawn | replaced`), authors, owning-sig, participating-sigs, reviewers, approvers, editor, creation-date, last-updated, see-also, and **`replaces` / `superseded-by`** (supersession is bidirectional in metadata). KEPs live under `/keps/<sig-name>/`, and each SIG has an OWNERS file — ownership is structural, not aspirational. https://github.com/kubernetes/enhancements/tree/master/keps/sig-architecture/0000-kep-process **[observed]**
- The KEP process doc explicitly lists "number of orphaned KEPs" and "number of retired KEPs" as *success metrics to watch*, while admitting stale-KEP handling is an unresolved question — i.e., even Kubernetes measures staleness rather than having solved it. **[observed]**

### IETF RFCs — the immutability + linked-supersession model

- RFCs are **archival: never modified after publication**. Change happens only via new RFCs carrying `Obsoletes:` / `Updates:` headers (e.g., RFC 821 → obsoleted by 2821 → obsoleted by 5321), and every rendering of an RFC displays whether it has been obsoleted/updated and by what. https://www.ietf.org/process/rfcs/ **[observed]**
- Dead documents get an explicit **Historic** status rather than deletion (https://www.ietf.org/blog/iesg-statement-designating-rfcs-historic/), and corrections live in a separate errata system rather than in-place edits — a known pain point, since readers must merge errata mentally. **[observed]**
- Lesson **[inference]**: at multi-decade scale, append-only + supersession links + rendered "obsoleted-by" banners is the only model that has actually survived. Its weakness (errata not shown in place) is the price of immutability; a rendered index layer can compensate.

### TC39 — what manual curation costs

TC39 tracks proposals through stages (0, 1, 2, 2.7, 3, 4), each requiring a named **champion**; active-stage tables, an inactive-proposals list, and a finished-proposals list are **manually maintained** Markdown tables in https://github.com/tc39/proposals. It works — but only because a standing committee curates it as part of its job. The separate *inactive* list is the key hygiene mechanism: stalled work is moved out of the active tables instead of rotting in them. **[observed; the "manually maintained" judgment is inference from the repo's structure]**

### Oxide Computer RFDs — the modern small-company benchmark

Oxide has produced **500+ RFDs in under 5 years** (~40 employees at the start), covering technical design, hardware selection, process, culture, and hiring. https://oxide.computer/blog/rfd-1-requests-for-discussion, https://oxide.computer/blog/a-tool-for-discussion **[self-reported]**. Mechanics worth copying **[observed in their published tooling/process]**:

- RFD 1 defines a small state machine (prediscussion → ideation → discussion → published → committed; plus abandoned) with state stored in document metadata. https://rfd.shared.oxide.computer/rfd/0001
- Documents are AsciiDoc in a repo, iterated on branches, discussed via PRs; PR comments are re-mapped inline onto the rendered document in their custom frontend.
- They built a real reading surface: https://github.com/oxidecomputer/rfd-site — Meilisearch full-text search (CMD+K), jump-to-number navigation, **hover previews on cross-RFD links showing status and last-update date**, and per-RFD short URLs (`{num}.rfd.oxide.computer`).
- They publish a **machine-readable CSV of all RFDs** (number, state, link) so anyone can build tooling on the corpus, plus an rfd-api backend.
- Their philosophy line is the best one-sentence framing of a context system: allow "timely discussion of rough ideas, while still becoming a permanent repository for more established ones."

---

## 3. Spec-driven development and ephemeral work packages

### GitHub spec-kit — the closest analog to `03_specs/`, and its emerging pain

spec-kit creates one numbered folder per feature (`specs/XXX-branch-name/spec.md` + plan + tasks) on a feature branch. https://github.com/github/spec-kit **[observed]**. The maintainers' position (discussion #1804, "How do you keep your spec files canonical?"): specs are **frozen once planning starts**; requirement changes produce the *next numbered spec*, never a re-opened old one. https://github.com/github/spec-kit/discussions/1804 **[observed — maintainer statement]**

But the community discussion documents exactly the failure mode opendocs is designing against **[observed — user reports in that thread]**:

- Accumulated sequential specs create "mental overhead": to know the current behavior of a feature you must read every spec that ever touched it ("What is the invitation system *now*?").
- One proposed fix is a double loop: `reconcile` (update the spec when implementation diverges, pre-merge) and `archive` (after merge, roll the feature's durable content into a central living memory file, `.specify/memory/spec.md`).
- Others simply **delete spec branches after squash-merging**, relying on git history for archaeology.
- Martin Fowler's site classifies the tools by exactly this axis — "spec-anchored" (keep specs canonical per feature) vs treating specs as disposable inputs: https://martinfowler.com/articles/exploring-gen-ai/sdd-3-tools.html **[observed]**

### Shape Up — the strongest "delete, don't archive" precedent

Basecamp's betting process **deliberately discards** shaped pitches that don't get bet on — there is no backlog, explicitly to avoid an "endless graveyard of abandoned ideas"; if an idea matters, someone re-pitches it with fresh context. https://basecamp.com/shapeup/2.2-chapter-08 **[observed — published methodology]**. Note this is about *unstarted* work; Shape Up is silent on retention of pitches for shipped work. **[inference]**

### Google design docs — what happens when completed docs are kept forever

Malte Ubl ("Design Docs at Google"): update the doc while the system is unshipped; after that, humans reliably fail to update, changes get isolated into new documents, and the corpus degrades into "the US constitution with a bunch of amendments rather than one consistent piece of documentation." His mitigation: at minimum, **link amendments from the original doc** for the "poor future maintenance programmer trying to understand their target system through design doc archaeology." https://www.industrialempathy.com/posts/design-docs-at-google/ **[observed — insider account]**. The critical counterpoint (https://www.lucasfcosta.com/blog/design-docs): docs that stop being updated when implementation starts were serving process theater, not design. **[opinion piece]**

### Amazon working-backwards docs

PR/FAQs and six-pagers are decision-meeting artifacts (read silently in the first 20–25 minutes of the meeting). https://workingbackwards.com/concepts/working-backwards-pr-faq-process/, https://www.theprfaq.com/articles/amazon-writing-culture **[self-reported/secondary]**. Notably, none of the public sources describe a long-term archival or indexing system for them — the durable output is the decision and the funded team, not the document. **[observed absence; interpretation is inference]**

### Synthesis for ephemeral work packages **[inference]**

The industry splits three ways: keep-everything (spec-kit default, Google design docs) → produces archaeology problems and "what is true now?" confusion; delete-everything (Shape Up unbet pitches, squash-merge deleters) → clean, but loses rationale unless it's captured elsewhere; and **delete-after-extracting-residue** (spec-kit's community `archive` extension; PEP model where Final PEPs hand truth off to reference docs). The third model is the only one that solves both problems, and it matches opendocs' stated design. The hard part everyone under-specifies is *enforcing* the extraction step — nobody does it voluntarily at spec #900.

---

## 4. AI-agent-era practices (2024–2026)

- **AGENTS.md** became the cross-tool standard: formalized mid-2025, backed by OpenAI, Google, Cursor, Factory, Amp and others, contributed to the Agentic AI Foundation (Linux Foundation) in December 2025, and used by **60,000+ open-source repos** (site's own count). Nested AGENTS.md files are the monorepo pattern — agents read the *nearest* file in the directory tree, so subdirectories ship tailored instructions (OpenAI's own monorepo has 88 of them). https://agents.md/ **[self-reported by the standard's site; adoption breadth corroborated by tool-support lists, e.g. https://blog.buildbetter.ai/agents-md-complete-guide-for-engineering-teams-in-2026/]**
- **Anthropic's Claude Code guidance** (https://code.claude.com/docs/en/best-practices) **[observed — vendor docs, but describing practices, not selling]**: memory files load every session, so every line costs context budget; the pruning test is *"Would removing this cause Claude to make mistakes? If not, cut it."* Bloated memory files cause instruction-following to degrade ("the rules that matter get lost"). The recommended architecture is **progressive disclosure**: a short root file with `@path` imports and pointers; child-directory CLAUDE.md files pulled in on demand; skills for domain knowledge loaded only when relevant. Treat the memory file like code: review it when the agent misbehaves, prune regularly.
- Practitioner guides converge on concrete numbers — keep the root context file under ~200 lines; models reliably follow on the order of 150–200 distinct instructions per context (e.g., https://dev.to/nishilbhave/claudemd-best-practices-the-complete-2026-guide-435j) **[practitioner claims, not vendor-verified]**.
- Empirical evaluation of repo context files has started appearing (e.g., "Evaluating AGENTS.md: Are Repository-Level Context Files Helpful for Coding Agents?", https://arxiv.org/pdf/2602.11988) — evidence base is young; treat specific effect sizes as unsettled. **[observed that the literature exists; findings not verified in this pass]**
- Freshness tooling for agent-readable docs is emerging: CI freshness scoring that compares last-modified dates of code vs. the docs describing it (https://dosu.dev/blog/score-documentation-freshness-in-ci) **[vendor self-description]**, alongside standard docs-as-code linting/link-checking (§5).
- Key implication for opendocs **[inference]**: at 100s of decisions and 1000s of specs, *agents must never need to list or read the whole corpus*. The generated index (§5) is not a nicety — it is the agent's entry point. An agent that can read `02_decision/INDEX.md` (number, title, status, superseded-by, one-line summary) answers "what's our current decision on X?" in one file read; without it, the answer costs a directory scan plus N file reads and risks retrieving a superseded decision as if current. Status banners and supersession links are how you prevent an agent from confidently citing dead decisions.

---

## 5. Concrete maintenance mechanics worth stealing

1. **Generated, never hand-edited, index** — PEP 0 is built from per-file headers with build-time validation (https://peps.python.org/docs/rendering_system/); adr-log injects an ADR index at a `<!-- adrlog -->` marker in CI (https://github.com/adr/adr-log); Oxide publishes a CSV of all RFDs for programmatic use (https://oxide.computer/blog/rfd-1-requests-for-discussion). TC39's hand-curated tables are the counterexample: they work only because a standing committee owns them.
2. **Small, closed, validated metadata schema** — PEP headers (RFC-2822 plain text) and KEP `kep.yaml` are the two proven shapes. Both include supersession links *in both directions* (`Replaces`/`Superseded-By`), an owner, dates, and a status from a closed enum. Validation runs in the build and fails on bad metadata.
3. **Immutability + supersession, with rendered banners** — IETF: documents never change; the *rendering layer* shows "obsoleted by RFC NNNN" on every view (https://www.ietf.org/process/rfcs/). Nygard/adr-tools: creating the superseding record automatically edits the old record's status line (https://github.com/npryce/adr-tools).
4. **Separate state machines for decision vs. implementation** — Rust's tracking issues exist because the RFC text can't tell you whether the thing shipped (https://www.ncameron.org/blog/the-problem-with-rfcs/, https://internals.rust-lang.org/t/tracking-issues/3950).
5. **Structural ownership** — KEP OWNERS files per SIG; Google's finding that "documents without owners become stale and difficult to maintain," plus **automated freshness nudges**: last-reviewed metadata with email reminders roughly every three months, and "Last reviewed by <owner>" bylines to create accountability (Software Engineering at Google, ch. 10: https://abseil.io/resources/swe-book/html/ch10.html).
6. **Mark dead docs, don't silently abandon them** — Google: even a note saying "This no longer works!" beats silence; IETF's Historic status is the formalized version. (Same sources as above.)
7. **Link checking and doc linting in CI** — lychee (fast Rust link checker built for CI, https://lychee.cli.rs/); GitLab runs docs linting + link checks as regular test jobs (https://docs.gitlab.com/development/documentation/testing/).
8. **Explicit inactive/stalled lists and proposal expiry** — TC39's inactive-proposals list; Rust's 54 stale open RFCs are what happens without an expiry mechanism; Kubernetes tracks "orphaned KEPs" as a metric.
9. **Store records in source control next to the code they govern** — Thoughtworks Radar's core recommendation; every surviving system (PEPs, KEPs, RFCs-in-repo, RFDs, ADRs) is git-based. Wikis are where decision records go to die. **[the last sentence is inference, but a widely repeated practitioner observation]**
10. **A real reading surface once the corpus is big** — Oxide judged 500 documents worth a custom search frontend with hover-preview metadata; Backstage's ADR plugin exists because grep stops being enough for non-authors. For a repo-first system, the cheap version is a generated INDEX.md plus strict grep-ability conventions (stable ID tokens like `D-0042` that appear in filenames, headers, and cross-references). **[last clause inference]**

---

## Recommendations for opendocs

Mapped to the `context/01_research`, `02_decision`, `03_specs`, `04_code` layout. Ordered roughly by leverage; the first three are the ones to do before the corpus grows.

### R1. Define a tiny plain-text header schema now, and lint it in CI (all directories)

Adopt the PEP model: a fixed set of plain-text header lines at the top of every document (the memo convention already started this). Suggested closed sets:

- `01_research/`: `Title, Status (draft | complete | superseded | obsolete), Date, Owner, Superseded-by (optional)`
- `02_decision/`: `Title, ID (D-NNNN), Status (proposed | accepted | superseded | rejected | withdrawn), Date, Owner, Supersedes / Superseded-by (both directions, PEP-style), Informed-by (links to research memos), Implemented-by (links to specs/PRs — see R4)`
- `03_specs/`: `Title, ID (S-NNNN), Status (open | landed | abandoned), Date, Owner, Decisions (links to the D-records it implements)`

A ~50-line script in CI validates: required headers present, status in the enum, every `Superseded-by` target exists and back-links via `Supersedes`, every ID matches its filename. PEPs prove this validation is what keeps a corpus of hundreds coherent for decades (https://peps.python.org/docs/rendering_system/).

### R2. Auto-generate INDEX.md per directory; forbid hand-editing it (01, 02, 03)

One CI job (or pre-commit hook) regenerates `01_research/INDEX.md`, `02_decision/INDEX.md`, and `03_specs/LOG.md` from headers: ID/date, title, status, superseded-by, owner, one-line summary. This is PEP 0 + adr-log. Two consumers: humans scanning, and agents — make the index the documented agent entry point (see R6) so an agent never needs to read 300 decision files to find the current one. Also emit a machine-readable version (CSV or JSON, per Oxide) once tooling wants it.

### R3. Keep decisions append-only with supersession as the only status edit — and render banners

Already the plan; the research confirms it (Nygard, IETF). Add the two mechanics that make it survive: (a) creating a superseding decision *must* edit the old decision's status line in the same commit (script it, per adr-tools `adr new -s`); (b) the generated index shows superseded records struck through or in a separate section, so the *reading surface* carries the banner even though files are immutable. Guard against the #1 reported failure — sprawl from trivial ADRs — with a one-line significance test in `02_decision/README`: material effect on architecture, operations, or long-term maintainability, else it's a code-review comment.

### R4. Track implementation status separately from decision status

Rust's central lesson: an accepted decision tells you nothing about whether reality matches it. Give each accepted decision an `Implemented-by:` header pointing at the spec(s)/PR(s) that realized it, filled in when the spec lands (see R5). A periodic true-up (R7) checks accepted decisions with empty `Implemented-by` older than N months — those are either stalled (mark it) or lies (supersede them).

### R5. Keep delete-after-landing for specs, but make residue extraction a gate, and keep an append-only spec ledger

The spec-kit community's live pain (unbounded specs/ folders, "what is the invitation system now?" — https://github.com/github/spec-kit/discussions/1804) validates deleting specs; Shape Up validates discarding without guilt. But add the two things the delete-everything camp loses:

- **Residue gate**: the commit/PR that deletes a landed spec folder must (a) update `Implemented-by:` on the decisions it implemented, and (b) either add durable findings to a research memo / new decision or state "no durable residue." A checklist in `03_specs/README` plus a CI check that a spec-folder deletion touches `02_decision/` or explicitly opts out. Nobody extracts residue voluntarily at spec #900 — it must be a gate.
- **Spec ledger** (`03_specs/LOG.md`, append-only, one line per spec: `S-NNNN | title | opened | landed/abandoned | landing PR/commit | residue → D-NNNN / memo / none`). This preserves the number space, gives archaeologists a git-history entry point without keeping the folders, and gives agents a way to answer "was there ever a spec about X?" in one read. Cost: one line per spec; ~1000 specs ≈ one readable file.

### R6. Make `context/` agent-legible by design

- Root `AGENTS.md`/`CLAUDE.md` stays short (pointer file, progressive disclosure — https://code.claude.com/docs/en/best-practices): what `context/` is, the reading order (INDEX files first), and the iron rule *"never treat a superseded/obsolete document as current."*
- Per-directory `README.md` (or nested agent file) in 01–04 stating that directory's contract: what belongs here, the status enum, the lifecycle. Nearest-file-wins is the established monorepo pattern (https://agents.md/).
- Prune the root file on a "would removing this cause mistakes?" test; put everything else behind links.

### R7. Institute a lightweight quarterly true-up, with an owner

Steal Google's freshness mechanic (https://abseil.io/resources/swe-book/html/ch10.html) at repo scale: a quarterly pass (human + agent-assisted) that (a) flags `proposed` decisions and `open` specs older than N weeks — expire them to withdrawn/abandoned rather than letting them rot (Rust's 54 stale RFCs; TC39's inactive list is the model); (b) samples accepted decisions against the code for silent reversals; (c) marks obsolete research memos with a status change + pointer rather than deleting them ("This no longer works!" beats silence). Every document already has an `Owner:` header (R1) — the true-up is where ownership gets exercised.

### R8. CI checks, in priority order

1. Header schema lint + supersession bidirectionality (R1) — cheapest, highest value.
2. Index regeneration + fail-if-dirty (R2).
3. Internal link check across `context/` (lychee: https://lychee.cli.rs/) — external links can be warn-only to avoid flaky CI.
4. Spec-deletion residue gate (R5).
5. Later, if wanted: freshness report (docs whose subject code changed since their `Date:`, per https://dosu.dev/blog/score-documentation-freshness-in-ci) as a periodic report, not a merge blocker.

### R9. Grep-ability conventions

Stable ID tokens (`D-0042`, `S-0317`) used in filenames, headers, and every cross-reference; zero-padded numbers so lexical sort = numeric sort; dated kebab-case memo filenames (already in place); a one-line `Summary:`-style sentence near the top of every document so `grep -A2 'D-0042'` and index generation both get a human-readable gloss. If the corpus outgrows grep + INDEX.md (Oxide judged that point ~hundreds of docs), a generated static site over the same headers is the escape hatch — the metadata investment from R1 is what keeps that door open.

### What we're consciously *not* adopting **[inference]**

- Manual curation of index tables (TC39): works only with a standing committee; we automate instead.
- Keep-all-specs-forever (spec-kit default): its canonical-state problem is documented by its own users; our residue-flow design is the fix, R5 makes it enforceable.
- Heavy per-doc YAML in memos: PEP-style plain-text headers are equally parseable and match the memo convention; reserve YAML for a future `kep.yaml`-style sidecar only if tooling demands it.
