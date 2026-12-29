# Web UI design

**The pack's generated half is a build output (#1215).** A fresh checkout carries source only.
Before opening the data-backed pages or serving the pack, run `bash scripts/ci/build-design-pack.sh`:
it materialises the published ref `refs/heads/design-pack-live` and regenerates the source-derived
files (needs `pandoc`). The gate, the image build and the publish workflow run it for you; the
files it writes are gitignored, so a branch never carries them.

The latest design is **[studio.html](studio.html)** — the **SPEC_V2 organisational operating model**.
Open it directly in a browser once the pack is built; no server is required. When `data/snapshot.js` is present
(written by `conveyor snapshot`), the pages it covers render the conveyor's own rows — Portfolio,
Organisation, Jobs, Programme definition, Architecture capability, Procedures, Operations,
Metering and the Plan **Boards** tab — and carry a `LIVE` ribbon with the snapshot hash and
timestamp; an unwired destination or tab keeps the `V2 · PROPOSED` ribbon.
The Plan **Boards** tab is a join, not a seed: it renders each project's GitHub issues from the
live issue registry (or its committed fallback), joined to the conveyor's own cards and runs. A
unit with no real card is shown as **not intaken**. V1 surfaces implemented in the Rust app are
unlabelled.
The registry is served live by the app at `/design/data/issues.json`
(`crates/api/src/issues.rs`, a 30 s cache) from the public tenant's registered repository — the
explicit `CONVEYOR_PUBLIC_REPOSITORY` binding when the tenant has several repositories, otherwise
the single/default binding. An ambiguous binding is surfaced as a payload `warning`
(`issue-registry-repository-ambiguous`) and the fallback is marked stale; it is never silently
guessed. The committed `data/issues.json` is the **build-time fallback**: the app reads it from
the git-synced design-pack root (`CONVEYOR_DESIGN_PACK_ROOT`, `/pack/current/docs`) first and
then the image root (`CONVEYOR_WEB_ROOT`, `/srv/site`); its payload carries `source: file`,
`stale: true` and its age, and no page renders it as a live read.
The `issue-registry` workflow (`.github/workflows/issue-registry.yml`) refreshes that fallback on
a schedule, on every push to main and on issue changes, landing the result through one auto-merged
refresh pull request (#3041); `scripts/fetch-issues.sh` remains runnable by hand to reproduce a
refresh.

**[Capability scope](studio.html#scope)** is the pack's statement of the programme envelope
(SPEC_V2 §0, D80–D86): the four-layer outcome chain, the three interaction surfaces, the product
applications the conveyor serves, the capability domains with each project's measured status, the
CMMI-5 improvement loop and the non-goals. Its data is authored in `scope.js` (tracked source, no
fetch); it shows a project's status only from the published coverage record and says so when the
checkout has none.

**[Risk](studio.html#risk)** is the published risk dashboard: it reads the snapshot's
`msp.register_items` (kind `risk`) and `msp.wbs_nodes` and computes the same 5×5 scores, bands,
overdue reviews, mitigation plans and linked mitigation work-package progress as the app's
`risks.dashboard`, with an honest empty state when no risk rows are published.

**[Governance & compliance](studio.html#governance)** is the published governance and compliance
dashboard: it reads only the snapshot's governance and compliance sections — boards and board
decisions (`architecture.board`, `architecture.board_decisions`), approvals and decisions
(`work.approvals`, `work.approval_decisions`), policy review rows when the snapshot carries them,
architecture compliance reviews and waivers, compliance exceptions and the compliance register
(`compliance.obligations`, `controls`, `control_obligations`, `assessments`, `control_tests`,
`findings`, `capa_actions`, `exceptions`), plus risks and tranche reviews for the commitments
calendar. It computes the same posture as `governance.dashboard` and `compliance.dashboard`
(statuses computed from dates, coverage unmeasured on a zero denominator, the six-value test
vocabulary), filters by project, links the Claude session records under `docs/evidence/sessions/`,
and shows an honest empty state when no rows are published.

**The real operator UI is the app, not this pack.** Every V2 destination is a route in `apps/web`
(Leptos CSR in the same binary); SPEC_V2 §10.5 is its normative specification and
`docs/plans/T18-real-v2-ui.md` is the delivery plan. The pack remains the public programme site and
the reviewed design reference: a page here is evidence of intent, never of implementation, and the
V2 coverage record (`docs/evidence/v2-coverage.json`) measures the app's routes and specs.

**A separate client, specified here.** [GEMBA-WALK-SPEC.md](GEMBA-WALK-SPEC.md) specifies the Gemba
Walk at `https://game.nonagentic.ai/` — a candidate primary UI (ADR 0021/0024, D67/D68) that is
**not** a page in this pack and is never served at `/design/`. The **mock game** — the seeded
design-reference demo of that client — **is** a page here at [game.html](game.html); it reads no
API, renders no live row and is not the client. Its workstations, boards and screens are pickable
and open the six operating walls (Architecture, Portfolio, Project, Kanban, Coach, Kata) plus the
Programme, Council, Runtime and Strategy panels; the retired single-floor page is no longer
embedded or loadable. The pack remains the public site; the app remains
normative until the walk's measured parity gate. The walk's Organisation destinations —
`/organisation/chart`, `/organisation/raci` and `/organisation/positions/:id` — are live in
`apps/web` (`apps/web/src/screens/org_chart.rs`) and `apps/walk`; the executed 2026-12-21 walk proof
(9/9 passed, receipt `docs/evidence/t20/walk/README.md`) records that entering a seat changes the
view preset only, never a privilege (#3191). Its T18 development routes (`/repositories`,
`/development`, `/issues`) share the portfolio room. Its world layer is
[GEMBA-WALK-ECS.md](GEMBA-WALK-ECS.md) — a `bevy_ecs 0.20.1` simulation in `crates/walk-world`
behind the `WorldView` port (ADR 0022); the renderer is canvas-2D (ADR 0023), with WebGL2 behind the
port. Its MSP/TOGAF/SAFe inception
set is [`docs/plans/inception/GEMBA-WALK/`](../plans/inception/GEMBA-WALK/README.md); CR-WALK-001
records the 2026-11-27 host and identity change.

**Two surfaces, one pack.** Served by the app at **https://conveyor.nonagentic.ai/design/** the pack
is the **operating site**: the unauthenticated routes `/design/data/snapshot.js`,
`/design/docs/outputs.js`, `/design/docs/output-<id>.html` and
`/design/docs/attachment-<id>` are read from Postgres for the tenant named by
`CONVEYOR_PUBLIC_TENANT`, so the public reads the real programme and every output marked
publishable. The snapshot header also carries the serving image's commit (`git_sha`) and its build
time (`deployed_at`); the data panel marks the published data `STALE` when `generated_at` predates
that build, and claims nothing when the build carries no stamp (#867 / #782 P3.2).
`console.js` finds the same-origin `/config.json`, signs in against the realm the server
already trusts (auth-code + PKCE S256, token in memory), and turns the same pack into the operator
console — intake an issue as a card, move it, comment, claim and release, compose an output. Signed
out there is no API request and no write control; a missing asset is served `no-store`, never
cached as a 404.

**Authors and publishers are different roles.** An invited tenant member (`member`) composes and
edits outputs and files a publish request (`documents.request_publish`); only an `admin` moves an
output into or out of the public window (`documents.publish`). A published output is locked to its
author: an edit to public content is an admin act, so the author asks for an unpublish first. Every
content mutation appends a revision (`documents.revision_list/get`); `documents.revision_restore`
copies a text version forward as a new draft and never republishes. A file attached to an output is
a child `document` (`kind='attachment'`): PNG and JPEG are served inline, every other type is a
download, and an attachment is public only while its parent is.

The public sidebar carries the programme only: **Portfolio, Capability scope, Delivery, Risk,
Governance, Programme definition (when the snapshot publishes it), Projects, Outputs,
Plan & WBS, Validation, Proofs, Standards, Procedures, Execution room, Build control, Documents,
Contribute and System architecture**. The V2 product-design study (Organisation, Jobs, Authoring,
Improve, Operations, Tools, Metering and the V1 surfaces) is the operator console's; a signed-out
direct hash is a sign-in gate, and a reviewer can open it explicitly with `?design=1`. The pack
still loads the fixture scripts, but no public page renders them.

**Programme definition** (`programme`) is the MSP layer of SPEC_V2 §8.3: the definition set,
the benefits map and benefit profiles, tranches with end-of-tranche reviews, stakeholder profiles,
and the transition and measured realization of each benefit. Signed in, its five tabs read and
write the programme store — `programmes.list`/`update`, `benefits.list`/`create`/`update`/`delete`/
`link`/`link_list`/`unlink`/`transition_list`/`transition_upsert`, `tranches.list`/`create`/
`update`/`delete`/`review_list`/`review`, `stakeholders.profile_list`/`profile_create`/
`profile_update`/`profile_delete` and `cadences.list`/`create`/`update`/`delete`, every edit
carrying `If-Match`. Signed out, the tabs render the published `msp` snapshot read-only;
`?design=1` keeps the fixture study. The two distinctions hold throughout: a capability is not a
benefit, and a tranche review is a programme decision, not a demo. The narrative study of the
programme architecture and benefits realization is
[`Program_Architecture_and_Benefits_Realization.md`](Program_Architecture_and_Benefits_Realization.md).

**Architecture capability** (`adm`) is the TOGAF ADM layer of SPEC_V2 §8.1: the Preliminary
phase (principles, tailored profile, Architecture Board, maturity and skills), the phase rail A–H
with its typed artefacts and contracts, the artefact repository (catalog, matrix and diagram, with
entries and derivation/realization/reuse links), and the board/compliance register with the six
compliance levels and the waiver discipline. Signed in, the screen reads the live architecture rows
(including `architecture.reviews_list` and `architecture.waivers_list`) and the public snapshot's
`compliance_reviews`/`waivers`; `?design=1` keeps the fixture study. Its controls demonstrate the refusals the model depends on — a phase
cannot close while a mandatory artefact is draft, a review records one compliance level, a waiver
needs an accepting owner and a review date, and Phase H records exactly one change or kata.

**Outputs** is the programme register: every output across all projects with its project, unit,
category, author, state and public URL, filtered by those fields and paged with `next_cursor`.
Signed in it composes, edits with `If-Match`, requests or decides publication, reads the history,
attaches a file, downloads and deletes; signed out it lists the published index only. A project's
workspace adds its tranche, `blocked_by`, measured status and evidence from `data/coverage.json`,
groups its outputs by unit and category, and shows **Expected outputs** — the project's own
checklist from `meta.expected_outputs`: P0's 36 expected outputs (its definition set), or a
delivery project's brief and, for V2, its inception analysis and architecture design. Each row is
absent, present-private or published; the first missing row is marked **next** and carries its
compose template. P0's brief artefact is a computed `project briefs 54/54` coverage row across
54/54 delivery projects; across all 73 live projects, 56/73 live projects have a brief at the
2026-12-15 snapshot (the two missing are `CODING-DRILL` and `WEBSITE-PROSPECTS`). A missing output
is a visible gap; it is not a backend gate. An admin's **Review
requests** panel lists every draft whose author asked for publication
(`documents.list {publish_requested: true}`) and publishes it in place; publication is the same
`documents.publish` action as the register's, and there is no separate approve/deny action.

**The delivery view** renders the work model at four levels from the same published snapshot.
**Portfolio** (`#portfolio`) is the focused L1 dashboard (#2966): **Duration**, **Completion**,
**Portfolio-level issues** and **Action items**, plus a compact provenance header, with exact
denominators and no invented bars. **Programme** (`#portfolio/<programmeId>`, and the **Delivery**
destination at `#delivery`) carries the Gantt and rails: the programme's projects grouped by
their MSP tranche (`project.meta.tranche`) under the tranche rail, the benefit rail (measured vs
unmeasured baseline, never "realised" without a transition) and the SAFe cadence / TOGAF
capability line. In the app, the L2 programme delivery view is live at `/portfolio/:programme_id`
(`apps/web/src/screens/v2.rs::L2ProgrammeView`, #3189) with the same tranche grouping,
observed-actuals/planned timeline and benefit/capability rails; the wider L1–L4 delivery view
(work-package route, architecture artefacts, `work.progress`) is open unit #3141 and is not
merged. **Projects** draws the selected project's board as a kanban at
`#projects/<projectId>`, with the project's own record above it — TOGAF contract and compliance
review, PMP WBS/register/baseline counts when present, and the declared artefacts. A card with
children is a work-package tile, and opening any card (`#projects/<projectId>/wp/<cardId>`) shows
its execution — runs and steps, gate, Definition of Done, spend — followed by its child cards
across their lanes, archived children included as done. A childless card is still a work package:
its execution is the whole answer and the page says there are no child cards. A bar is
**actuals** — first observed card or run activity to completion, or to the snapshot time while in
flight — and a planned window is a dashed track only when `project.meta.plan_start`/`meta.plan_end`
are present; a row with no event says *no dated activity* rather than inventing one. Spend comes
from `measure.inference` (`by_project`, `by_card`): tokens are stored, cost is derived from the
pinned commercial price, and a row with no priced call renders `—*` with its unpriced count —
never `$0`. The public boundary is the tenant portfolio: a programme-bound project is public; a
standalone project is public only when it is `active`/`paused` and carries a board or a card.

**The standards record is generated, not asserted.** The snapshot computes
`msp.benefit_realisation` (baseline → transition → post measurement), `msp.dependencies` (the
declared graph, typed only where the declaration is typed), `msp.tranche_reconciliation`
(declared state vs the authorising review and the projects actually delivering) and
`architecture.phase_progress` (A–H per project with its contract and compliance review). An
artefact that needs a decision nobody made is published as absent, never invented. The L1
scorecard and the L2 rails read those sections plus the `rework` register, whose denominators
come from `governance/conformance.json`, not from the view.

**The MSP, TOGAF, SAFe and PMP artefacts are generated documents.** `seed/output-standard.json`
v7 names, for every artefact, its standard, level, subject kind (programme, project, tranche,
benefit, capability, phase, artifact or card), mandatory flag, SPEC clause and the source each
required section derives from. `scripts/generate-standards.py` resolves every applicable artefact
against the snapshot, its published documents and the gap register, then publishes
`data/standards.json`, one page per artefact under `docs/standards/` and an index. A section with a
named row or document renders that record, its provenance and the catalogue's own explanation of
what the section is for; a section without one is *absent*, with the fixed line naming the record
that would satisfy it. The generator never calls a model: the artefact record is derived, not
drafted.

**Every mandatory artefact is instanced, even when nothing evidences it.** A PMP artefact is
generated for every live project (an archived project is history, not work); every project's
declared A–H phase in `seed/programme.json` produces its own phase page even before a contract
exists (Preliminary is the programme-level capability, not a per-project phase); and every
`architecture_artifact` row is its own typed page (catalog, matrix or diagram)
with its metadata, entries, links and document, rather than one summary page per project. The
result is a larger and more honest record: at the 2026-12-15 snapshot (bundle 923d557ac7) it is
**2,599 artefacts — 2,311 evidenced, 108 partial, 180 absent** — where the earlier generator omitted
the absent ones and a single unfiltered contract made 48 statements of architecture work look
evidenced. Absence is the work queue, not a failure of the page.

**The findings are the rework register.** Each unresolved mandatory artefact is a finding with a
specific Definition of Done — the missing heading, the exact snapshot container or document that
would satisfy it, and the `generate-standards.py --check` command that must stop reporting it. The
audit merges the artefact ledger with the checked-in v1 code ledger and the data-gap rules; a gap
rule that already owns a defect keeps the package (`COVERED_BY`), so one defect never becomes two
cards. `docs/evidence/rework-register.json` is the committed register; a project in a still-planned
tranche is *not yet due* and its package is planning work (P2), while an authorised tranche keeps
the full severity. The four levels link to the artefacts they own, show the missing headings on
partial and absent rows, and the L2 programme page rolls every project's record up worst-first.

**The source pointers are a gate, not a convention.** `generate-standards.py --check` refuses a
catalogue whose declared row source names a snapshot file or JSON pointer that does not resolve, so
a typo fails instead of rendering as a permanent `absent`. A container the current snapshot
projection does not carry yet (compliance reviews, waivers, lessons, demo credits) is marked
`optional` in the source, which is honest and removable when the projection lands; it does not
silence a typo. `check-standards.cjs`, `check-data.cjs` and `scripts/ci/tests/standards_pack.sh`
gate the published record, its page hashes, its package linkage and two-run byte identity.

**The record is committed, not only buildable.** `docs/design/scripts/publish-standards.sh` runs
the same pass-1/pass-2 pipeline against the committed snapshot with no database and installs
`data/standards.json`, `data/standards.js`, one page per artefact under `docs/standards/` and the
register global `data/rework.js`; the canonical register is `data/rework.json`, written only by
the live publish, and `docs/evidence/rework-register.json` is its evidence copy (the same object,
serialised by the audit), with `docs/evidence/standards-findings.json` as its findings ledger.
`--check` compares the committed pack with a fresh build, and `scripts/ci/tests/standards_pack.sh`
validates the committed record, register and findings ledger as a published pack (schema, summary
arithmetic, package linkage) — the record cannot silently disappear from the served site again.
A write is refused when the snapshot derives a different register than the published
one: that means the issue-driven seed has moved past the last live publish, and a record written
there would name packages the published register lacks.

**The rework loop.** `scripts/audit-programme-conformance.py --rework-out` turns the gap register,
the checked-in v1 audit (`docs/evidence/v1-conformance-findings.json`) and the artefact findings
(`docs/evidence/standards-findings.json`) into the register the live publish writes
(`data/rework.json`, evidence copy `docs/evidence/rework-register.json`): one package per
remediation unit, carrying its standard, SPEC clause,
artefact, severity, evidence and Definition of Done. A data gap and an artefact that describe the
same missing record are one package, never two: the generator suppresses the artefact finding when
the gap register already owns the defect. The live publish carries the register into `snapshot.js`
(`conveyor snapshot --conformance`); a pack published from the committed snapshot carries it as
`data/rework.js`, and the public view reads either (`live.rework || CONVEYOR_REWORK`).
`scripts/materialise-rework.py` turns an open package into a
card with `meta.rework_key` on the owning project's board. Materialisation is a separate,
explicit, dry-run-first command with its own writable URL — the publish transaction stays
read-only. A card already applied is never duplicated; a package no longer in the register is
reported cleared, never auto-archived.

**The output standard** is data: `seed/output-standard.json` owns the vocabulary and the
per-project-class due-now and at-closure sets. The frozen `seed/programme.json` carries each
project's `meta.expected_outputs` / `meta.closure_outputs`, and `data/output-standard.js` serves
this console; `documents.compose` and `documents.update` canonicalise the legacy aliases (`brief`,
`analysis`, `architecture`) and refuse anything else with `422 unknown_category`. The project
checklist counts the due-now set and shows the at-closure set separately; the first missing due-now
output is **next**. The **Programme queue** on Portfolio is the programme-level work list — every
project's published vs expected outputs, its closure count and its next output, ordered by tranche.
The public project page shows published counts only; the public queue never counts a private draft.

**The authoring standard** (`seed/output-standard.json` version 7) carries a `templates` map: one
entry per category with its required headings, optional headings, a Markdown skeleton and the
standards metadata the generator reads. The category list is the shared vocabulary: the output
classes' due-now/closure sets use it, and the standards catalogue marks the artefact categories it
generates as `on_demand` so a new artefact category never widens a project's output checklist. The
console seeds the skeleton on compose and shows a live **completeness** panel; **Preview** renders a
saved draft with the same `conveyor_render::markdown` the public page uses. The server blocks the
transition to public — through `documents.publish` or a `documents.compose`/`documents.update` that
sets `publishable: true` — with `409 output_incomplete` naming every missing heading; an unpublish
and an already-published row are never checked, so the outputs that predate the templates stay
public. The admin's review queue can **Return** a requested draft with a note (`documents.return`:
the request clears, `meta.rework` records the note and the missing sections in one UPDATE, and
`document.returned` is the event) or **Open a kata** — a published `decision` on the kata project
carrying `{kata, system_issue, source_document_id, source_project_id, coach_note}` — which returns
the source with a note linking the kata. A returned draft shows the **returned** state in the
register and its project.

The **Projects** destination is the programme workspace: the tenant's projects, a project's board,
plan link and linked issues, its cards with their process binding and the card type's expected
outputs, its text **outputs** (compose, edit, request publish, admin publish, history, attachments)
and the public feedback inbox. Intake binds the card type's READY process (`meta.process_key`), so a
card can **Start run** (`process_runs.start`) and open in the Execution room. **The board is
optional**: a project without one (an archived row, or a row from before the seed's board-ensure)
still opens its header, checklist and outputs; cards, runs and intake need a board and say so.
Signed in, the New/Edit project dialogs take a **delivery class** and a **tranche**; the class is
resolved from `seed/output-standard.json`, and its due-now and at-closure sets are written to
`meta.expected_outputs`/`meta.closure_outputs` through `projects.update`, so a project created here
appears in the programme queue. The class picker is generated from the standard, so #221's added
classes appear without a code change; the seed owns its own 71 rows (M8 registered 2026-12-16 by #2779)
and a later `migrate --seed` restores their class and sets. An admin's publish sets the output's
public bit; the live route serves it immediately. The old homepage mirror at `nonagentic.ai/design` was retired on
2026-11-18: that path 308-redirects to the app-served pack, and the vendored copy is gone.

The **Execution room** at `/execution` (`apps/web/src/screens/execution.rs`) lists the tenant's
runs (`runs.list`), renders one run's steps, tool-call ledger, gates, inputs and run tree
(`runs.get`, `tool_calls.list`) with its executor kind, job binding and release pin, and records a
pending gate decision (`approvals.decide`). **Portfolio** signed in reads the real programme from
the API — projects, linked units, loaded boards and `meta.depends_on` edges — never the design
fixtures.

**Development surfaces and the GitHub channel (T18/T6).** The app routes `/repositories`
(`apps/web/src/screens/repositories.rs`: connect and manage repositories with
`repositories.list`, `repositories.create`, `repositories.link`, `repositories.update`,
`repositories.unlink`, `repositories.delete` and `secrets.list`), `/development`
(`apps/web/src/screens/development.rs`: read and charter a development project with
`development_projects.list`, `development_projects.get`, `development_projects.charter`,
`development_projects.record_step`, `development_projects.review_gate`,
`development_projects.merge_gate`, `development_projects.deploy_gate`,
`development_projects.close`, `development_projects.rollback` and `approvals.decide`) and
`/issues` (`apps/web/src/screens/issues.rs`: the live `/api/issues` registry joined to projects
and development units through `development_projects.list`/`get`, with the committed-file
fallback named stale) are live T18 destinations (#3179); the walk client mirrors them under the portfolio room
(`apps/walk/src/router/routes/development-surfaces.js`). The GitHub channel (#3177) syncs a
registered repository's issue, branch, PR, check-run and merge facts with
`development_projects.sync_github` into the tenant-scoped `github_*_fact` rows and append-only
`github_fact_history` (migration `0236_github_channel.sql`) and reads them back through
`development_projects.github_state`; repository and CI reads are tenant- and repository-scoped
(#3180), and `development_projects.record_step` records each step with its evidence. The typed
`github.*` gateway actions ship in the published `github` toolkit bound to the conveyor tenant's
role agents in `seed/tenant-tool-bindings.json` (`github.token` for the `github` bindings,
`licence.token` for `coding`; #3178).

**Contribute**
is the public entry point: it lists the `status:ready` units from the issue registry, the four-check
claim protocol, the 5/15–30/30+ first-contribution paths, the small-fix path and the credit links.
Issue status is a published snapshot to verify on GitHub, and the page writes nothing.

The **Proofs** page renders the published snapshot's `proofs` section: every recorded certificate
newest first with its theorem, verdict, link grade, trust, subject and specification, and any
named gaps in a separate panel that is never presented as a proof. An absent proofs snapshot
renders an honest empty state; the pure renderer is `docs/design/proofs.js`, driven by
`docs/design/scripts/check-proofs.cjs`.

The **Validation** page is the measured programme: every project's status with its evidence, its
tranche and dependency edges, its units and its gap list; every screen's
live/mixed/proposed/legacy state; and every action the pack invokes. The data is
`data/coverage.json`, which `scripts/build-coverage.py` derives from the slice frontmatter, the
migrations, the compiled action-registry dump and `v2.js` — never a hand-written status.
A project's units are the frozen seed's `meta.issues` plus the open registry issues carrying the
project-key label: the seed is the bootstrap of record and no longer moves (#782 P4), so a unit
created after the freeze attaches by its label rather than by editing the seed.
A V2 slice whose deliverable is behaviour (T18's routes and their specs) is a curated row; it may
claim `built` only with a non-empty `delivered` path list, which `check-coverage.cjs` resolves, so a
bare status flip cannot pass.
`docs/design/scripts/check-coverage.cjs` is the gate, and the `design-pack` CI job runs it with
the nine companion data checkers (`check-data`, `check-proofs`, `check-game`, `check-seo`, `check-delivery`,
`check-standards`, `check-outputs`, `check-docs`, `check-vocabulary`) and `build-docs.py --check`,
plus its twelve Playwright surface checkers (`check-game-surfaces`, `check-console`, `check-v2`,
`check-v2-delivery`, `check-v2-portfolio`, `check-v2-revisions`, `check-v2-progress`,
`check-studio`, `check-learning`, `check-workbench`, `check-architecture`, `check-portfolio`) and
the opt-in live palette probe `check-live-palette`, plus the roadmap truth checker
(`check-roadmap`) — 24 `check-*.cjs` scripts in total.

- **Portfolio & plan:** the computed in-flight set, programme shared configuration, typed
  project-dependency edges, the WSJF backlog, PI cadence, capacity and per-project metering; the
  Plan **WBS**, **Baseline vs forecast**, **Registers** and **Cadence** tabs read and write the
  project's store rows signed in (`wbs.*`, `baselines.list`/`take`, `registers.*` and
  `project_dependencies.*`), and render the published `msp` snapshot read-only signed out. The
  earlier WSJF, capacity, metering and change-control fixtures stay the study.
- **Organisation & jobs:** industry → ordered departments → jobs, the full job anatomy, immutable
  releases, tenant-scoped bindings and the stale-binding refusal; the authority matrix, approval
  policies, the rule → laya → generation → human decision ladder, tenant refinements and laya config.
- **Procedures & authoring:** capability → procedure → step, SOP intake (single/batch), RDF/OWL and
  BPMN/Visio/draw.io conversion, the PDDL action space, the knowledge-pack pairing and publish;
  chat/document intake drafts every tenant asset behind a review gate.
- **Tools:** toolkit versions, bindings and effect ceilings, the `tool_call` ledger, probes, BYO
  OpenAPI/MCP tools, governed tool authoring, the direct MinIO storage adapter and credential
  profiles. The seed catalogue (`seed/toolkits/`) carries 16 published and 2 draft toolkits
  (`research`, the research capability toolkit of 13 tools from #3423, and `youtube`) — `jeveration` was published on 2026-12-24 by #3572, alongside the published
  `github` gateway toolkit (37
  `github.*` tools, published v1 by #3178) and the tenant `github`/`coding` bindings in
  `seed/tenant-tool-bindings.json` — reconciled by `docs/evidence/t14/toolkit-catalogue.json` and
  its content-verified receipts (#3187). V1's coding catalogue (367 API operations) remains as a
  banner-labelled reference.
- **Improve & operations:** coach triage with the closed sets, kata six Gets, lessons with
  independent evidence and human adoption; incidents, on-call, runbooks, dry-run + dual-control
  writes, postmortems and the andon cord.
- **Measure:** the retained S17–S21 evals, benchmarks, hillclimb and prompt audit, plus metering
  roll-ups and drill-down from tenant to tool call with billing reconciliation.
- **Knowledge & memory workbench:** effective job-release configuration over industry → ordered
  departments → job (with `department_conflict` resolution and dependents), the seven-state source
  transformation with source/passage inspection and retrieval tests, the memory record lifecycle
  (Current/History/Derivation, successor/exclude/digest actions), the review & release queue, the
  explain-context manifest and per-object evaluation with memory-policy comparison.
- **System architecture:** ArchiMate 3.2 high-level views (organisation and work, platform and
  integrations, deployment) and pre-rendered Mermaid low-level design (component context, run and
  broker sequences, run state, decision ladder, three ER diagrams, knowledge pipeline, memory
  lifecycle, improvement loop and slice DAG), plus a UI map for every sidebar destination. The
  Mermaid sources live in `architecture/diagrams/`; the light and dark SVGs are committed, local
  and pre-rendered — the page has no runtime Mermaid dependency.
- **Documents:** every tracked design/spec/plan/evidence document is rendered from Markdown to a
  standalone HTML page under `docs/` and listed by the Documents destination.
- **Retained V1 surfaces:** programme control, boards, execution, decisions, requirements,
  principles, ArchiMate/UML, assurance, baselines, TOC (optional reasoning study), knowledge design,
  eight memory levels, and the tenant-administration screens documented in `STUDIO-SPEC.md`. The
  **Projects** destination is the live/snapshot programme workspace, not the retired V1 fixture.

Without a snapshot, every service result is an offline fixture. With `data/snapshot.js`, the
platform's public rows replace those fixtures on the pages that have a live source;
`docs/design/scripts/check-data.cjs` verifies the manifest hashes, the secret-metadata-only rule
and the email/token redaction. See [STUDIO-SPEC.md](STUDIO-SPEC.md) for sources,
boundaries and verification.

The **Organisation & Jobs** pages are the first destination whose mock data became the real seed:
`seed/organisation.json` (transcribed from this pack's `v2.js` fixtures and SPEC_V2 §4.6) is an
image input, compiled by `migrate --seed` into industries, the five ordered software departments
and the catalogue positions, with one immutable release per described job. A publish never rewrites
a seed: a seed change is a repository PR, a new image and a `migrate --seed` run.

The pack is served at **https://conveyor.nonagentic.ai/design/** by the app image;
**https://nonagentic.ai/design/** 308-redirects there (the homepage repository's vendored copy was
retired on 2026-11-18). Opening `studio.html` directly is still the offline entry point. The
image's `/design` route also carries the generated documents (`docs/`) and the data directory (the
placeholder snapshot and the public issue registry) beside the runtime files, so the console's
Documents destination and data links resolve. `node
docs/design/scripts/check-console.cjs` is the console gate: a signed-out pack makes zero API
requests, a signed-in one sends the actions it renders, and the 401/412 paths are rendered.

## Programme truth ledger (`programme-truth.js`)

`docs/design/programme-truth.js` (`window.CONVEYOR_PROGRAMME_TRUTH`, schema `programme-truth/v1`)
is a static projection of the 2026-12-25 evidence-audit ledger (`final-ledger.json`, not in this
repository) over the live design snapshot: `snapshot_git_sha`
`9881ea20ab0057c52ea82ca6874d13d18b2c3a61`, 83 projects, 54 work packages. The studio's
"Programme truth — what is done and what is still todo" panel (`v2.js`) renders it and shows
`audit ledger HISTORICAL — snapshot mismatch` whenever `snapshot_git_sha` differs from the live
snapshot's `git_sha`. There is no in-repo generator for this file.

To refresh it:

1. Re-run the evidence audit against the current live snapshot (`scripts/snapshot-live.sh` / the
   deployed `conveyor snapshot`) to produce a new `final-ledger.json`.
2. Project that ledger to `docs/design/programme-truth.js` with `schema: programme-truth/v1` and
   `snapshot_git_sha` equal to the live snapshot's `git_sha`.
3. The design pack itself (the live snapshot the studio reads from `docs/design/data/`) is a
   build output: `docs/design/scripts/publish-data.sh --data-only` writes the bundle, it is pushed
   to `refs/heads/design-pack-data`, and `.github/workflows/design-pack-publish.yml` installs it,
   rebuilds the source-derived half and force-updates `refs/heads/design-pack-live`.

## Lifecycle words

A unit of work moves through four reader-facing states. The wire values on the record stay
`OPEN`/`CLOSED`; the pack and the app render the lifecycle word, and no unit or project render
says `Closed`.

**Open → Claimed → In review → Completed**

| State | What it means | The exit |
|---|---|---|
| Open | the unit is in the queue and unclaimed | a pushed `issue/<n>-*` branch claims it → Claimed |
| Claimed | a session owns the branch | the PR opens when the acceptance command is green → In review |
| In review | the PR is open and CI runs | merged → Completed; closed without a merge → Not planned |
| Completed | delivered | — |

The two exits are **Completed** (the PR merged) and **Not planned** (the issue closed without a
merge). A closed issue with no PR data reads Completed: absence of PR data is not evidence of
abandonment. Incident rows keep `Closed`/`Resolved` (an incident is not a unit of work), and an
ADM phase reads `Complete`.

`docs/design/scripts/check-vocabulary.cjs` refuses a unit or project render that maps a closed
state to the literal `Closed`; it runs in the `design-pack` job.

## Documents

`scripts/build-docs.py` renders every `docs/**/*.md` and the root `README.md` to
`docs/<repo path>.html` (for example `docs/SPEC_V2.html`, `docs/plans/00-INDEX.html`) and writes
the index to `docs/documents.json` + `docs/documents.js`. The pages are standalone — local fonts,
local stylesheet, no fetch — so they work from `file://` and from the published site.

- Links between documents resolve to their generated `.html` page; links to any other tracked file
  resolve to the GitHub `main` URL, so a reader never lands on a 404.
- Regenerate with `python3 docs/design/scripts/build-docs.py` (requires pandoc) and commit the
  output. `node docs/design/scripts/check-docs.cjs` is the gate; it needs no pandoc.
- The Documents destination in `studio.html` reads `docs/documents.js`. Without that file (a clean
  checkout before generation) the destination says so instead of rendering a broken list.

**Platform outputs** are the second document source: a publishable text output is served live at
`/design/docs/output-<id>.html` and indexed by `/design/docs/outputs.js`, both read from Postgres
for the public tenant. The committed `data/outputs.js` placeholder is only the clean-checkout
fallback; the live route shadows it. `conveyor snapshot --outputs-dir` writes the same bytes for
an offline pack, and a parity test holds the two to one renderer. A body is rendered with raw HTML
neutralised, so the public page has no executable markup from an author.

**Standards artefacts** are the third generated document source: `scripts/generate-standards.py
--html-out docs/standards` writes one page per MSP/TOGAF/SAFe/PMP artefact plus an index, each
carrying its status, resolved sources, gate state and the package that must close. The publish
runs them in pass 2, after the strict conformance gate, so a failed publish never writes a
standards page; `check-standards.cjs` and `check-data.cjs` gate the published record.

## Feedback

The public surface is GitHub, not a service. Every public programme page renders **Feedback &
discussion** (the repository's Discussions) and **Report this screen** (a prefilled issue with the
`feedback` label, carrying the page, snapshot, git SHA and URL) in its live data panel; the
snapshot's `feedback_url` carries the repository target. The panel names only the files the public
window serves — `data/snapshot.js`, `docs/outputs.js` and `docs/documents.json` — never the old
404 data files. A standalone output page carries a **Discuss this output** link. The links are
anchors: the public page makes no GitHub call and no `/api/` request. The issue template is
`.github/ISSUE_TEMPLATE/feedback.yml`.

The console lists the `feedback`-labelled issues on the Projects destination and can **intake** one
into a project's intake lane (`cards.create` carrying `meta.issue`); the issue stays the GitHub
unit and is not modified.

## Media narration runbook

The speech voice catalogue and its language selection, including the Dutch Piper voice used by
the OpenPlanner demo-film narration, are documented in
[voice-catalogue.md](../runbooks/voice-catalogue.md). The catalogue's `nl-NL` entry is the
selection the deck and film narration consumers use. The demo-film production chain and the
runtime budgets its animated slides and render need are tracked in
[the demo-film plan](../plans/demo-film/PLAN.md).

## Retired studies

The earlier v1 studies are preserved under [`legacy/`](legacy/) and are **not** published by
this pack or linked from the site; the SPEC_V2 studio above replaces them.
