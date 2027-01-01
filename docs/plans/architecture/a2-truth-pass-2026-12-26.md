---
document: architecture/a2-truth-pass
version: 1
status: current
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: P0, T9, T20, C1, C2
rationale: the A2 architecture truth pass — the state of the TOGAF ADM Preliminary to D deliverables verified against the measured record, the stale statements corrected in place, the accepted A1 owner directions folded in, and the machine-checked trace matrix and findings register summarised.
---

# A2 architecture truth pass — 2026-12-26

Phase A, unit A2 of the approved 2026-12-25 remediation plan. **Baseline:**
`origin/main@2546fb7273fe9d1bac4915834cae18fdc2582eb2`, measured 2026-12-26; 2026-12-25
design-pack snapshot `generated_at` `2026-12-25T10:10:40.957342+00:00`; `seed/programme.json`
blob `c382eff3b2006de1169caa9b80b54e8abd20450a` (75 projects);
`seed/programme-definition.json` blob `d61d43f391d80247853fb0ea007825d611fd6d59` (12 benefits,
16 links, 17 tranches, 75 projects).

**What this pass did.** It treated the existing architecture set and the T17 architecture
outputs as draft salvage: each ADM phase deliverable was checked against the committed seed,
the measured record, the capability model, the service catalogue and the ADM package; stale
statements were corrected in the named document; every correction and every inconsistency is
recorded in [`a2-findings-register.md`](a2-findings-register.md). It fed the machine-readable
[`a2-trace-matrix.json`](a2-trace-matrix.json) (capability → requirement → output → project(s) →
benefit/objective plus one canonical owner per component/service/interface) whose check is
`python3 -I scripts/check-architecture-trace.py --check`. No live programme or governed record
was modified; governed writes stay in A4.

## Preliminary

- **Principles.** PF-1 v5 is one catalogue of **33 entries AP-01…AP-33** (20 core + 13 data),
  snapshot `docs/architecture/principles/catalogue.v5.json` (33 entries), re-authored by #3146
  and projected into `docs/plans/architecture/programme-architecture.md` §2. The 2026-12-19
  package text citing AP-01…AP-20 is dated history and is superseded (A2-F-11).
- **Tailored ADM profile.** `conveyor-software-delivery` v3, adopted 2026-11-19, phase set
  Preliminary…H, contract kinds a→SoAW, f→delivery_contract, g→statement_of_intent,
  h→request_for_architecture (`docs/evidence/t9-live/`, snapshot `architecture.json` profiles[0]).
- **Artefact standard.** 64 seeded `artifact_type` rows (`crates/store/src/architecture.rs`
  `seed_standard_tx`; migrations 0282, 0285, 0286), taxonomy and metadata standard adopted
  (`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`).
- **Architecture Board.** The Architecture Board row and charter are live; the Design Board
  charter is prepared and live-pending (`preliminary/design-board-charter.md`,
  `preliminary/governance-baseline.md`).
- **Maturity and skills.** 9 maturity dimensions (0–5) and 7 skills categories; the recorded
  baseline is 2026-11-19 with scores 1–3; the live duplicate maturity group ART.16 is still
  recorded as present, with the approval-gated removal path added by #3154
  (`preliminary/architecture-maturity-model.md`).
- **Correction applied:** the Preliminary phase text carries no unverified claim; the stale
  AP-01…AP-20 reading is recorded in A2-F-11.

## A — Architecture Vision

- **Stakeholder map.** `SH-01…SH-08` with definitions and concern→view framing
  ([`ARCHITECTURE-VISION.md`](../../conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md) §2);
  11 `stakeholder -[influence]-> goal` edges authored 2026-12-22 (ADM-A-GAP-02 closed).
