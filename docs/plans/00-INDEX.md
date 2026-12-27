# 00 — INDEX · `conveyor` implementation plans

**Read order for a new session:** this file → `03-DELIVERY.md` → `01-CONTRACT.md` → the slice you are
building → its source-map anchor. Do not read every plan.

**Historical build orders.** The `S##` plans record how the V1 slices were gated. `rbuild` lines in
them are historical (CONTRACT §16, owner 2026-11-20); they are not a route to run now. The current
route is the GitHub-hosted `preflight.yml` for the compile/lint verdict and
`~/.claude/scripts/cargo-guard.py` on m4 for interactive feedback — never a local gate.

**Work is claimed by a GitHub issue, not by a branch or a conversation.** The slice status table below is
*inventory* — what has been built. The *queue* is the open issues: `gh issue list --label unit --state open`.
Run the `issue-pickup` skill before creating any branch. From 2026-12-27 (owner direction 2026-12-27,
ADR 0043 `docs/decisions/0043-work-package-pr-lineage.md`) new work is a work package = one PR: anchor
issue `work-package` + `wp:<uuid>`, branch `wp/<project-key>-<wp8>-<slug>`, tasks as commits or nested
issues; in-flight pre-2026-12-27 lanes keep the legacy one issue = one branch = exactly one PR rule.
A slice plan's remaining work is **one issue/work package** (owner rule 2026-11-11), unless an explicit
≤5 split is written down. `03-DELIVERY.md` is the authority.

**Queue status 2026-11-17.** The V1 `S##` plans, the V2 `T0–T17` slices and the three
cross-cutting projects are registered. The V2 units are #34 (T0) and #72–#88 (T1–T17);
`seed/programme.json` is the frozen mapping of record — a change is a reviewable data PR.
Measured 2026-11-17: T0, T1 (`e3d7c4e`) and T2 (`39363ba`) are merged; **#74 (T3) is claimed** and
#76 (T13) is the other ready unit; #74 is the T-chain's remaining construction blocker and it
unblocks T9 (#81), T10 (#82), T11 (#84) and T12 (#88). (Corrected 2026-12-16: this snapshot is
historical. P0 closed 2026-11-20 with 36 of 36 expected outputs published — the P0 class carries 36
categories and all 36 have published P0 outputs in the 2026-12-15 snapshot; `tranche-review` was
recorded via #503 (closed 2026-11-20); T0–T3 are closed; the gate units #302 (the closure gate) and
#303 (the benefit/tranche retirement path) are closed. The live record carries 71 seed projects,
73 published snapshot projects and 17 tranches — see
[`docs/plans/PROGRAMME-PROGRESS.md`](PROGRAMME-PROGRESS.md) and
`docs/plans/P0-programme-definition.md`.) `docs/design/data/coverage.json` is the measured status and tranche of every
project — the slice frontmatter, the migrations, the compiled action registry and `v2.js` are the
evidence, and `docs/design/scripts/check-coverage.cjs` is the gate. ADR 0005 still fixes the
absorption order — absorption first (#44 → #45 → #46), the product spine behind it.

**T18 added 2026-11-22.** The real V2 UI is its own slice (`docs/SPEC_V2.md` §12 T18;
`docs/plans/T18-real-v2-ui.md`): the app (`apps/web`) is the UI, the design pack is the public site
and the reference, and the V2 coverage instrument measures the app's routes and specs instead of the
mock. The kickoff unit is **#559** (this plan, the artefact documents and the programme
registration); it creates the five sequenced delivery units **#562–#566**. Tranche 4 authorises
construction on the spine (T0/T1/T2/T3); each destination's live acceptance waits on its owning
slice, and the project closes after T12.

**T19 added 2026-11-23, closed 2026-11-24.** Decision forums (meetings) are their own slice
(`docs/SPEC_V2.md` §12 T19; `docs/plans/T19-decision-forums.md`): a meeting is a card over
approvals with typed positions, quorum and the three decision rules, and the owner can decide
live or asynchronously. **#605** authored the plan and the MSP/TOGAF/SAFe artefact set; **#606**
implemented it (merged `3880d28a`); **#650** recorded the live gate on the deployed engine — the
human seat deciding one item in the web room and one over MCP, both `via='meeting'` — closed the
meeting on its published minutes, and published T19, its board and benefit B7 into the programme
snapshot. The gate found and closed two deployment defects in the MCP surface (allowed hosts and
session affinity). `docs/plans/T19/closure-review.md` is the decision; the `meeting_type`
authoring route and the T9/T10 binding are the T19F follow-on (below). T19 is independent of T18
(the UI lane); it consumes T1/T2/T3 and the built T9/T10 seams. The meeting ruling is D66 because
D64–D65 are the real-UI rulings.

**GEMBA-WALK added 2026-11-26, accepted 2026-11-26.** The owner has directed that a separate,
game-style client may become the primary UI. `docs/plans/GEMBA-WALK.md` is its project plan and
`docs/design/GEMBA-WALK-SPEC.md` its architecture; ADR 0021 — accepted as a delegated rule decision
— authorises a candidate client with full read/write parity through the existing
registry; ADR 0024 and D68 (2026-11-27, CR-WALK-001) move it to `https://game.nonagentic.ai/` at the
root with its own public client `conveyor-game`; §10.5.11 + D67/D68 record the boundary. It is **not** a §12 `T##` slice. Its
MSP/TOGAF/SAFe inception set is [`inception/GEMBA-WALK/`](inception/GEMBA-WALK/README.md);
programme registration and the live publication are the inception unit (#792), and the build issues
G0/S1–S4 are created after that publication gate. `apps/web` stays normative until the measured P6
parity gate.

**The walk's world layer, added 2026-11-27.** `docs/design/GEMBA-WALK-ECS.md` is the architecture of
the simulation: `bevy_ecs 0.20.1` in `crates/walk-world`, compiled to wasm, behind the `WorldView`
port. ADR 0022 accepts it as a delegated rule decision; the renderer is canvas-2D (ADR 0023),
measured against WebGL2 in the P0 spike; the record is
`docs/evidence/walk-spike.md`. The unit is #806; the four affected typed artefact rows move to v2.

**T19F added 2026-11-24, built 2026-11-25.** Decision-forum governance is the follow-on T19's
closure review named (`docs/SPEC_V2.md` §12 T19F; `docs/plans/T19F-meeting-bindings.md`): a policy
change is a reviewed authoring asset that publishes the next immutable `meeting_type` version, a
board subject decision can be taken in a sitting with per-seat `via='meeting'` decisions, and a
cadence row materialises exactly one meeting. **#682** carried the plan and the MSP/TOGAF/SAFe
artefact set (PR #686), **#683** the implementation (PR #700), **#684** the deployment-gated live
proof (PR #711); **#722** recorded the human review and took the live gate to 12/12. The project is
**closed** at tranche 6 in the live record (2026-12-15 snapshot status `closed`; seed
`measured_status=built`), after the closure review; the strict conformance remediation remains its
follow-on unit.

**BDD-WORK-PACKAGE added 2026-11-28.** The delivery-item standard is `docs/SPEC_V2.md` §5.8
(D69) and its implementation plan is [`07-BDD-DELIVERY.md`](07-BDD-DELIVERY.md): one BDD user
story, Gherkin acceptance criteria with a `@verify` per scenario, an INVEST Definition of Ready
and an acceptance-criteria-based Definition of Done, at the work package and below. The standard
v4 catalogue and the unit contract landed in #920/#923; #928/#929 added the evidence ratchet;
#933 carries the spec section, the plan and the four delivery units (the contract and skills, the
app `work_package_spec`, the app screens, the public per-unit readiness). It is a cross-cutting
plan under `SPEC-V2`, not a §12 `T##` slice.

**T20 added and approved 2026-11-30.** Org charts, the chain of command and RACI are their own slice
(`docs/SPEC_V2.md` §12 T20; `docs/plans/T20-org-charts-and-chain-of-command.md`): one `position`
graph in two chains (the permanent line, tenant → department → job, and the temporary change chain,
portfolio → programme → project → work package), the four org charts as projections of that one
graph, a RACI assignment over capability/department/programme/project/work package with exactly one
accountable seat, an authority resolver that lets a seat lower the meta-role default but never raise
it, a time-boxed delegation, a computed escalation, and recorded collaboration whose notes never
move a card. **#1070** carries the spec amendment (§4.7, §4.2, §6.6, §6.7, §10.3–10.5, §15.1
D70–D76) and the plan; U1–U6 are created after it lands. D70–D76 are **approved (owner,
2026-11-30)**, recorded from the owner's instruction delegating the approval of this lane to the
session. The project is `active` at tranche 10 by the coverage graph; `seed/programme.json`
carries the row, so the spec and the programme record move together.

**The capability envelope registered 2026-12-13 (issue #2450).** SPEC_V2 §0 and D80–D86 state
the whole envelope — the outcome chain, the three interaction surfaces, the product applications,
the content/web scope, configuration evaluation and the CMMI-5 loop. This registration makes the
record match it: M1 is recorded delivered (closed) and M2 is recorded paused in tranche 14 by
ADR 0037 (2026-12-15, not closed; its design was published via #2104), M3–M7 join the merqi track, W1 (web presence)
and C1 (measurement and improvement) join as their own slices, A1 records the delivered agent layer,
and the in-flight `BLOG-PROGRAMME` and `ASSET` registers become project rows. The `T15` content
units are relabelled to M5A–M5C so the tool-authoring project is not credited with content work.
The programme-level target architecture is [`architecture/programme-architecture.md`](architecture/programme-architecture.md)
and each new or updated project's scope and intermediate deliverables are in
[`CAPABILITY-PROGRAMME-DOSSIER.md`](CAPABILITY-PROGRAMME-DOSSIER.md). The owner's private development
fleet is recorded as a reference input — its delivery machinery and its blog-authoring pipeline, by
role and with the no-runtime-dependency boundary — in
[`reuse/fleet-reference-inputs.md`](reuse/fleet-reference-inputs.md).

**Research capability added 2026-12-22 (long-lift lane).** The AHTAPol/legal research platform is
re-architected as one field-neutral research capability inside conveyor — primitives (protocol,
corpus, source, evidence location, observation, claim, analysis run, output, profile), a research
organisation (industry → departments → jobs → positions/RACI), profiles for healthcare, legal,
business and CS, and tools that reuse discovery, webscraper, scientific stats/formal, strata,
lean4, inference and documents. Design: [`research-capability/README.md`](research-capability/README.md);
plan: [`research-capability/PLAN.md`](research-capability/PLAN.md); next session:
[`research-capability/NEXT-SESSION.md`](research-capability/NEXT-SESSION.md). The work runs on the
long-lived lane `lane/research-capability` (worktree `.worktrees/research-capability`) and is
tracked by #3423; it is not a §12 `T##` slice.

## Programme `conveyor-buildout`

The whole SPEC_V2 buildout is **one programme**. Every current plan is a **project** in it and the
registered GitHub issues are its units. `seed/programme.json` is the frozen mapping of record,
reviewed and changed by data PR; the live rows are the record after install:

- `S00`–`S21` — the V1 slice plans in `slices/` (including the `S06a`–`S06d` variants);
- `T0`–`T19` — the SPEC_V2 slices (`docs/SPEC_V2.md` §12); the `T9` row's implementation plan is
  `docs/plans/T9-architecture-capability.md` (the ADM capability, the artefact standard and the
  phase/contract gates); the `T18` row's is `docs/plans/T18-real-v2-ui.md` (the real UI, its five
  units and the delivery view); the `T19` row's is `docs/plans/T19-decision-forums.md` (the
  meeting forum, its D1–D8 parts and the programme artefact set); `T19F` is the follow-on slice
  for forum governance (`docs/plans/T19F-meeting-bindings.md`);
- `P0` — the programme definition (`docs/plans/P0-programme-definition.md`), the first project
  and the gate T1–T19 depend on (issues #120–#122);
- `SPEC-V2`, `DESIGN-PUBLISH`, `PLATFORM`, `GEMBA-WALK` — the cross-cutting units.
- `PLATFORM` — conformance as rows: `docs/plans/conformance-rows.md` (#783) is a **design note, not
  a slice plan**. It inventories the 5,450 lines of `scripts/audit-programme-conformance.py`,
  `scripts/generate-standards.py` and `scripts/governance-chain.py`, names one owner per invariant
  and stages the replacement (a `conformance`/`standards`/`rework` snapshot section plus
  `snapshot --strict`, then the deletions). Its stages were delivered: #783 closed 2026-11-27, the
  implementation merged as #881, and the rework closed as #1331 on 2026-12-03.
- M0 — Programme registration for the merqi consolidation increment (`docs/plans/merqi/`, issue
  #1513): the definition set, the decision register (D1–D10; D1/D3 amended in part, D2 amended in
  part by D8), the reuse and dependency map, the as-is evidence register, the project briefs
  (M1–M4, M5A–M5C, M6–M7), the owner-vision coverage map, the autonomy-governance coverage note and
  the session playbook that starts them. The four source repositories are read-only inputs; conveyor
  takes no runtime dependency, and the old applications stay untouched. The delivery projects are
  now registered rows (2026-12-13, #2450): M1 is delivered (closed), M2 is paused in tranche 14 by
  ADR 0037 (2026-12-15) with its design published via #2104, M3–M7 are planned with their
  first units in the queue, and the gate's "no non-built project without an open unit" rule holds.
- M2 — Full capability design: the content workspace and fabric orchestration
  (`docs/plans/merqi/M2/architecture-design.md`, issue #2104): the capability map over the 183 M1
  rows, the procedure/process/knowledge conversion, the orchestration mapping (no second
  scheduler), the BYO connection model, the client-surface map and a live delivery contract; the
  single design for M5A–M5C (D6). Tranche 14.
- M5T — Content tool estate — content analysis and creation (`docs/plans/merqi/M5T/tool-estate-spec.md`,
  issue #1725): D10's delivery project. The per-tenant service endpoint registry, the production and
  analysis tools, and the platform exposure and conveyor-tenant licences, run as a full SAFe project
  with the `merqi-proposed` artefact set. Registered now (tranche 15) because D10 authorises its
  definition/SAFe unit; M3, M4 and M5A–M5C now carry open units in the queue
  (M2 paused 2026-12-15 via ADR 0037 after #2104 published its design).
- M5V — Video editing studio — the multi-track NLE (`docs/plans/merqi/M5V/video-editor-design.md`,
  issue #1749): D11's delivery project. The multi-track NLE in the conveyor web app — the timeline
  document, media bin, preview, typed AI proposals a human accepts, partial re-render and
  collaboration — on the existing media executor and tenant-resolved services from the M5T
  service registry. Registered now; `merqi-proposed` until closure.
- M1 — As-is audit of the merqi applications (`docs/plans/merqi/M1/`, issue #2079, closed):
  the measured inventory, dispositions, drops, duplication map and benefit baselines. Recorded as
  delivered in the 2026-12-13 registration; tranche 14.
- M3 — Sales capability (`docs/plans/merqi/M0/briefs/M3-sales-capability.md`, tranche 15): a lead
  is a typed card with linked contact/company cards and sales procedures run as conveyor work.
- M4 — Marketing capability (`docs/plans/merqi/M0/briefs/M4-marketing-capability.md`, tranche 15):
  pull-based campaigns as MSP programmes, content through M5A, measurement through M5B.
- M5A/M5B/M5C — Content creation, content analysis and website review/redesign
  (`docs/plans/merqi/M0/briefs/M5A-*.md`, `M5B-*.md`, `M5C-*.md`, tranche 15): the content
  workspaces whose units are already open. M5C's "nothing is deployed" boundary is amended by
  D82: content publication belongs to W1.
- M6 — Growth and Twenty (`docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`, tranche 15,
  paused): reopens only on a measured M1 case (D4).
- M7 — w2v cutover and decommission (`docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`,
  tranche 16): retires the old applications and the remaining w2v services.
- W1 — Web presence (`docs/plans/web-presence.md`, tranche 14): product-application website
  content — page spec, authoring, review and publication into the shared website harness; the
  conveyor owns neither the harness nor hosting (D82).
- C1 — Measurement and improvement, the CMMI-5 loop
  (`docs/plans/maturity/C1-measurement-and-improvement.md`, tranche 15): process-performance
  baselines, causal analysis, configuration evaluation and the adoption decision (D85–D86).
- C2 — Data governance and management, the data maturity roadmap
  (`docs/plans/maturity/C2-data-governance-and-management.md`, tranche 15; D87, registered
  #2787): metadata management, data governance, data lineage and master data management, with the
  measured review `docs/plans/architecture/data-architecture-review.md` and the roadmap
  `docs/plans/architecture/data-maturity-roadmap.md`; units #2781–#2784.
- Data architecture review and data maturity roadmap
  ([`architecture/data-architecture-review.md`](architecture/data-architecture-review.md),
  [`architecture/data-maturity-roadmap.md`](architecture/data-maturity-roadmap.md), tranche 15):
  the measured full-scope data landscape (record DB, external stores, `strata`, MinIO, served
  record, execution references), the `DA-R01`–`DA-R10` findings and the four data-management
  horizons (metadata H0, governance and lineage H1, master data H2, measured loop H3). Unit #2778
  delivers the documents and diagrams; the four implementation units are filed from the roadmap.
- A1 — Agent layer capability record (`docs/plans/inception/agent-layer/`, issue #1921, closed):
  the delivered role prompts, first tool grant and wiring report; the agent platform itself stays a
  separate MCP consumer (D81, D59).
- BLOG-PROGRAMME (`docs/plans/blog/00-INDEX.md`, tranche 15): the blog production seam, registered
  from the in-flight `blog` units.
- ASSET (`docs/plans/asset-authoring-synthesis.md`, tranche 15): the asset-authoring register,
  registered from the in-flight `asset-authoring` units.
- CONTENT — Content production (`docs/plans/content-production.md`, tranche 15): the shared
  channel-neutral content core; inception set in `docs/plans/inception/CONTENT/`, issue map
  `docs/plans/content-production/issue-map.md` and model-backed register
  `docs/architecture/content/`. Channel specifics remain on W1, BLOG-PROGRAMME, M5A/M5T/M5V, M4
  and M8; registered by WP1 (#2941).

Each project carries `meta.plan`, `meta.track` and `meta.issues`; each slice plan carries a
one-line `Programme project:` header. Each delivery unit's issue carries the same context in four
fields — `Tranche`, `Brief`, `ADM phase/plateau` and `Benefits` — defined in `03-DELIVERY.md` §
"Issue content contract", so a tranche review can read the buildout's issue ledger directly.
`migrate --seed` installs the programme and its projects idempotently
(`crates/store/src/seed_programme.rs`), and `conveyor snapshot` publishes the same rows to the
public design site.

**Status 2026-11-07 (historical snapshot):** plan set complete then — 19 slice plans at that date, the binding data architecture, the contract and five
source maps. `docs/SPEC.md` is the approved spec; `01-CONTRACT.md` is the cross-slice rulebook and outranks
every slice plan.

**S09 Part A (2026-11-08, built):** documents and secrets over the object store — migration `0013`
(`document`, `secret`, `repository`, `project_repository`, all ENABLE+FORCE RLS), the `document.purge` job, the
byte route `GET /api/documents/{id}/content`, and **11 actions** (`documents.create/get/list/download/update/delete`,
`secrets.create/rotate/get/list/delete`) with **4 new scopes**. Counts move **153 → 164 actions**, **169 → 181
served-spec ops**, **50 → 54 tables**, migrations through **`0013`**; `cargo test --workspace` **448 passed /
0 failed**. Three defects were found by running it, not by reading it: axum's 2 MiB default body limit refused a
legal 10 MiB upload before the action's cap (fixed with a 16 MiB transport envelope), `document.purge` deleted the
object *before* checking the tombstone (a live document could lose its bytes; the guard and its test are in
`apps/server/tests/documents_purge.rs`), and `documents/mod.rs` + `documents/documents.rs` trips
`clippy::module_inception` (the module is `documents/actions.rs`).
✅ **The S3 wire is PROVEN (2026-11-08)** — this line used to read "UNVERIFIED locally": the suite still runs
the same `object_store` trait against its in-memory backend (`CONVEYOR_S3_BACKEND=memory`) for speed, but the
socket leg was measured against a real S3 server. `minio/minio` is gone from Docker Hub and `quay.io` answers
401 to an anonymous pull, so `scripts/prove-s3.sh` starts **RustFS** on `127.0.0.1:9000`, creates the bucket
with `mc`, and runs `cargo test -p conveyor-actions --test s3_wire -- --ignored`. Endpoint, **path-style
addressing and SigV4** all crossed a socket: put → head → get → overwrite → delete → head-false.
⚠️ It is NOT in the every-run gate: the server is a container and the check is a one-off proof, re-runnable
with that one command.
**S09 Part B (2026-11-08, built):** `repositories.*` (6 over the tables `0013` created), `documents.report`
(8 live counts over event/card/run/approval/delivery — no rollup stored), and **8 external actions** declared as
hand-written `ActionSpec`s with `HandlerRef::External` (`workers.list`, `providers.list`, `graphs.list`,
`artifacts.list`, `billing.summary`, `coding_jobs.create|get`, `retrieval.query`). **2 new scopes**
(`integrations:read|write`). Totals now **54 tables · 179 actions (167 internal + 12 external) · 50 scopes ·
196 served-spec ops**, `cargo test --workspace` **452 passed / 0 failed**.
**S09 Lane A (2026-11-08, built — S09 is now 27/27):** `documents.ingest`, the sealing of the webhook signing
secret, and the S3-wire proof above. Totals **54 tables · 180 actions (168 internal + 12 external) · 197
served-spec ops · migrations through `0014`**.
**S11 step 4 (2026-11-08, built):** the six `procedures.*` actions (`create|get|list|update|publish|retire`)
over S11 steps 1-3's `procedure`/`procedure_step`/`run_step`, and `procedures:read|write`. Totals now **57
tables** (58 in `public` on 2026-11-08 less the `_sqlx_migrations` ledger) · **186 actions (174 internal + 12
external)** · **52 scopes** · **203 served-spec ops · migrations through `0017`**.
**S11 step 7 (2026-11-09, built):** `procedure_runs.start` — a published version starts a run on a card,
composing S06's `runs.create`/`runs.start` rather than a second state machine: card-type match, version
check, run row with `procedure_id` + `inputs`, one `queued` `run_step` per step, `queued→running`, and ONE
`procedure.step` job (position 1, attempt 1, dedupe `<run>:1:1`). `NewRun` gained `procedure_id`/`inputs`;
`enqueue_procedure_step_tx` is the run-coupled job insert. Totals now **187 actions (175 internal + 12)** ·
**204 served-spec ops** (52 scopes and 57 tables unchanged). ⚠️ The `procedure.step` handler is step 8's —
until it lands the job sits `pending`, and a dead one has no reaper yet (`reap_dead_runs_tx` only matches
`run.execute`), so step 8 must extend reaping or a card's live-run slot is held forever.
**S11 step 8 (2026-11-09, built):** the `procedure.step` executor (`crates/actions/src/procedure/step.rs`)
and its worker arm: claim (`queued→running`, the resolved input persisted on the same row) → template resolve
against `card.*` / `run.inputs.*` / earlier `steps.<n>.output` → `invoke` as an internal `service` principal →
record + `run_step.changed` + chain/retry/fail in ONE transaction. One job per step; the record and the next
position's job (or the retry's new attempt) commit together. A replay uses the STORED input, never a fresh
resolution. `procedures.publish` now refuses (403 `procedure.action_forbidden`) a step whose action the
publisher's role cannot invoke (`cards:write` is admin-only, `procedures:write` is member, and the executor
runs as admin). `run.reap` gained `reap_dead_procedure_runs_tx`: a dead `procedure.step` job fails the run
`crashed`, fails the driven step, skips the rest and frees `uq_run_live`. A gated step fails closed through the
applying gate built at step 9 (the old placeholder refusal is gone). **CONTRACT-CHANGE REQUEST 4:** the event is `run_step.changed`
— `run.step_changed` has two dots, which CONTRACT §7 and `outbox::valid_event_type` refuse, so every emit
would have rolled its transaction back. Counts unchanged: **57 tables · 187 actions · 52 scopes · 204 ops**.
**S11 step 9 (2026-11-09, built):** gates, cancel, and the D22 start seam. A gated step parks BEFORE it is
claimed: `gate_kind` opens an S06 `approval` (`kind='procedure'`, `gate=gate_kind`,
`meta={position,attempt,procedure_step_id}`, quorum from the catalogue gate's `dual_control`, `expires_at`
from its `meta`) and the run goes `waiting_approval`; the step stays `queued`, so a duplicate job is a no-op.
`resolve_gate` (called by `approvals.decide` and the `approval.expire` worker) is the only wake path:
`approved` re-enqueues the same `(position,attempt)` as its own job (a `:gate` dedupe suffix, so an
approval landing while the park job is still `running` cannot collapse the resume into a stall); `rejected|expired` applies `on_error`
through the ordinary chain (`fail`/`continue`/`retry`, the retry re-gating a new attempt). Cancel is S06's
`runs.cancel`, now also skipping the run's queued `run_step` rows and emitting `run_step.changed` for each;
`record_and_chain` refuses to chain once its run is no longer `running`. **D22 seam:** migration
`0021_s11_run_capability` adds forward-reference `run.capability_id`/`run.capability_agent_id` (no FK; S15's
`0020` adds the targets), and `procedure_runs.start` calls `resolve_start_context` + `ensure_start_ready`
before anything is written — today `Unresolved`, with S15 filling the `Resolved` arm. Dropped from S11's
declared actions: `procedure_runs.complete_step` and `procedure_runs.cancel`. Counts unchanged from S10:
**57 tables · 189 actions · 52 scopes · 210 served-spec ops · migrations through `0023`**.
**S11 close-out + `kata_executor` + S06c (2026-11-09, built):** `kata_executor` is a real fifth membership
role (migration `0022_s11_kata_executor_role`, CCR 5): a synthetic tenant-admin, `admin`-equivalent in
`Scope::granted_to`, held only by a MACHINE principal (`members.set_role` refuses a human), and the role the
procedure step executor runs as. `AGENT_TOOLS` grows to **22**: `projects.execute` (S06c), the six
`procedures.*`/`procedure_runs.start` install surface, and `runs.cancel`/`runs.finish` — the agent platform runs
project work and installs the improvements it designs; the allowlist remains the authorization. **S06c is BUILT**
(MCP tasks, SEP-2663): `ActionSpec.task_capable` + the derive `task = true`, `projects.execute`
(start-or-reattach the project's start-process run on its start card, task id = run id; #2609
replaced the original card-less run), `tasks/get|update|cancel` backed by the
run and answered through `approvals.decide`/`runs.cancel`, migration `0023_s06c_mcp_tasks` (the
`uq_run_project_live` partial index + `approval_project_idx`), and the reaper now skips card-less runs. S11's
procedure seed is **DEFERRED** (George 2026-11-09); the tenant-scoped count is 0 by decision. Counts:
**83 tables · 243 actions · 63 scopes · 264 served-spec ops · migrations through `0027`** (superseded: `migrations/` through `0032` create **88** — the snapshot predates `0028`'s three and `0030`'s two; see `02-DATA-ARCHITECTURE §2.16`)
(measured 2026-11-09 14:50Z: `pg_class` on `conveyor_dev` after `0027`; registry/`--check-lock` after
S15's three knowledge/memory actions).
**S00 signed (2026-11-08; recorded here 2026-11-09 from the inventory session's verified evidence):** the
usage inventory is SIGNED — `parity/parity.yaml` sha256 `866acfc96fa2a608c98f13551243f7a75b47060bc3fa6b55751086f774d6ef25`,
**1,300 surfaces (218 used / 295 rare / 543 unused / 244 dropped)**, gate G1–G7 + `check-jsonschema` green,
and `parity/SUMMARY.md` is FINAL with the signed block (`signed_off: georgedekker 2026-11-08`). ⚠️ One design
item it records, since settled, and this line must not lose: the RM card ledger is `used` (29 + 20 active workflows,
145 call sites; claim/fact rows with `source{list,node,execution_id}` + a laya verdict). SPEC §4 drops the
`planka_card_id` KEY, not the capability, so a card-scoped claim/verdict store must exist at cutover re-keyed
to the conveyor card id — likely S15 `work_package_memory` or an event-derived store. **Settled 2026-11-09 (owner
ruling): S15 owns it** — no new slice. S15 builds the card-scoped ledger as `work_package_memory`'s card variant
(or an event-derived store if that proves cheaper), inside its existing migration `0020` (#295 closed; #345
merged re-homed the per-card claim/fact ledger to the conveyor card id).

- **`documents.ingest`** — reads the bytes through `fetch_bytes` (the same hash-verified path the download
  uses), opens the tenant's own **sealed secret `strata_ingest.token`**, pushes multipart to
  `CONVEYOR_STRATA_INGEST_URL/api/ingest/jobs` with `store_id` first, and writes the returned `jobs[0].job_id`
  into `document.external_ref` in the caller's transaction. Fails closed: no token ⇒ `422 ingest_not_configured`
  **before any request**; already ingested ⇒ `409`; upstream 401/5xx ⇒ `502`; 4xx ⇒ `422`; unconfigured URL ⇒
  `503`. New transport `crates/actions/src/integrations/ingest.rs`, carried by name in `externals_declared`'s
  exactly-compared allowlist (now four).
  ⚠️ **A deviation from the slice plan, recorded:** the plan said a failed push sets `status='failed'`, but
  `fetch_bytes` requires `status='active'` — a transient upstream outage would make the document unreadable.
  A failed push writes nothing; the engine's `record_failure` already records it on the audit trail.
- **The webhook signing secret is sealed** (migration `0014`, `secret_key_id` column): written sealed under the
  tenant KEK, opened by the two delivery readers, and converted for pre-existing rows by
  `conveyor admin reseal-webhooks` (idempotent). A build with no `CONVEYOR_SECRET_KEK` **refuses** the insert
  instead of writing the token in the clear.
- ⚠️ **`scopes` at 52** (50 at S09; S11 added `procedures:read|write`); `documents.ingest` carries `documents:write`.
- **A fresh validator found one blocker, two majors and four minors; all are fixed.** The blocker was real and
  the test that had missed it was the sequential one: **two concurrent ingests both passed the `external_ref`
  check and both pushed**, because the check and the write are separated by the upstream call. The read is now
  `FOR UPDATE` (`document::get_document_locked_tx`), and `two_concurrent_ingests_push_exactly_once` proves one
  200, one 409 and **one** upstream call. The majors: the reseal test used the superuser pool, so the RLS
  scoping was untested (it now runs as `conveyor_migrate`, the same subject-to-RLS role production uses); and a
  token that is not legal in an HTTP header used to surface as a 503 "could not be reached" (it is now a 422
  naming the credential). Also added: `each_tenant_pushes_under_its_own_token` (two tenants, two tokens — the
  cross-tenant claim was previously asserted only for a tenant with NO token), and a deterministic
  `source_id = conveyor:<document id>` so the at-least-once retry below lands on the same upstream source.
  **Measured (2026-12-13, #2504):** the 202-commit window (upstream accepted, local commit fails) is an
  at-least-once boundary inherent to pushing inside the caller's transaction; closing it needs a push job
  outside the tx. The retry identity on that boundary is proved: `the_default_source_id_is_the_document`
  asserts the wire carries `conveyor:<document id>` by default and a supplied id verbatim, and
  `the_retry_after_a_post_202_commit_failure_lands_on_the_same_source` injects a deferred-constraint commit
  failure after the stub's 202 and proves the retry re-pushes the same `source_id` and commits exactly once.

**S11 (2026-11-08, in progress — build-order steps 1–3 of 12):** migrations `0015`–`0017` create `procedure`,
`procedure_step` and `run_step` (all ENABLE+FORCE RLS with `tenant_isolation` policies), add
`run.procedure_id` / `run.inputs`, `uq_procedure_draft`, and `procedure.lock_version`. Built: `domain::template`
(`resolve`, the static `validate_template`, 9 tests), `domain::procedure` (`OnError`, `StepInput`,
`ActionFacts`, `validate_publish` with its six publish checks, 7 tests), and `store::procedure`
(create draft / fork / publish / retire / update, steps replace, `run_step` materialise → claim → record →
append attempt, 4 tests). Next: the six `procedures.*` actions, then start, the `procedure.step` executor and
gate/retry/cancel.
⚠️ **Two schema facts worth not re-deriving:** `procedure.version` is the FAMILY version (`uq tenant+key+version`),
so `If-Match` compares the new `lock_version` instead (CONTRACT-CHANGE REQUEST 3 in the slice plan); and a second
draft is refused by `uq_procedure_draft`, not by a SELECT — Postgres reports whichever unique constraint it hits
first, so a create must map **both** `uq_procedure_draft` and `procedure_tenant_key_version_key` to
`DraftExists` or a 409 becomes a 500.
⚠️ **`sqlx::migrate!` embeds the migration set at COMPILE time** — a newly added `.sql` file is invisible to
`migrate` until the crate rebuilds, and the command still exits 0. Touch `crates/store/src/migrate.rs` after
adding one; verify by the ledger, never by the migrate log line.
⚠️ **Each declared external is proven on its own path** (#2594): the test stub routes the 15 services'
declared `(method, path)` pairs explicitly (`crates/actions/tests/support/mod.rs`
`EXTERNAL_ROUTES`) and answers 404 for an undeclared path; `externals_declared` still asserts the
per-service prefix and `crates/actions/tests/external_paths.rs` asserts the exact table both ways.
What is proven is the contract — declared spec, timeout, breaker, idempotency, audit, parity — not
any real service's response shape.
`externals_declared` also asserts no `reqwest::` call exists outside the three permitted transports.

**Implementation 2026-11-08 (previous lane):** S01–S08 and S06b are built in `$HOME/Movies/conveyor` — still **no
`.git`, no cluster deploy**. Measured on the closing gate of the S00-verdict + retention lane
(`/tmp/lane-gate.sh`, 2026-11-08): **50 tables · 153 registered actions (149 internal + 4 external) · 44 scopes ·
169 served-spec ops**, migrations `0001`–`0005`, `0007`–`0012`, and `cargo test --workspace` **440 passed /
0 failed**. The action register's own test (`crates/actions/tests/registry.rs`) and `served-spec.lock.json` carry
the same 153/169; anything else is stale by definition.
⚠️ **Scope moved because the measurement said so.** S00 day 2 (the usage inventory that was specified to run
first) measured **seven built tables at zero usage** — `audience`, `audience_member`, `outline`, `outline_node`,
`project_capability`, `deliverable`, `register_item` — and migration `0011` dropped them with the 24 actions that
existed only to serve them (177 → 153, 193 → 169 ops). `project_stakeholder` stayed on 21 live rows; the other
six PENDING-S0 tables measured KEEP. SPEC D3 is annotated accordingly: D3's "all of RM" is bounded by D2 and S0.
This is the one place in the build where a later slice was rolled back by a migration — it is expected behaviour
of the plan's own rule ("zero-usage surface is dropped, not ported"), not a defect discovered late.

**S08 Part B2 (2026-11-08, closes S08):** the renderer, the XMI codec, the three exchange actions, the two byte
routes, the two retention producers and migration `0010`. **57 tables stay 57** (B2 adds none), actions
**173 → 176**, events **48 → 49** (`model.exported`, declared in B1 and now emitted), scopes unchanged at 44,
served-spec lock **187 → 192** (+3 action paths, +2 byte routes). Measured on the closing gate: fmt clean,
clippy `-D warnings` clean workspace-wide, `cargo test --workspace` green, `--check-lock` exit 0, `migrate`
twice with the second a no-op. Five plan/spec defects were found and corrected in the same pass — `typst` →
`svg2pdf`, `xmi:id = <uuid>` was not a legal XML id, `DejaVuSansMono` had no consumer, "byte-identical
re-export" was unachievable, and the `fontdb`/`load_system_fonts` claim was false — each is recorded where it
was wrong rather than silently fixed. ⚠️ The workspace at that gate also carried the **S06b** work of a
concurrent session (machine auth, `_meta.operation`, agent allowlist); its `approvals.request` took the count to
177 (lock 193) and **is** part of the 153/169 figures above (177 − 24 = 153).
⚠️ **The "489 tests / 95 binaries" this line carried for S07-1 does not reproduce** (`cargo test --workspace
-- --list` counts **332** test names: 330 run + 2 ignored). It was a sum across that gate's several
*separate* `cargo test` invocations, not a workspace count, so the two were never comparable; the measured
workspace figure is 330/332. S00 day 1 produced `parity/parity.yaml` (1,299 surfaces, provisional); S00 day 2 is
**done**: the second Loki sample was taken at `2026-11-08T22:21:24Z` (epoch +86400, 1,241,610 control lines;
`parity/SUMMARY.md:16-21`), S00 is signed 2026-11-08, and its gate ran. (Corrected 2026-12-14: this line still
described the sample as not yet taken.) Day 2's 13 PENDING-S0 table verdicts are already recorded
(`parity/evidence/02-day2-method.txt` §9 "PENDING-S0 — the 13 tables 02-DATA-ARCHITECTURE §9 assigns to S0") and 7 of them are executed by migration `0011`. Nothing else in the build reads the sample. See the per-slice statuses below.

## Tree lease — the bootstrap tree has one writer at a time

CONTRACT §13.1 is the rule; this table is the claim. Its owner opens a row before the first edit and closes it
after the gate, so a reader can tell "someone is mid-slice" from "the tree is quiet" without asking.

| session | slice | module dirs | started | released |
|---|---|---|---|---|
| `renderer-xmi-golden-fixtures` | S00 verdicts (0011) + retention (0012) | `crates/**`, `apps/**`, `migrations/**`, `scripts/**`, `served-spec.lock.json`, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `slices/S{06,07,08,09,12,15}*.md` | 2026-11-08 17:12Z | 2026-11-08 17:40Z (gate green) |
| `conveyor-agent-mcp-interface` | S06b conveyor-side closure (`mcp_agent` + local evidence) | `crates/api/tests/mcp_agent.rs`, `crates/actions/src/control/approvals.rs`, `docs/evidence/`, `docs/plans/00-INDEX.md` (S06b row) | 2026-11-09 04:33Z | 2026-11-09 04:38Z (gate green) |
| `build-s10-copilot` | S10 copilot/AG-UI — **split tree by message** with `procedure-step-executor` (S11): S11 keeps `crates/store/src/{procedure,run}.rs`, `crates/actions/src/procedure/**`, `migrations/0015-0017` and the `worker.rs` dispatch; S10 takes the remainder | `migrations/0018_copilot.sql`, `crates/domain/src/{copilot,lib}.rs`, `crates/store/src/{copilot,lib,migrate}.rs`, `crates/actions/src/{spec,agent_surface,registry,lib}.rs`, `crates/actions/src/integrations/inference.rs`, `crates/actions-derive/src/lib.rs`, `crates/api/src/{lib.rs,copilot/**}`, `crates/api/tests/copilot*/**`, `crates/actions/tests/{registry,parity_http_mcp,copilot_coverage}.rs`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S10 cell) | 2026-11-09 04:55Z | 2026-11-09 05:28Z (per-package gate green; the workspace gate is `procedure-step-executor`'s, run once on the combined tree) |
| `executor-model-docs` | docs only — D22 + CONTRACT §17 + S13/S15/KNOWLEDGE-MEMORY amendments | `docs/SPEC.md`, `docs/plans/01-CONTRACT.md`, `docs/plans/slices/{S13,S15}-*.md`, `docs/KNOWLEDGE-MEMORY.md`, `docs/plans/00-INDEX.md` (decision register, S13/S15 rows, migration sequence, this row — **never** the `build-s10-copilot` row or the S10 cell) | 2026-11-09 | 2026-11-09 (docs checks: 19/19 front-matter, links, unique D/migration numbers) |
| `improve-01` | Built-tree hardening: S10's three missing proofs + receipt, S09 `retrieval.query` path, gates that cannot pass, spec/plan truth pass, adversarial review. **Split tree by message** with `s11-gates-cancel-seam`: S11 keeps `procedure/**`, `store/src/{run,procedure*}.rs`, `worker.rs`, `migrations/0015-0017,0021` and the S11/S15 slice docs + S11 index row | `crates/api/tests/{copilot_turn,copilot_approve,mcp_agent,externals_declared}.rs`, `crates/actions/tests/copilot_coverage.rs`, `crates/actions/src/{spec.rs (AGENT_TOOLS only),integrations/external.rs}`, `docs/evidence/`, `docs/plans/00-INDEX.md` (S06b/S06c/S10/S15 rows + register — **never** the S11 row), `docs/SPEC.md`, `docs/plans/01-CONTRACT.md`, `docs/plans/slices/S{06b,07,08,09,10}-*.md` | 2026-11-09 06:21Z | 2026-11-09 06:38Z — gate green (actions/api/store/domain clippy clean; 209 ops unchanged; S07 36 · S08 28 · S09 30 tests) **but the adversarial review is NOT closed** — 12 findings in `docs/evidence/IMPROVE-01.md`, one fixed without its test and two awaiting an owner ruling. Tree is free; the next session of this lane continues from that file |
| `s11-gates-cancel-seam` | S11 close-out (step 10 verify, step 11 seed deferral, step 12 rehearsal) + `kata_executor` synthetic tenant-admin (CCR 5) + **S06c MCP tasks** | `migrations/{0022_s11_kata_executor_role,0023_s06c_mcp_tasks}.sql`, `crates/auth/src/principal.rs`, `crates/actions/src/{spec,handlers,invoke,mcp,mcp/tasks,board/{projects,views},control/{approvals,views},procedure/{step,procedures,views},views}.rs`, `crates/store/src/{run,approval,actions,migrate}.rs`, `crates/actions-derive/src/lib.rs`, `crates/actions/tests/support/mod.rs`, `crates/{actions,api,store}/tests/{mcp_tasks*,kata_role,parity_http_mcp,registry,transitions}.rs`, `apps/server/tests/procedure_reap.rs`, `served-spec.lock.json`, docs | 2026-11-09 06:47Z | 2026-11-09 08:25Z — **GATE_GREEN** (`/tmp/s11-step12-gate.sh`, exit 0): fmt/clippy clean, lock **210** ops, suite **569 passed / 0 failed**, migrations applied twice (ledger `1-5,7-18,21,22,23`), S11 §7 rehearsal succeeded (3 `run_step` rows, one approval resolved), S06c `projects.execute` create-or-return. Tree free |
| `s16-inference-audit-docs` | **docs only, no code** — SPEC D23 + CONTRACT §18 + data-arch §2.17 and the new **S16** slice plan: the inference ledger (`inference_call`) and the prompt audit (`prompt_audit`/`prompt_audit_finding`), modelled on the `claude-api` skill's `prompt-audit` method; the cache hit/write/miss definition; and the inference-router / billing asks | `docs/SPEC.md`, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `docs/plans/slices/S16-inference-audit.md` (new), `docs/plans/slices/S{10,11,12,13,15}-*.md` (one line each) | 2026-11-09 06:55Z | 2026-11-09 07:20Z — docs gate green (S16 10/10 sections, 1,137 prose words, front-matter parses, gate block `bash -n` clean, `0024` free, front-matter sums re-derived to **68/218/71**). A fresh validator that wrote none of it returned **3 blockers, 3 majors, 6 minors**; all 12 fixed (two stale `AGENT_TOOLS` counts, the totals, a "stubbed router" that contradicted SPEC §9, an event named after the wrong aggregate, an unnamed withheld action, a vacuous `test -z "$(psql …)"`, the S04 dependency, a stale SPEC table count, and a non-verb action name → `inference_usage.report`). **Docs only — nothing was built.** |
| `movies-01` | **docs only, no code** — S17 + S18: SPEC **D24** (absorb `conveyor-bench` as a native Rust harness), CONTRACT **§19** (the benchmark contract), data-arch **§2.18** (4 tables) + §2.16/§3.8/§5/§6/§8, the new slice plans `S17-benchmark-harness` and `S18-kata-improvement`, and S12's screens 13-14 | `docs/SPEC.md`, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `docs/plans/slices/{S12,S17,S18}-*.md` | 2026-11-09 07:27Z | 2026-11-09 07:34Z — docs gate green (22 slice files, 10/10 sections each, front-matter parses and sums to **72 tables · 228 actions · 73 events**, prose S17 **1,075** / S18 **1,097** words, both gate blocks `bash -n` clean, `0025` free, all links and `depends_on` resolve). **Docs only — nothing was built.** |
| `improve-01` (session 2, `close-review-findings`) | Review-finding closure: verify/fix findings #3–#17, record the owner rulings in the decision register, remove the copilot proposal TTL (ruling: approvals never expire). **No peer files**: S11 keeps `procedure/**`, `store/src/{run,procedure*}.rs`, `worker.rs`, `migrations/0015-0017,0021-0023` | `crates/actions/src/{invoke,board/{webhooks,matrix},control/approvals,documents/{secrets,repositories},integrations/inference}.rs`, `crates/api/src/copilot/turns.rs`, `crates/api/tests/{documents_roundtrip,repositories_crud,secrets_never_revealed,approval_dual,machine_login,mcp_agent,kata_role}.rs`, `crates/actions/tests/{idempotency,registry}.rs`, `crates/store/src/{idempotency,webhook,secret,repository}.rs`, `crates/auth/src/jwks.rs`, `scripts/grants-runtime.sql`, `docs/evidence/`, `docs/plans/00-INDEX.md` (this row + decision register + counts), `docs/plans/slices/S{06c,11}-*.md` (gate lines only) | 2026-11-09 08:46 | 2026-11-09 09:22 — **gate green**: `cargo test --workspace --no-fail-fast` exit 0 (0 failed), clippy on api/actions/store/domain/auth `-D warnings` exit 0, fmt `--check` exit 0, `--check-lock` exit 0 at **210 ops** (regenerated after the two effect corrections), ledger through `0025`. Receipt: `docs/evidence/IMPROVE-01.md` §Session 2. Tree shared with `s17-benchmark-core` (disjoint split); **still open**: the tenancy ruling row above |
| `s17-benchmark-core` | **S17 build steps 1–7** — native benchmark harness core: Rust port of swebench 5.0.2 `make_test_spec` (eval-script transform) + golden oracle, hashed seed artifact, migration `0025`, domain `arm`/`mcnemar`/`parsers`/`grade`, banked-log parity gate. Docs: SPEC D24, CONTRACT §19, S17 slice amended for the Rust-generated eval script. **Split tree by message** with `close-review-findings`: their files untouched; this lane owns BOTH migration-ledger lists (`crates/store/src/migrate.rs` + `crates/store/tests/s07_schema.rs`) | `crates/domain/src/{lib.rs,benchmark/**}`, `migrations/0025_s17_benchmark.sql`, `crates/store/src/migrate.rs`, `crates/store/tests/s07_schema.rs`, `seed/benchmark/**`, `tools/seed-benchmark/**`, `crates/{domain,actions}/tests/fixtures/benchmark/**`, `crates/actions/tests/benchmark_parity.rs`, `docs/evidence/S17-CORE.md`, `docs/plans/00-INDEX.md` (this row + S17 cell only), `docs/SPEC.md` D24, `docs/plans/01-CONTRACT.md` §19, `docs/plans/slices/S17-benchmark-harness.md` | 2026-11-09 07:58Z | 2026-11-09 10:58Z — **GATE_GREEN** (rbuild on the build host, CONTRACT §16): workspace **615 passed / 0 failed / 3 ignored** across 116 binaries; `clippy --workspace --all-targets -D warnings` clean; `fmt --all -- --check` exit 0; `--check-lock` **210** ops; golden eval scripts **50/50**; parity **555/555** graded rows across the 17 banked runs; seed tool built and run on the build host with a byte-identical artifact; migration `0025` applied and RLS enabled+forced on all four tables (compose `conveyor_dev`). Evidence: `docs/evidence/S17-CORE.md`. **Steps 8–12 remain** (store, the 8 actions, sandbox, driver, lock) — next session of this lane |

| `build-eval-conveyor-plan` | **docs only, no code, no migrations, no lock file** — S19 + S20: SPEC **D25** (eval builder — the `claude-api` `build-eval` + `eval-audit` methods as an aggregate) and **D26** (eval hillclimb — `eval-hillclimb` + `cost-hillclimb`), CONTRACT **§20** (the eval record), data-arch **§2.19** (10 tables) + **§2.20** (1) + §2.16 count + §3.9/§3.10 + §5 JSONB rows + §6 retention, the new slice plans `S19-eval-builder` and `S20-eval-hillclimb`, and S12's screens 15–21 (14 → 21). **Split tree by message** with `s17-benchmark-core` (D24/§19/S17 untouched) and `close-review-findings` (its lease rows, ruling rows, OPEN tenancy row and line-75 counts untouched) | `docs/SPEC.md` (D25/D26, §4, §5.2, §5.7, §6, §8, §9, §10), `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md` (new sections/rows only), `docs/plans/slices/{S19-eval-builder,S20-eval-hillclimb}.md` (new), `docs/plans/slices/S12-ui-buildout.md` (screen rows + "fourteen" → "twenty-one") | 2026-11-09 | **docs gate green** (24 slice files, 10/10 sections each, front-matter parses via `yq`, **0 duplicate names** across tables/actions/events, prose S19 **1,645** / S20 **1,412** words, every gate block `bash -n` clean, `0026`/`0027` free on disk, register re-derived to **83/267/82**). **Docs only — nothing was built.** Both observations now closed (conveyor#2505): the four slice plans are inside their caps, measured S07 **1,758** · S09 **1,608** · S11 **1,652** · S08 **2,297** words (caps 1,800 / 1,800 / 1,800 / 2,400); **CCR 5 closed by 0026_s19_eval** — the ALTER and `uq_appr_eval_pending` shipped and the ledger records `0026` applied |
| `improve-01` (session 3, `tenancy-change-deferred-findings`) | **Tenancy: one identity, many memberships, one active tenant resolved from `X-Active-Tenant`** (owner ruling 2026-11-09; an absent header with more than one membership is a 400, never a silent choice); plus the two deferred findings — webhook address policy (#6) and proposal-input custody so `secrets.rotate` can be `destructive` (#11). No new action, no new scope, no new migration. **No peer files**: S17's `crates/domain/src/benchmark/**`, `tools/seed-benchmark/**`, `migrations/0025` and both migration-ledger lists stay untouched; the S19 CCR row is not adjudicated here | `crates/auth/src/{authn,error,principal}.rs`, `crates/actions/src/board/webhooks.rs`, `crates/actions/src/documents/secrets.rs`, `crates/actions/tests/{copilot_coverage.rs,support/mod.rs}`, `crates/api/Cargo.toml`, `crates/api/src/{error.rs,routes/me.rs,copilot/proposal.rs}`, `crates/api/tests/{active_tenant,proposal_custody,webhook_shape}.rs`, `apps/server/src/worker.rs` (two `ExecutionError` arms), `docs/plans/{00-INDEX,01-CONTRACT}.md`, `docs/SPEC.md`, `docs/evidence/IMPROVE-01.md`, `served-spec.lock.json` (regenerated once) | 2026-11-09 11:58 | 2026-11-09 12:31 — **gate green**: `rbuild --gate` exit 0 (**647 passed / 0 failed**, 119 binaries), strict clippy `--workspace --all-targets -- -D warnings` exit 0, `--check-lock` exit 0 at **210 ops** (`secrets.rotate` effect `write` → `destructive`, hash `ed9089…`). All three reversal proofs fired. Receipt: `docs/evidence/IMPROVE-01.md` §Session 3 |

| `s16-inference-build` | **S16 build** — inference ledger (`inference_call`) + prompt audit (`prompt_audit`/`prompt_audit_finding`): migration `0024`, the engine capture seam, the eight actions, the **event-on-Nth-call** trigger (owner 2026-11-09, replacing the slice's sweep), and the publish gate. **Split tree by message with `build-eval-instrument`**: it keeps `crates/actions/src/{spec,lib}.rs`, `crates/actions-derive/src/lib.rs` and `crates/actions/tests/registry.rs` until its **"spec free"** message; this lane keeps everything below, and takes `crates/store/src/migrate.rs` + `crates/store/tests/s07_schema.rs` (released by that lane). ⚠️ `migrations/0024` is not created until the peer's **"store green"** ping, because the embedded-set test would go red for its fresh-DB store tests | `migrations/0024_s16_inference_audit.sql`, `crates/domain/src/{inference,prompt_audit,lib}.rs`, `crates/domain/tests/inference_usage.rs`, `crates/store/src/{inference,prompt_audit,lib}.rs`, `crates/store/tests/{inference_,inference_constraints,prompt_audit,s16_schema}.rs`, `crates/actions/src/{inference/**,prompt_audit/**,prompts/prompt_audit_v1.md,invoke.rs,procedure/{procedures,views}.rs,spec.rs,lib.rs}`, `crates/actions/tests/{inference,inference_capture,prompt_audit_scan,prompt_audits,procedure_publish_audit_gate,registry}.rs`, `crates/actions/tests/fixtures/inference/**`, `apps/server/src/worker.rs`, `apps/server/tests/prompt_audit_run.rs`, `served-spec.lock.json`, `docs/SPEC.md`, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `docs/plans/slices/S16-inference-audit.md` | 2026-11-09 11:55Z | 2026-11-09 12:55Z — **S16 COMPLETE (build); shared files RELEASED to S17's active session, then S13.** Measured at this pass: **216 actions (203 internal + 13 external) · 57 scopes · 28 AGENT_TOOLS · lock 237 ops**; migration `0024` applied twice in tests. Evidence: domain 165; store **18** (`s16_schema` 1, `inference_` 2, `prompt_audit` 3, `s16_capture` 4, `s16_prune` 2, `jobs` 6); actions S16 targets 16; server `prompt_audit_run` 2; `parity_http_mcp` green at 216 (all 8 S16 samples present); `clippy --workspace --all-targets -D warnings` clean. ⚠️ The workspace-suite run saw **4 failed targets, all external**: S17's 8 benchmark actions landed mid-run while its count updates/parity samples were in flight (registry 224 vs EXPECTED 216, api/lib 224 vs 189, portfolio 59 vs 57, parity missing its 8) — every S16 target passed. After S17's update the tree measures **224 actions · 59 scopes · 245 ops**, lock sha256 `35fb4c0522a47ae2091bfb8804557caa3592d4d8cb9e094a5cdece87ddd8b5cd`. A later run also met an **external** red from S19 Part B: its new `EvalStoreError::Label` variant leaves an eval `match` non-exhaustive in `conveyor-actions`; not S16. Not done here: the live-router capture rehearsal (needs `CONVEYOR_EXTERNAL_INFERENCE_URL`) and the two prune schedule rows (`store/src/schedule.rs` owned by S17). |
| `s19-eval-build-a` | **S19 Part A steps 1–7** — the eval instrument's schema and store. Migration `0026_s19_eval.sql` (11 tables, 11 forced-RLS policies, `approval.eval_id` + `uq_appr_eval_pending` — CCR 5 **approved by the owner** on 2026-11-09, deferred to this build session). **Split tree by message** with `tenancy-change-deferred-findings`: it keeps `crates/auth/**`, `crates/api/**`, `crates/actions/src/{board/webhooks.rs,documents/secrets.rs}`, `crates/actions/tests/**`, `docs/evidence/**`; neither of us touches `crates/actions/src/spec.rs` or `crates/actions-derive/src/lib.rs` while the other is active. ⚠️ `served-spec.lock.json` is regenerated by **them first** (their `secrets.rotate` effect change — **released 2026-11-09**: final on the dev box at **210 ops**, `secrets.rotate` hash `ed9089…`); this lane runs `--write-lock` once on top of it after step 7, never concurrently | `migrations/0026_s19_eval.sql` (new), `crates/store/src/migrate.rs`, `crates/store/tests/s07_schema.rs`, then `crates/domain/src/{eval/**,lib.rs}`, `crates/domain/tests/eval_isolation.rs`, `crates/store/src/{eval/**,lib.rs,approval.rs}`, `crates/store/tests/eval_*.rs`, `crates/actions/src/{eval/**,lib.rs,spec.rs,board/events.rs}`, `crates/actions-derive/src/lib.rs`, `crates/actions/tests/{registry,parity_http_mcp,eval_*}.rs`, `served-spec.lock.json` | 2026-11-09 11:05Z | 2026-11-09 12:34Z — **GATE GREEN (Part A)** on the build host/`rbuild`: domain eval **28/28** (`eval_`) + `eval_isolation` 1/1; store **27 binaries, 0 failed** (the §7-named `eval_schema::ten_tables_rls_forced_and_0026_applied`, `eval_signoff_idx::a_second_pending_signoff_is_refused` asserting the constraint **name**, `eval_slot`, `eval_store`, `eval_signoff_gate`, `eval_constraints` incl. `no_eval_table_has_a_cost_column` with exact names — `cost_ceiling_cents` is legal); actions **25 targets 0 failed**, 19 eval actions, parity **208 actions** both transports, registry **208 (195+13)**, clippy `-D warnings` + fmt clean; lock **229 ops**, `secrets.rotate` hash `ed9089…3e44` unchanged. Independent `validator-deep`: **PART_A PASS 10/10**; its two in-lane findings fixed (eval event names added to the webhook vocabulary `S05_EVENT_TYPES` 15→22; `evals.draw_split` now emits `eval.changed`). Counts moved **189→208 actions · 52→55 scopes · AGENT_TOOLS unchanged (22)**. Shared files free in queue: S16 → S17 → S13. ⚠️ `cargo test -p conveyor-store eval_` selects only **1 of 7** (two §7 test names contain no `eval_`) — run the binaries explicitly. |
| `s17-benchmark-store-sandbox` | **S17 build steps 8–12** — store (suite/instance seed idempotent by `seed_sha256`, run/case CRUD, paired compare, promote, reap), the 8 benchmark actions + `benchmarks:read`/`benchmarks:write`, the k8s Job sandbox, `benchmark.run.poll`/`benchmark.reap`, lock + gate. **Split tree by message**: new files first — `crates/store/src/{benchmark,seed_benchmark}.rs`, `crates/actions/src/benchmark/**`, `apps/server/src/sandbox.rs`, `apps/server/tests/{benchmark_jobs,sandbox_live}.rs`, `crates/api/tests/benchmark_rls.rs`, `crates/store/src/schedule.rs`; shared files — `crates/store/src/lib.rs` (one-line module registration), `crates/actions/src/{lib,spec}.rs`, `crates/actions-derive/src/lib.rs`, `crates/actions/tests/{registry,parity_http_mcp}.rs`, `crates/api/{src/lib.rs,tests/portfolio_roundtrip.rs}`, `apps/server/src/{lib,worker}.rs`, `Cargo.toml`, `Cargo.lock`, `served-spec.lock.json` — only after `s16-inference-build` announces **spec free** and `s19-eval-build-a` releases them; counts recomputed from the live registry, never copied | 2026-11-09 11:49Z | **NOT gate-green — session ended 13:30Z.** Built + tested: `store::benchmark`/`seed_benchmark` (`benchmark_rls` green), `apps/server/src/sandbox.rs` (`benchmark_jobs` 8/8, incl. a stub-API driver tick that starts/grades/finishes a control run), the `benchmark_worker` driver/reaper, and the **unregistered** `crates/actions/src/benchmark/{mod,runs,cases}.rs`. The shared-file pass — spec 2 scopes + 8 actions, derive, registry/api counts, 2 `worker.rs` dispatch arms, `benchmark.reap` in `schedule.rs`, `--write-lock` — is the NEXT session's, after `s19-eval-build-a` releases then S16's short pass; both agreed to record the measured counts and lock hash. **S17 COMPLETE 2026-11-09 — every S17 target green; the workspace-wide gate is blocked externally.** Steps 8–12 landed after the parallel release: `store::benchmark`/`seed_benchmark` (seed idempotent by `seed_sha256`, run/case CRUD, derived counters, paired compare, promote, reap), the 8 actions + 2 scopes registered, the k8s Job sandbox, the `benchmark.run.poll` driver + `benchmark.reap` (schedule row added), and parity samples for all 8. Measured on the build host/`rbuild`: registry 8/8 (**224 actions = 211 internal + 13 external**), `parity_http_mcp` 4/4 over all 224 on HTTP+MCP, `benchmark_parity` 2/2 (**555/555**), `benchmark_specgen` 3/3 (**50/50**), domain 34/34, `benchmark_rls` 1/1, `benchmark_jobs` 8/8 (stub-K8s tick grades + finishes a gold control), `prune` 13/13, clippy `--workspace --all-targets -D warnings` clean, `--check-lock` exit 0 — my 224-action state was **245 ops**; after the peer registrations landed I regenerated the lock at the live **237-action** spec → **258 ops** (`--check-lock` exit 0), seed artifact byte-identical, compose RLS probe 4/4 `t`. Counts at this lane's finish: **59 scopes · 245 ops**. ⚠️ `cargo test --workspace --locked` could not be taken green — three attempts, none blocked by an S17 file: 14:12:56 S13's pre-derive-table `workflow` snapshot; 14:17 `crates/actions/src/eval/runs.rs:264` (S19-B, mid-edit) `E0308`; 14:20 compiled and ran — `parity_http_mcp` the only red, then missing S13's 6 `workflows.*` + S19-B's 7 `eval_runs`/`eval_results` (all 8 benchmark samples present; cargo stops at the first failing target). **Re-measured 14:35: only S19-B's 7 remain** — S13's samples landed, lock 258 ops; the last red is S19-B's fixture work (its next session). The last lane to settle owns the final workspace gate and the last `--write-lock`. Evidence: `docs/evidence/S17-CORE.md` §Steps 8–12 and §Final gate record. |
| `s13-engine` | **S13 session 1 — the definition model + the pure engine (steps 2 and 5)**. **Split tree by message**: this lane takes `crates/workflow/**` only; the shared files (`crates/actions/src/spec.rs`, `crates/actions/src/lib.rs`, `crates/store/src/{lib.rs,migrate.rs}`, `crates/store/tests/s07_schema.rs`, `served-spec.lock.json`) are taken only after `inference-ledger-prompt-audit` (S16) and `build-eval-instrument` (S19 Part A) release. No migration, no action, no lock this session — 189 actions / 210 ops stay frozen until S13 step 4 | `crates/workflow/**`, `docs/evidence/S13-ENGINE.md`, `docs/plans/00-INDEX.md` (this row + S13 cell) | 2026-11-09 12:55 | 2026-11-09 13:15 — **session-1 slice green**: `rbuild -- test -p conveyor-workflow` **25 passed / 0 failed**, `clippy -p conveyor-workflow --all-targets -- -D warnings` exit 0, `fmt --check` exit 0; **four reversal proofs fired**. No action, no migration, no lock — 189/210 unchanged. Shared files were not taken (S16/S17 still queued). Receipt `docs/evidence/S13-ENGINE.md` |
| `s19-eval-build-b` | **S19 Part B steps 8–12** — the case driver, the four runner properties, `eval_runs.*` + `eval.run.tick` + `eval.reap`, the four grader kinds, the served-model assertion and `eval_results.label`. 7 actions (19 → 26 of 33). **No migration, no ledger edit** — `0026` already carries `eval_run`/`eval_case_result`/`eval_attempt_error`/`eval_trace`. **Peer-split**: S16 (`s16-inference-build`, open) keeps `crates/actions/src/{spec,lib}.rs`, `crates/actions-derive/src/lib.rs`, `crates/actions/tests/registry.rs`, `served-spec.lock.json` until its **"spec free"** message — this lane's step 5 runs then, or the lane lands unregistered (S17 precedent). `apps/server/src/{lib,worker}.rs` and `crates/store/src/schedule.rs` are also `s17-benchmark-store-sandbox`'s; taken by message, one lane at a time | `crates/domain/src/eval/{grade,runner}.rs`, `crates/domain/src/eval/{mod,state}.rs`, `crates/domain/tests/eval_grade.rs`, `crates/store/src/eval/{runs,traces}.rs`, `crates/store/src/eval/{mod,results}.rs`, `crates/store/tests/{eval_runs,eval_results}.rs`, `crates/actions/src/eval/{runs,results,graders,mod,evals}.rs`, `crates/actions/src/prompts/eval_judge_{rubric,pairwise}_v1.md`, `crates/actions/tests/{eval_runs,eval_graders,eval_served_model}.rs`, `crates/api/tests/eval_heldout.rs`, `apps/server/src/{eval_runner,eval_worker}.rs`, `apps/server/tests/{eval_runner,eval_runner_properties,eval_jobs}.rs`, then `apps/server/src/{lib,worker}.rs`, `crates/store/src/schedule.rs`, `crates/actions/src/spec.rs`, `crates/actions-derive/src/lib.rs`, `crates/actions/tests/registry.rs`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S19 cell) | 2026-11-09 12:57Z | **Session 1 — BUILT, NOT PROVEN; actions NOT registered.** Green (measured, `rbuild`): `cargo check -p conveyor-actions -p conveyor-server` exit 0; domain suite **200 passed / 0 failed** (incl. `eval::grade` 11, `eval::runner` 15, `tests/eval_grade` 5); store `eval_runs` **4/4**, `eval_results` **5/5**; actions lib **51/51** (incl. `eval::graders` 5). Landed: `domain/eval/{grade,runner}.rs` (+`RunStatus`/`RunMode`, `EvalError::IllegalRunTransition`), `store/eval/{runs,traces}.rs` + `results` reads/label/`next_attempt` + `cases::get_case_tx` + `EvalStoreError::Label`, `actions/eval/{runs,results,graders}.rs` + `prompts/eval_judge_{rubric,pairwise}_v1.md` (7 actions, **unregistered**), `apps/server/src/{eval_runner,eval_worker}.rs` + 3 `run_kind` arms + `payload_uuid` + 2 `lib.rs` module lines, `store/src/schedule.rs` 2 rows (16→18). ⛔ **NOT done, and the lane is not gate-green without them:** (a) registration — `spec.rs` AGENT_TOOLS + `actions-derive` wire table + `registry.rs` EXPECTED + lock, all still untouched by this lane; (b) **no driver-level proof exists** — `eval_runner`, `eval_runner_properties`, `eval_jobs`, `eval_heldout` and the three `conveyor-actions` eval test binaries are NOT written, so the driver and the tick compile but have never run. Next session of this lane starts there. **Correction (session 1, late): the 7 eval actions ARE registered** — `#[crate::action]` self-registers; the derive wire table is not the registration path. So the live registry is **237** and this lane broke two gates, both now fixed in `crates/actions/tests/registry.rs`: `EXPECTED` 230→237 (7 names inserted in sorted position), the internal/external pair (217,13)→(224,13), and the eval-surface assertion 19→26 — `registry` is **8/8 green**. ⛔ **Still RED and half this lane's:** `parity_http_mcp` — missing samples for this lane's 7 **and** S13's 6 `workflows.*`; 13 missing, 7 mine. Adding them needs a prepared eval at `inputs_approved` (version + cases + metrics + two digest-matched sign-offs) plus a run/result fixture, i.e. the same fixture the un-written `eval_jobs` test needs — not attempted at this context depth. **Session 1 ended here.** The two fixtures it needs are named in the parity message to S13: a ready eval (version + case + metric + locked split + both gates `approved` via `record_decision_tx`) for `eval_runs.start`, and a filled slot (an `eval_case_result`, `pending_label` for `label`) for `eval_results.*`. Prepare helpers that already exist: `seed_eval`, `seed_eval_version`, `seed_eval_case`, `seed_eval_metric`, `seed_eval_gate`. **Lock resolved by S17 at the live spec: 258 ops** (245 + this lane's 7 routes + S13's 6), `--check-lock` exit 0 — so this lane needs no `--write-lock` of its own. ⛔ Still open on this lane: (i) `spec.rs` `AGENT_TOOLS` never gained the slice §5's six (`evals.get/list`, `eval_cases.list/create`, `eval_runs.get`, `eval_results.list`) — it is still 28; (ii) the 7 parity samples + their two fixtures; (iii) the driver tests. ⭐ **S13's shared-file pass closed — `spec.rs`, `actions-derive/src/lib.rs`, `registry.rs` and `served-spec.lock.json` are free from 2026-11-09 (S13's message).** Lock on disk is S17's regeneration from the live 237-action spec, sha `b8234660…`, `--check-lock` exit 0 at **258 ops**. ⛔ **Trap for whoever takes `AGENT_TOOLS`**: `crates/actions/tests/registry.rs::no_eval_signoff_or_answer_key_action_is_agent_reachable` currently asserts **no** eval action is agent-reachable (all 26 fail `agent_may`). The slice §5 wants six of them reachable, so that test must be narrowed deliberately to "the sign-off, answer-key and start actions are not" — it is not a count to bump, it is an assertion whose meaning changes. Peers told: S13 (shared files) and S17 (worker/lib/schedule now claimed by this lane). **Session 2 (2026-11-09T15:20Z), lane CLOSED for steps 8–12 — the driver, tick and reaper are now PROVED BY EXECUTION, not merely compiling.** New binaries, every one run on the build host: `conveyor-server --test eval_runner` **3/3** (a 5-case pilot → 5 rows + 5 traces, grade an object keyed by metric, model from the response; a 5xx leaves the slot EMPTY with one `serving` attempt error and the retry fills it while the error survives; a substituted served model fails permanently), `--test eval_runner_properties` **5/5** (deadline is a total ceiling, attempts 1→2 with retry_count 0→1 and differing jitter, strict per-attempt scores 0.0 and 1.0 with no merge, `grader` and `harness` classes), `--test eval_jobs` **3/3** (tick heartbeats then completes; a dead slot finalises `partial`; the reaper voids only the run nothing polled), `conveyor-actions --test eval_runs` **4/4**, `--test eval_graders` **2/2**, `--test eval_served_model` **2/2**, `conveyor-api --test eval_heldout` **1/1**, `registry` **8/8**. ⛔ **A real defect was found only because the code finally ran:** `eval_worker::tick` set `complete`/`partial` straight from `queued`, which the domain's table forbids — `an eval run cannot transition from queued to complete` — so a run whose cases all landed before the first tick could NEVER finalise. Fixed by making the `queued → running` step first; the failing test now passes. Also fixed: the driver's `judge_is_subject` evidence row now carries the machine code, not prose only. **`AGENT_TOOLS` 28 → 34** (the slice §5 six: `eval_cases.create|list`, `eval_results.list`, `eval_runs.get`, `evals.get|list`) and `registry.rs::no_eval_signoff_or_answer_key_action_is_agent_reachable` NARROWED ON PURPOSE — it now proves the six ARE reachable and that `eval_signoffs.*`, `eval_runs.start|cancel`, `eval_results.get|label` never are, plus that `KataExecutor` really holds the scopes the six declare; it is not a count bump. Held-out wall proved as **two** walls, which is stronger than the slice assumed: the agent's `eval_results.get` is refused by the ALLOWLIST (`action-forbidden`) before any row is read, and a human `member` that CAN invoke is refused by SCOPE (`held_out_split`, naming `evals:approve`) on `test` and allowed on `train`. **Parity: the seven eval samples are IN and green** (`expect_status` + `assert_outcome` added — the harness compared bodies and never statuses, so a fixture that made the action refuse passed as parity; that new assertion immediately caught my own wrong guess that `eval_results.label` answers 200, it answers **201**). ⚠️ **`parity_http_mcp` is STILL RED, attributably on S13**: the run reaches `workflows.get was not prepared before its input was built` — S13 session 3's half-landed block (samples declared, prepare arm missing); every `eval_*` sample ahead of it passed. ⚠️ **Workspace `clippy -D warnings` is red on `crates/store/src/workflow/run.rs:125` (`type_complexity`, S13's file), so the touched crates could not be linted end to end**; `cargo fmt -p {actions,server,api} -- --check` is clean, `--check-lock` is **`lock OK`, real exit 0, 258 ops** (unchanged: the six agent tools add no route). **Re-measured after S13's and S15's actions landed (15:52Z):** `parity_http_mcp` **4/4 GREEN** (the seven eval samples with their `expect_status` assertions are in it), `registry` **8/8 at `EXPECTED: [&str; 243]`**, `eval_runner` **3/3** after the clippy fix, **26 eval actions · 34 AGENT_TOOLS** unchanged. ⚠️ **The served-spec lock is RED and it is not this lane's:** `--check-lock` exits **1** with *"added: `POST /api/actions/{knowledge.query,memory.recall,memory.remember}/invocations`; changed: `GET /api/actions`"* — S15's three actions have landed without a `--write-lock`. **S15 owns that write** (S13 measured 240 actions / 261 ops at their release; expect 243 / 264). This lane adds no route, so it writes no lock. ⛔ Whoever writes it must copy it back from the build host immediately: `rbuild`'s pre-run rsync overwrites the build host's tree on the next call (S13 lost a cycle to that today). One clippy debt of this lane's was found by S13 and is now fixed: `apps/server/src/eval_runner.rs:207` `collapsible_if` is a single let-chain, so `clippy -p conveyor-server` is no longer blocked by this lane (it still stops on S15's `apps/server/tests/memory_consolidate.rs:23`). ⚠️ `apps/server/tests/common/eval_fixture.rs` was briefly a `pub mod` inside the SHARED harness and broke every `conveyor-store` test binary (that harness is `#[path]`-included by `crates/store/tests/*`, which have no axum) — moved to `apps/server/tests/eval_support/mod.rs` and pulled by `#[path]` from the three driver binaries only; S15 confirmed the fix. Evidence: `docs/evidence/S19-B.md`. **NEXT (this lane): none — steps 8–12 are complete.** Successor Part C (steps 13–17) is unclaimed. |
| `build-web-ui-wave1` | **S12 wave 1** — Leptos CSR shell, action client, SSE, sign-in, Today/Board/cockpit/Run queue, Playwright harness. **Split tree**: owns `apps/web/**`, `Cargo.toml`, `Cargo.lock`, `docs/design/web-ui.html` and this row; does **not** touch `crates/**`, `apps/server/**`, `migrations/**` or `served-spec.lock.json` (S16 and S19-B hold the served spec; S17 is queued for Cargo/lock). Backend RBAC (0028, roles/invites/tenants) queues behind the spec release | `apps/web/**`, `Cargo.toml`, `Cargo.lock`, `docs/design/web-ui.html`, `docs/plans/00-INDEX.md` (this row) | 2026-11-09 13:01Z | 2026-11-09 13:41Z — **WAVE 1 GREEN**: host `check -p conveyor-web` (39.65s, `--locked`) and wasm32 check green; strict `clippy -p conveyor-web --target wasm32 -- -D warnings` and `fmt -p conveyor-web -- --check` clean; `cargo leptos build --release --frontend-only` (wasm **1,368,094 B**) on the build host; **8/8 Playwright specs** against the real binary + dev DB (shell/login, Today empty, Board keyboard + pointer drag, cockpit claim/approve/new-run, run-queue filter, Advanced, ⌘K invoke). `Cargo.lock` resolved with Leptos 0.9.0-rc1 and `--locked` checks pass. Workspace `--gate` deliberately **not** run: S16/S19-B hold the tree (CONTRACT §13.1). Tree free; `Cargo.toml`/`Cargo.lock` released to S17. Dev servers left running on the dev box for inspection: API `127.0.0.1:8930` (`target/local/conveyor`), web `127.0.0.1:8931`. |
| `s13-engine` (session 2) | **S13 steps 1, 3 and 4** — the workflow engine's shared-file pass: migration `0019_s13_workflow.sql` + both ledger lines; `crates/store/src/workflow/**` + the `store/lib.rs` module line; **six** `workflows.*` actions (the slice puts `workflow_runs.*`, `workflow_traces.export` and `agent.run`/`inference.chat` at steps 6–9), the two new `workflows:*` scopes, the four `workflow.*` event types, their parity samples, registry `EXPECTED`, and the lock **last**. **Parallel, no queue (owner ruling 2026-11-09)**: targeted `Edit` only on shared files, re-read before each; S17's `benchmark/**`, S19-B's `eval/**`, `worker.rs`, `schedule.rs` and S16's capture seam are not touched. Both `agent.run`-internal and `inference.chat`-declares-`captures_usage` correct session 1's note | `migrations/0019_s13_workflow.sql`, `crates/store/src/{lib.rs,migrate.rs,workflow/**}`, `crates/store/tests/{s07_schema.rs,workflow_publish.rs}`, `crates/actions/src/{spec.rs (scopes + 12 actions only),lib.rs,workflow/**}`, `crates/actions/tests/{registry.rs,workflows.rs,parity_http_mcp.rs}`, `crates/api/{src/lib.rs,tests/portfolio_roundtrip.rs}`, `apps/server/tests/prune.rs`, `served-spec.lock.json`, `docs/evidence/S13-ENGINE.md`, `docs/plans/00-INDEX.md` (this row + S13 cell) | 2026-11-09 14:06 | 2026-11-09 14:58 — **slice green**. Store: `s07_schema` + `workflow_publish` **5/5**; actions: lib **46**, `registry` **8/8**, `workflows` **4/4**. `clippy -p conveyor-actions -p conveyor-store -p conveyor-actions-derive --all-targets -D warnings` exit 0; `fmt --check` clean for those packages. `--check-lock` **exit 0 at 258 ops** (sha `b8234660…`). Full workspace suite at 14:44 CET: **24 binaries green, 1 red target — `parity_http_mcp`, S19 Part B's 7 eval actions have no samples** (its fixtures cannot land this session). Three reversal proofs fired (retire-before-publish, the 256 KiB guard, the ledger line). **Six** actions landed, not the 12 the plan named — the slice puts `workflow_runs.*`/`export`/`agent.run`/`inference.chat` at steps 6–9. The tree moved after the suite (S15 landed `0020`/`0027` at 14:53 CET), so the next lane re-runs it. Receipt: `docs/evidence/S13-ENGINE.md` §Session 2 |
| `s15-capability-aggregate` | **S15 steps 1–4 only** — the capability aggregate's schema, seed, domain and store: migration `0020_capability.sql` (five tables per data-arch §2.15 + `version`/timestamps and the 1..20/1..300 CHECKs, `card_type.capability_id`/`procedure.capability_id` nullable, FK constraints on 0021's existing `run` columns), the 17 `catalogue_entry(kind='capability')` rows moved to `seed/capability.json`, `domain::capability`, `store::capability`. **Step 5 (the seven actions) was not in this session; it has since landed** (see the step-5 row) — it was deferred because `parity_http_mcp` was red on 13 peer samples (S13's 6 + S19-B's 7) and S19-B's row then owned that file | `migrations/0020_capability.sql`, `seed/{catalogue,capability}.json`, `crates/store/src/{seed,capability,lib,migrate}.rs`, `crates/store/tests/{capability,capability_seed,s07_schema,s07_seed}.rs`, `crates/domain/src/{capability,lib,catalogue}.rs`, `crates/actions/src/governance/catalogues.rs` (only if the `CatalogueKind::Capability` removal reaches it), `docs/plans/00-INDEX.md` (this row) | 2026-11-09 13:53Z | 2026-11-09 14:20Z — **STEPS 1–4 GATE-GREEN; STEP 5 SINCE PROVEN** (see the step-5 row). Evidence: domain `capability` **7/7**; store `--test capability` **6/6** (four-way RLS on all five tables + the typed-refusal test); `s07_seed` **3/3**; `s07_schema` **3/3** (ledger 1–27); actions `--lib` **51/51**; `--check-lock` **exit 0 at 258 ops** (scope count 61 → 63, no action references them yet). Migrations `0020` + `0027` apply on a fresh DB. ⛔ **Not proven:** the catalogue→capability data move on a pre-existing DB — there is no dev DB on the build host (:5439 refused) and the harness always starts fresh, where the move is a no-op. ✅ **Step 5 (7 actions) built and proven:** the parity sweep is green over all 925 registered actions including the 13 peer samples (S13's 6 + S19-B's 7) — ci-public.yml run `49103281497`, shard 4 PASS 141.871 s, main@0e64230ebc; `python3 scripts/check-registry-invariants.py --root . --check` exit 0. Released to `knowledge-memory-run-wiring` (lease `s15-capability-runtime`, steps 6–13) including the two `pub mod memory;` lines. Workspace fmt is red only on peer files (`integrations/strata.rs`, `eval/grade.rs`, the S16 `measure()` fixture in `store/src/seed.rs`); domain clippy is red on the peer's `memory.rs:244`, not this lane. |
| `build-web-ui-wave2` | **S12 wave 2** — (A) measure/eval screens: Usage & cache, Prompt & procedure audit, Benchmarks, Evals (full interactive, only actions already in the lock); (B) RBAC/provisioning backend: migration `0028`, `tenant_role_scope`/`invite`/`platform_admin`, email-keyed identity rebind, `roles.policy_*`/`invites.*`/`members.remove`/`tenants.*`, licence mint in the tenant wizard; (C) Members/Roles/Platform screens + design delta; (D) `runs.get` + Run detail. **Split tree by module**: owns `apps/web/**`, `docs/design/**`, `crates/store/src/seed.rs` fixtures and new RBAC/run files; shared files (`served-spec.lock.json`, `crates/actions/src/{spec,lib}.rs`, `crates/actions/tests/{registry,parity_http_mcp}.rs`, `crates/api/src/lib.rs`, `crates/store/src/{lib,migrate}.rs`) are taken by targeted `Edit` + re-read before each, with `s15-capability-aggregate` open on disjoint files | `apps/web/**`, `docs/design/**`, `migrations/0028_*`, new `crates/{store,auth,actions,api}` RBAC/run files, `crates/store/src/seed.rs`, `docs/plans/00-INDEX.md` (this row) | 2026-11-09 13:59Z | 2026-11-09 14:11Z — **A1 checkpoint GREEN** (lane continues). Usage & cache live at `/measure/usage` (`inference_usage.report` + `inference_calls.list`): tiles, stacked cache-class chart, per-model/per-caller ratios, prompt-hash table (cache-hostile first), filtered call table; headline ratio is the design's `hits ÷ (hits + misses)`, writes separate, unknown its own bucket. Ledger fixture in `crates/store/src/seed.rs::measure` (12 rows for `dev-a`; `dev-b` stays empty). Verified: wasm32 `check`, strict `clippy -D warnings`, `fmt -p conveyor-web -- --check`; **11/11 Playwright** (3 new: seeded ledger + cache filter, empty tenant, no horizontal page scroll at 1280/390) against the real API + DB. ⚠️ Build path: `cargo leptos build` writes the workspace `target/site`, not `apps/web/target/site`; the dev server serves `apps/web/target/site/pkg`, so sync `target/site/pkg` there — `rbuild --copy-back apps/web/target/site` copies a stale synced tree. No workspace suite (S15 open, CONTRACT §13.1); `served-spec.lock.json` untouched. NEXT: A2 prompt & procedure audit, then A3 benchmarks, A4 evals, then B/C/D. **Checkpoint 2 (2026-11-09 ~15:35Z) — SLICE 1 GREEN**: migration `0028_rbac_provisioning.sql` (tenant_role_scope, invite + invite_self_read, platform_admin, owner→admin with RLS lifted for the rewrite because FORCE RLS made the plain UPDATE match zero rows silently — measured); `Role` loses `owner`; `Session` carries the tenant policy + `is_super_admin`; email-keyed identity (verified email → rebind → invite); SSE topic→scope gate; `/api/me` keeps `active_tenant` when one was selected and answers `null` only for the multi-membership bootstrap. New actions: `roles.policy_get|set|reset`, `invites.create|list|revoke`, `members.remove` (7), with the last-admin guard in a per-tenant advisory lock. Registry **259 actions · 280 ops**, lock sha `6c6906c4…` (S15 regenerated; unchanged by this lane), parity 4/4 with the seven RBAC samples (also fixed S15’s `capability_agents.create` prepare arm, which deleted with a bare `&pg.owner` and matched zero rows under FORCE RLS). Screens: **Members** and **Roles & permissions** built (invite/revoke, role change, last-admin explanation, the role×scope matrix with admin and the kernel fixed, override round-trip, Reset, Advanced raw scope names). Verified: `store` RBAC 7/7, api `rbac_policy` 2/2 (the same member is refused → allowed → refused as the stored override changes), `machine_login` 6/6, `registry` 8/8, `parity_http_mcp` 4/4 when this lane closed its shared window, wasm32 check + strict clippy + fmt, **Playwright 16/16** against a live API (259 actions) + the compose Postgres with the dev seed (fr-test is platform admin; `kata` and `execution` tenants seeded). ⚠️ Two APIs were already listening on :8930 (a peer’s and mine) — this lane verified on :8932 (API) / :8933 (dev server). NOT done on this lane: Platform screen + provisioning client + licences/gitops realm work; A2–A4; `runs.get`; design-doc delta. ⚠️ `parity_http_mcp` went RED after this checkpoint for six **S20** actions (`eval_climbs.{compare,get,list,round,start,stop}`) registered without samples — measured, attributed by the S15 session to the `eval-hillclimb-loop` slice, not this lane. **Checkpoint 3 (2026-11-09, owner-approved plan) — TENANCY SPINE BUILT + ESTATE LIVE; measure screens NOT started.** Estate: `licenses#318` MERGED (migration `090`: `app_issuer(conveyor→fr)` + `api_client(secure-apps, conveyor-backend, fr)`; full unit suite 3619 green before the commit) and `gitops#5145` MERGED (realm-conveyor `conveyor-backend` gains exactly realm-management {manage-users,view-users,query-users,view-realm} + managed secret; secure-apps twin with provision-caller/license-reader/billing-internal, `P7_SHARED` declares provision-caller with fr-backend and billing-internal with billing-service; Deployment env `SERVICE_*`/`PROVISIONING_BASE_URL`/`BILLING_BASE_URL`/`KEYCLOAK_ADMIN_*`; SOPS `keycloak-conveyor-realm-admin`, `keycloak-conveyor-backend`, plus the owner-ruled temporary-password Secret `keycloak-conveyor-admin` folded from the deploy-conveyor-service session). The peer session reconciled Flux and re-applied the realm Job: realm exists, roles + secret converged, owner credential set; pods wait only on `:latest` promotion. **Conveyor code (uncommitted — S20 open):** `crates/auth/{oauth,service,provisioning,keycloak_admin,billing}.rs` + `licence.rs` bearer; `crates/api/services.rs` + config/state; `crates/store/platform.rs` (RLS-scoped list/detail/create/invite); `crates/api/routes/{platform,billing}.rs` (5 + 1 routes, super-admin via `CallerIdentity`); shell fix: a multi-membership caller now defaults to a membership before the manifest call. Verified: auth 44+7+4, `platform_provisioning` **3/3** (super-admin gate, create writes provisioning's id + admin membership, failure writes nothing, billing admin/member isolation), strict clippy + fmt on auth/store/api/web; **Playwright 19/19** against the new binary on `:8934` (web `:8935`), incl. 3 Platform specs; design delta adds the Platform wireframe + Cost & usage panel and removes the Owner column (13 wireframes, no overflow 1280/390). ⚠️ `clippy -p conveyor-server --all-targets` is red on **S20's** `apps/server/tests/eval_support/mod.rs` (3 dead-code fields), not this lane. **NOT done:** A2 prompt audit, A3 benchmarks, A4 evals, `runs.get`; **no conveyor commit** (tree shared with `s20-eval-climb`, which still holds `served-spec.lock.json` — expected final write **293 ops**: S15's `capabilities.get` + this lane's six route ops). **Checkpoint 4 (2026-11-09 ~18:05Z) — owner-approved plan, execution started.** Scope: A2 prompt & procedure audit, A3 benchmarks, A4 evals, then part D `runs.get` + Run detail. Measured at start: **267 actions** live on `:8934` (`eval_audits.*`/`eval_findings.*` do not exist → Planned), **182 dirty paths**, S20 row closed 16:50 but its leftovers remain uncommitted — **no commit this pass**. Owner rulings: eval depth = report + run/sign-off/climb (authoring is a labelled Planned panel); benchmarks = honest control screen (baseline/conveyor arms 409 `arm_not_ready` until S18, never faked; Promote disabled); `runs.get` included after A2–A4. Planned backend deltas: `approvals.list.eval_id` (additive filter — the sign-off tab cannot otherwise list an eval's gates) and `runs.get` (reuses `run::get_run_tx`, `procedure::list_run_steps_tx`, `approval::list_approvals_tx`; no migration). Fixtures: `seed.rs::dev` gains clearly-marked measure fixtures for dev-a only. **Checkpoint 4 COMPLETE (2026-11-09 ~18:55Z) — A2+A3+A4+D BUILT AND VERIFIED.** Screens: `/measure/prompt-audit` (audit list/detail, finding cards with Accept/Reject, open-high footer, cadence editor under `If-Match`, pre-publish `prompt_audits.check`, Run-audit form with the `actions` surface disabled per S16 CCR-7); `/evals/benchmarks` + `/evals/benchmarks/run/:id` (suites, control runs, start gold/empty only, refusal-first compare, case join; baseline/conveyor listed disabled with the 409 reason, Promote disabled); `/evals` + `/evals/:id/:tab` (Cases incl. split pills + draw, Runs with start/cancel/regrade and the 409 gate list, Report with browser-derived means/cost/latency and the test-split refusal, Sign-off across all four gates, Climb; Audit/Interop Planned); `/runs/:id` (steps strip, run_step jobs table with per-attempt rows and verbatim errors, gates, inputs, Cancel) with the run-queue rows now linking to it. Backend: `approvals.list.eval_id` (+ `ApprovalOut.eval_id`; the sign-off tab’s only way to list a gate) and `runs.get` (268th action; `RunDetail` inputs/procedure read + `list_run_steps_detail_tx`). Fixtures: `seed.rs::measure_improve` — one audit with 4 findings + a queued one, suite `verified50-v1` with gold/empty control runs (8 cases each), one eval (version, 6 cases, 2 metrics, split drawn, inputs approved + grading pending, completed run with 6 results, one planned climb); a re-seed restores the two mutated fixtures (finding statuses, the grading gate’s decision row — a pending gate with a decision is a state the product cannot produce). **Verified**: registry 8/8 (268 actions = 254 internal + 14 external), parity_http_mcp 4/4, api lib 30/30, store `prompt_audit` 3/3, strict clippy on store/actions/api `--all-targets` clean, wasm32 check + strict clippy + `fmt -p conveyor-web -- --check` clean, **Playwright 29/29** against the real binary + dev DB (:8936/:8937) incl. 7 measure specs and 3 run-detail specs (cross-tenant 404, 390 px); every new screen browser-checked at 1280 and 390. ⚠️ Two build traps measured: host `check -p conveyor-web` is VACUOUS (the crate is `cfg(target_arch = "wasm32")`), so the real gate is `check/clippy --target wasm32-unknown-unknown --features csr`; and `rbuild --copy-back target/debug/conveyor-server` misses because the binary is `target/debug/conveyor` and slot0 lives at `<repo>/target` — copy `<build-host>:$HOME/build/conveyor/target/debug/conveyor`. ⚠️ `served-spec.lock.json` remains RED (measured `--print-openapi --check-lock` exit 1): changed GET /api/actions + approvals.*; added the six `/api/platform|tenants` routes, `runs.get`, S20’s `eval_runs.regrade` — the last settling lane writes it. ⚠️ The integration snapshot `e92de62` (`lane/train-2026-11-09`, by another session) captured this lane’s work INCLUDING an intermediate `RunStepRecord` carrying `started_at`/`finished_at`, which `clippy -D warnings` rejects (`large_enum_variant` on `Next::Invoke`); the working tree fixes it with `procedure::list_run_steps_detail_tx` (one-line handler swap + store read) — **LANDED 2026-11-09 18:23Z in `0de9fcc`** on `lane/train-2026-11-09`, pushed through `eb9bda2` (whose only extra change is S13’s docs row). **Checkpoint 5 (2026-11-09 18:45Z) — the fix is in the committed tree and gated on it, clean worktree at `0de9fcc`:** `git show 0de9fcc` carries `RunStepDetail` + `list_run_steps_detail_tx` and the `runs_get` swap, with `RunStepRecord`/`RunStepRow`/`RUN_STEP_COLUMNS` stripped of `started_at`/`finished_at`; strict clippy `-p conveyor-store -p conveyor-actions --all-targets -- -D warnings` **green** (42.68 s); `s11_procedure` **11/11**, `registry` **8/8**, `parity_http_mcp` **4/4**. ⚠️ `fmt --check -p conveyor-store/-p conveyor-actions` is red on peer files only (`board/cards.rs`, `board/pull.rs`, `workflow/runs.rs` — measured after `0de9fcc`); neither of this lane’s files appears. **Checkpoint 6 (2026-11-09 18:39Z) — the second wave-2 leftover, surfaced by S13’s workspace gate: the `AppState.services` field (this lane’s Platform work) left `apps/server/tests/rls.rs` and `events.rs` building `AppState` without it (E0063; `clippy --workspace --all-targets -D warnings` exit 101 on exactly that target). Both constructors now call `Services::from_config(&config)` (unconfigured in tests — the `None` per service the state already models). Measured on the working tree: `clippy --workspace --all-targets -- -D warnings` **green** (1 m 22 s), `rls` **5/5**, `events` **2/2**. Uncommitted; rides the next shared-tree commit with this row.** **Checkpoint 7 (2026-11-09 19:40Z) — workspace validation:** `rbuild -- test --workspace --locked --no-fail-fast` = **195/196 binaries green**; the single red at `7d32d80` is `conveyor-api --test externals_declared` (`no_handler_calls_a_service_directly` flagging S15’s `crates/actions/src/integrations/strata.rs`, missing from the test’s exact allowlist — pre-existing, not this lane). The working tree already carries another session’s uncommitted fix (strata.rs added to `ALLOWED`, measured 20:28 local) and that binary is **3/3 green** on it. Nothing of this lane appears in the red. **Checkpoint 8 (2026-11-09 20:05Z) — SHIPPED FOR REVIEW: PR [#5](https://github.com/nonagenticai/conveyor/pull/5)** (`lane/train-2026-11-09` → `main`, non-draft, head `9812c19`, the train’s ONE PR; it supersedes #1 and #2). Verified: `0de9fcc`, `7d32d80` and `8649282` are ancestors of the tip, and the tip’s `crates/store/src/procedure.rs` + `crates/actions/src/control/runs.rs` carry `list_run_steps_detail_tx` while `apps/server/tests/{rls,events}.rs` carry `Services::from_config`. One lane, one PR — no per-wave branch ever existed. |
| `build-web-ui-wave4` | **S12 completion (2026-11-10)** — audit W9/W13 remainder + the deploy piece. Board keyset paging and authoring (projects/cards/lanes/labels/fields, edit+archive under `If-Match`); cockpit card edit + approval decision history (read added); run-detail run tree (read added); process `outputs` (read added); eval authoring (create/update/retire, version freeze, case + metric editors over a `eval_versions.get` metrics read); W10 OIDC harness (`oidc.setup.ts`, two-mode config). Backend: D29 bound-executor readiness (the six blocked specs pass), four read additions, and the same-origin static UI (server fallback + generated `/config.json` + Dockerfile web stage). Verified: **64/64 Playwright** against the server-served site on a fresh reseed, wasm check green, fmt clean; `rbuild --gate` run at the tip. **No PR opened — the owner held CI for the CI-redesign session.** | `apps/web/**`, `crates/{actions,store,domain,api}`, `Dockerfile` | 2026-11-10 10:23Z | 2026-11-10 12:55Z — **BUILT, LOCAL GATE IN FLIGHT**; deploy waits on the owner's go-ahead and the train PR |
| `s15-capability-runtime` | **S15 steps 6–13** — the knowledge/memory runtime half: real `strata_rag` harness (compose `strata` profile), `domain::memory`, `store::memory`, `actions::integrations::strata`, `knowledge.query`, `memory.remember\|recall`, `memory.consolidate` on run completion, run capability/agent wiring + pre-run readiness. **Joins `s15-capability-aggregate`** (steps 1–5, its files untouched until release). New files first; shared files (`crates/actions/src/{spec,lib}.rs`, `actions-derive/src/lib.rs`, `actions/tests/{registry,parity_http_mcp}.rs`, `api/src/lib.rs`, `store/src/{lib,migrate}.rs`, `store/tests/s07_schema.rs`, `served-spec.lock.json`, `docs/plans/00-INDEX.md`) taken only by message, one window, after `s13-engine` (released 2026-11-09 14:58) and coordinated with `build-web-ui-wave2` | new: `crates/domain/src/memory.rs`, `crates/store/src/memory.rs`, `crates/actions/src/integrations/strata.rs`, `crates/actions/src/{knowledge,memory}/**`, `apps/server/src/memory_consolidate.rs`, tests `crates/{domain,store,actions}/tests/{memory*,knowledge*}`, `crates/api/tests/{capability_readiness,run_capability}.rs`, `scripts/strata/**`, `compose.yaml`, `docs/evidence/S15-RUNTIME.md`; after release `crates/actions/src/procedure/runs.rs`, `crates/store/src/run.rs`, `crates/store/src/lib.rs` | 2026-11-09 14:02Z | 2026-11-09 14:55Z — **steps 6–13 core GATE-GREEN; shared set RELEASED.** Built + proven: real strata compose profile (store→ingest→query), `domain::memory` **7/7**, `store::memory` **3/3** (two-tenant RLS + digest-once), `knowledge.query`/`memory.remember`/`memory.recall` registered, run resolution + `409 capability_not_ready` **3/3**, terminal-run `memory.consolidate` **1/1**, parity **4/4 over 243 actions**, registry **8/8**, api lib **29/29**, portfolio **2/2**, `--check-lock` **exit 0 at 264 ops** (sha `9d1150b1…`). Counts **243 actions (230 internal + 13 external) · 63 scopes · 264 ops**. Not done: `capabilities.get` `{ready,blocking[]}` + agent caps refusal (waits on `s15-capability-crud-actions` step 5), and the ignored live-strata `knowledge.query` proof. ⚠️ Workspace fmt/clippy still red on peer files (common/mod.rs, eval_*, seed.rs, store/tests/capability.rs, authn.rs mid-edit); none is this lane. Evidence `docs/evidence/S15-RUNTIME.md`. |
| `s13-engine` (session 3) | **S13 steps 6–7** — the scheduler on `job(kind='workflow.node')`, the three `workflow_runs.*` actions, and node execution (action/procedure/condition/loop/gate) with retry/timeout/idempotency; the two pure gate binaries `workflow_scheduler` + `workflow_nodes`. **Parallel, no queue (owner ruling)**: targeted `Edit` only, re-read before each; S15's `capabilities:*` scopes, S19's eval samples, `apps/web/**` and `eval/**` are not touched. | `crates/workflow/{src/**,tests/**}`, `crates/store/src/workflow/{mod,run}.rs`, `crates/actions/src/workflow/{mod,runs,node}.rs`, `crates/actions/src/control/approvals.rs` (workflow-gate arm only), `apps/server/src/worker.rs` (one arm), `crates/actions/tests/{registry,workflow_runs,parity_http_mcp}.rs` (added samples only), `served-spec.lock.json`, `docs/evidence/S13-ENGINE.md` (§Session 3), `docs/plans/00-INDEX.md` (this row + S13 cell) | 2026-11-09 15:16 | 2026-11-09 15:43 — **slice green**: workflow **40** tests (14/11/6/9); store `s07_schema` 3 + `workflow_publish` 5; actions `registry` 8 / `workflows` 4 / `workflow_runs` 4 / `parity_http_mcp` **4** (the tree-wide red was this lane's and is fixed); api `approval_dual` 4 + `mcp_agent` 2; server `approval_expire` 1 / `procedure_gate` 1 / `procedure_step` 1 / `procedure_reap` 3 / `jobs_kill` 2. Clippy `-p conveyor-workflow -p conveyor-actions --all-targets -- -D warnings` clean. Lock **261 ops**, sha `f29b050d53a9c0c3…`, `--check-lock` OK. Three reversal proofs fired (resume assertion, idempotency key, run-status guard). Receipt: `docs/evidence/S13-ENGINE.md` §Session 3 |
| `bootstrap-conveyor` | **Repo bootstrap + CI, steps 1–3 of 7** (owner-deferred 2026-11-09) — `.gitignore`, `.gitleaksignore`, `git init -b main` + first push, repo secrets, `.github/workflows/ci.yml` (build-only). **Adds two files at the repo root; touches no Rust source.** Shared-file note: `docs/plans/00-INDEX.md` edited by targeted `Edit` only (this row + the deferred section). Steps 4–7 (master DB, gitops manifests, Keycloak, `deploy_namespace`) are a **separate `gitops-production` lane** and are not claimed here | `.gitignore`, `.gitleaksignore`, `.github/workflows/ci.yml`, `docs/plans/00-INDEX.md` (this row + the deferred section) | 2026-11-09 14:26Z | *(open)* |
| `s15-capability-aggregate` (step 5) | **S15 step 5 — the seven capability actions** (`capabilities.list/get/bind_knowledge`, `capability_agents.create/update/list/get`): handlers on the built store/domain, `knowledge.bound` in the same tx, caps + `prompt_ref` grammar refused at write (422), If-Match on update (404/412 from typed store errors), seven parity samples, `AGENT_TOOLS` gains the four reads only, counts and lock **last**. No migration, no new scope, no new event. **Shared-file window taken by message** from `knowledge-memory-run-wiring` (S15 runtime, open); its `knowledge/**`/`memory/**`, S19's `eval/**` and `apps/web/**` untouched | new: `crates/actions/src/capability/**`, `crates/actions/tests/capability.rs`; shared after release: `crates/actions/src/{lib,spec}.rs`, `crates/actions/tests/{registry,parity_http_mcp}.rs`, `crates/api/src/lib.rs`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S15 cell), `docs/plans/slices/S15-capability-knowledge-memory.md` (§11 build record only) | 2026-11-09 15:54 | 2026-11-09 16:25 — **STEP 5 GATE-GREEN.** Seven actions in `crates/actions/src/capability/{mod,views,capabilities,agents}.rs` + `crates/actions/tests/capability.rs` **8/8**: list/get + keyset pagination, bind upsert + `knowledge.bound` in the same tx, caps/`prompt_ref`/`allowed_actions` refused as 422s naming the field, If-Match 404/412 with the current document, duplicate 409, viewer read-only, cross-tenant 404 with zero writes, and the agent-tool surface (four reads in, three writes out). `AGENT_TOOLS` 36 → 40. Counts **259 actions (245 internal + 14 external) · 63 scopes · 280 served-spec ops**, lock sha `6c6906c4…`, `--check-lock` exit 0. Registry **8/8**, actions lib **61**, store capability **6/6**. Two reversal proofs fired: `bind_knowledge` scope → read makes the viewer test fail (200 vs 403); `MAX_ITERATIONS` 20 → 21 makes the 21-cap sample fail (500 vs 422 — the DB CHECK, exactly what the domain refusal prevents). Fixed this lane's `assert_eq!(x, false)` clippy in `store/tests/capability.rs`. ✅ **The step-5 red is cleared**: the RBAC lane's seven samples (`invites.*`, `members.remove`, `roles.policy_*`) now exist, and the shared sweep is green over all 925 registered actions including S13's six `workflows.*` and S19-B's seven `eval_*` — `parity_http_mcp` PASS, ci-public.yml run `49103281497`, shard 4, PASS 141.871 s at main@0e64230ebc; `python3 scripts/check-registry-invariants.py --root . --check` exit 0. Repairs found on the way: `seed::catalogue` no longer imports capabilities — `seed::seed_catalogue(pool, slug)` is the capability-aware importer the tests must call. Not built: `capabilities.get {ready, blocking[]}` (the runtime lane's step-12 item, now unblocked) and the live-strata knowledge proof. |
| `s13-engine` (session 4) | **S13 step 8** — `agent.run` (internal, pure capped loop: 8/20 turns, 20/50 tool calls, 300 s, depth 0; typed `agent.turn_limit` / `agent.tool_limit` / `agent.timeout`, never silent) + `inference.chat` (external, inference-router, `captures_usage`), the publish rule that refuses a workflow node naming `inference.chat` directly, the step-executor renderer (`capability_agent` → `{model, messages, tools, max_turns, prompt_ref}`; CONTRACT §17 puts it in the step executor, not the loop) and `capability_agent_id` through `workflow_runs.start` + `WorkflowRunContext`. No new scope, no migration, no event. **Split tree by message**: `s15-capability-crud-actions` keeps `actions/src/{spec,lib}.rs`, `registry.rs`, `parity_http_mcp.rs`, `served-spec.lock.json` until its "shared free"; S15's `knowledge/**`, `memory/**`, `procedure/**`, `integrations/strata.rs` and S19's `eval/**` untouched | `crates/workflow/{src/agent.rs,src/definition.rs,src/lib.rs,tests/{workflow_agent,definition_validate}.rs}`, `crates/actions/src/workflow/{agent,runs,node}.rs`, `crates/actions/src/integrations/inference.rs`, `crates/actions/tests/agent_run.rs`, `crates/store/src/workflow/run.rs`, then the shared set by message | 2026-11-09 16:00 | 2026-11-09 16:40 — **slice green for step 8**: workflow `workflow_agent` **10/10** + `definition_validate` **15/15**; actions `agent_run` **1/1**, `agent_run_resolved` **1/1**, `workflow_runs` **4/4**, `registry` **8/8** at `EXPECTED 259`, `parity_http_mcp` **4/4**, lib **61/61**; store `workflow_publish` **5/5** + `s07_schema` **3/3**; `clippy -p conveyor-workflow -p conveyor-actions --all-targets -D warnings` and `-p conveyor-store --lib` exit 0; fmt `--check` exit 0. Five reversal proofs fired. ⚠️ Two reds measured during the pass and both resolved by their owners before release, re-measured: `--check-lock` **exit 0** at 280 ops sha `6c6906c4…` (the one-op drift was S15's reversal window), and `machine_login` **6/6** (web-ui-wave-2-rbac's `/api/me` `active_tenant: null` bootstrap, fixed). ⚠️ `cargo fmt -p conveyor-store` also reformatted the peer-owned `store/src/seed.rs` (formatting only; owner told). Receipt: `docs/evidence/S13-ENGINE.md` §Session 4 |
| `s13-engine` (session 5) | **S13 step 9** — trace export + `admin trace-diff`: the pure `trace` module (masked hashes, effect projection, last-attempt collapse), the `run_step` trace read, `workflow_traces.export`, the file-only `admin trace-diff`, and the writer hash policy. **Joins session 4's lane** (step 8 released 16:40; its files are now free). New files first; the shared set (`registry.rs`, `parity_http_mcp.rs`, `api/src/lib.rs`, `served-spec.lock.json`) is taken **last**, after the RBAC lane's seven samples | new `crates/workflow/src/trace.rs`, `crates/workflow/tests/{workflow_trace,trace_diff}.rs`, `crates/store/src/workflow/run_step.rs`, `crates/store/tests/workflow_trace.rs`, `crates/actions/src/workflow/trace.rs`, `crates/actions/tests/workflow_trace_export.rs`, `apps/server/src/admin/{mod,trace_diff}.rs`; edits `crates/workflow/src/lib.rs`, `crates/store/src/workflow/mod.rs`, `crates/actions/src/workflow/mod.rs`, `apps/server/src/{lib,main}.rs`, `crates/actions/src/workflow/node.rs` + `crates/store/src/workflow/run.rs` (writer policy); then the shared set; `docs/evidence/S13-ENGINE.md`, this row | 2026-11-09 16:24 | 2026-11-09 16:52 — **slice green for step 9's code**: `workflow_trace` **7/7** + `trace_diff` **7/7**; store `workflow_trace` **2/2** (two-tenant RLS); action `workflow_trace_export` **4/4**; `conveyor-workflow`/`conveyor-store` clippy clean; this lane's files fmt clean; `admin trace-diff` proves **0 / 1 / 2** on `fixtures/trace-diff/`. Registration landed for `workflow_traces.export` (`EXPECTED` 260, api 260, one parity sample). ⚠️ S20 then pushed api 266 + its clippy fix and handed the lock over: `parity` **4/4**, `registry` **8/8**, api lib **29/29** at **266**; this session wrote `served-spec.lock.json` at **287 ops**, sha `47550345…`, copied it back, and **`--check-lock` exit 0** (after `s13-agent-inference-nodes` fixed its in-flight `prompt.rs`; its prompt work adds no actions/scopes and it will not regenerate the lock). Receipt: `docs/evidence/S13-ENGINE.md` §Session 5. |

| `s20-eval-climb` | **S20 — eval hillclimb, Part A + Part B** (A1–A5 new files, B1–B5, shared pass, matrix turn). New: `crates/domain/src/eval/climb.rs`, `crates/store/src/eval/climb.rs`, `crates/actions/src/eval/{climbs,run_core}.rs`, `crates/{domain,store}/tests/eval_climb_*`, `crates/actions/tests/eval_{climb_gate,compare,stall,cost_walk,regrade,final}.rs`, `migrations/0029_s20_eval_climb_report.sql`. Shared, **after release**: `crates/actions/src/{spec,invoke,mcp,agent_surface}.rs` + `board/events.rs`, `crates/actions/tests/{registry,parity_http_mcp}.rs`, `apps/server/src/worker.rs`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S20 cell), `docs/evidence/S20.md` | 2026-11-09 15:22 | 2026-11-09 16:50 — **Part A + Part B green.** **247 actions on this branch · 33 eval actions · 30 events · lock RED, not written** (four attributable causes: this lane's `eval_runs.regrade`, the `GET /api/actions` hash, S15's `capabilities.get` change and the tenancy lane's six `/api/platform|tenants` routes — the last two are **uncommitted peer code**, so writing the lock here would bind this branch to registrations it does not contain; expected **294** when all three settle). Binaries: `eval_regrade` 5, `eval_compare` 2, `eval_stall` 1, `eval_cost_walk` 1, `eval_climb_gate` 7 (incl. the split proof), `eval_final` 1, `eval_runs` 4, `registry` 8, `parity_http_mcp` 4, server `eval_runner` 5, `eval_jobs` 3, domain rules 22, schema 2, api count 1. **Six more defects execution found** (all fixed, all in `docs/evidence/S20.md`): the stall gate was unreachable (a categorisation round reset the streak), a cost climb measured no cost and its guardrail passed vacuously, `advance_lever` was never called, a cost walk's winner was picked by quality, and `eval_climb.round_completed` fired only at `stop`. Plus the regrade's two: the tick counted only `eval.case.run`, and the transcript stored no output to re-grade. **Not this lane:** the `AGENT_TOOLS` grant set stays one contract (no retirement), the lock (last lane to settle), screen 21 (S12). |
| `s13-agent-inference-nodes` | **S13 step 8's two open items + the owner's prompt ruling (2026-11-09)** — (1) `procedure.step` drives `agent.run` through one shared seam (no more typed 409); (2) migration `0030_prompt_catalogue.sql` (`prompt` + `prompt_section`, RLS) + the domain/store/actions three-source compiler + per-tenant seeds; (3) **all three prompt surfaces** resolve through it (`agent.run` resolved path, copilot, prompt audit); (4) `S21-message-construction.md` + SPEC D27 + CONTRACT §17 amendment; (5) the fmt-slip rule recorded. **No new action, no new scope** — the served spec is **not** regenerated here; S20's `lib.rs` count 260 → 266 and the lock 280 → 287 stay its open item. ⛔ Not `workflow/node.rs`'s step-9 trace edits, `eval/**` (S20), `knowledge/**`/`memory/**` (S15), `apps/web/**` (S12) | `migrations/0030_prompt_catalogue.sql`, `crates/domain/src/prompt.rs`, `crates/store/src/{prompt.rs,prompts/**,seed.rs}`, `crates/actions/src/prompt/**`, `crates/actions/src/{procedure/step.rs,workflow/agent.rs,prompt_audit/mod.rs}`, `crates/api/src/copilot/turns.rs`, `apps/server/src/prompt_audit_run.rs`, their tests, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `docs/plans/slices/S21-message-construction.md`, `docs/SPEC.md`, `docs/evidence/S13-ENGINE.md` | 2026-11-09 17:19 | **lane gate green on the touched set**: domain **209**; store `prompt_catalogue` **3/3** + `s07_schema` **3/3** (ledger through **30**); actions `lib` **61** · `registry` **8** · `parity` **4** · `agent_run` **1** · `agent_run_resolved` **1** · `procedure_agent` **1** · `procedure_agent_resolved` **1** · `prompt_compile` **2** · `procedure_step` **14**; api **13** across 11 binaries; server `prompt_audit_run` **2/2**; `clippy -D warnings` clean on domain/store/actions/api; fmt clean on this lane's files. ⚠️ Two reds **named, neither this lane**: `--check-lock` on `capabilities.get` (S15 step 12 in flight — the lock stays 287 ops, sha `47550345…`) and `clippy -p conveyor-server` on S19's `tests/eval_support` dead code. Receipt `docs/evidence/S13-ENGINE.md` §Session 6; S21 design written |
| `s15-capability-readiness` | **S15 step 12 — readiness** (joining `s15-capability-aggregate` step 5): `capabilities.get` gains `{ready, blocking[]}` and the pre-run guard, the GET and the executor's prompt refusal share ONE `Readiness`/`FieldError` projection. **No new action, scope, event or migration** — action/scopes/table counts unchanged; `capabilities.get`'s output schema and its 15 s → 30 s timeout move the served-spec lock (one `--write-lock` at this lane's gate, then S20's last-settling pass). **Depends on `s13-agent-inference-nodes`' live prompt catalogue** (`store::prompt::get_prompt_tx`) for `prompt_ref` resolvability — read-only; this lane does NOT edit `crates/actions/src/prompt/**`, `crates/domain/src/prompt.rs`, `crates/store/src/prompt.rs`, `crates/store/src/prompts/**` or `migrations/0030`. ⛔ Not `eval/**` (S20), `registry.rs`/`parity_http_mcp.rs` (S20's last pass), `apps/web/**` (S12) | new: `crates/actions/src/capability/readiness.rs`, `crates/api/tests/capability_readiness.rs`, `docs/evidence/S15-READINESS.md`; edits: `crates/domain/src/capability.rs`, `crates/actions/src/capability/{mod,views,capabilities}.rs`, `crates/actions/src/procedure/runs.rs`, `crates/actions/src/spec.rs` (`FieldError` `JsonSchema`), `crates/actions/tests/{capability,run_capability}.rs`, `docs/plans/slices/S15-capability-knowledge-memory.md`, `docs/plans/00-INDEX.md` (this row + S15 cell only), `served-spec.lock.json` (one write) | 2026-11-09 17:05 | 2026-11-09 17:35 — **GATE-GREEN (targeted)**. `capabilities.get` returns `{ready, blocking[]}` and `procedure_runs.start` refuses on the same one projection (`readiness_fields` → `Vec<FieldError>`); the empty-leaves guard is fixed; `prompt_ref` resolvability reads S13's prompt catalogue (retired counts as unresolved). No new action/scope/migration: **266 actions · 40 AGENT_TOOLS**. Evidence: domain readiness **6/6** (2 this lane); actions `capability` **9/9**, `run_capability` **3/3**; api `capability_readiness` **3/3** + its live missing-pack case **1/1** (`--ignored`, real strata on the dev box); `registry` **8/8** at `EXPECTED 266`; scoped clippy + rustfmt clean. Two reversal proofs fired (delete the `Ok(empty)` arm → unit red; delete the `action_not_registered` branch → GET red **and** start returns **201** instead of 409). Carried `0020` catalogue→capability move proof closed on a real pre-existing row. External reds, attributed: workspace clippy on `crates/actions/tests/approval_expired.rs:87`; crate fmt on the tenancy lane's invite test; `parity_http_mcp` on S20's `eval_runs.regrade` sample; `--check-lock` = **changed `capabilities.get`** (this lane) + **6 added platform/tenant routes** (tenancy lane in flight) → the last settling lane writes **293 ops**. Receipt `docs/evidence/S15-READINESS.md`; build record S15 §13. Tree free |
| `improve-01` (session 2) | **The lane's two unclaimed review findings** (its receipt §Open, both re-measured present in the current tree): (1) **F4** `project_requests.promote` declares only `requests:write` while creating a project and board — a member-granted scope reaching admin-only `projects:write` behaviour; (2) **S14** `record_decision_tx` guards only `status='pending'` and never `expires_at`, so an expired gate can still be decided before the sweep — and copilot proposals **are** created with a TTL (`turns.rs:158`). Each fix gets a test that fails by reversal. No new action, no migration expected; S14 is a store WHERE clause plus an error mapping. ⛔ Not `capability/**` (S15 step 12), `eval/**` (S20), `knowledge/**`/`memory/**` (S15) | `crates/actions/src/governance/requests.rs`, `crates/store/src/approval.rs`, their tests, `docs/evidence/IMPROVE-01.md`, this row | 2026-11-09 17:35 | **released — nothing applied.** Both items were already **closed by owner rulings** recorded in this lane's own receipt (the 12:39 disposition table) and the decision register: **F4** — `requests:write` is defined as "create, decide and promote" (`00-INDEX:976`, approved); **S14** — approvals never expire, and the copilot's `PROPOSAL_TTL_HOURS` was removed (`api/src/copilot/turns.rs:158` is `expires_at: None`). Both fixes were implemented and green (F4: member **403** vs admin **200**, reversal fired and a project was created; S14: an expired decide refused **409**, reversal approved it) and then **reverted** on reading the disposition table — a code-present finding is not an open finding. No code change landed; no migration; counts unchanged (**266 actions · 287 ops**). ⚠️ The lane's receipt, not the code, is the disposition record: read it before re-fixing anything here |
| `s13-trace-fixtures` | **S13 steps 10–13** — record the three legacy traces from the live n8n before its history prunes (`fixtures/{a,b,c}.old.jsonl` + `executions.json` + `SHA256SUMS`), the **flatted → `TraceRecord` projection in Rust** (`crates/workflow/src/n8n.rs`, `--old-workflow` behind `admin trace-diff`), re-author A/B/C and prove the diffs (exit 0, or a ledger row carrying both hashes — §5.4), `fixtures/gate5.json` (the §7 harness body, currently missing), and the first rows of `parity/n8n-dispositions.tsv`. **Joins `s13-agent-inference-nodes`**: its `prompt/**`, `migrations/0030`, `procedure/step.rs` and `workflow/agent.rs` are not touched. **No action, scope, route or migration** — the served-spec lock is not written here | new `crates/workflow/src/n8n.rs`, `crates/workflow/tests/workflow_n8n.rs`, `fixtures/{a,b,c}.old.jsonl`, `fixtures/{executions.json,SHA256SUMS,gate5.json,a.flow.json,b.flow.json,c.flow.json}`, `parity/n8n-dispositions.tsv`; edits `crates/workflow/src/{lib.rs,trace.rs}`, `apps/server/src/admin/trace_diff.rs`, `docs/evidence/S13-ENGINE.md`, `docs/plans/00-INDEX.md` (this row + S13 cell) | 2026-11-09 16:31Z | **Step 10 + the projection GATE-GREEN; steps 11–13 BLOCKED on an owner decision.** Built: three recorded fixtures (`a` cap.analysis.consult 1218441 · `b` wip.pull 1218451 · `c` cap.testing.consult 1218449) with their workflow snapshots, hashes and provenance; `crates/workflow/src/n8n.rs` (flatted decode with cycle/depth bounds, `project_execution` → §5.4 records, source-linked input hashes, `unmapped` refused by the CLI); `admin trace-diff --old-workflow`; `parity/n8n-dispositions.tsv` (3 rows, no header — step 15's `wc -l`=348 stays the gate). Proof: `rbuild -- test -p conveyor-workflow` **78 green** (lib 4, definition_validate 15, engine_advance 11, trace_diff 7, workflow_agent 10, **workflow_n8n 9**, workflow_nodes 6, workflow_scheduler 9, workflow_trace 7); `clippy -p conveyor-workflow --all-targets` and `-p conveyor-actions --lib` and `-p conveyor-server --lib --bins` clean; `rustfmt --check` clean on exactly the touched files; CLI exit **1** with four named deltas on fixture A and exit **2** naming the unmapped `planka` comment/list node. ⛔ **Not built, and why:** `fixtures/gate5.json`, the three `.flow.json` definitions and their zero-delta proof. §5.4 compares `input_hash`/`output_hash`, and the old node's payload is the external system's row (RM `projects.get` 62 keys incl. `planka_list_ids`/`it_inputs`; the conveyor answers `ProjectView{project, boards}`) — masking cannot reconcile two schemas, so an exit-0 A/B/C diff is unattainable without an owner ruling on hash normalisation. `diff_records` was NOT relaxed and no hash was hand-edited. ⚠️ Fixture C was re-picked three times: `bug_analysis.DOING` has only error executions, and `project_start_request_analysis.DOING` runs a `planka` comment/list node that has **no conveyor action** — a flow with an unmappable node is not a fixture. ⚠️ A duplicate `TraceRecord` import this lane introduced in `crates/actions/src/workflow/trace.rs` was removed before it reached the gate; **the remover is not established** — `s13-agent-inference-nodes` measured it at 17:35 and deliberately left the file alone (it is this lane's), and corrected an earlier credit to it (recorded in the receipt). No action, scope, route or migration — no lock write; `--check-lock` stays S20/S15's. |
| `s13-trace-gate` (was `record-n8n-trace-diffs`) | **S13 steps 11–13 — the trace gate, after the owner threw out the cross-system hash rule** (joins `s13-trace-fixtures`): implement `DiffMode::{SameSystem,Migration}` + the CLI's `--old-workflow` selection, author `fixtures/gate5.json` (5 effects + gate park/resume) and `fixtures/{a,b,c}.flow.json`, prove the three A/B/C diffs exit 0 against the recordings, and run the §7 harness. **No action, scope, route or migration** — no served-spec lock write. ⛔ Not `fixtures/gate5`'s retry assertion (corrected: a 5xx defers by design; retry-succeeds is the scheduler test's), not `eval/**` (S20), not `apps/web/**` (S12), not S15's prompt files | `crates/workflow/src/trace.rs`, `crates/workflow/tests/trace_diff.rs`, `crates/actions/src/workflow/trace.rs` (re-export), `apps/server/src/admin/trace_diff.rs`, `crates/actions/tests/n8n_migration.rs` (new), `fixtures/{gate5.json,a.flow.json,b.flow.json,c.flow.json}` (new), `docs/plans/slices/S13-n8n-engine.md`, `docs/evidence/S13-ENGINE.md`, `docs/plans/00-INDEX.md` (this row + decision register + S13 cell) | 2026-11-09 17:05Z | **released 2026-11-09 ~17:45Z — gate green on the built scope.** Landed: `DiffMode` + CLI selection (`trace_diff` **11/11**); `fixtures/gate5.json` + `fixtures/{a,b,c}.flow.json`; `crates/actions/tests/n8n_migration.rs` **3/3** (A/C agent flows, B conditional + reorder negative, gate5 park/resume/move) against both the reviewed `Expected` and the old projection; the §7 shell harness **GATE5_OK** (fresh PG 5441, binary on 8938, 5 effects, diff 0/1); **`parity/n8n-dispositions.tsv` = 348 rows** (280 matrix · 54 procedure · 2 platform-job · 12 retire); `docs/decisions/0002-editor.md` (fallback A). ⛔ **Fixed a real defect the harness found:** the tick key `<run>:tick` collided with the running job that enqueues it (live-dedupe index counts `running`), so a deployed run executed one node and stalled — now `<run>:tick:<run_step count>` and `crates/store/tests/workflow_tick.rs` **1/1** proves the successor is inserted while the current job is live. ⛔ **Steps 14–15 blocked on missing plumbing** (no inbound webhook→procedure, schedule→procedure, `run.failed` consumer, or `fr.*`/coach actions — the five flows pulled from n8n: 32/14/14/14/15 nodes); **15b** (retire 348 live flows) is S14 P1's precondition, not run before cutover. Evidence `docs/evidence/S13-ENGINE.md` §Session 8. |
| `s21-message-construction` | **S21 step 1 — budgeted compile + the role component** (joining the built D27 seam from `s13-agent-inference-nodes`). The recipe names a `budget_chars` per section and per prompt; the renderer measures every section (and the whole prompt) and **refuses with the measured size, never truncates**; a new `role` source renders the capability binding's intended role (`capability_agent.params->>'role'`); the renderer enforces the §4 trust order (instructions → procedure → capability/role → knowledge → project/card). **No new action, scope or route** — the served spec and `served-spec.lock.json` are untouched (S20 owns them). Also fixes a red already in the tree: `crates/store/src/migrate.rs`'s embedded-set test ends at 29 while `0030` is on disk (the prompt-catalogue lane updated `s07_schema.rs` only). Deferred by the slice itself: the `plan` projection (§6, "a later S21 step"), tenant-authored recipes (needs a CRUD surface) and memory selection | new: `migrations/0031_s21_prompt_budget.sql`, `docs/evidence/S21-BUDGET.md`; edits: `crates/domain/src/prompt.rs`, `crates/store/src/{prompt.rs,seed.rs,migrate.rs}`, `crates/store/tests/{prompt_catalogue.rs,s07_schema.rs}`, `crates/actions/src/prompt/mod.rs`, `crates/actions/tests/{prompt_compile.rs,procedure_agent_resolved.rs}`, `docs/plans/slices/S21-message-construction.md`, `docs/plans/00-INDEX.md` (this row + S21 cell + migration sequence) | 2026-11-09 | 2026-11-09 — **STEP 1 GATE-GREEN (targeted)**: domain prompt **6/6** · store lib **37/37** (ledger through **31**) + `prompt_catalogue` **4/4** · actions `prompt_compile` **4/4** + `procedure_agent_resolved` **1/1** · `clippy -D warnings` on domain/store/actions all-targets exit 0 · four reversal proofs fired (section budget, prompt budget, role arm, trust sort) · independent deep audit YES, its two non-blocking findings closed. No action/scope/route/lock change. Receipt `docs/evidence/S21-BUDGET.md` |
| `s13-trace-gate-behaviour` | **S13 step 11's gate, second limb — the reviewed expectation** (builds ON `record-n8n-trace-diffs`'s landed `DiffMode::{SameSystem,Migration}`; nothing of it is reverted): `crates/workflow/src/expect.rs` (the `Expected` schema, `derive` from the recorded execution + the authored flow, `compare` through the one diff path, `end_state_matches`), `fixtures/{a,b,c}.expected.json` (node ids = the conveyor flow's ids, `old_node_id` as provenance, end_state fail-closed), `trace-diff --expect`, the hand-reviewable derivation proved by a test that re-derives every committed file. **No action, scope, route or migration** — no served-spec lock write. ⛔ Not `crates/actions/tests/n8n_migration.rs`, `fixtures/{gate5,a,b,c}.flow.json`, `parity/n8n-dispositions.tsv` or `docs/evidence/S13-ENGINE.md` (the peer's) | `crates/workflow/src/{trace.rs,expect.rs,lib.rs}`, `crates/actions/src/workflow/trace.rs` (re-export), `apps/server/src/admin/trace_diff.rs`, `crates/workflow/tests/trace_expect.rs` (new), `fixtures/{a,b,c}.expected.json` (new), `docs/plans/slices/S13-n8n-engine.md` (§5.4), `docs/evidence/S13-TRACE-EXPECT.md` (new), `docs/plans/00-INDEX.md` (this row) | 2026-11-09 18:15Z | 2026-11-09 18:52Z — **GATE-GREEN (this unit)**: `test -p conveyor-workflow` all green (trace_expect **6/6**, trace_diff **11/11** — the peer's, unchanged, workflow_n8n **9/9**); clippy `-D warnings` exit 0 on workflow `--all-targets`, actions `--lib`, server `--bins`; rustfmt clean on the five touched files; CLI `trace-diff --expect` exit **0** on the recorded path and exit **1** with a named delta when one effect is mutated; the committed expectations re-derive exactly. No action/scope/migration — counts unchanged. ⚠️ `--check-lock` is **red on peers' in-flight entries only** (changed `capabilities.get` + `GET /api/actions`; added `eval_climbs.*`, `eval_runs.regrade`, `eval_signoffs.*`, `/api/platform/tenants*`) — not this unit; the lock stays S20/S15's to write. Receipt `docs/evidence/S13-TRACE-EXPECT.md` |
| `s19-eval-build-c` | **S19 Part C steps 13–17 — report, audit, interop** (successor to `s19-eval-build-a/b`, recorded *unclaimed* at `00-INDEX.md:210` and `docs/evidence/S19-B.md:90`). This session builds **step 13 `eval_runs.report` only**: per-metric mean + CI, noise floor `1/sqrt(n·reps)`, headroom, per-tag breakdown, error/truncation counts, cost priced from `eval_case_result`/`eval_attempt_error` usage and the frozen version's prices. No table, no migration, no new scope, no worker arm. **Branch `lane/s19-eval-build-c`** based on `b7c7e8b` (main's bootstrap snapshot predates S19-B's driver tests); rebases onto main when PR #2 merges. **Split tree**: new `crates/actions/src/eval/report.rs`, `crates/actions/tests/eval_report.rs`; the store reads and S20's price helpers reused (`run_core::all_results`, `climbs::{price_usage,tokens_of}` made `pub(crate)`), no new store module; shared set only at the end — `crates/actions/src/{eval/mod,spec}.rs` (`AGENT_TOOLS` only), `crates/actions/tests/{registry,parity_http_mcp}.rs`, `crates/api/src/lib.rs` count. `served-spec.lock.json` stays the settling lane's; `apps/web/**` (S12), `apps/server/**`, `migrations/**` untouched | new: `crates/actions/src/eval/report.rs`, `crates/actions/tests/eval_report.rs`, `docs/evidence/S19-C.md`; edits: `crates/actions/src/eval/{mod,climbs}.rs`, then the shared set; this row + the S19 cell | 2026-11-09 17:40Z | 2026-11-09 18:35Z (step 13) · 2026-11-09 19:05Z (**Part C complete**) · merged with the train at `7d32d80` — **steps 13–17 gate-green**: `eval_report` **5/5**, `eval_audit` **4/4**, `eval_controls` **3/3**, `eval_audits` **2/2**, `eval_roundtrip` **1/1**, `registry` **8/8** at **276**, `parity_http_mcp` **4/4**, api lib **30/30**, workspace `clippy --all-targets -D warnings` **exit 0**, `fmt --all --check` clean, **`--check-lock` exit 0 with the lock written at 304 ops**. Seven new actions (`eval_runs.report`, `eval_audits.start|get|list`, `eval_findings.list|decide`, `eval_runs.export`), one job kind `eval.audit.run`, one schedule row `eval.prune`, `AGENT_TOOLS` 43. No migration. Receipt `docs/evidence/S19-C.md`; PR #3, stacked on the train |
| `s13-named-flows` | **S13 steps 14–15b, 16–17 — finish the lane** (owner order 2026-11-09, this session): re-author the four named flows + `kata.open` with their real branches; one trigger seam (inbound hook route, `workflow.start` worker kind + `schedules.upsert` payload, `run.failed` → `err.card`); `cards.comment` service author; one new action `cards.list`; dispositions targets refined; the 15b retirement script + dry-run; step 16 decision cited; the step-17 gate. **No migration, no table.** | Split tree: new `crates/api/src/routes/hooks.rs`, `crates/api/tests/{named_flows,kata_open}.rs`, `fixtures/named/**`, `seed/workflows/named.json`, `scripts/retire-n8n-flows.sh`; edits: `crates/actions/src/workflow/runs.rs`, `crates/actions/src/board/cards.rs`, `crates/actions/src/{views,handlers}.rs`, `crates/api/src/{lib,config}.rs`, `apps/server/src/worker.rs`, `crates/store/src/{run.rs,workflow/run.rs,schedule.rs,seed.rs}`, the two run.failed emitters, `parity/n8n-dispositions.tsv`, `docs/evidence/S13-ENGINE.md`, `docs/plans/00-INDEX.md` (this row + S13 cell) | 2026-11-09 17:57Z | 2026-11-09 18:30Z — **GATE-GREEN (this lane)**: named_flows 6/6, kata_open 1/1, registry 4/4 (269 actions, (255,14)), parity_http_mcp 8/8, api lib 30/30, `--check-lock` exit 0; workspace **clippy --all-targets -D warnings exit 0**; `fmt --all --check` red only on S19/S20 eval files. 15b's dry run blocked on the missing N8N_API_KEY; the flip is S14 P1. Released |
| `docs-process-model` | **docs only, no code** — the process model: the DAG is retired; capability → process (stored as `procedure`) → task/tool; the run tree; the care-bus port; per-type processes; `projects.create` absorbs the start. Edits SPEC D6/D20/D22 + §2/§5.2/§5.5–§5.7/§6/§8/§10/§11; CONTRACT §1/§3/§6/§7/§17/§21; DATA-ARCH §2.12–§2.16/§3.2/§5/§8; the S11/S12/S13/S14/S15/S02/S03/S06 slices + S17/S18 pins; the 0002 editor note | `docs/SPEC.md`, `docs/plans/{00-INDEX,01-CONTRACT,02-DATA-ARCHITECTURE}.md`, `docs/plans/slices/**`, `docs/decisions/0002-editor.md` | 2026-11-09 | 2026-11-09 — **docs gate green**: every slice plan has §1–§10, front-matter parses, every `slices/…` link resolves, S13's gate block is `bash -n` clean, and only `docs/**` changed — **no code, no migration, no lock** |
| `s21-plan-outputs` (session `capability-readiness-guard`) | **S21 step 2 — the plan projection over declared step outputs** (owner ruling 2026-11-09: add the declaration, then write the spec lock and land the train): migration `0032` (`procedure_step.outputs`), `conveyor_domain::plan` (`project` + `findings`: undeclared output path, a producer with `on_error=continue` whose value may be absent, a self/forward reference, a gate whose catalogue expiry cannot be read, an unreachable step), publish refuses `422 procedure.plan_invalid`, `StepIn`/`StepOut` gain the member. **No new action, scope or route**; the served spec moves only on the six `procedures.*` operations. ⛔ Not `crates/actions/tests/{registry,parity_http_mcp}.rs`, `eval/**` (S20's), `crates/store/src/run.rs` and `crates/workflow/**` (the S13 lanes') | `migrations/0032_s21_plan_outputs.sql`, `crates/domain/src/{plan,procedure,lib}.rs`, `crates/store/src/{procedure,migrate}.rs`, `crates/store/tests/{s07_schema,s11_procedure}.rs`, `crates/actions/src/procedure/{views,mod,procedures}.rs`, `crates/actions/tests/procedure.rs`, `docs/plans/slices/S21-message-construction.md`, `docs/evidence/S21-PLAN.md`, `served-spec.lock.json` | 2026-11-09 18:45Z | 2026-11-09 20:33Z — **GATE-GREEN (this unit AND the workspace)**: domain plan **14/14**, store `s11_procedure` **11/11** + `s07_schema` **3/3**, actions `procedure` **12/12** and `procedure_step` **14/14**, clippy `--workspace --all-targets -- -D warnings` **exit 0**, **eight** reversal proofs fired; the served-spec lock regenerated over the WHOLE tree (**287 → 297 ops**, `--check-lock` exit 0); `test --workspace --locked --no-fail-fast` **exit 0, zero failing binaries** (196 targets). Reaching green cleared, besides this slice: a stale tenancy `/api/me` test (the switcher bootstrap is 200 + list; CONTRACT §9 now says so), S15's `integrations/strata.rs` missing from `externals_declared`'s exact allowlist, and the `scripts/db-roles.sql` cluster-wide ALTER ROLE race (`XX000 tuple concurrently updated`, 27 targets in one run — now serialised by a transaction-scoped advisory lock). The first suite run also died `StorageFull` at the build host's **7 GiB** free; three cold conveyor slot caches were pruned (77 GiB). ⚠️ `fmt --all` remains red on four S19/S20 eval files only, none of them this lane's. Commits `0de9fcc` → `8649282` on `lane/train-2026-11-09` (pushed); **no PR opened** — the train's single merge belongs to bootstrap. |
| `s18-kata-improvement` | **S18 — the kata improvement loop, steps 1–4.** This lane builds **the trend** (`benchmark_runs.trend`, a query — no table, no event), the `compare_two_tx` shared with `benchmark_runs.compare`, the **`conveyor` arm's door** (`benchmark_runs.start` takes an active `capability_agent` and pins `subject_version`), **the producer** (`benchmark.case.produce`: one `agent.run` per case), and **the improvement verdict** (`benchmark.improvement.run`, enqueued by `benchmark_runs.start` given a `baseline_run_id`). One migration, `0034`, adds the columns those three facts need. The `procedure` producer is refused at the door (a procedure run is card-scoped); the `baseline` arm is still S17's. Base `008f8f8`. Split tree by message: takes `crates/actions/src/benchmark/**`, `crates/store/src/{benchmark,migrate,inference}.rs`, `crates/domain/src/inference.rs`, `crates/actions/src/{invoke.rs,inference/**,benchmark/**}`, `apps/server/src/{benchmark_worker,benchmark_producer,benchmark_improvement,eval_runner,worker,lib}.rs`, the benchmark/inference tests, `migrations/0033-0034`, `served-spec.lock.json`, and this row + the S18 cell | `crates/actions/src/benchmark/{mod,runs,trend}.rs`, `crates/store/src/benchmark.rs`, `crates/api/tests/{benchmark_trend,benchmark_arm}.rs`, `apps/server/src/{benchmark_producer,benchmark_improvement}.rs`, `migrations/{0033_d23_eval_caller,0034_s18_kata_arm}.sql`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S18 cell), `docs/evidence/{S18-A,S18-B,D23-EVAL-CALLER}.md` | 2026-11-09 20:58Z | 2026-11-09 — **STEPS 1–4 GATE-GREEN, released.** `benchmark_runs.trend` registered (**277** actions, (263, 14)); one `compare_two_tx` shared with `benchmark_runs.compare`; S18 §9.4 enforced before any number. The `conveyor` arm's door (`409 arm_not_ready` before the first case), the producer job (`benchmark.case.produce`) and the improvement job (`benchmark.improvement.run`) are built, plus D23's amendment (`caller_kind='eval'` + `inference_call.eval_run_id`). Tree **277 actions · 305 lock ops**, `AGENT_TOOLS` 43. Commits `aa82894` (trend) and the arm commit; both **pushed**; **no PR opened** — the lane's single PR belongs to the finished S18 unit. Still open: the `procedure` producer, the `baseline` arm, screen 14 (S12's file) |
| `s18-kata-improvement` (session 2) | **S18 step 1's live path** — the producer was dead: it invoked `agent.run`, whose handler refuses a direct call by construction, so every case was `no_attempt`. It now drives `run_step` (the seam `procedure.step`/`workflow.node` share) with its explicit tool-less input and the row's caps; no `prompt_ref` (a benchmark run cannot render `agent@1`, so the ledger must not claim it). | `crates/actions/src/workflow/agent.rs` (`run_step` visibility + doc), `apps/server/src/benchmark_producer.rs`, `apps/server/tests/benchmark_producer.rs`, this row + the S18 cell + `docs/evidence/S18-B.md` | 2026-11-09 22:45Z | **gate green 2026-11-09** — producer **5/5**, seam regressions `agent_run` 1/1 · `procedure_agent` 1/1 · `benchmark_jobs` 8/8, clippy `-D warnings`, `--check-lock` exit 0 at 305 ops (no lock change). Not yet pushed (train PR #5 is mid-flight) |

| `s13-process-engine` | **S13 — the whole process engine lane** (one PR, branch `lane/s13-process-engine`, **landed 2026-11-10**): migration `0035_process_tree` (procedure→process, the SOP `procedure`, `process_map`, the run tree, kinds/actors, capability kinds/agent roles, `run_step.judge`, the bus cursor, `inference_call.caller_kind` procedure_step→process_step), migration `0036_s19_output_grade` (S19's per-output grade path), the step executor by kind, the judge (`checker`/`laya`/`eval`; reject → rerun with the reason, `max_rejects` default 2 → run failed → `err.card`; an outage parks and re-enqueues; `run_step.judge` records the verdict), `crates/bus` (envelope, groups `process`/`tool`, 5 deliveries → `bus:dead`, the relay from `event` by seq, `process.step` as the Redis-absent fallback), `projects.create`/`wip.pull`/`err.card` (`projects.create` writes project + board + start card `project_start_request_analysis` (intake) + root run in one transaction and emits `card.created`; `err.card` runs on `run.failed` — BLOCKED lane + comment + coach root run; `wip.pull` reacts to `card.moved`; the hook route and `CONVEYOR_HOOK_SECRET` are deleted), and the default catalogue 70 type files / 280 processes / 350 SOPs via `crates/store/src/process_seed.rs` (`apply_all` after `migrate --seed`; the loader test applies the whole catalogue twice on a fresh DB). ⛔ **Retained: the workflow engine** (`crates/workflow`, the `workflow` table, `workflows.*`/`workflow_runs.*`, the `workflow.node`/`workflow.start` job kinds — owner ruling 2026-11-09: it is the tool-sequence executor; a `call` step resolves `child_process_key` process-first, workflow-second; **there is no 0034 drop migration**) | `migrations/0035_process_tree.sql`, `migrations/0036_s19_output_grade.sql`, `crates/{domain,store,actions,api,bus}/**`, `apps/server/**`, `apps/web/**`, `seed/processes/**`, `parity/n8n-dispositions.tsv`, `served-spec.lock.json`, `docs/plans/00-INDEX.md` (this row + S11/S13/S19 cells), `docs/evidence/S13-PROCESS.md`; the retained workflow modules only for import paths, never their internals | 2026-11-09 22:20Z | 2026-11-10 — **landed**: the engine, judge, bus, computed set and catalogue above. **Session 2 (2026-11-10, no PR per owner):** W4 bound-executor resolution, W5 (migration `0037_run_tree_workflow_step`), D29 readiness, the catalogue E2E (333 processes), the BYO token path; `docs/evidence/S13-PROCESS.md` § Session 2. **Remains:** the tool-sequence `workflows/` files (a scope call — the actions exist, the authoring is excluded by the 2026-11-10 audit) and the historical n8n trace fixtures (they ARE in `fixtures/`). **Session 3 (2026-11-10, no PR per owner):** one step contract (agent steps store `agent.run`; publish, seed and executor agree; a catalogue fork republishes — D29), the seed's gate/call support with `ask_fr`'s human gate and the coach's `kata.open` call, the run-lifecycle closure (finish refusal, descendant cascade, prefix-matched reaper), lease renewal (audit V1), the judge record (criteria + output hash, projected) and its eval-pin publish refusal, map authoring (`process_maps.create|update|publish|retire`, 292 actions / 319 served ops), the bus replay proof + gate-resume announcement + a compose `worker`, and the install path that now seeds the catalogue vocabulary first |

Recorded because three sessions edited this directory the same day with no VCS: one session's `cargo fmt --all`
reformatted another's files, a half-written `mcp.rs` made the workspace unbuildable for both, and a peer's red was
read as a regression. A peer that needs to write takes the lease by message first, never by editing.

**Validation history.** A first pass over the freshly written set found 13 issues; all were fixed. A second,
deeper pass — three independent auditors over disjoint files, then four fix agents on disjoint file sets, then a
fresh whole-set validator — found **7 blockers, 41 major and 36 minor** defects and every one was fixed or
recorded with a default. The blockers are worth naming because each was a plan that could not have been built as written:

- S07 and S09 front-matter was **not valid YAML** (brace shorthand in a flow sequence) — both expanded.
- S06a's outbound direction used `MCP_FR_BASE_URL`, which points at fr, so the sender had no destination — it is
  now `MCP_EVENTS_URL` (fr's own variable, `http://mcp.mcp.svc.cluster.local:8033/api/channels/fr/events`).
- S06a's gate named a test target its deliverables did not contain (`tests/` subdirectories are not Cargo targets).
- S06 used `crates/jobs`, contradicting CONTRACT §1 — it is `crates/store/src/jobs/`, as S02 has it.
- S04's gate demanded "20 actions" against 16 declared ones — the four missing are now named, typed
  `kind: external` fixtures (`fixtures.echo/slow/fail/timeout`).
- `02-DATA-ARCHITECTURE §8` claimed two forward references; there are three (`run.procedure_id`, `run.inputs`,
  `run.workflow_id`) plus four `run_step` columns S13 adds.

Structural checks on the finished tree **(as of pass 3 — the SPEC sha has changed deliberately twice since; see
Pass 4 and Pass 5)**: **25 files, no `.git`**, `SPEC.md` sha256 `350bb2ee…`, 16/16
front-matter blocks parse, **67 tables · 225 actions · 66 events**, every name unique and one-dot-clean, the 67
tables equal `02-DATA-ARCHITECTURE §2.16`'s ownership exactly, migrations `0001`–`0013` unique and slice-ordered,
every slice carrying the ten contract sections (S00 twelve, as permitted), every gate holding at least one
executable command, and every slice's prose inside its cap. Forty `UNVERIFIED` markers went in; what remains are
build-time measurements with their commands, or statements with a stated default.

**Third pass, after every fix.** A fresh whole-set validator — again one that wrote nothing — returned
**1 blocker, 10 major and 17 minor**, and every finding is now fixed or was stale. The blocker: S07's eval test
sat in a repo-root subdirectory (not a Cargo target) while six of its gate targets were named nowhere. Real
majors: a two-dot event name survived in S10's body; S05 still said Planka has 30 tables (it has 33); S14's
andon route and its P1 precondition contradicted S06 and S13; four slices declared events no body emits; two
gates named test targets their §5 did not list. One major — "every gate opens with a bare `cargo`" — had already
been fixed while the validator read the files, and every gate block now opens with `source ~/.cargo/env`.

**Pass 4 (2026-11-07 — after George took the decision the SPEC had left open).** `mcp_server`'s long-term role is
no longer an open question: **SPEC §3 D18** makes it the permanent interface between the conveyor and the `agent`
app. `SPEC.md` therefore changed on purpose — sha256 `350bb2ee…` → `e6ddf2b4…` — and that is the first pass
allowed to alter the approved spec, because the spec itself listed the question as undecided. §4.5 was rewritten
around the permanent seam, §6 gained the escalation paragraph, §12.1 is closed with a tombstone so nobody re-opens
it. The data model gained the two columns without which an agent's decision is not recordable —
`approval_decision.decided_by_kind` and `via` — and `01-CONTRACT.md` §8 now separates the two surfaces that are
both called "MCP". S03, S06, S06a, S10, S12 and S14 follow. Every gate block now **extracts and passes `bash -n`**
(16/16, measured — the "gates are runnable" claim had never actually been tested); S14's gate is a real fenced
block, S11's fence is tagged, and S06 was trimmed back to 1,773 words after the additions pushed it over its
1,800 hard cap.

**Pass 4 validation.** A fresh whole-set validator that wrote nothing returned **5 blockers, 2 major, 6 minor** —
and every one was real, four of them in this pass's own edits. The blockers: S01's gate grepped
`spikes/web/RESULTS.md` while the build order deleted it, so it could never be green (step 14 now splices that
table into the ADR's `## Measured` before deleting, and the gate counts rows in the ADR); S13's gate sent
`projects.create` without its required `key` and `cards.create` with `project_id`/`title` instead of
`board_id`/`list_id`/`card_type_code` — 422 on both, so every later line saw a null id; S14's parity gate piped
S00's `test:`/`e2e:`/`probe:` **labels** into a shell, which exits 127 on the first `used` item — it now runs each
*kind*; S14's andon block used `runs.start` for a 409 that belongs to `runs.create`, and posted `{}` to `IdIn`
actions; and the source map S06a cites as authority still carried the outbound URL as `MCP_FR_BASE_URL` — the very
defect §"Validation history" above records as fixed. Fixed alongside: `andon.release` was `IdIn` against a table
keyed on `tenant_id`; S06's new gate property depended on S06a, which depends on S06; the PENDING-S0 arithmetic
said 62 where §9's thirteen tables give **54**; S02 and S14 disagreed on the owner role (`conveyor` vs
`conveyor_migrate`); S09 started a `minio` compose service that `compose.yaml` does not declare; and §5's
"nothing in a UNIQUE may be jsonb" contradicted `uq_approval_copilot_turn`'s expression index.

**Pass 5 (2026-11-07 — truth and gates).** The first four passes proved *structure*: names unique, fences tagged,
`bash -n` clean. None asked whether a gate's **exit status** could go red, and none re-measured a count against
live Postgres. Pass 5 did both, with two independent audits of the slice bodies and of the data model. It found
real defects in both classes:

- **A blocker in the D18 seam.** `projects.create` accepted `{key,name,…}`; `mcp_server` sends
  `{title,project_type,description?,problem_statement?,desired_outcome?,repository_url?}` (`fr.py:30,244-249`).
  S05's input now matches the wire (`title`; `key` optional and server-derived), S06a carries the field mapping
  and the decision vocabulary (`approved/rejected` → `approve/reject`, `comment`/`reason` → `note`), and S13's
  gate uses the new shape.
- **Gates that could not fail.** 15 of 16 blocks ran without `set -euo pipefail`, so only the last command
  decided; six lines asserted nothing — a printing `find|wc`, an `lsof` that exits 1 when the port is *free*, a
  `grep -c`, a `kubectl get ns`, a `git status|grep -c` in a directory that must not be a repo, an `mc stat`
  expected to 404. Every block is now fail-closed and assertion-only; the rule is CONTRACT §14, and S06a's gate
  also runs the real Python verifier and requires the agent-task evidence file.
- **Counts that disagreed with live Postgres.** fr **86 domain tables** (88 base, 90 relations incl. two views),
  RM **57** (58 incl. `alembic_version`), Planka **33** (35 incl. `migration`/`migration_lock`); `pm_projects`
  was missing from the inventory; SPEC said 91 and 56. Every figure now sits beside its query; n8n's split is the
  measured 280 (276 active) / 51 / 10 / 7, and SPEC's "9 cloned locally" is the measured **8**.
- **Data-model defects the S03 schema review would have hit.** An invalid `ix () where engaged`; §5 claimed to be
  the exhaustive jsonb list while omitting 31 columns (now 45 rows covering 51 columns); the published-procedure
  uniqueness existed only in prose; `voided` had a state but no transition; `superseded_by_id` claimed a DEFERRED
  CHECK PostgreSQL cannot express; the trigram indexes §4 requires were absent from the DDL; three `version int`
  contradicted the contract's `bigint`; §8 omitted S08→S07; `message` could be reaped out from under a live
  `delivery`.
- **Slices that could not run as written.** S14's `pg_dump` brace-expanded three databases into one `-d`; S11 and
  S13 started `serve` without the `worker` that drains their job kinds and without the seed their own error
  message told you to run; S07's eval printed recall/MRR instead of asserting them; S05's gate called an
  `admin diff` nothing delivered; S10 named four test targets its §5 never listed, and S13 named six plus an
  entire code tree it never listed at all — both now have their file trees; `channels.bind` wrote a column
  that does not exist (`external_ref` → `route_key`); S01 built CSR and SSR into one target dir and served SSR
  with a static server; S12 read a YAML file with `jq`; S04's `ActionManifest` had no shape; S11's steps could not
  supply the `If-Match` that S06's mutating actions require.
- **New cross-slice rules, because each was a rule and not a typo.** Gates are fail-closed (§14); a mutating
  internal invocation carries `If-Match` as the reserved `_version` input member, stripped by the executor (§6); a
  pinned SHA is a snapshot, not the tip (§16); the eleven S02-owned tables are stated once (§2); caps count
  narrative prose only — tables and code excluded (§14), otherwise a plan whose detail is a table is punished for
  following "tables over prose".
- **Dependencies corrected:** S11 now depends on S07 (it reads `migrate --seed`'s card_type and gate codes); S14
  now depends on S12 (its parity gate runs S12's Playwright suite); data-arch §8 gives S08 its S07 dependency.
- **Refuted, do not re-raise:** `workspaces_andon_history` and `telegram_pending_answers` are not live fr tables —
  fr migrations `065` and `223` drop them (verified in the migration files); `project_stakeholder.meta` and
  `action_invocation.response` do not exist (the real column is `idempotency_key.response`).

**Pass 5 validation, round 1.** A fresh whole-set validator returned **3 blockers, 5 majors, 5 minors** — and it
was right on every one that mattered. The blockers: the matrix lived on **two different catalogue kinds** (S03/S05
named one; data-arch and the S07 seed put it on the project_type row), so a seeded database would deny every
card move; **three gates read tenant-owned tables with no tenant set** — `conveyor_runtime` under RLS+FORCE sees
zero rows, so S11 and S13 died at their own guard and S09 passed *vacuously*; and S11/S13 created projects with a
null `project_type_code`, which `may_move` denies. Majors: S07's `EXPLAIN` ran without `enable_seqscan=off` on an
empty table; three `curl`s could fail invisibly (no `-f`, or `jq -e .` accepting a 401 problem body); S14's probe
loop accepted `000` (an unreachable target); S05 gated 2 of its 6 stated properties. Every finding is fixed: the
matrix is **one row** (`project_type.meta.matrix`), every psql read is wrapped in
`BEGIN; SET LOCAL app.current_tenant=…; …; COMMIT;`, the gates pass a real project type, and the assertions check
HTTP status rather than the mere presence of JSON.

**Pass 5 validation, round 2.** A second fresh validator returned **1 blocker, 5 majors and 7 minors** — again real:
**dev-auth was defined three ways** (CONTRACT's "fixed dev principal", S02's `Bearer dev:<user>`, and gates that
sent no header at all), so every authenticated call was a 401 while the psql reads were scoped to `dev-a`; JSON
bodies went out without `content-type` (form-encoded, so axum answers 415); S11/S13 picked the project type and
card type independently, so `may_move` could deny the gate's own move; S13's "n8n active count 0 at close" had no
producing step; S11's seed-count check read an RLS table unscoped; S14 could pass an empty probe set. All fixed:
dev-auth is one rule (`dev:alice` **is** dev-a, resolved through `membership`: zero rows ⇒ 401, several without `X-Active-Tenant` ⇒ 400 (D32)), every gate
authenticates and scopes to that tenant, every JSON POST names its content type, the gates resolve a **legal**
`(project_type, card_type)` pair from the seeded matrix with an empty-result guard, S13 ships step 15b (retire
every legacy flow; assert 0 active in both the API and the DB), and S14 asserts one probe row per probe acceptance
plus all six evidence files.

**Pass 5 validation, round 3.** A third validator returned **0 blockers, 5 majors, 5 minors** — the dev-auth rule
held, and it caught what the repair missed: S12's gate curled an app nobody started; S14 ran S12's suite against
production carrying only a dev cookie; S02 never implemented the cookie transport; two S14 rehearsal checks were
unauthenticated or untyped; `migrate --seed`'s signature disagreed with every caller. All fixed: S12 starts and
owns its app, the suite's login helper has two modes keyed on `DEV_AUTH_TOKEN`, S14 seeds a Keycloak test user for
the deployed run, and `--tenant` on the seed is optional.

**And executing the gate SQL and expressions — not reading them — found a defect all three validators missed:
`yq` silently returns nothing for `(.acceptance//"")` written without spaces**, so S00's G3 (acceptance format)
and G7 (dropped reason) and S14's probe cross-check could never fail; `startswith`/`ltrimstr` are not yq
operators at all, so the probe list would have errored. Six expressions were rewritten in the form that works and
each was run against a matching and a violating row. On a throwaway `postgres:18`, the `(project_type, card_type)`
pair query, the `SET LOCAL` tenant helper (value vs empty), S05's schema-absence assertion (with a positive
control) and S07's `EXPLAIN` (BitmapOr on both GINs) were all executed, not assumed.

**Pass 5 validation, round 4.** A fourth validator, asked only to confirm the round-3 repairs, returned
**0 blockers, 0 majors, 7 minors** — every major confirmed fixed, nothing broken by the repair: S12's gate owns its
app end-to-end, the deployed e2e path authenticates with real OIDC (`E2E_USER`), S02 ships the cookie transport,
both S14 rehearsal checks are authenticated and typed, and every yq expression returns the violating row when
given one. The seven minors (S14 missing a `cd` and a browser install, S12's fixed `sleep`, a stray action-name
line in `R2-codes.txt`, a dev cookie attached unconditionally, two JSON placeholders) are fixed as well.
**The set is finished.** ⚠️ This line used to end "— S00 is the next executable step", which was true when the
plan set was written and is stale now: S00 is signed (day 2 complete, 2026-11-08), S01–S09 are built, and the live
"next executable" list is at the bottom of this file.

**Final state (measured, not asserted):** 25 files, no `.git`; **67 tables · 225 actions · 66 events**, zero
duplicates; 15/15 ten-section slices (S00 twelve, as permitted); **16/16 gates extract and pass `bash -n`**; no
file over its prose cap; 12 `UNVERIFIED` markers, each paired with a resolving command or a stated default.

**Pass 6 (2026-11-08 — D18 → D19, D20).** George reopened the agent seam and replaced D18 with **D19**: the agent
calls the conveyor's own `/mcp`, and `nonagenticai_mcp_server` remains the gateway for every other backend. The
evidence that the direct path is a registration rather than a protocol: the conveyor already serves rmcp `/mcp` from
the same registry (121 operations, parity-tested), the agent already imports `_meta.operation` from tool listings and
already supports tenant external MCP systems with per-tenant credentials, and the two genuine gaps are one `_meta`
key and a machine authenticator (never built; `licence.rs` is an app-entitlement verdict, not a token verifier).
S06a is **superseded and not built** — every S06a reference above this line, in passes 1–5, is historical.
`S06b` takes its slot and its 2,400-word cap; `S06c` adds D21's MCP tasks extension; `S15` adds D20's
capability/knowledge/memory model. New totals:
**28 files, 72 tables · 237 actions · 68 events**, 18 ten-section slices plus `docs/KNOWLEDGE-MEMORY.md`.
`slices/S10`, `S14`, `01-CONTRACT §8` and `02-DATA-ARCHITECTURE §2.15/§2.16/§8/§7.2` move with it; the served-spec
lock must be regenerated, not held.

**Pass 7 (2026-11-09 — D22, the executor model).** The plan named a `CapabilityAgent` "executor" without saying what
executes it: S15 built config and no loop, S13's `agent.run` took its model from the step input, and S10's copilot
was a third surface. George closed it as **SPEC D22**: one executor slot, three kinds (procedure S11 · internal
`agent.run` S13 · external agent over `/mcp` + MCP tasks D19/D21), with `capability_agent` as the one persisted spec
and the conveyor never depending on `agent`. ⚠️ **Superseded 2026-11-09 by the process model:** two kinds, not three
— a **process** (an agent stage runs `agent.run` under the process agent; a tool call is executed by a tool agent)
and an **external agent**; see the Process model row in the decision register. Added **CONTRACT §17** (the rulebook: one spec, hard typed caps,
scope intersection, built-in versioned `prompt_ref`, pre-run readiness `409 capability_not_ready`, one memory
writer, the copilot is not a work executor, no second runtime); amended `S13`, `S15`, `docs/KNOWLEDGE-MEMORY.md`;
corrected the migration sequence below (S13's plan named `0013` → **`0019`**; S15's named `0014` → **`0020`**; the
index's own list said `0016`/`0017` — all four numbers were already applied, so neither plan could have run as
written). **No table, action, event or scope count changes**:
`capability_agent` was already S15's and `agent.run` already S13's. `SPEC.md` sha256 is now
**`9c9b57f3a14759f5bace29062b19146ccb18411d2e02b7a70a13b113d53fcd8a`** (was `e6ddf2b4…`).

**Pass 8 (2026-11-09 — D24, the benchmark harness).** George ruled that `conveyor-bench` is **absorbed, not
integrated**: the conveyor owns the whole measurement loop in Rust and there is **no Python in the product**.
Added **SPEC D24**, **CONTRACT §19**, `02-DATA-ARCHITECTURE §2.18` (four tables), and two slices — **S17** (the
native harness: hashed seed artifact, a parity port of `grade_log` and the 12 repo parsers, the k8s Job sandbox,
the gold/empty/baseline arms, the single run driver, exact McNemar and the promote control) and **S18** (the
`conveyor` arm pinned to `capability_agent`/`procedure` versions, the promoted baseline and the kata improvement
loop). New totals: **72 tables · 228 actions · 73 events**, **22 slice files** (S06a/S06b/S06c included; S06a
superseded); migration **`0025_s17_benchmark`** (S18 ships none). S12 gains screens 13–14. The old repo is frozen
after S17's parity gate, then archived; its committed logs are the port's test oracle.

**Pass 9 (2026-11-10 — D31, the interaction connector standard).** George ruled that web, Telegram and MCP
are **three instances of one class of user-interaction app**, not three special cases: one standard with
multicast and first response, thin per-connector code, and config entered through the web UI and stored in
Postgres. Added **SPEC D31**, **CONTRACT §8** (identity/grants/multicast/floor), **migration
`0038_s06d_connector_standard`** (`channel_action_grant`, `interaction_dispatch`, the open kind vocabulary,
the `service` decider kind and the Telegram identity backfill), and **S06d** (`channel::connectors`,
`channel::command`, the generic inbound route, `interaction.dispatch`/`interaction.close`, the seven
`channels.*` admin actions). The machine floor now also closes roles/invites/departments/webhooks and
`boards.set_member`. New totals: **85 tables · 274 actions · 82 events**. S12 gains the screen contract in
`handoffs/S12-connectors.md`. Migration numbers 0035/0036 belong to the S12 lane's process tree and S19
output grade; S06d is 0037 in the merged lane.

---

## Slices

> ⚠️ **The Status column is the historical build record of the 2026-11-07/08 planning passes and later
> build lanes; counts inside it are inventory, not backlog, and its early "remaining" notes are historical.**
> **The Current disposition column (2026-12-22) is the reconciled state: every slice row names an issue
> or a closed-with-evidence state** (per `seed/programme.json` and the slice evidence). Live delivery
> status is the delivery unit rows (`development_project`), published as
> `https://conveyor.nonagentic.ai/design/data/programme.json`, `…/delivery.json` and
> `…/programme.csv` — the snapshot is the live record.

| # | Plan | Slice | Depends on | Closes with | Status | Current disposition (2026-12-22) |
|---|---|---|---|---|---|---|
| S00 | [`slices/S00-usage-inventory.md`](slices/S00-usage-inventory.md) | Usage inventory → `parity.yaml` | contract | feature list signed; zero-usage dropped | **signed 2026-11-08** — 1,300 surfaces (218 used / 295 rare / 543 unused / 244 dropped) in `parity/`; `SUMMARY.md` FINAL | closed — evidence: `parity/SUMMARY.md` |
| S01 | [`slices/S01-ui-spike.md`](slices/S01-ui-spike.md) | UI spike: Leptos SSR vs WASM SPA | contract | recorded decision + measured numbers | **built** — CSR ADR `decisions/0001-ui-stack.md`; validated | closed — evidence: `docs/decisions/0001-ui-stack.md` |
| S02 | [`slices/S02-skeleton.md`](slices/S02-skeleton.md) | Workspace, compose, tenancy, migrations, audit, auth, jobs, SSE | S00, contract | two tenants isolated; login works | **built** — validated | closed — #2 (evidence: `docs/plans/slices/S02-skeleton.md`) |
| S03 | [`slices/S03-domain-schema.md`](slices/S03-domain-schema.md) | Aggregates, state machines, baseline schema | S02 | proptests on transitions; schema review | **built** — validated (14 tables) | closed — evidence: `migrations/0002_domain.sql` (built) |
| S04 | [`slices/S04-action-registry.md`](slices/S04-action-registry.md) | Action registry: derive, OpenAPI, MCP, invocation | S02, S03 | 20 actions identical over HTTP and MCP | **built** — validated (20 actions) | active — #3, #812 (live record status active; evidence: `migrations/0003_action_registry.sql`) |
| S05 | [`slices/S05-board.md`](slices/S05-board.md) | Projects, boards, lists, cards, labels, comments, tasks, custom fields, webhooks | S03, S04 | board replay; two-client race; 1k-card load | **built (a/b/c)** — validated (9 tables, 39 actions, k6 p95 25 ms) | closed — evidence: `migrations/0004_board.sql` (built) |
| S06 | [`slices/S06-control-plane.md`](slices/S06-control-plane.md) | Claims, runs, approvals, andon, comms, notifications | S03, S04, S05 | golden card-type × list path; dual control; retry | **built (1 + 2)** — validated (17 actions, 17 events) | closed — #4, #604 |
| ~~S06a~~ | [`slices/S06a-mcp-server-channel.md`](slices/S06a-mcp-server-channel.md) | `mcp_server` / `agent` signed channel, both directions | — | — | **superseded by S06b** (SPEC D19, 2026-11-08) — not built | archived — superseded by S06b (SPEC D19, 2026-11-08) |
| S06b | [`slices/S06b-agent-direct-interface.md`](slices/S06b-agent-direct-interface.md) | Agent direct interface: `_meta.operation`, machine authenticator, principal kind, `approvals.request` | S04, S05, S06 | one real agent task over `/mcp`; `decided_by_kind='agent'` | **built** (code landed by a concurrent session; `approvals.request` is in the **188** and the lock) — **closed locally 2026-11-09**: `crates/api/tests/mcp_agent.rs` proves the agent's allowlist against admin/viewer (**12** tools when S06b closed; **22** after the 2026-11-09 agent-platform extension in `AGENT_TOOLS`) and the create→progress→decide→close lifecycle with `decided_by_kind='agent'`, **including a real run** (`projects.get` → `boards.get` → `cards.create` → `runs.create`), so the evidence carries a non-null `run_id` — card-scoped, not S06c's project-execution task. `docs/evidence/S06b-agent-task.md` records it; `docs/evidence/IMPROVE-01.md` carries the receipt. The live agent task and the agent's tool import remain S14 §7 | closed — evidence: `docs/evidence/S06b-agent-task.md` |
| S06c | [`slices/S06c-mcp-tasks.md`](slices/S06c-mcp-tasks.md) | MCP tasks (SEP-2663): `projects.execute`, project execution run, approval-as-input-request | S04, S05, S06, S06b | task waits, is answered, reaches terminal; cross-tenant `-32602` | **BUILT 2026-11-09** (George lifted the D19 deferral): `enable_tasks()`, `projects.execute` (task id = run id), `tasks/get\|update\|cancel` in `crates/actions/src/mcp/tasks.rs`, migration `0023` (two indexes). Proven by `crates/api/tests/mcp_tasks.rs` (the §7 property table over the real transport), `crates/actions/tests/mcp_tasks_contract.rs`, and the store's create-or-return test. `S14` still does not depend on it | closed — evidence: `docs/plans/slices/S06c-mcp-tasks.md` (built 2026-11-09) |
| S06d | [`slices/S06d-connector-standard.md`](slices/S06d-connector-standard.md) | Interaction connector standard: kinds/bindings, shared inbound grammar, multicast + first response, tenant-admin grants | S02, S04, S05, S06, S06b, S06c | two adapters (Telegram + webhook) over one standard; multicast → first answer → siblings expired; the machine floor refuses an eval sign-off | **BUILT 2026-11-10** (slice `train-2026-11-09/s06d`): migration `0037`, the connector registry/adapters, the generic inbound route, `interaction.dispatch`/`interaction.close`, and `channels.kinds\|bind\|get\|list\|test\|policy_*`. Gap-free local tests: `channel_inbound`, `channel_policy`, `interaction_dispatch`, `procedure` publisher, W1 store. S12 handoff: `handoffs/S12-connectors.md` | closed — evidence: `docs/plans/slices/S06d-connector-standard.md` (built 2026-11-10) |
| S07 | [`slices/S07-requirements-search.md`](slices/S07-requirements-search.md) | Requirements, catalogues, revisions, quality scoring, search | S03, S04 | relevance eval beats baseline | **live consumer proof: #18** — **built (1 + 2)** — validated (5 tables, 32 actions, 11 events, catalogue seed, relevance eval B 1.000 vs floor 0.725) | closed — evidence: `docs/plans/slices/S07-requirements-search.md` (built) |
| S08 | [`slices/S08-governance-modelling.md`](slices/S08-governance-modelling.md) | Principles/ADRs, ArchiMate, UML, views, render/export, TOC, portfolio | S03, S04, S07 | golden SVG/PNG/PDF/XMI fixtures | **live proof: #18** — **built (A + B1 + B2) — closed 2026-11-08** — 11 tables, 68 actions, TOC, profiles, publish/validate, renderer + XMI + byte routes, retention producers | closed — evidence: `docs/plans/slices/S08-governance-modelling.md` (built) |
| S09 | [`slices/S09-documents-integrations.md`](slices/S09-documents-integrations.md) | Documents, repositories, secrets, workers UI, reports, billing display | S03, S04 | feature-list items green | **live proof: #18** — **built (A + B + Lane A) — 27/27 actions**, validated 2026-11-08; the S3 wire is proven by `scripts/prove-s3.sh` | closed — #156, #168, #183, #195, #231, #245, #571, #577, #579 |
| S10 | [`slices/S10-copilot-ag-ui.md`](slices/S10-copilot-ag-ui.md) | Copilot / AG-UI + tenant MCP interface | S02, S03, S04, S06 | scripted agent session passes | **conversation UI: #16; live inference proof: #20** — **built 2026-11-09 — gate green (per-package)** — `0018_copilot` (conversation, conversation_turn, `uq_approval_copilot_turn`), `completions.create` (registry **188**, spec lock **209** ops), `AgentHints` + the `agent_surface` projection + `GET /api/copilot/actions`, the turn runner (≤8 rounds), proposals as `copilot.action` approvals + `copilot.proposal.execute\|sweep` + `copilot.turn.reap` schedule rows, SSE `conversation:<id>`, AG-UI serializer; 9 tests in 8 binaries + `copilot_coverage`. **Deviations recorded:** proposal `diff` carries `to` only (no invented `from`); AG-UI `tool_call.input`/`tool_result.output` are `null` by construction (the invocation row is the payload); `actionId` = the approval id (one uuid per proposal); `completions.create` has no outbound licence token (none exists — `RequireLicence` is inbound); `agent_tier` population beyond `cards.get`/`cards.move` is S12/S15's mapping. **Closed locally 2026-11-09** (`improve-01`): the redaction rule is now a **fail-closed guard** (`copilot_coverage::no_proposal_triggering_action_carries_a_secret`, proven by reversal), the round cap and the `proposal:<id>` replay have tests (`copilot_rounds`, `copilot_crash_replay` — each its own binary, because the inference URL is process-global). Receipt: `docs/evidence/IMPROVE-01.md` | closed — evidence: `docs/evidence/IMPROVE-01.md` |
| S11 | [`slices/S11-procedures.md`](slices/S11-procedures.md) | Processes, steps and SOPs, redesigned | S03, S04, S06, S07 | author → publish → execute a process run with a judged step | **CLOSED 2026-11-10** — steps 1–9 built (`0015`–`0017` + `0021`, domain/store, six actions, `procedure_runs.start` + the D22 seam, the `procedure.step` executor + reaping, gates + cancel), and the close-out landed (`kata_executor`, S06c, `0027`); the procedure seed is **DEFERRED** (owner ruling 2026-11-09 — the tenant-scoped count is 0 by decision). **Amended 2026-11-09 (process model):** `procedure` is **renamed `process`** and `procedure_step` → `process_step`; a new **`procedure` (SOP)** table carries the definition of ready/done, acceptance criteria and inspection; `process_map` is the user-facing DAG. A step has `kind ∈ agent\|computed\|gate\|call`, an `actor`, `child_process_key`, `process_agent_id` and `procedure_id`. The 280 default catalogue and the run tree are S13's; migration `0035` lands it | closed — #5 |
| S12 | [`slices/S12-ui-buildout.md`](slices/S12-ui-buildout.md) | Per-screen UI build-out (derived checklist) | S01, S02, S04, S05–S11 | Playwright click-through per item | **wave 3 built 2026-11-09 (`lane/s12-wave3`)** — six screens on the real actions (requirements, architecture, procedures, search, admin, copilot) plus the eval Audit/Interop tabs; **56/56 Playwright tests green on a freshly seeded DB**. **Amended 2026-11-09:** screen 7 (procedures) becomes the **process view** — steps, actor, SOP (ready/done/acceptance/inspection), judge verdicts and the process's **user-facing outputs**; a new **process-map** screen renders the per-project-type DAG with the live position; the run detail gains the **run tree**. The execution engine has no graph editor (a map editor is a Leptos/SVG DAG, decision 0002 amended). **Built 2026-11-10 on `lane/s12-wave3` (process model):** screen 7 is the **process view** (`processes.*`, SOP panel via `procedures.get`, `process_runs.start`), screen 22 the **process map** (read-only SVG over `process_maps.get/list`; the live position is named as missing, not faked), screen 14 **Improvement** (`benchmark_runs.trend`, start-candidate, promote), and Benchmarks now offers S18's conveyor arm + Promote (`baseline` stays 409). Specs: processes 5, process-map 2, improvement 3. **Still open:** eval authoring (`evals.create/update/retire`, `eval_versions.create`, case/metric editors), `eval_results.label`, `eval_runs.report`, `eval_climbs.round/compare`, the board/cockpit declared actions, `quality.score`, `models.update`/`model_views.get\|generate`, `prompt_findings.list`. **Backend reads missing for the amended rows:** `ProcessOut` omits the stored process `outputs`; `runs.get` omits the stored run tree; no read derives the map's live position. ⚠️ **Blocker measured 2026-11-10:** with the shipped process catalogue, `projects.create` / `process_runs.start` refuse `409 capability_not_ready` (`agent_ambiguous`) — S15's readiness projection requires exactly one active executor per capability while the catalogue seeds one process agent per process. Six board-dependent specs fail on it; it is S13/S15's rule conflict, not a UI defect. **UI REDESIGN 2026-11-10 (`lane/s12-wave3`, owner-ordered):** the shipped UI was rejected on navigation, raw-JSON rendering and the tenant configurator being thin. `docs/design/UI-SPEC.md` is now the binding UI specification (six hubs, 62 routes, twelve interaction contracts, coverage matrices, gap register) and `docs/design/web-ui.html` was rebuilt from scratch against it — project-centric, dark default with light/system themes, typed renderers only (no raw JSON outside Developer mode), and the Configure hub at editor depth (project types, catalogue instantiate, capabilities, agents with the permitted-actions matrix, the process step editor, the SOP ready/done/acceptance editor and loader, the process map, the AG-UI assistant with its test chat, knowledge and schedules). Verified in Chrome on 66 sampled URLs: every route renders, zero console errors, no horizontal overflow at 390 px, both themes. **Superseded (2026-11-10 design-only snapshot):** the UI was subsequently built (`apps/web`; `docs/design/v2.js`; `docs/design/UI-SPEC.md`); the awaiting-review note is historical. | closed — #6, #26, #27, #28, #370, #375, #389, #390, #391, #392, #400, #459, #468, #470, #471 |
| S13 | [`slices/S13-n8n-engine.md`](slices/S13-n8n-engine.md) | **Process engine + care-bus** — the process is the executor, the DAG retained as the tool-sequence engine; the 348 flows re-authored as processes/handlers | S03, S04, S11, S15 | trace diff + the run tree + a Redis-loss replay | **BUILT 2026-11-10** — amended 2026-11-09: `agent.run` takes the resolved `capability_agent` in its step input (D22/§17); migration `0019`; **session 1 built 2026-11-09** — the definition model, publish validator and pure executor in `crates/workflow` (25 tests, four reversal proofs; receipt `docs/evidence/S13-ENGINE.md`); **session 2 built 2026-11-09** — migration `0019_s13_workflow` (the `workflow` table, `run.workflow_id`, the four `run_step` trace columns) + both ledger lines, `crates/store/src/workflow/**`, and the six `workflows.*` actions with their parity samples (two `workflows:*` scopes; **steps 6–17 remain** — `workflow_runs.*`, `workflow_traces.export`, `agent.run`/`inference.chat`, the scheduler, trace/diff, the 348-flow work and the editor); **session 3 built 2026-11-09** — steps 6–7: the `workflow.node` scheduler (pure `plan`/`apply`, trace replay via `Engine::resume`), `workflow_runs.start\|get\|cancel`, action/condition/loop/gate/procedure node execution with retry/timeout/idempotency (registry **240**, lock **261** ops, parity green; receipt §Session 3); **session 4 built 2026-11-09** — step 8: the pure capped loop (`crates/workflow/src/agent.rs`; 8/20 turns · 20/50 tool calls · 300 s · depth 0, typed `agent.turn_limit\|tool_limit\|timeout`, cap refused never clamped), `agent.run` + `inference.chat` registered (259 actions · 63 scopes · 280 ops, lock sha `6c6906c4…`, S15's write), the executor-driven loop with one `action_invocation` per model/tool call on `run:{id}` (two new end-to-end binaries, 10 pure cap tests), the `DirectModelCall` publish rule, the step-executor renderer, and `capability_agent_id` through `workflow_runs.start`/`WorkflowRunContext` (five reversal proofs; receipt §Session 4) — **session 5 built step 9** (`workflow_traces.export`, the pure `trace`/`diff`, the masked-hash writer, `admin trace-diff`; 20 tests across four binaries, three reversal proofs; receipt §Session 5) — **session 6, 2026-11-09** — step 8's two open items closed: `procedure.step` drives `agent.run` through the one shared seam (`crates/actions/src/workflow/agent.rs::run_step`; a procedure step no longer reaches the handler's typed 409, proved end to end and by reversal), and the prompt catalogue (D27, migration `0030`) compiles the executor's system message from the run's facts — the same catalogue serves the copilot and the prompt audit (receipt §Session 6) — **session 7, 2026-11-09 (`s13-trace-fixtures`)** — step 10's recording is DONE and the n8n projection is built: `fixtures/{a,b,c}.old.jsonl` (raw flatted executions 1218441 / 1218451 / 1218449, captured read-only from the live `n8n` DB before its ~3-day history pruned) + `fixtures/{a,b,c}.workflow.json` (`workflow_entity` id/name/versionId/nodes — an execution carries no node types) + `SHA256SUMS` + `executions.json`; `crates/workflow/src/n8n.rs` (flatted decode, `project_execution` → `TraceRecord`, effect map that **refuses** an unmapped operation) wired into `admin trace-diff` as `--old-workflow`; **9** new tests, crate suite green; `parity/n8n-dispositions.tsv` started with its three fixture rows. ⛔ **Steps 11–13 are blocked on an owner decision, not on code**: §5.4 compares `input_hash`/`output_hash` across the old and new systems, and an old node carries the external system's row (RM's `projects.get` = 62 keys vs the conveyor's `ProjectView{project, boards}`), so an exit-0 A/B/C diff is unattainable as written — effect, node id and outcome are comparable today (receipt `docs/evidence/S13-ENGINE.md` §Session 7). — **session 8, 2026-11-09 (`s13-trace-gate`) — steps 11–13 BUILT** after the owner threw out the §5.4 cross-system hash rule: `DiffMode::{SameSystem,Migration}` + the CLI's `--old-workflow` selection; `fixtures/gate5.json` (read → condition → update → gate → move) plus `fixtures/{a,b,c}.flow.json`; `crates/actions/tests/n8n_migration.rs` proves A/C/B reproduce their recordings (migration diff empty) **and** the reviewed `fixtures/*.expected.json`, with a reorder negative; gate5 parks `waiting_approval`, resumes on `approvals.decide`, moves the card and exports 5 effects. ⚠️ Two plan corrections found by execution: the retry assertion (a 5xx defers; retry-succeeds is `workflow_scheduler`'s) and the claim/comment nodes (a workflow node runs as `actor_id: nil`, so both fail a parent check; gate5 uses `cards.get` + `cards.update`). ⛔ **The §7 shell harness found and this lane fixed a real defect:** the tick key `<run>:tick` collided with the running job that enqueues it, so a deployed run executed one node and stalled; it is now `<run>:tick:<run_step count>`, proved by `crates/store/tests/workflow_tick.rs` and the harness end to end. `parity/n8n-dispositions.tsv` = **348 rows** (280 matrix · 54 procedure · 2 platform-job · 12 retire); `docs/decisions/0002-editor.md` = fallback A (step 16d). **Steps 14–15 are blocked on missing plumbing** (inbound webhook→procedure, schedule→procedure, a `run.failed` consumer, `fr.*`/coach actions — the five live flows are 32/14/14/14/15 nodes), and **15b** (retire the 348 live flows) is S14 P1's precondition, not run before cutover. **Step 17** (workspace gate) is measured in the lane handoff: fmt red on peers' files, this lane's files clean. — **session 9, 2026-11-09 (`finish-s13-lane-steps`) — steps 14–15 BUILT**: the trigger seam (`POST /api/hooks/{hook}`, the `workflow.start` worker kind plus a `schedules.upsert` payload, `run.failed` → `err.card`, service-author card comments/creates), the four named flows and `kata.open` re-authored as workflows with `ask_fr` a procedure (`fixtures/named/`), **89/89** legacy nodes mapped with the coach-child delta named, `cards.list` (**269** actions, 255 internal + 14 external), and the **348** disposition rows with the five targets refined. **15b**: `scripts/retire-n8n-flows.sh` (cursor paging, 348 assertion, `--apply` flip + zero-active check); the dry run is blocked on the missing `N8N_API_KEY` and the flip is S14 P1. **Step 16** = decision 0002 (fallback A). ⛔ A workflow cannot start a child procedure on its own card (`uq_run_live`) — the coach is a separate run, recorded as a delta. **Gate**: `named_flows` **6/6**, `kata_open` **1/1**, `registry` **4/4** (**269** actions, **(255, 14)**), `parity_http_mcp` **8/8** over all 269 actions on both transports, `conveyor-api --lib` **30/30**, `n8n_migration` **3/3**, `trace_diff` **11/11**, and `--print-openapi --check-lock` exit **0**. Workspace **clippy --all-targets -D warnings exit 0**; `fmt --all --check` is red only on the S19/S20 eval files, and every file this lane touched is rustfmt-clean. ⛔ **SUPERSEDED 2026-11-09 (process model).** The DAG is **not carried**: `crates/workflow`'s graph engine, the `workflow` table/`workflows.*`/`workflow_runs.*`, the hook route, `fixtures/named/**` and the 49 `delta:` rows retire. S13 is now the **process engine + care-bus**: ordered steps on `process`/`process_step` (`agent\|computed\|gate\|call`), the **run tree** (`parent_run_id`, root-only live index, depth ≤3 — this is what unblocks the coach child), the **laya/eval judge** on every step, the **process map** (the user-facing DAG), `projects.create` absorbing `conveyor.start`, `wip.pull`/`err.card` as computed handlers, the Redis Streams bus (ported from `agent-api/src/runtime/bus.rs`), and the 280 default-catalogue processes + 70 process agents + tool agents. The trace/diff gate stays, read over `run_step`. **AS BUILT 2026-11-10:** migrations `0035_process_tree` (renames, SOP, `process_map`, run tree, kinds/roles, `run_step.judge`, bus cursor, the `caller_kind` move) and `0036_s19_output_grade`; the step executor with the judge (checker/laya/eval; reject → rerun with the reason, `max_rejects` default 2 → run failed → `err.card`; an outage parks and re-enqueues); `crates/bus` (envelope, groups `process`/`tool`, 5 deliveries → `bus:dead`, relay from `event` by seq, `process.step` as the Redis-absent fallback); `projects.create`/`wip.pull`/`err.card` (project + board + start card `project_start_request_analysis` + root run in one transaction, `card.created`; `err.card` on `run.failed`; `wip.pull` on `card.moved`; the hook route and `CONVEYOR_HOOK_SECRET` deleted); catalogue 70 type files / 280 processes / 350 SOPs via `crates/store/src/process_seed.rs` (loader test applies it twice on a fresh DB). ⛔ **The DAG is NOT deleted** — `crates/workflow`, `workflow`, `workflows.*`/`workflow_runs.*` and `workflow.node`/`workflow.start` are retained as the tool-sequence executor (owner ruling 2026-11-09); **no 0034 drop**. **Outstanding:** `seed/processes/maps.yaml` (the 7 project-type maps), the tool-sequence `workflows/` files, the dispositions TSV rewrite, the n8n trace fixtures. **Scope correction 2026-11-10:** old-flow retirement (15b, the 348 live flows, any `active flows = 0` check) is **not** a launch gate and not an S14 precondition; the trace fixtures are the engine's regression test (S13 §7) | closed — #7, #136, #179, #198, #620, #626 |
| S14 | [`slices/S14-cutover.md`](slices/S14-cutover.md) | Deploy, seed, coexist with RM / Planka (FR retired 2026-12-23) (**rewrite: #29**; no decommission gate; D19: the new `/mcp` + licence principal, the old `mcp_server` connections untouched) | S00, S06b, S12, S13 | the new product's own acceptance + live agent run | **rewritten 2026-11-29 (#29)** — `docs/plans/slices/S14-cutover.md` (independent deployment and coexistence); deployment live (see §Repo bootstrap + CI + gitops). **Amended 2026-11-09:** the start path is `projects.create` (the fr webhook is retired); the Redis bus is part of the stack; the trace-diff source is the process trace (`run_step`) | closed — #8, #29 (rewritten 2026-11-29; evidence: `docs/plans/slices/S14-cutover.md`) |
| S15 | [`slices/S15-capability-knowledge-memory.md`](slices/S15-capability-knowledge-memory.md) | Capability aggregate, capability-agent, strata pack binding, work-package memory | S03, S04, S06, S11 | pinned pack → cited hit; memory write → consolidate → recall | **steps 1–4 built and green 2026-11-09** — `0020_capability.sql` (five tables, the 17 catalogue rows moved) + `0027_run_capability_fks.sql`; `seed/capability.json`; `domain::capability`; `store::capability`; scopes `capabilities:read\|write`; evidence domain 7/7 · store capability 5/5 · s07_seed 3/3 · s07_schema 3/3 · lock 258 unchanged. **Step 5 (seven actions) built and green 2026-11-09 16:25** — `capabilities.list/get/bind_knowledge` + `capability_agents.create/update/list/get`; actions `--test capability` **8/8**, `AGENT_TOOLS` 36 → 40 (the reads only), tree measures **259 actions · 63 scopes · 280 ops**, lock sha `6c6906c4…`, `--check-lock` exit 0. **Steps 6–13 built by `knowledge-memory-run-wiring`** — real strata compose profile (proven: store→ingest→query), `domain::memory` 7/7, `store::memory` 3/3, `knowledge.query`/`memory.remember`/`memory.recall` registered, run resolution + `409 capability_not_ready` readiness 3/3, terminal-run `memory.consolidate` job 1/1, parity 243/243 HTTP+MCP, **243 actions · 63 scopes · 264 ops**, lock sha `9d1150b1…`. Step 12 readiness **built 2026-11-09** (lane `s15-capability-readiness`): `capabilities.get` returns `{ready, blocking[]}` and `procedure_runs.start` refuses on the same one projection; evidence `docs/evidence/S15-READINESS.md`. Remaining: the live-strata `knowledge.query` proof (runtime lane). Evidence `docs/evidence/S15-RUNTIME.md`. Amendment: `capability_agent` is configuration, the loop is S13's (D22/§17); pre-run readiness; migration `0020`. **Also owns the RM card ledger** (owner ruling 2026-11-09): the card-scoped claim/verdict store the S00 inventory found `used` (P-1101 GET, P-1224 POST) — it has no other owner, and SPEC §4 drops the `planka_card_id` key, not the capability. Build it here as `work_package_memory`'s card variant; the peer's `0021` and this row's migration note are otherwise unchanged. **Amended 2026-11-09 (process model):** `capability` gains **`kind ∈ system \| tenant`** — `project_management`, `kanban_coach` and `kata` are the fixed system capabilities, everything else is tenant-defined; `capability_agent` gains a **role** (`process_agent` \| `tool_agent`), `process_key` and `toolset` — one process agent per process/card type, one tool agent per toolset; readiness resolves the process agent for the run | closed — #9 (evidence: `docs/evidence/S15-RUNTIME.md`, `docs/evidence/S15-READINESS.md`) |
| S16 | [`slices/S16-inference-audit.md`](slices/S16-inference-audit.md) | Inference ledger and prompt audit (D23) | S02, S03, S04, S10, S11 | a real call captured with its cache class; an audit that reproduces and cannot edit its own surfaces | **plan written 2026-11-09** — 3 tables (`inference_call`, `prompt_audit`, `prompt_audit_finding`), 8 actions, 4 events, 2 scopes (`inference:read` and `inference:write`), 2 screens declared for S12, migration `0024`. The prompt audit is modelled on the `claude-api` skill's `prompt-audit` method (its Steps 0–7, four groups and Step 5 column set, carried verbatim); the cache side defines hit / write / miss / unknown from the provider's two cache token classes, because `inference-router` has **no** response cache. **BUILT 2026-11-09** — migration `0024`, the engine capture seam, the eight actions, the event-on-Nth-call trigger and the publish gate. S16 measured **216 actions · 57 scopes · 28 AGENT_TOOLS · 237 ops**; the combined tree after S17 measures **224 · 59 · 245**. Evidence: the lease row `s16-inference-build` and S16 §12 | closed — #10 (evidence: `docs/plans/slices/S16-inference-audit.md`, built 2026-11-09) |
| S17 | [`slices/S17-benchmark-harness.md`](slices/S17-benchmark-harness.md) | Native benchmark harness — absorb `conveyor-bench` in Rust (D24) | S02, S03, S04, S09 | the banked eval logs reproduce the banked verdicts row for row (555 graded cases); gold 50/50, empty 0/50; the valid pair reproduces 8 discordant / p = 0.289 | **steps 1–12 built 2026-11-09** — 4 tables, 8 actions, 2 events, 2 scopes, migration `0025` applied. The eval script is generated by the Rust `make_test_spec` port (golden 50/50 vs swebench 5.0.2); the grader is a parity port of `grade_log` and the 6 parser functions covering the 12 repos; **parity green: 555/555 graded rows across the 17 banked runs**, gold 50/50, empty 0/50, valid pair p = 0.289. Steps 8–12: `store::benchmark` + `seed_benchmark`, the 8 actions registered (224 actions · 59 scopes · 245 ops at this lane's finish), the k8s Job sandbox (fail-closed, manifest contract tested), the single driver `benchmark.run.poll` + `benchmark.reap` (stub-K8s tick proof), parity samples for all 8. Evidence: `docs/evidence/S17-CORE.md`. **Remaining (historical; superseded 2026-11-22):** the workspace-wide suite ran green in `ci-public` run 45021016396 (`checks-shard (1)` 1914 passed, `checks-shard (2)` 1705 passed; `docs/evidence/S17-CORE.md` §P4), and the final live sandbox and gold/empty control receipts are in `docs/evidence/S17-CORE.md`; the `conveyor` arm is S18's, screens are S12's. **Process model 2026-11-09:** the subject is the **process** (`process_id`); the old `procedure_id` pin migrates in `0035` (a SOP is not a measured subject). The grader, parsers and suite are unchanged | closed — #11, #635 (evidence: `docs/evidence/S17-CORE.md`) |
| S18 | [`slices/S18-kata-improvement.md`](slices/S18-kata-improvement.md) | Kata continuous-improvement loop over the benchmark (D24) | S13, S15, S17 | a version-to-version delta with exact McNemar; baseline + regression flags; the improvement job keeps or reverts | **STEPS 1–4 BUILT 2026-11-09** (lane `s18-kata-improvement`, off `008f8f8`; two commits, migration `0034`). **The trend** (`benchmark_runs.trend`, internal, `benchmarks:read`, read-only): a suite's `succeeded` runs as points carrying `rate`, `control_ok`, `direction` and `vs_baseline`, the last being `benchmark_runs.compare`'s own `CompareView` — both handlers call **one** `compare_two_tx`, so a point cannot disagree with the compare action. S18 §9.4 is enforced before any number: only a `conveyor` point against a `conveyor` baseline that itself succeeded is plotted; a control, a non-conveyor or partial baseline, a differing oracle/prompt and a missed control are displayed with `comparable:false` and the reason, never dropped and never averaged. **The arm's door**: `benchmark_runs.start` takes an active `capability_agent`, records `subject_version` at start (S18 §3 — the version is pinned, never joined), and refuses a missing or unready binding `409 arm_not_ready` before the first case; a `process` subject is refused because a process run is card-scoped and a benchmark instance is not a card. **The producer** (`benchmark.case.produce`): one `agent.run` per case over `producer_instances_tx`, so the answer key is never in context; a typed refusal or an empty reply is `no_attempt` (never a model failure) and `MAX_PRODUCE_ATTEMPTS` (3) bounds a broken arm so it cannot hold a run live. **The verdict** (`benchmark.improvement.run`, enqueued by `benchmark_runs.start` when given a `baseline_run_id`) observes and compares through `benchmark_runs.get`/`.compare` — never a private path — and records `keep\|revert\|inconclusive` with the p-value on the candidate; it never starts a second candidate and never promotes. Tree **277 actions · 305 lock ops**, `AGENT_TOOLS` unchanged (43). ⛔ **The arm measures a tool-less agent**: it answers from the problem statement alone, so a low `conveyor` rate is not "the conveyor cannot fix bugs". Not built: the `process` producer and the `baseline` arm. Screen 14's data contract is already declared in `slices/S12-ui-buildout.md` row 14 (non-mutating `benchmark_runs.trend` + the candidate controls), so building it is S12's. Receipts `docs/evidence/S18-A.md` (the trend) and `S18-B.md` (the arm). **Process model 2026-11-09:** the arm pins the **process** (`process_id`) and the run's **process agent**; the old `procedure_id` pin migrates in `0035` **Session 2 (2026-11-09):** the producer's live path was dead — it invoked `agent.run`, whose handler refuses a direct call — and is now fixed to drive the shared `run_step` seam with the agent row's caps; `apps/server/tests/benchmark_producer.rs` proves **5/5** (including a re-delivery replay and the answer-key absence), with `agent_run`/`procedure_agent`/`benchmark_jobs` still green and the lock unchanged at 305. | closed — #12, #30 (evidence: `docs/evidence/S18-A.md`, `docs/evidence/S18-B.md`) |
| S19 | [`slices/S19-eval-builder.md`](slices/S19-eval-builder.md) | Eval builder — the `claude-api` `build-eval` + `eval-audit` methods as an aggregate | S02, S03, S04, S06, S09, S10, S11, S16 | two sign-offs load-bearing; a failed attempt leaves its slot empty; oracle ≈100 % / null ≈0 %; no answer-key action agent-reachable | **plan written 2026-11-09** — 10 tables (`eval`, `eval_version`, `eval_case`, `eval_metric`, `eval_run`, `eval_case_result`, `eval_attempt_error`, `eval_trace`, `eval_audit`, `eval_audit_finding`), **33 actions**, 3 scopes (`evals:read\|write\|approve`), 7 events, screens **15–20**, migration **`0026`**. The subject is a registered action (`completions`\|`copilot`\|`procedure`\|`external`; `agent_run` refused `409 subject_not_ready` until S13/S15). Sign-offs are `approval` rows (`eval_inputs`, `eval_grading`) carrying the instrument digest, so an edit voids them; the runner is one `job` per `(case, rep)`; cost is derived from S16's `inference_call`, which needs a small amendment (`caller_kind='eval'`, `eval_run_id`). **Built (A+B)** — 26 actions · 3 scopes · lock 258, tree **237 actions**; the case driver, the four runner properties, the tick and the reaper are **proved by execution** (`docs/evidence/S19-B.md`), and six eval tools are agent-reachable; **Part C (steps 13–17) built 2026-11-09** on `lane/s19-eval-build-c` — `eval_runs.report` (per-metric mean + CI over per-case means, noise floor and headroom over the held-out split, per-tag/per-split breakdown, error/truncation counts, cost from the recorded usage); the audit (`eval_audits.start\|get\|list`, `eval_findings.list\|decide`, one `eval.audit.run` job that runs the six-section checklist, the oracle/null controls over every programmatic pair, the judge's three known negatives and the noise-floor-vs-headroom line); `eval_runs.export` (gzip JSONL + traces as an S09 document, no answer key); `eval.prune` + its schedule row (eval_trace, 90 days); and the served-spec lock written. Tests: `eval_report` 5/5 · `eval_audit` 4/4 · `eval_controls` 3/3 · `eval_audits` 2/2 · `eval_roundtrip` 1/1 · `registry` 8/8 at **276 actions** · `parity_http_mcp` 4/4 · `--check-lock` 0 at **304 ops**. Receipt `docs/evidence/S19-C.md`. **S19 is 33/33 actions built** | closed — #13, #31 (evidence: `docs/evidence/S19-B.md`, `docs/evidence/S19-C.md`) |
| S20 | [`slices/S20-eval-hillclimb.md`](slices/S20-eval-hillclimb.md) | Eval hillclimb — the `eval-hillclimb` + `cost-hillclimb` loop over one eval version | S19 | a two-round climb keeps one and reverts one with the reason recorded; a paired delta reproduces by hand and refuses across versions; a fourth content round against a wall is refused | **closed — built; evidence `docs/evidence/S20.md`** (build began 2026-11-09 on lane `s20-eval-climb`). Corrected at the start: `eval_climb` already shipped in **`0026`**, so the slice's step 1 is stale; the only new DDL this slice needs is `eval_climb.narrative_md` (**migration `0029`**). Measured surface: **7 actions** (six `eval_climbs.*` + `eval_runs.regrade`), **1 new job kind** (`eval.regrade`), 2 events, no new scope (start/stop `evals:approve`, round/regrade `evals:write`, reads `evals:read`), screen **21** declared for S12. Owner rulings 2026-11-09: variant numbering **continues across climbs** (one *active* climb per eval); a grader fix is a **regrade into a new run**, never a re-grade in place; the report is `eval_climb.narrative_md`; the `AGENT_TOOLS` allowlist **is the one machine-channel grant set (the S06d floor); it is not retired** ("mcp is just another role … configured by tenant-admin"). Rounds are `eval_run` rows with `variant='v<N>'`; the split belongs to S19's version and cannot be redrawn; comparison reuses S17's exact McNemar; spend is derived at read time from the ledger model (W12), never a column. **Part A + the report are BUILT and proved by execution** (`docs/evidence/S20.md`; a two-round climb keeps one round and reverts the other with the reason recorded). **BUILT 2026-11-09:** `eval_runs.regrade` + the `eval.regrade` job kind (a new run under the eval's current version, one job per stored slot matched by `eval_case.ordinal`, grading the captured output and never re-invoking the subject; `evals:approve`), and the three action-level gate binaries (`eval_compare` 2, `eval_stall` 1, `eval_cost_walk` 1) plus the split proof and a regrade driver test. **247 actions on this branch · 33 eval actions · 30 events.** Wiring defects execution found and fixed: the stall gate was unreachable, a cost climb measured no cost or hold, `advance_lever` was never called, and `round_completed` fired only at `stop`. **Still open:** the `AGENT_TOOLS` grant set stays one contract (no retirement); the role matrix is its S06d floor and `served-spec.lock.json` (the last lane to settle writes it — this one's branch does not contain the peer registrations the lock would embed) | closed — #14 (evidence: `docs/evidence/S20.md`) |
| S21 | [`slices/S21-message-construction.md`](slices/S21-message-construction.md) | Message construction — a prompt compiled at run time from the procedure, capability/role and project/card sources, with selection, budgets and the `plan` projection | S09, S11, S13, S15, S16 | a required source missing refuses by name before a model call; identical recipe + facts compile byte-identically; an over-budget section refuses with its measured size | **remaining: none — step 11 merged 2026-11-25 (#697/PR #713)** — **plan written 2026-11-09** (D27). The v1 seam is **built** — migration `0030` (`prompt` + `prompt_section`, RLS, one active version per key), `conveyor_domain::prompt::compile` (pure, six source kinds, a required missing source refuses by name, SHA-256 of the compiled text), `conveyor_actions::prompt` (run / copilot / audit), the three surfaces resolving through it, and `seed::prompts_for_tenant` (`copilot_system@1`, `prompt_audit@1`, `agent@1`). **Step 1 built 2026-11-09 (lane `s21-message-construction`)** — migration `0031` adds `prompt.budget_chars` / `prompt_section.budget_chars` (characters; NULL = unbounded) and the `role` source kind. The renderer now refuses an over-budget section or prompt **with the measured size and never truncates**, renders the capability binding's intended role (`capability_agent.params->>'role'`) as its own section, and enforces the §4 trust order (instructions → procedure → capability/role → knowledge → project/card) by stable sort. Measured: domain prompt **6/6** (both budget boundaries included), store lib **37/37** + `prompt_catalogue` **4/4**, actions `prompt_compile` **4/4** + `procedure_agent_resolved` **1/1**, clippy `-D warnings` clean; four reversal proofs fired; fresh independent deep audit **YES** with its two non-blocking findings closed. Also fixed a red already in the tree: `crates/store/src/migrate.rs`'s embedded-set test ended at 29 while `0030` was on disk. No action, scope or route moved. **Step 2 built 2026-11-09** — the `plan` projection over declared `procedure_step.outputs`, derived on demand and enforced at publish. **Step 3 built 2026-11-22 (#15)** — `prompt_recipes.create\|list\|get\|activate\|retire` with `prompts:read\|write`, memory selection rendered as `prompt.memory`, and knowledge sections carrying selected retrieved content; design in `docs/decisions/0009-prompt-selection-and-recipe-authoring.md`, build record S21 §13, receipt `docs/evidence/S21-WORKPACKAGE.md`. **Step 4 built 2026-11-22 (#581)** — the `internal_agent` executor runtime: dispatch on `executor_kind` at `run.execute`, the pinned release as the execution authority, one `run_step` + one draft `document` + the `gate.precheck` laya decision, and the typed release grant bounding the agent's tool surface; design S21 §14, build record S21 §15, ADR 0010, receipt `docs/evidence/S21-EXECUTOR.md`. **Step 5 built and merged 2026-11-22 (#590)** — the applying gate: a `handover` parks the run in `waiting_approval`, the person's `executor` approval records a bound `gate.draft_apply` decision, and the `run.resume` worker applies the draft and finishes the run; `ladder.apply_draft`/`ladder.record` are hardened per rework `v1-w1c-2:T2`; design S21 §16, ADR 0011, receipt `docs/evidence/S21-APPLY.md`. **Step 6 built and merged 2026-11-23 (#599)** — the work package's run: `cards.create`/`cards.update` carry `job_binding_id` (an active binding, exposed on `CardOut`), `runs.create` inherits the card's binding and refuses a conflicting one, and every terminal root run of a card inserts one `attempt` hot memory row in the terminal transaction (succeeded, failed, cancelled and both reap sweeps); the live proof is recorded **blocked on the estate's caller licence**, not passed (S21-RUN.md); design S21 §17, ADR 0014, receipt `docs/evidence/S21-RUN.md`. **Step 7 built and merged 2026-11-23 (#612/PR #615)** — the run's episodic memory: the run's own prior steps render in the Memory section before the card's hot rows and the digest (`[step/<status>#<position>.<attempt>]`, whole bodies, a measured refusal over budget), `memory.recall` stops serving the digest as a hot row, and the process attempt is proved to reach the next run's prompt; design S21 §18, ADR 0015, receipt `docs/evidence/S21-MEMORY.md`; **no migration**. **Step 8 built and merged 2026-11-23 (#624/PR #627)** — the Request source: the current step's action text, resolved input, declared outputs, `on_result` and gate render as one request document in the process section and are passed unchanged to the laya judge; a synthetic run-level `agent.run` step contributes none of its executor envelope; design S21 §20, ADR 0016, receipt `docs/evidence/S21-REQUEST.md`; **no migration**. **Step 9 built and merged 2026-11-24 (#649/PR #651)** — the card handoff: `cards.assign` sets the card's active job binding, records what the receiver must know as one hot memory row, and starts the bound run in one transaction, refusing a second live root run and reusing the `runs.create` path and the `memory.remember` writer; design S21 §21, ADR 0017, receipt `docs/evidence/S21-HANDOFF.md`; **no migration**. **Step 10 built and merged 2026-11-24 (#656/PR #674)** — the L1 laya gate makes its own call: the ladder builds the case from the policy and an authored, versioned option set (`decision_option_sets.set\|get`), the engine performs the request as the external action `ladder.precheck`, and `ladder.evaluate` records a decision only from the engine's verified exchange (input-hash equality, 2xx, measured duration), with `Unavailable` following the policy's fail action and a non-firing `fire_when` not asked at all; the executor uses the same builder and makes one call per gate; design S21 §22, ADR 0018, receipt `docs/evidence/S21-LAYA.md`; **migration `0071`**. **Step 11 built and merged 2026-11-25 (#697/PR #713)** — the level closes: an accepted `gate.precheck` applies its draft when the policy declares `meta.on_accept=apply` (park by default, the one `apply_draft_tx` gate), an active `internal_agent` must resolve a prompt or `create/update`/readiness/`agent.run` refuse before any call and every call records a 64-hex `prompt_sha256` (`v1-p77-1`), `prompt_recipes.create` writes the recipe's `budget_chars` so the measured refusal is reachable (`v1-p77-2`), and the release compiles the knowledge layers base → industry → archetype → departments → job with `release_not_ready`/`department_conflict` (`v1-w1a-2`, `organisation_layers.set\|list`); design S21 §23, ADRs 0019/0020, receipts `S21-EXECUTION.md` and `T0-RELEASE-LAYERS.md`; **migration `0074`**. The budget residual is **not** this slice's: `v1-p75-1` is resolved on the #526 lane. | closed — #15, #581, #590, #599, #612, #624, #649, #656, #697, #734 (evidence: `docs/plans/slices/S21-message-construction.md`) |

**08 added 2026-12-07.** The w2v gap register ([`08-W2V-GAP-REGISTER.md`](08-W2V-GAP-REGISTER.md)) is a plan document, not a slice: it holds the ten measured gaps between the legacy media product and the conveyor across main and the active lanes, and the six unowned units U1–U6 whose issue drafts live under `docs/plans/w2v-gap/issues/`. Each U# unit opens its own issue when it is claimed.

**Status:** `ready` = executable now (no unmet predecessor); `plan written` = the plan is complete and waits for
its `depends_on`. Execution order for building is the table order. **S0 executes first** — it is the only slice
with no predecessor and it gates every scope decision. **S15 is listed last because of its number, not its
readiness:** its dependency is S11, so it may start as soon as S11 is built and does not wait for S14.

### Implementation record — where the build stands (2026-11-08)

*(This paragraph records the historical state at the close of **S06**; the dated pass totals are in the
sections below and the contract-delta register carries the 2026-11-09 inventory snapshot. Current slice
dispositions are the §Slices Current disposition column and the live programme record.)*
`$HOME/Movies/conveyor` holds a working 10-member workspace (still **no `.git`**): S01–S06 built and
fresh-agent validated — **41 of the 67 tables, 76 of the 225 actions, 32 events, migrations `0001`–`0005`**,
**273 tests / 0 failed** in one contiguous gate run. S06 was built in two halves (core: claim/jobs/runs/
approvals/andon; comms: messages/deliveries/notifications/channels/Telegram) and each half passed an
adversarial validator before the next started.

S06 corrections worth carrying (all measured, all fixed):
- `If-Match` is strict: a `0`/negative/malformed precondition is `412`, never coerced to version 1.
- The claim waiter is scheduled at the lease deadline and re-reads the CURRENT version; the payload's
  `expected_version` is informational (it could never win before).
- `approvals.decide` resumes the run on approval and cancels it on rejection — the domain has no
  `waiting_approval → failed` edge, and leaving the run live would hold `uq_run_live` forever.
- `open_gate_tx` emits `approval.requested` in the transition's transaction; `item_decisions` is persisted.
- `delivery` follows §3.6 exactly (pending → sent → delivered|failed|expired); a permanent failure
  (unknown kind, missing bot token/binding/chat) terminalises the row on the first attempt and dead-letters
  the job; retries re-attempt a `sent` row with `min(2^attempts·5s, 900s)`.
- `approval.redeliver` was **dropped**: nothing creates a delivery when a gate opens (S11 wires gate
  notifications), so it had no producer and no effect.
- Telegram: one process secret (`TELEGRAM_WEBHOOK_SECRET`, constant-time), binding→tenant by iterating the
  unscoped `tenant` table, `telegram:<update_id>` idempotency, and every non-auth condition ACKed 200
  (Telegram retries non-2xx); the reply calls the same `approvals.decide` as the web.
- The S06 scope set is NINE (`Scope::ALL` 24 → 33).

### S07-1 — governance core (built 2026-11-08)

Migration `0007_requirements.sql` ships §2.7's five tables (`outline`, `outline_node`, `quality_evaluation`,
`principle_conflict`, `project_request`), `pg_trgm` and the three trigram indexes §4 assigns to S07;
`outline*` ship as tables only (PENDING-S0, S08 owns the API). **31 actions, 11 events**, six scopes
(`Scope::ALL` 33 → 39), the `quality.score` job, and the catalogue seed. Six test files carry the slice's
properties: `s07_schema`, `s07_governance`, `s07_store`, `s07_seed` (store); `s07_assets`, `s07_requests`
(api); `quality_rubric` (server, drives a real worker). The served-spec lock is 121 ops.

S07 corrections worth carrying (all measured, all fixed):
- **One revision per mutation, always the same shape.** S03's `insert_asset_tx`/`transition_asset_tx` wrote
  a placeholder revision (`entity_type = <kind>`, three fields, server-side md5). They were rewired onto
  the one `write_revision`, so every mutation writes `entity_type='governed_asset'`, the full 14-key
  snapshot, SHA-256 of its canonical JSON, and `seq = version` — otherwise `compare 1..3` cannot work.
  `transitions.rs`'s one literal (`"requirement"` → `"governed_asset"`) moved with it.
- **`project_requests.promote` must build the board.** It created the project row only, while
  `projects.create` also builds the board and the template's five lanes (S5-D5). The board-from-template
  code is now ONE helper (`board::projects::insert_board_from_template`) used by both, in the same
  transaction — a promoted project is usable or nothing commits.
- **`quality.score` enqueues in the caller's transaction; the rubric runs in the worker.** The job row is
  atomic with the revision it scores; the scoring itself is post-commit, which is what §5.5's "after
  commit" protects against (the trigram reads holding the asset's row lock).
- `trace_links.list` serves **both** read directions from one action (either end is a filter) — the
  slice plan's two hand-written route files (`api/src/{requirements,…}.rs`) are not built; reads are
  actions, as S06 established.
- **No cursor on `catalogues.list` / `trace_links.list`**: the store reads take a limit and no keyset, so
  a supplied `cursor` is a `422` rather than a page that silently repeats.
- **The catalogue export is deduplicated across tenants.** RM's tables hold four tenants' copies of one
  vocabulary; `seed/catalogue.json` is distinct-on-name — **74 card types + 56 entries** (130 rows per tenant), not the 293/282/26
  totals. `pm_gates` and `architecture_standards` are empty, so their two rows are hand-authored.
- **RM's "matrix" is not S05's board matrix.** `pm_project_type_card_types` is
  `(card_type, phase, is_entry)` — which phase a card type is used in — not
  `{card_type: {from_list_kind: [to_list_kind]}}` that `may_move` reads. The import keeps RM's data under
  `project_type.meta.card_types` and gives every imported project type the **standard lane flow** under
  `meta.matrix`, so imported project types are usable; a type needing another flow overrides it.
- **`project_request.timeout` is deferred, not built.** fr's worker
  (`backend/src/workers/project-request-analysis-timeout.ts`) recovers requests stranded in `analysing`
  after **2 h** (not the 300 s the plan said); the conveyor's `project_request` has no `analysing` state
  (`draft|approved|rejected|promoted`), so the job has no transition to make. Revisit with S06a.
- `quality_evaluation` is append-only in the database too: `scripts/grants-runtime.sql` revokes UPDATE and
  DELETE from `conveyor_runtime`.
- The `parity_http_mcp` sample set is the gate that catches a new action with no HTTP/MCP parity proof —
  it failed on all 31 until the samples were added.
- **Independent validator, round 1 (FIX-FIRST, no blockers, 3 majors + 5 minors) — all fixed.** M1: the
  export shipped only RM's `default` board template, while `projects.create`/`promote` default to
  `standard` (which came from the dev-only seed), so a production-seeded tenant could not create a
  project. `seed/catalogue.json` now carries `standard` (five lanes, byte-identical to the dev seed's
  row) and `an_export_only_tenant_can_create_a_project_with_its_board` proves it. M2: the RLS test
  could not fail for a dropped policy (default-deny passes it) — it now counts `pg_policies` = 5 and
  reads each table back as its OWN tenant through the runtime role. M3: 8 of the 11 event types had no
  assertion — `governed_asset.*` and `project_request.*` are now asserted per mutation, including that a
  refused mutation writes none. Minors fixed: BOTH the transition and the supersession events now take `from`/`prev_data`
  from the row as the lock found it (`transition_asset_with_prior_tx`, and `supersede_asset_tx`
  returns the prior outgoing record), and the dry-run test also checks `card_type`. Two are recorded rather than changed: **the score is deterministic given (revision
  content, current trace links, current corpus)** — a rename legitimately changes an old revision's
  score, so "re-scoring yields the same number" holds for a quiescent database; and a trace end is
  spelled `governed_asset`, not `requirement` (§5.7's prose example uses the resource name, the store's
  whitelist is the table name).
- **Table count convention:** the 67-table register counts `tenant` and `app_user`; "46 of 67" includes
  them. A raw `pg_stat_user_tables` count is 47 (the extra is `_sqlx_migrations`).

### S07-2 — search and the eval set (built 2026-11-08)

`search.query` (one read-only action), the `search:read` scope (`Scope::ALL` 39 → **40**), `store/src/search.rs`
and two test files. **No table, no migration, no event.** Actions 107 → **108**, served-spec lock 121 → **122**.

**Completion record (CONTRACT §14):** `A/B × recall@5 · MRR · 40 queries · synthetic 128-asset corpus · 2026-11-08`

| arm | recall@5 | MRR |
|---|---|---|
| A — conjunctive `ILIKE` floor | 0.725 | 0.725 |
| **B — shipped FTS + trigram** | **1.000** | **0.946** |
| gap (target ≥ 0.20) | **0.275** | 0.221 |

Per intent (A → B recall@5): exact_key 1.000 → 1.000 · title 1.000 → 1.000 · body_phrase 1.000 → 1.000 ·
**paraphrase 0.000 → 1.000** · **typo 0.167 → 1.000**. The two intents the engine exists for are exactly the
two the floor cannot serve, which is what makes the comparison non-vacuous — and that is asserted
(`guard a`), not observed. **Baseline C (live RM `/search`) is unreachable** (`requirements_api` holds zero
requirements, principles and decisions) and the slice plan's stated fallback applies. **pgvector (arm D) is
not installed and was not needed** — the trigger in §5.6 never fired.
⚠️ The corpus and the 40 queries are synthetic and were authored knowing the engine is FTS + trigram, so the
absolute 1.000 is favourable by construction. **The load-bearing assertion is the delta against the floor**
and the per-intent floors, both of which a regression in either arm turns red.

**⛔ The finding that mattered — FORCE RLS disables every text-search index, silently.** Under a policy the
planner will not use an index whose qual is not leakproof, and `ts_match_vq` (`tsvector @@ tsquery`),
`texticlike` (`ILIKE`), `pg_trgm.similarity_op` (`%`) and `pg_trgm.word_similarity_op` (`<%`) all ship
`proleakproof = false`. Measured on `postgres:18` with a 50 000-row table, FORCE RLS and a
`NOSUPERUSER NOBYPASSRLS` role: **before**, `Bitmap Index Scan on <tenant btree>` + `Filter: tsv @@ …` —
an O(rows-per-tenant) sweep with no error; **after** marking the two operators `LEAKPROOF`, the same
statement, role and policy plan as `BitmapOr → governed_asset_tsv_idx + governed_asset_title_trgm_idx`
(1.6 ms). The `ALTER FUNCTION` needs a superuser and `conveyor_migrate` is `NOSUPERUSER` **by contract**, so
it lives in **`scripts/db-roles.sql`** — the file whose whole purpose is "run me as a superuser before
migrating". It now creates `pg_trgm`, marks both operators, and **raises** if either is still not leakproof;
every test harness and the dev stack already `include_str!` that file, so all of them get it. Recorded in
`01-CONTRACT.md` §2 and `02-DATA-ARCHITECTURE.md` §7 so no later slice re-derives it — and so nobody
"fixes" it by relaxing FORCE RLS. `crates/api/tests/search_index.rs` asserts `proleakproof` by name, so a
database provisioned without the step fails there instead of degrading.

S07-2 corrections worth carrying (all measured, all fixed):
- **`similarity` is the wrong trigram function.** `similarity('authentcation','Authentication service for
  enterprise tenants') = 0.255` — below the `%` threshold of 0.3, so a typo is never found.
  `word_similarity` over the same pair is **0.706**. The arms use `<%` / `word_similarity`; `%` /
  `similarity` would make the whole trigram arm decorative. `EXPLAIN` confirms `<%` is served by
  `gin_trgm_ops` (`Index Cond: (title %> 'paymnet')`).
- **The default `pg_trgm.word_similarity_threshold` of 0.6 is too high.** `word_similarity('paymnet',
  'Payment reconciliation ledger') = 0.500`; all six eval typos score 0.545–0.857 and **none** scores below
  0.545. `search_tx` sets the threshold to **0.40** with `set_config(..., true)` — transaction-local, the
  same safe form `begin_scoped` uses, never a session-level `SET` behind the pooler — and the test asserts
  it returns to 0.6 in the next transaction.
- **The exact-key bonus was dead code.** The asset arm restricted on `tsv @@ tsq OR $q <% title`, so a query
  that is nothing but a key — the exact case the bonus exists for — was filtered out before the bonus could
  score it. `OR key = $q` (and `OR code = $q` on the catalogue arm) make it reachable; the test proves it
  with a key the `english` configuration drops entirely.
- **`governed_asset.tsv` includes `key`**, so most keys *do* match FTS on their own. The disjunct is still
  load-bearing, just not for the reason the fix first assumed.
- **`superseded` corpus rows need a successor.** `governed_asset_superseded_pointer` rejects a
  `superseded` row without `superseded_by_id`, so the six such eval fixtures are inserted last, each
  pointing at an already-inserted asset.
- **The eval test is `#[ignore]`d but a structural test beside it is not**, so `cargo test --workspace`
  still fails if the data rots (39 queries, a missing expected key, a two-token typo).

**Independent validator (fresh agent, wrote none of it): PASS — 0 blockers, 0 majors, 6 minors.**
It reproduced the gate, the eval metrics from raw data, every refusal path, the cross-tenant zeros, and the
LEAKPROOF reversal (un-marking the operators turned the plan back into a tenant-btree scan). Its ablation
work is the part worth keeping, because it measured *which* assertions can actually fail:
- **The absolute thresholds are weak; the delta is not.** FTS-only ablation scored recall 0.838 / MRR 0.850
  and trigram-only 0.800 / 0.800 — both **above** 0.75 and 0.60. What goes red is `B ≥ A + 0.20` (gaps fell
  to 0.113 and 0.075) and `guard b` per intent (typo 0.000, body_phrase 0.000). **So the delta and the
  per-intent floor are the real gates; treat the overall numbers as reporting.**
- **The eval cannot see the key-exact bonus disappear** — `governed_asset.tsv` contains `key`, so
  `REQ-AUTH-001` matches FTS on its own and exact_key recall stays 1.000 without the bonus. The bonus is
  covered only by `crates/store/tests/s07_search.rs`'s stopword-key case. Do not delete that test.
- **`guard a` is a data check, not an engine check** — it reads the ILIKE floor only, so only editing the
  JSON can turn it red. That is deliberate (decision 10a); know which one you are relying on.
- Fixed as a result: this slice plan's gate used `grep -qE 'Bitmap|Index Scan'`, which the *degraded* plan
  satisfies. It now names the two GIN indexes, and the note beside it explains why.
- Recorded, not changed: the relevance gate is `#[ignore]` (the repo has no CI, so `/tmp/s072-gate.sh`-style
  manual gates are the only automation — a future lane should decide whether that is enough).

### S08 Part A — portfolio and TOC (built 2026-11-08)

Migration `0008_s08_portfolio.sql` ships §2.9's four tables (`project_stakeholder`, `project_capability`,
`deliverable`, `register_item`), all `ENABLE`+`FORCE` RLS. **33 actions** — programmes 4, stakeholders 5,
project_capabilities 4, deliverables 5, registers 5, tocs 6, toc_nodes 4 — over those four tables plus S03's
`programme` and **S07's `outline`/`outline_node`** (S08 ships no TOC table: S08-D5). Two scopes
(`Scope::ALL` 40 → **42**), two events (`portfolio.changed`, `toc.changed`). Actions 108 → **141**, tables
46 → **50**, events 43 → **45**, served-spec lock 122 → **155**.

**Part A is build-order steps 1–6** (`docs/plans/slices/S08-governance-modelling.md`). **Part B** — the seven
model tables, the ArchiMate 3.2 / UML 2.5.1 profiles, views, SVG/PNG/PDF/XMI rendering, the golden fixtures
and the four read-only architecture tools — is the next lane and shares no file with this one.

S08 Part A corrections worth carrying (all measured, all fixed):
- ⛔ **`outline`/`outline_node` carry no `version` column**, and an applied migration is immutable, so a
  version-based `If-Match` cannot address the TOC. The ETag is the row's `updated_at` as RFC 3339 and is
  compared **under the same row lock the write uses**. This forced a real seam change:
  `InvokeRequest.precondition: Option<Precondition::Version(i64) | Tag(String)>` and
  `HandlerCtx.if_match: Option<String>` alongside `HandlerCtx.version` — `crates/actions/src/invoke.rs`,
  `api/src/actions.rs`, `server/src/export.rs`. Existing version-based actions are unchanged and still
  refuse correctly; `mcp_input` now forwards a non-numeric `_version` as a tag, and the parity test asserts
  **200** (not merely body equality) for the three tagged samples.
- **`portfolio:read`/`portfolio:write` are new scopes rather than `projects:*`.** `projects:write` is
  **admin-only**, which would have made `stakeholders.create` and `deliverables.update` admin work. A member
  owns those; `portfolio:write` is granted to member/admin/owner.
- **A deliberate deviation from S07's pattern: portfolio events are written by the STORE, not the action.**
  The store test that proves "exactly one `portfolio.changed` per mutation" cannot reach
  `actions::board::events::append_raw_event`, and the row and its doorbell cannot be separated if the store
  owns both. The TOC actions still emit from the action layer. **Two patterns now coexist in one slice** —
  recorded as a consistency cost, not a defect; a later lane should pick one.
- **`deliverable.kind_code` and `project_capability.capability_code` resolve against `catalogue_entry`** in
  the caller's tenant (`deliverable_kind`/`milestone_kind`/`capability`), not by FK; a miss is a `422` naming
  the field. `register_item.kind` is a Rust-validated `resource|risk|benefit`, matching the DB CHECK.
- **`tocs.*` sees only `kind IN ('ltp','toc')`.** A `wbs` outline is S07's and is invisible to this surface;
  naming `wbs` is a `422`, not a silent default.
- **`project_capabilities.create` is unique per `(tenant, project, capability_code)`**, so the parity sample
  prepares its own project each round — round B collided with round A on the fixture project and got a `409`.
- Each bump of the migration ledger breaks `crates/store/tests/s07_schema.rs`'s exact-version assertion by
  design; the test now reads `{1,2,3,4,5,7,8}` and its doc comment says to keep it in step with the directory.
- `cargo fmt --check` is **in the gate**. It was red in three S07-2 files and no gate had run it.
- ⛔ **A pre-existing flaky test blocked this slice's gate, and it was not S08's code.**
  `the_matrix_cache_expires_so_a_changed_or_deleted_row_takes_effect`
  (`crates/actions/tests/board.rs`) asserts that a value is still served from the matrix cache
  inside its TTL — while **every other test's `fixture()` called the process-global
  `matrix::clear_cache()`**, emptying the entry between the warm read and the assertion. It
  passed 10/10 alone and failed under `cargo test --workspace` on a loaded machine, so the
  first gate run was green by luck. Fixed at the root: `matrix::clear_cache_for(tenant)` drops
  only that tenant's entries (the map is already keyed by tenant) and every fixture now uses
  it; `clear_cache()` survives for the whole-map case and is called nowhere in the actions
  test binaries. **The lesson is the general one: a process-global test fixture hook plus any
  test that asserts on that global is a race, and load is what exposes it.**

### S08 Part B1 — governance models, profiles, validation (built 2026-11-08)

Migration `0009_s08_models.sql` ships §2.8's seven tables (`model`, `model_element`, `model_relationship`,
`model_view`, `view_object`, `view_connection`, `model_validation_run`), all `ENABLE`+`FORCE` RLS with one
`tenant_isolation` policy each. **32 actions** — `models.*` 8, `model_elements.*` 4, `model_relationships.*`
4, `model_views.*` 6, `view_objects.*` 3, `view_connections.*` 3, and the four read-only architecture tools —
over them; two scopes (`Scope::ALL` 42 → **44**); three events (`model.created`, `model.published`,
`model.validated`). **Actions 141 → 173, tables 50 → 57, events 45 → 48, served-spec lock 155 → 187.**

**B1 is build-order steps 7–12, 17 and 18.** **B2** is `crates/render` — byte-identical SVG/PNG/PDF, the XMI
codec, the golden fixtures — plus the three actions that need it (`models.render`, `models.export_xmi`,
`models.import_xmi`). Together they are the slice's 35.

S08 Part B1 corrections worth carrying (all measured, all fixed):
- ⛔ **A model revision is written at publish and import, never per mutation.** `revision.content` is capped at
  **512 KiB** by the data architecture (raised from 256 KiB by owner direction 2026-12-25), and a full-model
  snapshot per `view_objects.create` would be O(N²), serialise the model row and breach the cap.
  `models.publish` freezes the graph, refuses an oversized document with `422 revision-too-large`
  (**never truncates**), and supersedes the previous published revision in the same transaction.
  `store/src/model.rs`'s test drives a graph past the cap and proves nothing was written.
- ⛔ **There are two `content_hash` conventions in the store and they disagree.**
  `governance::write_snapshot_revision` stores `conveyor_domain::compare::content_hash` (SHA-256 of the
  canonical JSON); `revision::insert_revision_tx` stores `md5(content::text)`. The model path uses the canonical
  one — **do not use `insert_revision_tx`**, whose only remaining caller is a test, and retire it in a later
  slice.
- **The profile is a strict subset of the registry, chosen by consumers.** Measured: registry **61 concepts /
  11 relationships**; profile **30 / 11**; deferred **31** (physical 4, business 7, application 5, technology 9,
  motivation 3, implementation 2, other 1). RM's `architecture_*` / `uml_*` / `modeling_*` tables hold **zero
  rows**, so §7.2's completion record closes on its stated default; fr's `modeling/archimate.ts` carries the same
  11 relationship kinds and `modeling/uml.ts` 25 UML kinds, of which 10 are in profile.
- **`models.publish` must carry the current row on a 412.** Its first version mapped a `VersionMismatch` straight
  to `precondition`; the HTTP test caught it. Every guarded write re-reads and returns `precondition_with`.
- **`ModelStoreError::KindRefused` exists so a bad `kind` is a `422` naming the field.** The first cut of the
  view store borrowed `BadCursor` for it, which read "page cursor is malformed" for a bad diagram kind.
- **`model_views.generate` writes through `view::replace_objects_tx` and then bumps the view's version** —
  replacing a view's contents is an edit, so the previous ETag must go stale (`412` on reuse).
- **Deletes declare `effect = "destructive"`**, like every other delete in the workspace; the first cut of the
  six model deletes said `"write"`.
- `crates/store/tests/s07_schema.rs`'s applied-version set is now `{1,2,3,4,5,7,8,9}` (breaks by design).
- **Legality is layer-level for ArchiMate and kind-level for UML.** The full 30 × 11 × 30 relationship table is
  not transcribed — composition/aggregation/specialization/association must join two elements of the same layer,
  and UML's `include`/`extend`/`message`/`realization` name their endpoint kinds. A rule that rejects a legal
  model is worse than one that misses an illegal edge.

**Next executable, in order (corrected 2026-11-08 — this list used to start with S08 Part B2, which is built):**
1. ~~**S09 Lane A**~~ **done 2026-11-08** — `documents.ingest` (27/27) and the sealed webhook secret
   (migration `0014`). S09 is complete.
2. ~~**S11 — procedures.**~~ **CLOSED 2026-11-10** (see the S11 row); the slices that waited on it
   are built. Migration **`0015`** (the plan said `0012`, which retention and documents took).
3. **S00 day 2 — DONE (corrected 2026-12-14).** The second sample was taken at `2026-11-08T22:21:24Z`
   (1,241,610 control lines; `parity/SUMMARY.md:16-21`), and S00 is signed 2026-11-08; day 2's five A-hit
   contradictions and the 13 PENDING-S0 verdicts are resolved in `parity/`. It no longer blocks S14.
4. ~~**S06a is deferred** until the `nonagenticai_mcp_server`/`agent` work on the other machine settles: it
   edits those repos, which this lane does not own.~~ **S06a is superseded by S06b (SPEC D19, 2026-11-08).** The
   conveyor half of S06b is built; the agent half is a registration plus a licence credential.
5. **S16 — inference ledger and prompt audit (D23). ✅ BUILT 2026-11-09.** Its four dependencies (S02,
   S03, S10, S11) were all built; it did not wait for S12–S15. Evidence in S16 §12 and the
   `s16-inference-build` lease row. (The two prune schedule rows now exist in `crates/store/src/schedule.rs`; the
   live-router rehearsal remains carried on #2237.)

**Build corrections a fresh session must not re-derive:** store modules are flat (`card.rs`, `list.rs`; no
`store/src/board/`); `migrate --dev-seed` seeds the `delivery` project_type + `standard` board_template (S07 owns
the full catalogue seed); webhook `event` names are the register types (`card.moved`), not Planka camelCase; the
webhook signing secret is stored verbatim in `secret_ciphertext` until S09's KEK; an applied migration is
immutable — the S05b comment edit + hand-patched `_sqlx_migrations` is recorded as a process violation, and no
other DB copies exist.

⛔ **`0001`–`0012` are FROZEN as of 2026-11-08 17:46Z — comment text included.** sqlx records a SHA-384 of each
file; editing one byte (even a citation in a comment) makes the next `migrate` refuse with *"previously applied but
has been modified"*. `0011`'s evidence citation was corrected before the freeze and the dev schema was re-migrated
from scratch afterwards (no data existed), so file and DB agree today. **A future correction goes in this file or
in `02-DATA-ARCHITECTURE.md`, never inside an applied migration.** `0011`'s own header still quotes a line range (188-222) that went stale the same day; it is
**left alone on purpose** — the durable anchor is the `02-day2-method.txt` §9 heading, which is what this file and
data-arch cite. Verify at any time, without touching anything:

```bash
for f in migrations/*.sql; do v=$(basename "$f" | sed 's/^0*\([0-9]*\)_.*/\1/'); \
  test "$(shasum -a 384 "$f" | awk '{print $1}')" = \
       "$(psql "$DATABASE_MIGRATE_URL" -tAc "SELECT encode(checksum,'hex') FROM _sqlx_migrations WHERE version=$v")" \
  && echo "v$v OK" || echo "v$v MISMATCH"; done
```

## Binding data model

| File | What it is | Binding on |
|---|---|---|
| [`02-DATA-ARCHITECTURE.md`](02-DATA-ARCHITECTURE.md) | Every table (columns, keys, FKs, RLS, indexes, retention), every state machine, the JSONB policy, the data dependency graph, and a **total** mapping of the fr / RM / Planka source tables to target-or-dropped | S03 implements it; **no slice may add a table that is not in it** |

## Source map

| File | Covers | Anchors |
|---|---|---|
| [`02-source-map/10-agent-patterns.md`](02-source-map/10-agent-patterns.md) | `agent`, `template-rust-service`, `strata_rag` | S02, S03, S04, S06, S06b, S06c, S15 |
| [`02-source-map/20-fr.md`](02-source-map/20-fr.md) | fr backend surface, capabilities, channels, workers, licence | S02, S05, S06, S09, S10, S12 |
| [`02-source-map/30-rm-planka-mcp-n8n.md`](02-source-map/30-rm-planka-mcp-n8n.md) | RM routers, Planka features, mcp_server channel, n8n flows/nodes | S00, S05, S06b, S07, S08, S13 |
| [`02-source-map/40-live-state.md`](02-source-map/40-live-state.md) | measured live constraints: Loki 24 h, n8n 3 d, empty Planka, row counts | S00, S05, S14 |
| [`02-source-map/50-schema-inventory.md`](02-source-map/50-schema-inventory.md) | complete fr/RM/Planka table lists the data model maps | S03, data architecture |

## Coverage — every SPEC section lands somewhere

| SPEC | Covered by |
|---|---|
| §1 Context | this file (no build work) |
| §2 What this spec proposes | S02 (spine), S13 (engine); scope list in `01-CONTRACT.md` |
| §3 D1–D24 | `01-CONTRACT.md` §1–§19; D17 → S06; **D19 → S06b; D20 → S15; D21 → S06c; D22 → S13/S15 (§17); D23 → S16 (§18); D24 → S17/S18 (§19)** |
| §4 Scope boundaries | S00 (what is actually used), every slice's OUT list |
| §4.5 The agent interface (D19) | **S06b** (`/mcp`, machine principal, tools, gate) |
| §5.1 Stack | S02 |
| §5.2 Repository layout | S02 |
| §5.3 Data | S03 |
| §5.4 Auth / tenancy | S02 |
| §5.5 Action registry | S04 |
| §5.6 Realtime and jobs | S02 (SSE + jobs), S03 (tables) |
| §5.7 UI | S01 (decision), S12 (build-out — screens 11–14 are declared by S16, S17 and S18) |
| §5.8 Channels | S06 (delivery module), S10 (MCP/AG-UI surface) |
| §5.9 Deployment | S02 (local), S14 (cluster) |
| §6 Unified domain model | S03; capability/knowledge/memory → S15 (`docs/KNOWLEDGE-MEMORY.md`); executor model (D22) → CONTRACT §17, S13 (`agent.run`), S15 (spec); benchmark suite/instance/run/case → S17 (D24) |
| §7 API | S04 (conventions + registry routes) |
| §8 Delivery plan | this file |
| §9 Verification | each slice's Gate section |
| §10 What this buys | this file (target metrics) |
| §11 R1–R11 | R1→S08 · R2→S07 · R3→S10 · R4→S13 · R5→S00 · R6→S02 · R7→S14 · R8→S02/S03 · R9→S14 · R10→S03 · R11→S06b |
| §12 Open decisions | "Open questions" below |

## Corrections to the SPEC found while planning (measured, 2026-11-07)

1. **SPEC §9 assumes ingress logs give per-path usage. Loki retention is 24 h** (`configmap-loki-config.yaml`,
   `retention_period: 24h`). The access log is a one-day sample — S0 must label it as such. See `02-source-map/40-live-state.md`.
2. **n8n execution history is 3 days** (470 rows, 2026-11-04 → 11-07), not a usage history. The 348 workflows'
   `nodes` JSON is the durable evidence.
3. **The live Planka DB is test data** — 4 boards, 5 cards, all `[agent-contract-test]`. It cannot evidence usage.
4. **The `planka-private` fork source is not on this machine.** `~/Movies/kanban` is `nonagenticai/kanban-mcp`;
   `kanban/planka/` is empty. S05 ports from `kanban/docs/openapi.json` (67 paths) + the live `kanban` schema.
5. **SPEC §5.2 path is wrong:** `agent/migrations/0001_tenancy.sql` → `agent/crates/agent-api/migrations/0001_tenancy.sql`.
6. **fr's outbound MCP emitter is not in `channels/`:** it is `backend/src/domain/engagement/adapters/mcp.ts`
   (`channels/mcp.ts` is inbound only). S06a must start at the adapter.
7. **`template-rust-service/scripts/rename.sh` cannot run here** — it uses `git ls-files`, and this is not a repo
   (CONTRACT §13). S02 builds the workspace by hand from the template's patterns.
8. **Rust:** 1.99.0 is installed but rustup's default is 1.98.0 — and **`~/.cargo/bin` is on no shell
   `PATH`**, so a bare `cargo` is "command not found". Every shell starts with `source ~/.cargo/env`;
   `rust-toolchain.toml` pins 1.99.0. See `01-CONTRACT.md` §16.
9. **Of the 348 n8n flows, only ~1 is a workflow after the split** (S13): 280 are the card-type × list matrix
   (`catalogue_entry`), 51 are procedures, 4 are named platform jobs, and of the 13 remaining, 12 are inactive
   (`zz.*`/dead) and **1 (`kata.open`) is live**. The engine is justified by 1 workflow, not 348 — say so plainly.
10. **The channel has two URLs, not one.** `mcp-external-driver` (namespace `mcp`, listens on **8036**) carries
    `MCP_FR_BASE_URL=http://fr-backend.fr.svc.cluster.local:8888` + `MCP_FR_CHANNEL_SECRET`; the **fr backend
    deployment** carries the outbound `MCP_EVENTS_URL=http://mcp.mcp.svc.cluster.local:8033/api/channels/fr/events`
    (the mcp service listens on **8033**). The cutover rewrites `MCP_FR_BASE_URL` to
    `http://conveyor.conveyor.svc.cluster.local:8930` and rotates the one shared secret; the conveyor reads its
    own `MCP_EVENTS_URL`. Measured 2026-11-07 in `gitops-production/clusters/strato/services/mcp/`.

## Measured while completing the plans (2026-11-07 — replaces a marker, not a guess)

11. **S0's probes now resolve.** n8n `execution_entity` is camelCase (`workflowId`, `startedAt`) and
    `workflow_entity.nodes` is `json`; Keycloak clients are in database `keycloak`, table `client`
    (`realm_id`, `client_id`, `enabled`); the Loki per-path query was validated on a 5-minute window with a
    **3,743-line positive control**; `pgvector/pgvector:0.8.7-pg18` exists (amd64 `sha256:2547711f871f…`,
    arm64 `sha256:ed9dc4e391eb…`).
12. **8 of the 24 `n8n-nodes-*` packages are cloned locally** (the ninth local package is `license-validator`,
    which is not one of them) — `30-rm-planka-mcp-n8n.md` says which, and S13/S04 must not assume an operation
    exists because a package is unlisted.
13. **Planka's schema is 33 tables, not 30** (`\dt` on `kanban`); the disposition of all 33 is
    `02-DATA-ARCHITECTURE §7.3`.
14. **The toolchain is not present by default:** `check-jsonschema`, `trunk`, `cargo-leptos` and
    `wasm32-unknown-unknown` are all absent — S00 installs the first, S01 the other three. `~/.cargo/bin` is on
    no `PATH` (item 8).

## Measured in pass 4 (2026-11-07 — when D18 was recorded)

15. **A question is an approval.** `nonagenticai_mcp_server/src/external/adapter.py:55` — *"Every task input is
    an fr approval (n8n questions are routed through fr too)"*. The conveyor needs no second "question" concept;
    `approval` is the human-escalation primitive (SPEC §4.5, §6; CONTRACT §8).
16. **The agent principal is already modelled, in fr and here.** fr's `agent_members` gives it a **uuid-v8**
    `user_id`, an `address LIKE 'agent:%'` unique per `(tenant, product)` (`fr/backend/src/db/schema.ts:2257-2273`).
    The conveyor's `app_user.kind='agent'` (null `oidc_subject`) is the same principal; there is no separate agent table.
17. **fr records the decider's kind and the conveyor had dropped it.** `approval_decisions.decided_by_kind ∈
    human|triage_agent|rule|agent` (NOT NULL, default `human`, migration 211) plus `via jsonb`
    `{channel, agent_member_id, product, job_id?}` (migration 219) — `schema.ts:1639,1640-1642`. Both are now carried
    on `approval_decision` (§2.3), because without them "an agent decided" is not recordable.
18. **The agent's answer vocabulary is two verbs plus text, and nothing else.** `tasks/update` accepts only
    `decision ∈ {approved, rejected}` with `comment`/`reason`; `decline`/`cancel` send nothing; it is forwarded as
    `approve <id> [comment]` / `reject <id> [reason]` (`src/external/fr.py:141-150`). Anything richer is a change to
    `mcp_server` + `agent`, not to the cutover — recorded in `S06a` §10 as the augmentation-semantics question.
19. **Refuted, and do not re-raise it:** `$HOME/Movies/kanban` is `nonagenticai/kanban-mcp` (an MCP wrapper),
    **not** the Planka fork — `git remote -v` says so and `kanban/planka/` holds only `.env` + `.vscode`. Its
    `swagger.json` (67 paths) documents the Planka *API*; its `Webhook` schema types `events` as a bare string array
    with no per-event payload, so it cannot close S05's `data` envelope question. Correction 4 above stands.

| `s06d-connector-standard` | **S06d — the interaction connector standard.** One registry entry per connector kind (typed config + schema, named sealed secrets, default grants, thin authenticate/parse/send), one inbound route + shared command grammar, per-tenant service identities, tenant-admin per-action grants with a hard machine floor, multicast dispatch with first-response close, and DB/UI configuration (`channels.kinds|bind|get|list|unbind|test|policy_*`). W1 (the generic eval-signoff door) and the procedure publisher-authority gate are closed in the same slice. No push/PR until the train's CI is fixed (owner instruction). | `migrations/0038_s06d_connector_standard.sql`, `crates/actions/src/channel/**`, `crates/actions/src/control/channels.rs`, `crates/actions/src/{invoke,spec,agent_surface,mcp,procedure/procedures}.rs`, `crates/auth/src/{principal,authn,lib}.rs`, `crates/store/src/{rbac,channel,delivery,interaction,migrate}.rs`, `crates/domain/src/{approval,channel}.rs`, `crates/api/src/{lib,config,routes/channels}.rs`, `apps/server/src/worker.rs`, the connector/policy/inbound/multicast tests, `served-spec.lock.json`, `docs/plans/slices/S06d-connector-standard.md`, `docs/plans/handoffs/S12-connectors.md`, `docs/SPEC.md` (D31), `docs/plans/{01-CONTRACT,00-INDEX}.md`, `docs/plans/slices/S06b-agent-direct-interface.md` | 2026-11-10 | **GATE-GREEN (targeted, 2026-11-10)**: the full workspace run found exactly five failures — the OpenAPI route/count (the removed Telegram path, 277→284), the external-call allowlist (the new `webhook.rs` transport), `kata_role` (a machine credential is channel-bound now), the default-schedule list (two new kinds) and a nil-tenant unit test — all fixed and their binaries re-run green; `clippy --workspace --all-targets -D warnings` and `fmt --check` clean; served-spec lock OK. Full suite not re-run end-to-end after the five fixes (each affected binary was). No push — owner CI hold; the S12 lane merges `slice/train-2026-11-09/s06d`. |
## Migration sequence (adjudication record; applied migrations are never deleted or rewritten)

**Measured 2026-12-25 at this delivery head (`origin/main` `b9b96f9849`):** `migrations/` carries **284 tracked `.sql` files** through `0289_produce_qc_result.sql` (247 at `origin/main` `1daf5094e8`; the later block includes `0277_tenant_removal.sql` from #3471/P5 and the architecture buildout migrations through `0289_produce_qc_result.sql`). Applied migrations are preserved — no shipped migration is deleted or rewritten (CONTRACT §2). The list below is the historical per-slice reservation and adjudication record, not a complete current inventory; the earlier "migrations through `0032`" snapshots are historical measurements, not the current count.

`0001_platform` (S02) · `0002_domain` (S03) · `0003_action_registry` (S04) · `0004_board` (S05) ·
`0005_control_plane` (S06) · `0006` reserved (S06b ships none — `approvals.request` writes S03's `approval`) ·
`0007_requirements` (S07) · `0008_s08_portfolio` + `0009_s08_models` (S08) · `0010_s08_retention` (S08 B2) ·
`0011_drop_unused_tables` (S00 day-2 verdicts) · `0012_retention_chain` · `0013_documents` (S09) ·
`0014_webhook_secret_seal` (S09 Lane A) · `0015_s11_procedure` + `0016_procedure_draft` +
`0017_procedure_lock_version` (S11) · `0018_copilot` (S10) · `0019_s13_workflow` (S13, applied 2026-11-09) ·
`0020_capability` (S15, **applied 2026-11-09** — five tables, the 17 catalogue rows moved, the
`card_type`/`procedure` capability columns) · `0021_s11_run_capability` (S11, applied 2026-11-09 — the two
forward-reference `run` columns; no FK) · `0022_s11_kata_executor_role` (S11, applied — a role value, no
table) · `0023_s06c_mcp_tasks` (S06c, applied — two indexes, still no table) · `0024_s16_inference_audit`
(S16, applied — the three tables of `02-DATA-ARCHITECTURE §2.17`) · `0025_s17_benchmark` (S17, **applied** —
the four tables of §2.18; S18 ships none) · `0026_s19_eval` (S19, **applied** — the ten tables of §2.19 plus
the `approval.eval_id` column and `uq_appr_eval_pending`) · `0027_run_capability_fks` (S15, **applied
2026-11-09** — the FKs 0021 could not declare, because 0021 runs after 0020 on a fresh database; measured
`42703`). **S20's `eval_climb` table takes the next free number, `0028`.** S12 and S14 ship none.
**Applied since:** `0028_rbac_provisioning` (S12 wave 2's RBAC), `0029_s20_eval_climb_report` (S20),
`0030_prompt_catalogue` (S13's D27 seam), `0031_s21_prompt_budget` (S21 step 1 — `prompt`/`prompt_section`
character budgets and the `role` source kind), `0032_s21_plan_outputs` (S21 step 2 — `procedure_step.outputs`,
the declared step outputs the plan projection validates). **On disk (2026-11-10):** the train's
`0033_d23_eval_caller` and `0034_s18_kata_arm` keep their numbers. S13 ships **`0035_process_tree`** — the
`procedure`→`process` and `procedure_step`→`process_step` renames, the **new
`procedure` SOP** table and **`process_map`**, the run tree (`parent_run_id`/`step_id`/`depth` + the root-only live
indexes), `process_step.kind`/`actor`/`child_process_key`/`process_agent_id`/`procedure_id`,
`capability.kind`, `capability_agent.role`/`process_key`/`toolset`, `run_step.judge`,
`event.bus_stream_id`/`published_at`, and `inference_call.caller_kind` `procedure_step`→`process_step` — and
**`0036_s19_output_grade`** (S19's per-output grade path). **There is no drop migration:** the workflow engine is
retained (owner ruling 2026-11-09), so `workflow`/`run.workflow_id` stay and no table is dropped.
**`0037_run_tree_workflow_step`** (S13's W5: a workflow parent starts its child from a
`run_step`, not a `process_step`) and **`0038_s06d_connector_standard`** (S06d: the
connector grant table, the multicast dispatch ledger, the open kind vocabulary, the
`service` decider kind and the Telegram identity backfill).
**Reserved 2026-11-22:** `0062_s21_prompt_selection` (S21 step 3, #15 — the draft/active/retired
recipe lifecycle, `prompt_section.selector`, and `memory` as a section kind; the number is re-checked
at merge because the list above is not exhaustive).

**S21 step 4 (#581) ships NO migration.** Its state lives in existing rows: the release anatomy and
its typed grants inside `job_release.release_snapshot` / `job_binding.release_snapshot` (0040), the
run-level trace in `run`/`run_step` (0002/0015/0019, `run_step.node_id` is already nullable), the
draft in `document` (0013), the decision in `decision` (0040/0046), and the tool rows in 0055. The
only structural change is Rust's `NewWorkflowStep.node_id: String → Option<String>`.

**S21 step 5 (#590) ships NO migration.** The park, the decision and the apply reuse existing rows:
`approval.meta` and `decision.meta` (0040/0046) carry the draft identity, `approval.kind` and
`job.kind` are free text (0002/0001), and the `waiting_approval → running` edge is already in the
domain table. The only new row is the `run.resume` job.

**S21 step 6 (#599) ships NO migration.** `card.job_binding_id` is the column `0040` already added;
`work_package_memory` and its kinds are S15's `0020`; the terminal transitions already exist. The
only structural change is Rust: `NewCard`, `CardRecord` and `CardOut` carry the column, and the
terminal hook inserts the attempt row.

**S21 step 7 (#612) ships NO migration.** The prior-step read reuses `run_step` (`0015`) under
`run_step_run_idx`; the selector's new members live in the existing `prompt_section.selector` jsonb
(`0062`). No schema change.

**S21 step 8 (#624) ships NO migration.** The request read reuses `run_step.input` (`0015`, written
at claim) and the frozen `process_step.outputs`/`action_text`/`gate_kind` (`0032`/`0058`); no column,
no table. The compiler reads and writes nothing.

**S21 step 9 (#649) ships NO migration.** The handoff writes `card.job_binding_id` (`0040`),
`work_package_memory` (`0020`), and `run`/`job`/`event` (`0002`); the live-run invariant is `0035`'s
`uq_run_live`. No column, no table.

**S21 step 10 (#656) ships migration `0071`.** It adds `decision_option_set` and
`decision_option_set_option` — the authored, versioned option set a laya case is built from —
and the nullable `decision_policy.fire_when`. No existing row changes shape; `decision_option`
keeps its meaning (what this decision chose between) and is written from the authored set.

**S21 step 11 (#697) ships migration `0074`.** It adds `organisation_layer` — one row per
`(tenant, level, scope, kind)` at base, industry, department archetype, department and job — which
the release compile resolves in order. `department` and `job_release` do not change shape; a new
publish carries a `layers` member in its existing snapshot and existing release rows are never
rewritten. The S21-side changes (the accepted-draft apply and the prompt guards) add no column.

⚠️ The numbers are reserved names, not an application order: a fresh database applies them in numeric
order, while an existing one records an early number later and fills the lower holes when those slices land.
**Every slice re-checks `migrations/` at start and takes the next free number** rather than trusting this
list; a duplicate version makes sqlx refuse to start.
A duplicate version makes sqlx refuse to start; this list is the adjudication and is checked by the validator.

**T20 (#1070) reserves `0117`, `0118` and `0119` and creates none of them.** `0115` and `0116` are
already taken (`0115_document_body_size_1m.sql`, `0116_kata_contract_instrument.sql`). `0117` is
the position tables and the `chain_of_command` view (`position`, `position_authority`,
`position_delegation`); `0118` is `raci_assignment`; `0119` is the collaboration tables
(`collaboration_request`, `message_thread`, `message`). The spec amendment ships no migration file
— U1, U3 and U4 create their own at their start, re-checking `migrations/` as this section
requires.

## Contract-delta register

Filled from each slice's front-matter; **a name appears exactly once**. **Inventory snapshot 2026-11-09** (counts are inventory, not current status or backlog; later slices and migrations supersede these totals — see §Migration sequence): **88 tables** (front-matter sum 83 + `0028`'s 3 RBAC tables + `0030`'s 2 prompt tables — §2.16's re-count) · **267 actions ·
82 events** (72/237/68 at the pass-5 baseline plus S06b's one action, S06c's one action and S15's 5 tables, 10 actions and 2 events; **minus the seven S00-verdict tables, their 24 actions and `toc.changed`**, removed
from S06/S07/S08's front-matter on 2026-11-08 and dropped by migration `0011`; **plus S16's 3 tables, 8 actions
and 4 events**, taken with D23 on 2026-11-09; **plus S17's 4 tables, 8 actions and 2 events and S18's 1 action**,
taken with D24 on 2026-11-09; **plus S19's 10 tables, 33 actions and 7 events**, taken with D25 on 2026-11-09;
**plus S20's 1 table, 6 actions and 2 events**, taken with D26). ⚠️ **Re-derived from the front-matter on 2026-11-09**
(the register's own rule: "the front-matter is authoritative"): the previous 65/213/67 carried two stale rows — S08 said
68 actions where it declares **44** (S00 dropped 24) and S11 said 9 where it declares **7** (two actions dropped
while building) — so the real pre-S16 sum was 65/211/67, not 65/213/67.
The front-matter is authoritative; `yq`-style uniqueness is checked on the final tree.

| Slice | Tables | Actions (count — resource families) | Events | Modules |
|---|---|---|---|---|
| S02 | 11 — tenant, app_user, membership, department, event, job, schedule, audit_event, action_invocation, idempotency_key, app_licence | 0 | platform emits | jobs, realtime |
| S03 | 14 — programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state | 0 | — | domain, store |
| S04 | 1 — action_registry | 20 — actions, audit, departments, events, fixtures, jobs, licences, me, members, schedules, tenants | — | actions |
| S05 | 9 — board_membership, label, card_label, comment, task_list, task, custom_field, custom_field_value, webhook_subscription | 39 — boards, cards, comments, custom_fields, labels, lists, projects, task_lists, tasks, webhooks | card.moved, card.archived, card.created, card.updated, card.unarchived, comment.created, comment.updated, comment.deleted, task_list.changed, task.changed, custom_field.changed, custom_field_value.changed, label.changed, board_member.changed, webhook.changed | board |
| S06 | 6 — channel_binding, channel_preference, message, delivery, audience, audience_member | 17 — andon, approvals, cards, channels, messages, notifications, runs | card.claimed, card.released, card.lease_expired, run.created, run.started, run.succeeded, run.failed, run.cancelled, approval.requested, approval.approved, approval.rejected, approval.expired, approval.voided, andon.engaged, andon.released, message.sent, delivery.changed | channel |
| S06b | — (no table; `approvals.request` writes S03's `approval`) | 1 — approvals | — | mcp, auth |
| S06d | 2 — channel_action_grant, interaction_dispatch | 7 — channels.kinds, channels.get, channels.list, channels.test, channels.policy_get, channels.policy_set, channels.policy_reset | — (uses message/delivery) | channel, auth, interaction |
| S06c | — (no table; `projects.execute` writes S03's `run`) | 1 — projects | — | mcp |
| S07 | 5 — outline, outline_node, quality_evaluation, principle_conflict, project_request | 32 — catalogues, decisions, principles, project_requests, quality, requirements, search, trace_links | governed_asset.created, governed_asset.updated, governed_asset.transitioned, governed_asset.superseded, quality.evaluated, catalogue.imported, project_request.created, project_request.updated, project_request.approved, project_request.rejected, project_request.promoted | search |
| S08 | 11 — project_stakeholder, project_capability, deliverable, register_item, model, model_element, model_relationship, model_view, view_object, view_connection, model_validation_run | 44 — deliverables, model_elements, model_relationships, model_views, models, programmes, project_capabilities, registers, stakeholders, toc_nodes, tocs, view_connections, view_objects | portfolio.changed, toc.changed, model.created, model.published, model.validated, model.exported | — |
| S09 | 4 — document, repository, project_repository, secret | 27 — artifacts, billing, coding_jobs, documents, graphs, providers, repositories, retrieval, secrets, workers | document.created, document.updated, document.deleted, document.ingested, repository.created, repository.linked, secret.created, secret.rotated, secret.deleted | integrations |
| S10 | 2 — conversation, conversation_turn | 1 — completions | conversation_turn.created | copilot |
| S11 | 5 — process, process_step, procedure (SOP), process_map, run_step | processes.* + procedures.* (SOP) + process_runs | process.published, process.retired, procedure.published, procedure.retired, run_step.changed | — |
| S13 | — (no table; the process/step/map columns land on S11's tables in `0035`) | agent, inference, laya, process_maps, process_runs | — | bus (the `workflow` module is retained as the tool-sequence executor) |
| S15 | 5 — capability, capability_agent, capability_knowledge, capability_relation, work_package_memory | 10 — capabilities, capability_agents, knowledge, memory | memory.recorded, knowledge.bound | capability, memory, knowledge |
| S16 | 3 — inference_call, prompt_audit, prompt_audit_finding | 8 — inference_calls, inference_usage, prompt_audits, prompt_findings | inference_call.recorded, prompt_audit.started, prompt_audit.completed, prompt_audit_finding.decided | inference, prompt_audit |
| S17 | 4 — benchmark_suite, benchmark_instance, benchmark_run, benchmark_case | 8 — benchmark_suites, benchmark_runs, benchmark_cases | benchmark_run.changed, benchmark_case.recorded | benchmark, sandbox |
| S18 | — (no table) | 1 — benchmark_runs (the `trend` read) | — | benchmark |
| S19 | 10 — eval, eval_version, eval_case, eval_metric, eval_run, eval_case_result, eval_attempt_error, eval_trace, eval_audit, eval_audit_finding | 33 — eval_audits, eval_cases, eval_climbs (S20), eval_findings, eval_metrics, eval_results, eval_runs, eval_signoffs, eval_versions, evals | eval.created, eval.changed, eval_case.changed, eval_run.changed, eval_result.recorded, eval_audit.completed, eval_finding.decided | eval |
| S20 | 1 — eval_climb | 6 — eval_climbs (start/get/list/stop/round/compare) | eval_climb.changed, eval_climb.round_completed | eval |
| S00, S01, S12, S14 | — (no table, action or event) | — | — | — |

## Decision register

Slice-local decisions closed while planning. A `CONTRACT-CHANGE REQUEST` is listed here as **open** until the
main session adjudicates it.

| Slice | Decision | Status |
|---|---|---|
| S04 | Add `crates/actions-derive` as a 10th workspace member (`[lib] proc-macro = true`) so `#[action]` generates spec + route + MCP tool + schema from one field set | **approved** — CONTRACT §1 amended |
| S03 | `archived_at ⇒ list.kind='archive'`; UI archiving writes `list_id`, the stamp is the bulk/sweep path | accepted (slice-local) |
| S11 | `run_step.attempt` + `uq (run_id, position, attempt)`, `max_attempts`, and `on_error ∈ fail|continue|retry` (replacing `skip`) | **approved** — `02-DATA-ARCHITECTURE §2.12` amended |
| S00 | `parity.yaml` adds `area` and `evidence_class` to CONTRACT §12's schema (both required by the classification rules) | **approved** — contract detail extension, no existing field removed |
| S00 | two extra plan sections (`Classification rules`, `Feature IDs`) — it is a measurement protocol, not a build slice | **approved** — CONTRACT §14 states it is the only permitted extension |
| S10 | `uq_approval_copilot_turn` — a partial unique index on S03's `approval`, added by S10's migration | **approved** — index, not a table; recorded in `02-DATA-ARCHITECTURE §2.11` |
| S06c | `ActionSpec.task_capable` — an additive declaration flag; `projects.execute` is the only action set to true, and its MCP result is a task handle instead of a plain result. `Run *—1 Card` → `Run *—1 (Card \| Project execution)`: a run with `card_id NULL` is the project execution. | **approved** — SPEC §6 and D21 amended; additive flag, no CONTRACT rule changed |
| S05/S06 | **Event names belong to the slice that implements the emitter**: `card.moved`/`card.archived` moved to S05 (it ships `cards.move`/`cards.archive`); **`asset.transitioned` was dropped from S03** because S07 owns `governed_asset.transitioned` (it ships the transition action). S06 owns `card.claimed`/`card.released`/`card.lease_expired`/`run.*`/`approval.*`/`andon.*`/`message.sent`/`delivery.changed` | **adjudicated** — no name defined twice |
| S02 | Isolation gate runs as `conveyor_runtime`, with a superuser positive control and an owner negative control (proves `FORCE ROW LEVEL SECURITY`) | accepted |
| S04 | The SPEC §8 S4 gate's "20 actions" = **16 internal + 4 `kind: external` fixture actions** (`fixtures.echo/slow/fail/timeout`) ingested from a checked-in fixture OpenAPI and served by a local stub, so timeout, 4xx/5xx normalisation and the circuit breaker are each proved | **adjudicated** — the 4 externals are named, typed and in `adds_actions` |
| S05 | `cards.unarchive` added — `card.unarchived` was declared with no action that could emit it | **adjudicated** |
| S06 | `channels.bind` + `channels.unbind` added — `channel_binding` had no producer, yet S06a resolves an `mcp` binding for `agent:<uuid>` | **adjudicated** |
| S09 | `coding.jobs.*` → **`coding_jobs.create/get`** (one dot); `documents.ingest` is **`kind: internal`** everywhere — `strata_ingest` is a service, never an action name | **adjudicated** |
| S11 | `max_attempts` = **default 1, CHECK ≥ 1, application cap 10** — the three statements now agree with `02-DATA-ARCHITECTURE §2.12` | **adjudicated** |
| S10 | `conversation.turn.created` → **`conversation_turn.created`**; CONTRACT §7 now states the one-dot event-type grammar | **adjudicated** |
| S13 | `inference.chat` added to `adds_actions` — the body already declared it as the LLM call's external action | **adjudicated** |
| S12 | One screen beyond SPEC §5.7's order — `copilot conversation`, declared by S10, not invented by S12 | **approved** — UI-only extension of §5.7's list; drops with S10 |
| CONTRACT | Caps count **prose only**; S06b/S08/S13/**S14** are the 2,400 class; S00's two extra sections sit at §9/§10 (first eight in contract order); S12 is exempt from the 1,000-word floor; new **§16 toolchain** (`source ~/.cargo/env`) | **approved** — S06a's slot passes to its successor |
| CONTRACT §12 | `parity.yaml` is **nine keys** — `area` and `evidence_class` added (S00's request, previously recorded as approved but never applied to the contract text) | **applied** |
| **D18** (George, 2026-11-07) | `nonagenticai_mcp_server` is the **permanent** interface between the conveyor and the `agent` app | **SUPERSEDED 2026-11-08 by D19** — the agent calls the conveyor's own `/mcp` |
| **D19** (George, 2026-11-08) | The agent calls the conveyor's own MCP surface; `mcp_server` remains the gateway for every other backend and its `fr` toolkit retires at cutover | **approved** — SPEC §3 D19, §4.5 rewritten, §12 tombstone replaced |
| **D20** (George, 2026-11-08) | Capability is a first-class aggregate with a capability-agent; knowledge is procedural (ontology) + domain (`strata` packs); memory is procedural (execution history) + work-package (hot rows + cold digests) | **approved** — SPEC §3 D20, §6, `docs/KNOWLEDGE-MEMORY.md`, slice S15 |
| **D22** (George, 2026-11-09) | **One executor slot, three kinds**: procedure (S11) · internal `agent.run` (S13) · external agent over `/mcp` + MCP tasks (D19/D21). `capability_agent` is the one persisted spec; the conveyor hosts no model and no second runtime and never depends on `agent`; caps, scope, prompt version and pre-run readiness are enforced and recorded; the copilot is an interactive surface, not a work executor | **approved** — SPEC §3 D22, §6; CONTRACT §17; S13 and S15 amended. **Superseded 2026-11-09 by the Process model row:** two kinds — a process (agent stage + tool agents) and an external agent |
| **D23** (2026-11-09) | **The inference ledger and the prompt audit.** `inference_call` records every model call the conveyor makes — prompt identity by hash, token counts, both provider cache classes, run/step/turn join keys, no bodies — written by the **action engine** inside its bookkeeping transaction. Cache is defined as **hit / write / miss / unknown**, never assumed, because `inference-router` has no response cache. The **prompt audit** follows the `claude-api` `prompt-audit` method (four groups, Step 5 columns, propose-never-apply) and runs as a procedure with one bounded `completions.create`. **Triggered three ways** — manual, a tenant's *after N executions* cadence swept against the ledger, and `procedures.publish`'s synchronous draft check (refuses a `high`-confidence finding, `acknowledge_findings: true` overrides it into the audit event). **Findings feed the kata-executor**, so the improvement loop and the audit are one loop | **approved** — SPEC §3 D23, §4, §5.7, §6, §8, §9; CONTRACT §18; `02-DATA-ARCHITECTURE` §2.16/§2.17/§3.7/§5/§6/§8; new slice **S16** |
| **D24** (George, 2026-11-09) | **`conveyor-bench` is absorbed, not integrated.** The conveyor owns the whole measurement loop in Rust — a hashed seed artifact (pinned dataset + precomputed eval scripts), a parity-ported grader (the `grade_log` ladder + the 12 repo parsers), a k8s Job sandbox, the gold/empty/baseline arms, exact-McNemar comparison, and the kata improvement loop. **No Python in the product**; the old repo is frozen and archived after the parity gate. | **approved** — SPEC §3 D24, §4, §5.1/§5.2, §5.7, §6, §8, §10, §11; CONTRACT §19; `02-DATA-ARCHITECTURE` §2.16/§2.18/§3.8/§5/§6/§8; new slices **S17** and **S18** |
| S16 / S04 | **`ActionSpec.captures_usage`** — an additive boolean declaring that an external action returns model usage the engine must record; `completions.create` (built) carries it now and `inference.chat` carries it when S13 lands, and no handler parses `usage` itself | **approved** — CONTRACT §18; additive field, no existing rule changed. Consequence recorded: `AGENT_TOOLS` grows `[&str; 22]` → `[&str; 28]` when S16 is built |
| DATA-ARCH §2.3 | `approval_decision` carries `decided_by_kind` (`human\|triage_agent\|rule\|agent`, default `human`) and `via jsonb` — fr's migrations 211/219, dropped by the first drafting. Without them "an agent decided" is not recordable and S06b cannot satisfy `approvals.decide` | **applied** — 02-DATA-ARCHITECTURE §2.3/§5/§7 |
| CONTRACT §8 | `channel_kind='mcp'` (the HMAC signed channel) and the app's `/mcp` server (S10, `rmcp` + tenant token) are **different surfaces** and were being conflated; §8 now said so explicitly | **WITHDRAWN 2026-11-08 by D19** — one surface, consumers by principal; §8 carries the change request |
| S06b | **Step 0 — re-capture the live tool surface before implementing.** The agent platform is being finished on another machine; the pins `dd2cabf6`/`6f7c5097` can be stale before the slice starts | **approved** — S06b §6 step 1 |
| S14 | §7 Gate rewritten as one fenced, `bash -n`-clean block; cutover step 14 re-imports the deployed conveyor's `/mcp` tool list and diffs it against S06b's evidence before the live agent task | **applied** |
| S11 | Gate fence tagged `bash` (it was untagged, so a `grep '^```bash'` sweep read it as missing) | **applied** |
| S11 | **CCR 4** — event `run.step_changed` → **`run_step.changed`**: the original has two dots, and CONTRACT §7 (`01-CONTRACT.md:146`) plus `store::outbox::valid_event_type` allow exactly one, so every emit would have rolled its transaction back. Same adjudication as `conversation.turn.created` → `conversation_turn.created` (S10) | **approved** — S11 front-matter, §5.2 and the contract-delta register amended |
| S19 | **CCR 5** — `approval` gains a nullable `eval_id` and `uq_appr_eval_pending` (`UNIQUE (tenant_id, eval_id, gate) WHERE status='pending' AND eval_id IS NOT NULL`). `uq_appr_pending` is `(tenant_id, run_id, gate)` and **cannot** cover an eval gate: `run_id` is NULL there and Postgres treats NULLs as distinct, so a `meta`-only gate admits two pending sign-offs and silently breaks the guarantee S03's comment says the index exists to make. Additive and nullable — no existing row, query or index changes | **approved** — owner ruling 2026-11-09: deferred to the S19 build session, then approved there, ahead of the other three options (a second `eval_signoff` store, a jsonb-expression index, or shipping without gates). Carried by `migrations/0026_s19_eval.sql` |
| S19 | Three scopes — **`evals:read`, `evals:write`, `evals:approve`** (`Scope::ALL` 52 → 55) — where `evals:approve` is `owner`/`admin` only and deliberately **not** `kata_executor`: a role held only by a machine principal cannot be a sign-off scope. Requesting a sign-off is `evals:write`; deciding it is `evals:approve` | accepted (slice-local) |
| S19 | **Amendment taken to S16's table:** `inference_call.caller_kind` gains `eval` and `inference_call` gains a nullable `eval_run_id` referencing S19's `eval_run.id` only — never a `benchmark_run.id`. Without it judge spend is invisible and the cost report cannot reconcile with the ledger | accepted (slice-local), recorded in S19 §9 |
| S20 | **No new scope.** `eval_climbs.start`/`stop` require `evals:approve` (they fix the goal and the budget); `eval_climbs.round` requires only `evals:write`, because the plan was signed once and carrying it out is work rather than a second sign-off | accepted (slice-local) |
| **improve-01** (George, 2026-11-09) | **An agent principal may decide an approval gate.** The agent platform will have full execution ability and decides its own rules for when to ask a human; the conveyor does not need to know whether an approval is human or agent | **approved — no code change**; `docs/evidence/IMPROVE-01.md` findings #1, and session 1's receipt carries the wording |
| **improve-01** (George, 2026-11-09) | **The agent holds full execution ability.** `projects.close` stays agent-reachable, `effect = destructive`, `confirm = none` | **approved — no code change**; finding #2 |
| **improve-01** (George, 2026-11-09) | **`secrets.rotate` keeps `effect = write`.** Making it `destructive` makes it proposal-triggering, and a proposal stores its input in `approval.meta` (readable by every member) *and replays that stored input at execute* (`api/src/copilot/proposal.rs:188-190`); redacting the stored value would break execution. Proposal-input custody is the real design item | **approved — recorded as a deviation, NOT fixed**; finding #11 |
| **improve-01** (George, 2026-11-09) | **Role model per tenant.** A tenant-admin designates tenant users as admin/member (the screens are S12), and a single-user tenant is tenant-admin by default. `project_requests.promote` stays member-scoped — `requests:write` is defined as "create, decide and promote" (`actions/src/spec.rs:49`) | **approved** — finding #4 no-change; production provisioning of the first member is **outside this tree** (S14 cutover), recorded as a dependency |
| **improve-01** (George, 2026-11-09) | **Webhook targets stay permissive; the SSRF tightening is DEFERRED.** `webhooks.test` is corrected to `effect = write`, and the missing address policy (loopback / link-local / metadata / DNS-rebinding) is recorded rather than built | **approved — deferred**; finding #6; `actions/src/board/webhooks.rs` carries the comment |
| **improve-01** (George, 2026-11-09) | **Approvals never expire.** No implicit TTL: a tenant that refuses to answer stalls its own project forever. Expiry survives only as an explicit opt-in by a caller (`approvals.request`) or a procedure step | **approved** — the copilot's 24 h TTL is removed (`api/src/copilot/turns.rs`); finding #14 no-change; `02-DATA-ARCHITECTURE §3.3` unchanged |
| **tenancy — built 2026-11-09** | **One Keycloak identity must hold different roles in different tenants** — tenant-admin in his own dev/test/production tenants, member or absent in a commercial customer's, so non-access to the commercial tenant is provable. ⛔ **Blocked today:** `auth/src/authn.rs:96-101` refuses any principal with more than one membership (401), and CONTRACT §9 (`01-CONTRACT.md:197`) *mandates* "exactly one". **Direction set 2026-11-09:** mirror fr's switcher — the frontend sends `X-Active-Tenant` on every request and the server resolves that tenant against the caller's membership (`fr/backend/src/middleware/request-context.ts:59`, `tokenProvesTenant`), so the conveyor takes the role from the selected membership and refuses a tenant with no membership row (the absent row IS the non-repudiation proof). ⛔ Do **not** mirror fr's current *"super_admin is tenant-admin everywhere"* rule (2026-10-27) — George is replacing it with explicit per-tenant roles. CONTRACT §9 must be amended | **built 2026-11-09 (session 3)** — `auth/src/authn.rs` selects the active membership from `X-Active-Tenant` against the caller's own rows; CONTRACT §9 and SPEC §5.4 amended (**D32**); `crates/api/tests/active_tenant.rs` proves owner-in-A / member-in-B / refused-in-C and that the selected row's role authorises the action |
| **improve-01 session 3** (George, 2026-11-09) | **Scope: the tenancy change + the two deferred findings.** The webhook address policy (#6) and `secrets.rotate` custody (#11) are built now rather than deferred; the four prose-cap overruns are now fixed (conveyor#2505). Multi-membership with **no `X-Active-Tenant`** is a **`400`** — no silent tenant choice. S19 **CCR 5** (`approval.eval_id` + `uq_appr_eval_pending`) is delivered: **CCR 5 closed by 0026_s19_eval**, the ALTER and index shipped and the ledger records `0026` applied | **approved** (answers taken in the session-3 plan); CCR 5 closed |
| **deploy** (George, 2026-11-09) | **The built web bundle is served by the server itself** — one image, one host (`conveyor.nonagentic.ai` → `:8930`, S14 §5): add the static handler to `conveyor-server` and embed the cargo-leptos output in the existing image. Not a second `conveyor-web` image | **approved** — for the deploy/gitops lane and S12's screens; not actioned by the trace lane |
| **benchmark grading node** (George, 2026-11-09) | **Benchmark sandbox Jobs run on the grading node** (a node selector plus a quota), not the CI node (CI capacity), not the object-store host (MinIO + the PG standby) | **approved — carried into config and proof:** `SANDBOX_NODE_SELECTOR` is the config point; the live sandbox lifecycle proof ran on `conveyor.ai/grading=compute-1` (2026-11-22) and the relay gold/empty controls ran with `conveyor.ai/grading=<grading-node>` (2026-11-23) — see `docs/evidence/S17-CORE.md` §Live run and §Final live receipts |
| **S13 trace gate** (George, 2026-11-09) | **The §5.4 cross-system hash rule is THROWN OUT.** A migrated flow is compared on the ordered `(position, normalised node id, effect, outcome)`; `input_hash`/`output_hash` are recorded in both traces and **never compared** between n8n and the conveyor (different schemas — RM's 62-key project row vs `ProjectView{project,boards}`). No normaliser, no projection digest. Same-system diffs keep the full tuple, hashes included | **approved** — S13 §5.4/§7 amended; `DiffMode::{SameSystem,Migration}` in `crates/workflow/src/trace.rs`; `admin trace-diff` selects Migration iff `--old-workflow` is given |

| **Process model** (George, 2026-11-09) | **The process is the unit; the DAG is a user-facing map.** capability → process → step → procedure (SOP) → task/tool. A process is an ordered list of steps (`agent \| computed \| gate \| call`); each step has a versioned **SOP** (definition of ready/done, acceptance criteria, inspection) and the process declares **user-facing outputs**. Runs are a **tree** (root-only live index, depth ≤3, cancel cascade). The **process map** is a declarative DAG per project type (processes/capabilities/phases), not the executor. Every step output is **judged** — the laya decision model (`{score, accepted, reason}`; reject → rerun with the reason, max 2, then BLOCKED → coach; outage waits). **System capabilities** (PM, kanban coach, kata) are fixed; every other capability and process is **tenant-defined**; the 280 are a default catalogue. `conveyor.start` is absorbed by `projects.create`; the **care-bus** (Redis Streams, from `agent-api/src/runtime/bus.rs`) is the step transport and never the record. | **approved** — SPEC D6/D20/D22/**D28/D29/D30**; CONTRACT §1/§3/§6/§7/§17/**§21**; DATA-ARCH §2.12/§2.13/§2.15/§3.2/§8; S11/S12/S13/S14/S15/S02/S03/S06 amended; the implementation roadmap is in this register's rows and in `~/.claude/plans/conveyor-find-out-how-happy-flute.md` |
| **S21** (George, 2026-11-09) | **The `plan` projection is derived ON DEMAND and enforced at publish; nothing is stored.** The step DSL gains `procedure_step.outputs` (declared paths, checked against the action's output schema), and publish refuses a reference no earlier step produces, a producer that may be skipped, or a gate whose catalogue expiry cannot be read (a VALID past timestamp is a supported `on_error` path). No plan table, no cached artifact | accepted (slice-local) — build record S21 §11, receipt `docs/evidence/S21-PLAN.md` |

## Repo bootstrap + CI + gitops (owner 2026-11-09)

✅ **Steps 1–3 DONE 2026-11-09 14:30Z** by lane `bootstrap-conveyor` (`conveyor#1`). `main` carries the
initial commit `e58e1ff` (678 files, 155,747 LOC) and the repo is no longer empty; `.gitignore` +
`.gitleaksignore` added; both repo secrets set; `.github/workflows/ci.yml` (build-only) on the
archetype. ⚠️ The initial commit is a **snapshot taken while `s13-engine` (session 3), `s15-capability-runtime`,
`s19-eval-build-b` and `build-web-ui-wave2` were mid-edit** — it is not a green-build baseline.
⚠️ **Deviation:** `scripts/new-rust-target.sh --secrets-only` is unreachable — its `DEFAULT_TENANT`
(`:83`) is declared in `CODING_GITHUB_PLATFORM_TENANTS`, and the platform guard runs before the
`--secrets-only` branch. The two `gh secret set` calls were made directly (values on stdin), identical
to the script's `set_secrets()`. Move the guard when someone next touches that script.

✅ **Steps 4–7 were completed** (corrected 2026-12-14): the repository, CI and the `conveyor`
deployment are live. The 2026-11-09 measurement below is retained as history:

- ~~`nonagenticai/conveyor` **exists, is private and EMPTY**~~ — ✅ **DONE**: no longer empty, `main` = `e58e1ff`,
  `lane/bootstrap` = `67e28ce`, 2 repo secrets. The original line read: **exists, is private and EMPTY** — no commits, no branches, no workflows, no repo secrets
  (the archived repo the §12 open question names was already replaced; `createdAt 2026-11-08T08:34Z`).
- The local tree has **no `.git`**. Master has **no `conveyor` DB or roles**. `gitops-production` has **no**
  conveyor service dir, pgbouncer stanza, ImagePolicy, route, cloudflared host or ARC reconcile Role.
- The deployment values are fixed in `slices/S14-cutover.md` §5, and the CI archetype is the one
  `nonagenticai/agent` uses.

Order (each step is a merge point, not a batch):
1. `.gitignore` (`target/`, `.DS_Store`, `.seed-gate/`, `.worktrees/`), `git init -b main`, one initial commit,
   `push -u origin main` — the ONE bootstrap push; every later unit is `lane/<slug>` + at most one PR.
2. Repo secrets `REGISTRY_USERNAME`/`REGISTRY_PASSWORD` (absent today) via
   `gitops-production/scripts/new-rust-target.sh --secrets-only nonagenticai/conveyor --name-ok`; values from the
   SOPS reflector root `clusters/strato/flux-system/registry-pull-secret.yaml` (age key `~/.config/sops/age/keys.txt`).
3. `.github/workflows/ci.yml` → `gitops-production/.github/workflows/rust-service.yml@main` with
   `image_name: conveyor`, `working_directory: "."`, `cargo_package: ""`, `rust_toolchain: "1.99.0"`,
   `prepull_images: library/postgres:18`, the template's `build_smoke`. **Build-only first** (no
   `deploy_namespace`): the archetype pushes only `sha-*`/`pr-*`; `:latest` exists only after the deploy job.
4. DB on master, direct (never through pgbouncer): `conveyor_migrate` owner, `conveyor_runtime`
   `NOSUPERUSER NOBYPASSRLS`, database `conveyor owner conveyor_migrate` (S14 §6.4); passwords in the SOPS secret.
5. Gitops: `services/conveyor/{namespace,deployment,service,networkpolicy,pdb,secrets.sops,kustomization}.yaml`
   (agent's shape), ImageRepository+ImagePolicy `conveyor`, the pgbouncer stanza, the ARC reconcile Role,
   `conveyor-public-vs` (`:8930`) + the cloudflared host `conveyor.nonagentic.ai`. Do **not** add the host to
   `AUTH_REQUIRED_HOSTS`.
6. Keycloak realm `conveyor` + `conveyor-web` (public PKCE) + `conveyor-backend` (confidential). Required: the
   server exits at boot without `CONVEYOR_OIDC_ISSUER` (`crates/auth/src/config.rs:24`).
7. Add `deploy_namespace: conveyor` to `ci.yml`; verify the rollout by `lastAppliedRevision` ancestry and the pod's
   imageID, then `/health`, `/health/ready` and the OIDC discovery document.

## Open questions (carried from SPEC §12 and the plan review)

1. ~~`mcp_server`'s long-term role~~ — **closed 2026-11-08 by D19, which supersedes D18.** The agent calls the
   conveyor's own `/mcp`; `mcp_server` remains the gateway for the agent platform's other backends and its `fr`
   toolkit retires at cutover. The question this leaves open is **not** the seam but the transport of
   "augment human escalations": v1's default is the agent as a **responder** (`approvals.list` + `approvals.decide`)
   plus `approvals.request` for escalation; attaching analysis to a pending gate without deciding is a later
   change to both apps. See `slices/S06b-agent-direct-interface.md` §10.
2. **Repo slug** — ✅ **CLOSED 2026-11-09.** `nonagenticai/conveyor` was created as a **private, empty**
   repository (2026-11-08T08:34Z; no commits, branches, workflows or secrets at that time); it has since been
   populated — see §Repo bootstrap + CI + gitops above. The archived repo the 2026-11-07
   measurement named no longer holds the name, so S14 step 1's rename is moot. The remaining work is the local
   `git init` + first push in the deferred section above.
3. **Port 8930** — free locally on 2026-11-07 (`lsof` empty); S02 re-verifies locally and in-cluster before
   binding. Never 8000.
4. **Archived-repo reuse** — ⚠️ **SUPERSEDED 2026-11-09 (owner):** the tree is still local-only with no `.git`,
   but the next session inits it and pushes to the empty `nonagenticai/conveyor` (deferred section above);
   CONTRACT §13's "no `git init` before repo creation" is satisfied — the repo exists.
5. **S05's Planka webhook vocabulary** — the fork's source is not on this machine, so the full per-event `data`
   envelope stays unverified until measured against the running `kanban` instance at S05; the proved subset is
   what the plan ports.

## UI specification — 2026-11-10 (design only; no application code)

`docs/design/UI-SPEC.md` is now the binding UI specification: users and jobs, the six-hub
information architecture (Inbox · Projects · Design · Configure · Quality · Admin), a 62-route screen
catalogue with one record per screen, twelve interaction contracts, the design system, two coverage
matrices and a gap register. `docs/design/web-ui.html` was rebuilt from scratch against it and
verified in Chrome on 66 sampled URLs: one non-empty view per route, zero console errors, zero
horizontal overflow at 390 px, dark and light both correct.

**This amends S12 §5, and the amendment is recorded, not self-approved** (S12's own rule: a screen no
slice declared is not built). The requests against this register:

| CCR | Change | Declared by |
|---|---|---|
| CCR-2 | Inbox as the landing screen (composed of S06 approvals + S10 notifications) | S06 / S10 |
| CCR-3 | Project index, request wizard, overview, outputs, document viewer, settings | S05 / S06 / S09 |
| CCR-4 | Decision register and principles screens | S08 governance actions |
| CCR-5 | Connectors and secrets screens | S06d (in flight) / S09 |
| CCR-6 | Split **Build** into **Design** (project assets) and **Configure** (tenant machinery); routes move from `/build/*` to `/design/*` and `/configure/*` | S11 / S13 / S15 |
| CCR-7 | Ten new Configure screens: project types, catalogue, capabilities, agents, SOP load, process map authoring, assistant, knowledge, schedules, configuration overview | S11 / S13 / S15 |

**Backend gaps the configurator is designed against (not built):** `project_types.*`,
`capabilities.create|update|retire`, `capability_agents.retire`, `catalogues.instantiate`,
`procedures.import_document`, `process_maps.create|update|publish`, `assistant.get|update|publish`,
`knowledge.packs.list`, process-run projections and the run tree, a project-scoped outputs aggregate,
and the process map's live position. Each is named on the screen that needs it and in UI-SPEC §7; no
screen fakes the write.

**Demo-film work package (2026-12-15, issue #2711).** `docs/plans/demo-film/PLAN.md` is the
multi-session plan for the 2026-12-15 OpenPlanner demo recording improvements: interactive
recording steps and marks, the slide-and-clip film composer, the standalone screenshot deck,
language-aware and supplied-audio narration, gherkin locators and session reuse, TOTP login and
idle trimming, HTTP-poll and scheduled-wait steps, and `/version` build discovery — delivered on
`issue/2711-demo-film` as one PR. `docs/plans/demo-film/STATUS.md` is the live slice ledger and
`docs/plans/demo-film/REPORT-2026-12-15.md` the scrubbed source report. The Dutch voice quality
work (U9) is a companion in the TTS service repository.