- **Requirements catalogue.** 22 entries: `RQ-01…RQ-14` and `CON-01…CON-08`
  (`docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §4.3); types are 11
  `constraint`, 2 `condition` (RQ-07, RQ-09), 1 `delta` (RQ-13), and the 8 constraints typed
  `constraint`. Every requirement is in the trace matrix with a capability, project and
  objective chain.
- **Statement of Architecture Work and vision.** The SoAW is prepared and live-pending
  (`ADM-PHASES.md` §4.1); the vision consolidation is `ARCHITECTURE-VISION.md` (dated package).
  The stale AP namespace in that package is recorded in A2-F-11; the current catalogue is
  AP-01…AP-33.
- **A1 owner directions folded in.** The 50 rows of
  `docs/plans/owner-direction-register-2026-12-26.md` (PR #3776 head `ba0e529f96`): **32
  record-derived rows are folded** into the trace matrix (their target projects are all mapped
  to capabilities: e.g. OD-10 CODING-DRILL → C-09; OD-11 CONTENT → C-12; OD-12 M0 → C-01;
  OD-23 M7 → C-09; OD-26 WEBSITE-PROSPECTS → C-10), and
  the **16 owner-confirmation rows were answered by the owner on 2026-12-27** (A2-F-21 closed);
  OD-49 (the REMED project admission) was decided by the owner the same day, and OD-50 (the
  registration of 2013-THE-RESEARCHER-TOOL-SCHEMAS) on 2026-12-31. The ARCH-\* project
  placement (OD-27) is confirmed in tranche 0; the five ARCH-\* projects are
  mapped as contributing projects in the trace matrix. The matrix records the source digest of
  the A1 register after the 2026-12-27 decision recording
  (`owner_directions_source.sha256` = `9512827d04dcbe2a13d43be69f39365fbd47ea067e9dfdb1eabe3872ceb09223`);
  the checker is fail-closed: it requires the register file present at the pinned path with exactly
  that sha256 and compares every row's requirement, disposition, confirm and derived state against
  the matrix and the truth-pass table. The per-row state table follows in § Owner-direction fold.

## B — Business

- **Capability catalogue.** 24 defined `C-01…C-24`, **24 active** after the owner decisions of
  2026-12-27 (`C-11` opened with M3; `C-23` Research and `C-24` HR staffing added); seven L1
  default domains (`capability-model.md` §2; C-U1 #3147 / migration 0288). Capability labels agree
  with the capability-model projection.
- **Value streams and outcomes.** `VS-01…VS-03` with stages `ST-01…ST-14`; courses of action
  `COA-01…COA-07`; confirmed outcome catalogue `OUT-04`, `OUT-05`, `OUT-07`, `OUT-10`
  (`05-model/OUT-CATALOGUE.md`); goals `GO-01…GO-12`. Every capability carries its objective
  (`GO-*`) and outcome (`OUT-*`) in the trace matrix.
- **Value-stream stages and goals** come from the traceability matrix (b) of
  `docs/conveyor-strategy-architecture-2026-12-19/TRACEABILITY.md`; no new goal is invented.
- **Organisation seats and jobs.** Human seats `R-H01…R-H12` (`capability-model.md` §3.4);
  `seed/organisation.json` 3 industries, 14 departments, 61 jobs (21 active, 40 draft)
  (`current-state.md` §2.1). Owner-seat cells that named project keys were normalised to the
  human seats (A2-F-13).
- **Corrections applied to `capability-model.md` §2:** C-08 lists M5T; C-10 and C-11 no longer
  list the paused M6; C-12 no longer produces website content and no longer lists M5T or ASSET;
  C-14 no longer lists W1; the C-12 definition names website content as C-15's (A2-F-12).
- **Trace coverage:** all 75 seed projects and the five `ARCH-*` projects carry one primary
  capability (at baseline 2546fb7273, 42 of the 75 seed projects were named in the model's
  Delivered-by column after expanding S17–S21 — 39 literal seed-key tokens: 36 simple-key +
  `BLOG-PROGRAMME` + the range endpoints — leaving 33 absent; reading the range as uncredited
  gives 37 literal names and 38 absent; the absent projects are mapped,
  A2-F-01/A2-F-02/A2-F-16); every capability's `projects` is `Delivered-by ∪ primary_projects`.
- **M6** remains a paused project in tranche 15; it is mapped to C-10 but is not a delivering
  project of C-10 or C-11 (A2-F-12).

## C — Data + Application

- **Data entities.** `docs/design/architecture/data-entities.json` (`data-entities/v2`):
  370 tables in 13 bounded contexts, 4,612 columns, 28 core entities, 1,753 glossary terms,
  357 force-RLS tables with 13 tenancy-allowlist tables, 912 FK relationships on 332 entities
  (re-measured 2026-12-23, `data-architecture-review.md` §1). 13 data contexts mapped to one
  canonical owner project each in the owners map (e.g. delivery → T1, spine → T0, architecture
  → T9, knowledge → T8, benefits → T10, licensing → T11).
- **Data objects.** `R-D01…R-D12` each mapped to one canonical owner project (e.g. R-D04 plan
  rows → T1, R-D05 benefit rows → T10, R-D07 position rows → T20, R-D11 tool estate → T13).
- **Application and service catalogue.** 44 application services `AS-01…AS-44`, 17 business
  services `BS-01…BS-17`, 44 service-level BDDs with 177 `@verify` scenarios
  (`service-catalogue.md` §3.1; `scripts/ci/tests/arch_service_bdd.sh`); action families counted
  from `docs/design/data/actions.json` (1,413 actions); `campaign.*` is 27 actions (A2-F-09).
- **Components.** `R-A01…R-A06` each mapped to one canonical owner project (R-A01 server → T0,
  R-A02 web UI → T18, R-A03 walk → GEMBA-WALK, R-A04 media → M5V, R-A05 actions → T0, R-A06 bus
  → T0). R-A04 is restated as the application-component provider, not a technology service
  (A2-F-15).
- **Interfaces.** Three interaction surfaces (web UI → T18, GEMBA Walk → GEMBA-WALK, MCP → A1)
  and nine external seams (publish → W1, inference → T13, laya → T2, strata → T8, identity →
  PLATFORM, licensing → T11, storage → T0, event bus → T0, k8s ops → PLATFORM) each have one
  canonical owner project.
- **Canonical owner map.** `a2-trace-matrix.json` `owners` has **138 entries**: 44 AS, 17 BS,
  6 R-A, 9 R-T, 12 R-D, 5 R-E, 13 data contexts, 20 technology standards and 12 interfaces;
  each subject appears once with one owner project and optional supporting projects; R-E04 is
  reference-only (no owner, with its reason). `service-catalogue.md` §9 points at this map.
- **Duplicates and incompatible outputs resolved to one owner:**
  - T13's duplicate WBS deliverable titles → accepted `01a20277-...` canonical (A2-F-07);
  - the B8 reference collision → `B8` (seed, M3/M4) and `B8-LIVE-GEMBA` (GEMBA-WALK) are
    separate benefit records (A2-F-04);
  - the B7 mis-filed inference-ledger link → excluded from B7 (A2-F-05);
  - the TS-nn namespace collision → technology standards namespaced `TECH-STD-nn` (A2-F-10);
  - T9 vs the five ARCH-* projects → `capability_owners` names **T9** as canonical owner of
    C-02, C-18 and C-19; C-19's project set is T9, T19F, T20 plus primary ARCH-PRINCIPLES
    (A2-F-24);
  - multi-project delivering sets → one canonical owner per subject (A2-F-19).

## D — Technology

- **Nodes and services.** Technology nodes/services `R-T01…R-T09` (PostgreSQL, MinIO, Redis,
  inference-router, laya, strata, Keycloak, Kubernetes, licenses/billing) and technology
  services `TS-01…TS-09` (`capability-model.md` §3.2, §5); each has one canonical owner
  (R-T01 PLATFORM, R-T02 T0, R-T03 PLATFORM, R-T04 T13, R-T05 T2, R-T06 T8, R-T07 PLATFORM,
  R-T08 PLATFORM, R-T09 T11).
- **Technology standards.** `ADM-PHASES.md` §1.3 lists 20 standards (TS-01…TS-20 there),
  namespaced in the trace matrix as `TECH-STD-01…TECH-STD-20` to remove the service collision
  (A2-F-10); owner T9 for the architecture standard set and PLATFORM for TECH-STD-20
  (`preflight.yml`).
- **Deployment estate.** One binary `conveyor-server` (`serve | migrate | worker | admin`) on
  port 8930, PostgreSQL 19 + pgvector, PgBouncer transaction pooler, Redis nudge bus, MinIO
  object storage, Kubernetes `conveyor` namespace, static web bundle (`apps/web`), Gemba Walk
  static sub-site (`apps/walk`), MCP `/mcp`; the auxiliary binaries `apps/licenses`,
  `billing-shim`, `host-agent`, `media`, `research`, `scientific` (`ADM-PHASES.md` §1.1–§1.2;
  `current-state.md`).
- **Phase D model.** `docs/architecture/conveyor-technology/model` 37 elements / 17 relationships
  / 3 views (prepared, live-pending); 18 baseline and 12 target technology items
  (`ADM-PHASES.md` §1.1–§1.2).
- **Correction recorded:** the earlier claim that R-T05 laya served no capability is closed by
  the serving statement in `capability-model.md` §4 (A2-F-14); R-A04 layer restated (A2-F-15).

## Trace matrix

`docs/plans/architecture/a2-trace-matrix.json` (schema `conveyor-architecture-trace/v1`,
measured 2026-12-26): **22 capabilities with 22 canonical owners, 22 requirements, 80 traced
projects (75 seed + 5 ARCH-\*), 14 benefit records (12 seed profiles + B-LOOP +
B8-LIVE-GEMBA), 13 recorded WBS outputs referenced by the benefit links as a list (out of 125
WBS nodes recorded in the 2026-12-25 snapshot), 138 owners, 40 trace rows.**`projects` for each
capability is the capability-model §2 Delivered-by set ∪ the projects whose primary capability
it is; `capability_owners` names one canonical owner project per capability. The chain is capability → requirement → project → declared
output `<KEY>:<category>` (and recorded `wbs:<id>` outputs) → benefit/objective. The check
`python3 -I scripts/check-architecture-trace.py --check` exits 0 and reports **0 orphan
requirement, 0 orphan output, 0 orphan benefit, 0 orphan project, 0 duplicate owner**. Negative
fixtures (`--self-test`) fail each orphan class and a duplicate owner naming the subject.

## Findings register

`docs/plans/architecture/a2-findings-register.md`: **24 findings** (A2-F-01…A2-F-24), every one
dispositioned in the closed class/status set. Orphan-class findings are all closed; open items
are only the 16 A1 owner-confirmation rows recorded pending (A2-F-21) and the routed A3/A4
follow-ons recorded closed-routed in the same register. **Zero orphans at exit.**

## Stale published programme outputs

The three published P0 outputs under `programme/p0/` (projects-dossier, tranche-plan,
benefits-registry) stated the historical 48-project / 14-tranche / 7-profile baseline. They now
state the measured 2026-12-25 record — **83 projects, 18 tranches, 13 benefit profiles** — with
the 2026-12-16 73/17/13 baseline recorded as history (A2-F-08); `programme/manifest.json`
carries the new sha256 for each and still matches all 2083 rows / 2085 files.
`docs/plans/P0-programme-definition.md` records that reconciliation.

## Benefits re-link

`docs/plans/benefits/benefits-map-2026-12-26.md` and the matrix `benefits`: the 12 seed benefit
profiles (plus the live B-LOOP and the B8 live collision record) are linked to real outputs of
traced projects; every measured baseline is recorded with its `measured_at` and the transition
`enacted_at`, and the checker asserts `baseline_measured_at <= enacted_at` for every transition
(the 8 measured baseline dates 2026-11-22…2026-11-27 and B-LOOP 2026-12-04 all precede their
transitions). B8 (marketing/sales) is explicitly `unmeasured` — no instrument has read the M1
baseline stores yet.

## Owner-direction fold

State and register disposition of the 50 rows of `docs/plans/owner-direction-register-2026-12-26.md`: 32 `folded`
(record-derived; their target projects are mapped in the trace matrix) and 18 `decided` (the 16 answered by
the owner on 2026-12-27 plus OD-49, the REMED project admission of the same day;
`docs/plans/architecture/owner-decisions-2026-12-27.md`; and OD-50, the registration of
2013-THE-RESEARCHER-TOOL-SCHEMAS, decided 2026-12-31;
`docs/plans/architecture/owner-decisions-2026-12-29.md` §5).

| Direction | State | Disposition | Confirm |
|---|---|---|---|
| OD-01 | decided | in-scope-unarchitected | decided |
| OD-02 | folded | in-scope-architected | - |
| OD-03 | folded | in-scope-architected | - |
| OD-04 | folded | in-scope-architected | - |
| OD-05 | folded | in-scope-architected | - |
| OD-06 | folded | in-scope-architected | - |
| OD-07 | folded | in-scope-architected | - |
| OD-08 | folded | in-scope-architected | - |
| OD-09 | folded | in-scope-architected | - |
| OD-10 | folded | in-scope-unarchitected | - |
| OD-11 | folded | in-scope-unarchitected | - |
| OD-12 | folded | in-scope-unarchitected | - |
| OD-13 | folded | in-scope-architected | - |
| OD-14 | decided | in-scope-unarchitected | decided |
| OD-15 | folded | in-scope-architected | - |
| OD-16 | folded | in-scope-architected | - |
| OD-17 | folded | in-scope-architected | - |
| OD-18 | folded | in-scope-architected | - |
| OD-19 | folded | in-scope-architected | - |
| OD-20 | folded | in-scope-architected | - |
| OD-21 | folded | in-scope-architected | - |
| OD-22 | decided | in-scope-architected | decided |
| OD-23 | folded | in-scope-unarchitected | - |
| OD-24 | folded | in-scope-architected | - |
| OD-25 | folded | in-scope-architected | - |
| OD-26 | folded | in-scope-unarchitected | - |
| OD-27 | decided | in-scope-unarchitected | decided |
| OD-28 | folded | supersedes | - |
| OD-29 | folded | in-scope-architected | - |
| OD-30 | folded | in-scope-architected | - |
| OD-31 | folded | in-scope-architected | - |
| OD-32 | folded | in-scope-architected | - |
| OD-33 | decided | in-scope-architected | decided |
| OD-34 | decided | new-requirement | decided |
| OD-35 | decided | in-scope-architected | decided |
| OD-36 | decided | new-requirement | decided |
| OD-37 | decided | in-scope-architected | decided |
| OD-38 | decided | in-scope-architected | decided |
| OD-39 | decided | in-scope-architected | decided |
| OD-40 | decided | in-scope-architected | decided |
| OD-41 | decided | new-requirement | decided |
| OD-42 | decided | in-scope-architected | decided |
| OD-43 | decided | in-scope-architected | decided |
| OD-44 | decided | new-requirement | decided |
| OD-45 | folded | supersedes | - |
| OD-46 | folded | supersedes | - |
| OD-47 | folded | in-scope-architected | - |
| OD-48 | folded | supersedes | - |
| OD-49 | decided | new-requirement | decided |
| OD-50 | decided | new-requirement | decided |
