---
document: architecture/state-by-tranche
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: T9, C1, C2
rationale: the current state at each tranche's entry and the future state at its exit, derived from the as-is baseline, the target model and the measured coverage record, so every tranche review can read what exists, what it adds and what plateau it reaches without re-deriving the architecture.
---

# State by tranche — entry and exit states from the as-is and target models

This is the bridge between [`current-state.md`](current-state.md) (the measured as-is),
[`future-state.md`](future-state.md) (the target and its gap-closure matrix) and the programme
register: for every tranche 0–16 and every project the seed assigns to it, the state at the
tranche's entry and the state at its exit. It is a reading of existing records, not a plan, a
status upgrade or a live probe.

## 1. Method and evidence rule

A tranche's state is read from three records, in this order:

1. **The project set — `seed/programme.json`.** Every project carries `meta.tranche`, the
   *declared* tranche. That field, not the tranche exit text and not a computed level, decides
   membership here. The tranche exit text in `seed/programme-definition.json` is quoted verbatim;
   where it names a different set from the seed, §5 records the disagreement rather than resolving it.
2. **The plateau — `seed/programme-definition.json` `projects`.** The seed's definition mirror
   records `adm_phase` and `programme_stage` per project; it records **no plateau**. A plateau
   (PSA, HLD, SD) is reported only where the project's own plan declares one in its frontmatter or
   its ADM phase/plateau line; otherwise the cell is `—` and the document says the seed declares
   none. No plateau is inferred from `adm_phase` (`docs/plans/T9-architecture-capability.md` §4.1:
   the tenant's `adm_profile`, not the phase code, assigns the plateau).
3. **The measured status — `docs/design/data/coverage.json`.** The coverage record is the measured
   status source (`docs/SPEC_V2.md` §0.2, §0.7). Its status vocabulary is
   `built | partial | planned | absent | proposed | standing | archived | unproven`; a delivered row
   stays `unproven` (`HONEST-EMPTY` or `UNPROVEN`) until a live probe lands in the window. Its
   `status` and its `measured` triple (actions / modules / table sightings) are quoted, never
   upgraded. Its `tranche` field is **not** the declared tranche: `scripts/build-coverage.py`
   computes it as the longest path over `meta.depends_on`, so it records the earliest tranche the
   dependency graph would allow. Both numbers are shown (declared/computed) and every difference is
   listed in §5.

**Evidence rule.** Every claim below is one of: a resolving repository path (verified with `test -e`
at authoring time), a named spec section (`docs/SPEC_V2.md` §…), a row of `seed/programme.json` or
`seed/programme-definition.json`, or a measured count/status from `docs/design/data/coverage.json`.
Anything else is `to measure`. No project, table, action family or plateau is invented; no private
slug, host or email appears.

**How "entry state" is read.** The coverage record is a current measurement, not a historical one;
the entry paragraph therefore states what the record shows **today** for the projects of the
preceding tranches, phrased as "measured now". It is evidence that the prior outputs exist in the
tree and the record, not proof they were live at the historical entry date. Every tranche 0–16 has
at least one project row in the seed, so no section below is empty; the counts per tranche are in §2.

## 2. Summary table

Tranche state is `seed/programme-definition.json` `tranches[].state` (T0 `closed`, T1 `authorised`,
T2–T16 `planned`). Entry and exit text is that file's own wording, abbreviated to one line. The
plateau column reports only what a project plan declares; the seed declares none.

| T | State | Projects (seed `meta.tranche`) | Entry state | Exit state | Plateau reached |
|---|---|---|---|---|---|
| 0 | closed | DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2, T0 (8) | the programme is mandated and P0 exists | every tranche-0 project meets its acceptance with published evidence; the review records continue, pause or stop | none declared by the seed; GEMBA-WALK's design declares PSA + HLD |
| 1 | authorised | S02, T1, T11 (3) | tranche-0 review decides continue; T0 measures 15 actions / 3 modules / 9 tables | every tranche-1 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 2 | planned | S03, T2 (2) | tranche-1 review decides continue; S02/T1/T11 measured but unproven | every tranche-2 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 3 | planned | S04, T13, T3 (3) | tranche-2 review decides continue; S03/T2 measured but unproven | every tranche-3 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 4 | planned | S05, S07, S09, T4, T9, T10, T14, T16, T18, T19 (10) | tranche-3 review decides continue; T3 is `built`/`PROVEN`, S04/T13 measured but unproven | every tranche-4 project meets its acceptance with published evidence; review records continue/pause/stop | PSA + HLD declared by T19's design |
| 5 | planned | S06, S08, S17, T7, T17 (5) | tranche-4 review decides continue; T3 and S05 are `built`/`PROVEN`; T9/T19 measure actions and tables, unproven | every tranche-5 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 6 | planned | S06a, S06b, S10, S11, T19F (5) | tranche-5 review decides continue; S06 and T17 are `built`/`PROVEN`; S08 is measured, unproven | every tranche-6 project meets its acceptance with published evidence; review records continue/pause/stop | PSA + HLD declared by T19F's design |
| 7 | planned | S06c, S15, S16 (3) | tranche-6 review decides continue; T19F is `built`/`PROVEN`; S10 is measured, unproven; S06a is archived | every tranche-7 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 8 | planned | S06d, S13, S19 (3) | tranche-7 review decides continue; S06c and S15 are `built`/`PROVEN`; S16 measured but unproven | every tranche-8 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 9 | planned | S18, S20, S21 (3) | tranche-8 review decides continue; S19 is `built`/`PROVEN`; S13 measured but unproven | every tranche-9 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 10 | planned | S12, T5, T20 (3) | tranche-9 review decides continue; S18 and S21 are `built`/`PROVEN`; S20 measured but unproven | every tranche-10 project meets its acceptance with published evidence; review records continue/pause/stop | PSA + HLD + capability declared by T20's register |
| 11 | planned | S14, T6, T8 (3) | tranche-10 review decides continue; T5 measures 11 actions, unproven | every tranche-11 project meets its acceptance with published evidence; review records continue/pause/stop | none declared (closure docs say capability only) |
| 12 | planned | T15 (1) | tranche-11 review decides continue; S14/T6/T8 measured but unproven | every tranche-12 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 13 | planned | A1, T12 (2) | tranche-12 review decides continue; T15 measures 10 actions, unproven | every tranche-13 project meets its acceptance with published evidence; review records continue/pause/stop | none declared |
| 14 | planned | CODING-DRILL, M0, M1, M2, W1, WEBSITE-PROSPECTS (6) | the owner authorises the merqi increment; M0 is registered | M0's definition set is accepted; M1 and M2 publish; W1's boundary is defined; review records continue/pause/stop | W1 declares Preliminary and HLD (proposed) |
| 15 | planned | ASSET, BLOG-PROGRAMME, C1, C2, CONTENT, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M8 (14) | tranche-14 review decides continue | M3, M4, M5A, M5B, M5C, M5T, M5V and M8 meet their BDD acceptance; W1, C1, BLOG-PROGRAMME, ASSET and C2 meet theirs; M6 reopens only on a measured case; review records continue/pause/stop | PSA + HLD + capability declared by M5T's artefacts |
| 16 | planned | M7 (1) | tranche-15 review decides continue | the remaining w2v services retire with parity evidence, the drop register is signed, live probes pass; the old applications are untouched (D4) | none declared |

## 3. Tranches 0–16

Each section quotes the definition's entry and exit text, then reads the entry state from the
coverage record, lists the seed's project set with each project's delivered element, and ends with
the exit state the review checks. "Delivers" is the seed's name/gate for the project; the target
element is the corresponding row of `docs/SPEC_V2.md` §12 (T-projects) or the project plan
(S-slices and the merqi/web/maturity/agent/programme rows).

### 3.0 Tranche 0 — closed

- **Entry (definition):** "the programme is mandated and P0 exists".
- **Exit (definition):** "every project in tranche 0 (DESIGN-PUBLISH, P0, PLATFORM, S00, S01,
  SPEC-V2, T0) meets its acceptance with published evidence, and the review records continue, pause
  or stop".

**Entry state.** Nothing precedes it. The measured record shows the eight tranche-0 rows today:
0 `built`, 1 `standing` (PLATFORM), 1 `planned` (GEMBA-WALK), 6 `unproven`; the only non-zero
measurement is T0 at 15 actions / 3 modules / 9 table sightings (`docs/design/data/coverage.json`).
The envelope, the register and the plan spine contracts exist as documents, not as a proven live
surface (`current-state.md` §6.5).

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| DESIGN-PUBLISH | closed / unproven | 0/0 | the SPEC_V2 studio design pack published live | none labelled |
| GEMBA-WALK | closed / planned | 0/0 | the separate game-style client (Bevy/Gemba Walk) | 12: #2391, #1288 ready; #2390, #2387, #2381, #1923 claimed; #2396, #2395, #2394, #2393, #2392, #1924 blocked |
| P0 | closed / unproven | 0/0 | programme definition — vision, blueprint, plan, briefs | none labelled |
| PLATFORM | closed / standing | 0/0 | CI, runners and platform | #784 open (labelled `programme`); the other recorded units are closed |
| S00 | closed / unproven | 0/0 | usage inventory → `parity/parity.yaml` | none |
| S01 | closed / unproven | 0/0 | UI spike — Leptos CSR vs Leptos SSR | none |
| SPEC-V2 | closed / unproven | 0/0 | the organisational operating model (SPEC_V2) | none |
| T0 | closed / unproven | 0/0 | model and contracts: org spine, decision-ladder types, executor contract | 11 open: #1285 ready; #2411, #2408, #2388, #2246, #2115, #2088 claimed; #2414 blocked; #2310, #2237, #2160 needs-human |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| DESIGN-PUBLISH | the published design site (`docs/design/`) | the same pack served live | `docs/design/STUDIO-SPEC.md`; coverage row |
| GEMBA-WALK | the static `apps/walk` sub-site (`current-state.md` §3.1) | a separate game-style client on the same registry and parity gate (`programme-architecture.md` §8) | `docs/plans/GEMBA-WALK.md` |
| P0 | no programme definition | vision, blueprint, plan, project briefs and tranche plan | `docs/plans/P0-programme-definition.md` |
| PLATFORM | the existing CI runners and workflows | the platform kept standing (no new application element) | `.github/workflows/ci-public.yml`; `Dockerfile` |
| S00 | no parity record | `parity/parity.yaml` usage inventory | `parity/parity.yaml` |
| S01 | no UI decision | ADR 0001 (Leptos stack) | `docs/decisions/0001-ui-stack.md` |
| SPEC-V2 | V1 spec | the V2 organisational operating model | `docs/SPEC_V2.md` |
| T0 | no organisation spine, no executor contract | `industry`/`department`/`job_catalogue`/`job_release`/`job_binding`; decision-ladder types; `Executor` contract with two live kinds and open `executor_kind` (§12 T0) | `crates/domain/src/executor.rs`, `crates/domain/src/organisation.rs`; coverage 15/3/9 |

**Exit state.** The envelope (`docs/SPEC_V2.md` §0), the ownership matrix (§10.1), the plan spine
contract (§12 T0) and the one-executor rule exist; the coverage instrument (`P0`/B6) and the seed
both exist, but their status readings differ (the seed's `measured_status` records 55 `built`,
the coverage record 10 `built`/`PROVEN`), which the evidence rule preserves rather than
reconciles. Plateau: none declared
by the seed; the only declared plateau in this tranche is GEMBA-WALK's PSA + HLD
(`docs/plans/inception/GEMBA-WALK/02-architecture-design.md`).
The review checks each project's acceptance with published evidence and records continue, pause or
stop. The exit text names seven projects and omits GEMBA-WALK; §5 reports that disagreement.

### 3.1 Tranche 1 — authorised

- **Entry (definition):** "the tranche 0 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 1 (S02, T1, T11) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Eight earlier rows: 1 `standing` (PLATFORM), 1 `planned`
(GEMBA-WALK), 6 `unproven`; 15 actions, 9 table sightings in total, all from T0. The envelope, the
organisation spine and the executor contract are measured; nothing in tranche 0 is `built`/`PROVEN`
(`current-state.md` §6.5).

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S02 | closed / unproven | 1/1 | skeleton — workspace, tenancy, auth, jobs, SSE | none |
| T1 | closed / unproven | 1/1 | plan spine — WBS, baseline, register, dependency, tranche, benefit | 3 open: #2446 ready; #2422, #2423 claimed |
| T11 | closed / unproven | 1/1 | metrics, metering and maturity (C0–C5, billing reconciliation) | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S02 | no server skeleton; 0 actions / 2 modules / 11 table sightings measured | workspace, tenancy, auth, durable jobs and SSE | `docs/plans/slices/S02-skeleton.md`; `crates/api/src/routes/events.rs` |
| T1 | 11 table sightings, 0 actions (migrations only) | `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`, `programme_tranche`, `benefit_profile`/`benefit_link`; WSJF and portfolio view (§12 T1) | `migrations/0044_plan_spine.sql`; coverage 0/0/11 |
| T11 | 8 actions / 3 modules / 2 tables measured | flow, quality, cost and governance metrics; C0–C5 thresholds; metering roll-ups; billing reconciliation (§12 T11) | `crates/actions/src/metrics`; coverage 8/3/2 |

**Exit state.** The plan spine (WBS, baseline, register, benefits) and the first metrics are rows and
the portfolio view reads them (`future-state.md` §7.2). Plateau: none declared. The review checks
each acceptance (T1's refused self-approval, recomputable WSJF, refused cycle and refused benefit
profile; T11's recomputation and exact reconciliation) and records continue, pause or stop.

### 3.2 Tranche 2 — planned

- **Entry (definition):** "the tranche 1 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 2 (S03, T2) meets its acceptance with published
  evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Eleven earlier rows: 1 `standing`, 1 `planned`, 9 `unproven`;
23 actions and 33 table sightings in total. S02's skeleton, T1's plan spine and T11's metrics are
measured, none proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S03 | closed / unproven | 2/2 | domain and schema — aggregates, state machines, baseline domain migration | none |
| T2 | closed / unproven | 2/2 | decision ladder — rule, laya, generation, human | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S03 | 0 actions / 2 modules / 14 table sightings | the domain aggregates and state machines under the stores | `docs/plans/slices/S03-domain-schema.md`; `crates/domain`, `crates/store` |
| T2 | 11 actions / 3 modules measured; no rule/laya/human audit shape | `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement`, `laya_inference_config`; laya client; policy evaluation; the generation split (§12 T2) | `crates/actions/src/ladder/mod.rs`, `crates/domain/src/ladder.rs` |

**Exit state.** The decision ladder is live: rule, laya and human decisions share one audit shape
(`future-state.md` §7.2). Plateau: none declared. The review checks T2's four acceptance lines
(same audit shape; tenant refinement without code change; pinned versions; generated draft cannot
transition a card) and records continue, pause or stop.

### 3.3 Tranche 3 — planned

- **Entry (definition):** "the tranche 2 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 3 (S04, T13, T3) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Thirteen earlier rows: 11 `unproven`, 1 `planned`, 1 `standing`;
34 actions and 47 table sightings. The domain/schema and decision-ladder outputs are measured, not
proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S04 | active / unproven | 3/3 | action registry — derive, manifest, OpenAPI, MCP, invocation, ingest | none |
| T13 | closed / unproven | 3/3 | tool platform — broker, effect classes, credential profiles, MinIO adapter | 11 open: #2443, #2410 ready; #2412, #2406, #2379, #2359, #2169, #2168 claimed; #2440, #2293 needs-human; #2426 not-ready |
| T3 | active / built (PROVEN) | 3/3 | PM job — charter, WBS, baseline, staffing, gate routing, closure | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S04 | 20 actions / 1 module / 1 table measured | the registry derivation, manifest, OpenAPI, MCP and external-ingest paths | `docs/plans/slices/S04-action-registry.md`; `crates/actions` |
| T13 | 0 actions / 0 modules / 4 table sightings; `ops.host_*` still absent (`current-state.md` §6.4) | `tool`/`toolkit`/`tool_binding`/`tool_call`; the in-process broker; effect classes; credential profiles; the MinIO tenant-prefixed adapter; the coding and kag-era toolkits (§12 T13) | `migrations/0055_tool_platform.sql`; coverage 0/0/4 |
| T3 | 7 actions measured; no PM job end to end | the PM job: charter → WBS → baseline → staffing → gates → closure (§12 T3) | coverage row T3; `docs/SPEC_V2.md` §12 T3 |

**Exit state.** The tool platform (broker, effect classes, credential profiles, MinIO adapter) and
the PM job exist (`future-state.md` §7.2). Plateau: none declared. The review checks T13's
broker-only coding call, one ledger row, refused destructive call, refused schema-invalid input and
tenant-prefixed MinIO read/write, and T3's end-to-end run with refused self-approval; it records
continue, pause or stop.

### 3.4 Tranche 4 — planned

- **Entry (definition):** "the tranche 3 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 4 (S05, S07, S09, T10, T14, T16, T18, T19, T4,
  T9) meets its acceptance with published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Sixteen earlier rows: 13 `unproven`, 1 `built`, 1 `planned`,
1 `standing`; 61 actions and 52 table sightings. The registry and tool platform are measured; T3
is `built`/`PROVEN`.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S05 | closed / built (PROVEN) | 4/4 | board — projects, boards, lists, cards, labels, comments, tasks, fields, webhooks, SSE | none |
| S07 | closed / unproven | 4/4 | requirements, catalogues, revisions, quality scoring, search | none |
| S09 | closed / unproven | 4/4 | documents, repositories, secrets, workers UI, reports/metrics, billing display | none |
| T10 | closed / unproven | 4/4 | SAFe cadence and MSP tranches | #2166 claimed |
| T14 | closed / unproven | 4/4 | estate toolkits (import wave over live services) | none |
| T16 | closed / unproven | 4/4 | SOP, RDF/OWL and process-document ingestion | none |
| T18 | closed / planned | 4/4 | the real V2 UI | 4 open: #2342, #2115 claimed; #2444, #2407 blocked |
| T19 | closed / unproven | 4/4 | decision forums (meetings) | #2237 needs-human |
| T4 | closed / unproven | 4/4 | kanban coach | none |
| T9 | closed / unproven | 4/4 | TOGAF ADM capability | #1286 ready |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S05 | 39 actions / 1 module / 9 table sightings | the board/card surface (projects, boards, lists, cards, fields, webhooks, SSE) | `docs/plans/slices/S05-board.md`; `crates/actions/src/board` |
| S07 | 32 actions / 1 module / 3 table sightings | requirements, catalogues, revisions, quality scoring, search | `docs/plans/slices/S07-requirements-search.md`; `crates/store/src/search.rs` |
| S09 | 26 actions / 1 module / 4 table sightings | documents, repositories, secrets, workers UI, reports/metrics, billing display | `docs/plans/slices/S09-documents-integrations.md` |
| T10 | 0 actions / 0 modules / 1 table sighting | SAFe backlog/WSJF/PI planning/demo/inspect-and-adapt; tranche review, benefits strategy and realization (§12 T10) | `migrations/0056_cadence_tranche.sql` |
| T14 | 3 actions / 1 module measured | the estate-toolkit import wave, each with a probe and one live call (§12 T14) | `crates/actions/src/toolkits` |
| T16 | 5 actions measured | SOP/RDF/OWL/BPMN ingestion to governed procedure drafts and knowledge packs (§12 T16) | coverage row T16; §12 T16 |
| T18 | 0 measured; 34 design-pack screens not app routes (`current-state.md` §7) | every V2 destination as a route with its spec and honest states (§12 T18) | `docs/plans/T18-real-v2-ui.md` |
| T19 | 12 actions / 1 module / 5 table sightings | `meeting_type`/`meeting`/agenda/attendance/position; quorum and three decision rules (§12 T19) | `crates/actions/src/meetings.rs`; `migrations/0065_meetings.sql` |
| T4 | 4 actions / 2 table sightings | the kanban-coach taxonomy, closed remedy set, per-signature uniqueness, depth cap (§12 T4) | `migrations/0057_coach.sql` |
| T9 | 29 actions / 1 module / 11 table sightings | the ADM capability: Preliminary, A–H, typed artefacts, contracts, compliance, waivers (§12 T9) | `crates/actions/src/architecture.rs`; `migrations/0054_architecture.sql` |

**Exit state.** The ADM capability and typed artefacts, the SAFe/MSP cadence, the forums, the estate
toolkits and the real UI exist; `ops.host_*` is still absent (`future-state.md` §7.2). Plateau:
PSA + HLD is declared by T19's design (`docs/plans/T19/architecture-design.md`); the seed declares
none. The review checks each project's acceptance (T9's phase/artifact refusal, T10's refusal of an
unevidenced review, T19's inquorate deferral and `via='meeting'` seats) and records continue, pause
or stop.

### 3.5 Tranche 5 — planned

- **Entry (definition):** "the tranche 4 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 5 (S06, S08, S17, T17, T7) meets its acceptance
  with published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Twenty-six earlier rows: 21 `unproven`, 2 `built`, 2 `planned`,
1 `standing`; 211 actions and 87 table sightings. S05 is `built`/`PROVEN`; ADM, forums, cadence
and ingestion are measured, unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S06 | closed / built (PROVEN) | 5/5 | control plane — claims, runs, approvals, andon, comms, notifications | none |
| S08 | closed / unproven | 5/5 | governance, modelling, render and export | none |
| S17 | closed / unproven | 5/5 | native benchmark harness | none |
| T17 | closed / built (PROVEN) | 5/5 | tenant asset authoring | #2439 ready |
| T7 | closed / unproven | 5/5 | operations — incidents, runbooks, gated write set, postmortem | #2237 needs-human |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S06 | 17 actions / 1 module / 4 table sightings | claims, runs, approvals, andon, comms and notifications | `docs/plans/slices/S06-control-plane.md`; `crates/actions/src/channel` |
| S08 | 44 actions / 0 modules / 8 table sightings; measured, unproven | governance, modelling, render and export | `migrations/0008_s08_portfolio.sql`; coverage S08 |
| S17 | 0 actions / 2 modules / 4 table sightings | the native benchmark harness | `docs/plans/slices/S17-benchmark-harness.md`; `apps/server/src/sandbox.rs` |
| T17 | 6 actions / 1 module / 2 table sightings | tenant asset authoring from briefs/documents to published catalogue (§12 T17) | `crates/actions/src/authoring`; `migrations/0064_authoring.sql` |
| T7 | 15 actions / 1 module measured; `ops.host_*` absent | the full operations set including `ops.host_*` and the gated write set (§12 T7; closes G-09) | `crates/ops`; `docs/SPEC_V2.md` §10.4.1 |

**Exit state.** Operations is complete, including the host mechanism; tenant asset authoring exists
(`future-state.md` §7.2). Plateau: none declared. The review checks T7's injected-failure triage and
refused destructive write, T17's self-publication refusal, and the other acceptances; it records
continue, pause or stop.

### 3.6 Tranche 6 — planned

- **Entry (definition):** "the tranche 5 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 6 (S06a, S06b, S10, S11, T19F) meets its
  acceptance with published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Thirty-one earlier rows: 24 `unproven`, 4 `built`, 2 `planned`,
1 `standing`; 293 actions and 105 table sightings. S05, S06, T3 and T17 are `built`/`PROVEN`;
S08 is measured, unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S06a | archived / archived | 6/6 | `mcp_server` signed channel, both directions (retired) | none |
| S06b | closed / unproven | 6/6 | agent direct interface — the conveyor's own MCP surface | none |
| S10 | closed / unproven | 6/6 | Copilot / AG-UI — one action surface, proposals, conversations | none |
| S11 | closed / unproven | 6/6 | processes, steps and SOPs — executable documentation | none |
| T19F | closed / built (PROVEN) | 6/6 | decision-forum governance (follow-on) | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S06a | the retired signed `mcp_server` channel | none — the row is `archived`; no target element | coverage row S06a (`archived`) |
| S06b | 1 action / 2 modules measured | the conveyor's own MCP surface (`/mcp`, task-level `projects.execute`) | `docs/plans/slices/S06b-agent-direct-interface.md`; `crates/actions/src/mcp` |
| S10 | 1 action / 1 module / 2 table sightings; measured, unproven | the copilot/AG-UI surface | `crates/api/src/copilot`; coverage S10 |
| S11 | 13 actions / 0 modules / 5 table sightings | processes, steps and SOPs as executable documentation | `docs/plans/slices/S11-procedures.md`; `migrations/0015_s11_procedure.sql` |
| T19F | 5 actions measured; no reviewed `meeting_type` route | the reviewed policy route and the explicit T9 board / T10 cadence binding (§12 T19F) | `docs/plans/T19F-meeting-bindings.md` |

**Exit state.** The agent direct interface exists; forum governance is versioned
(`future-state.md` §7.2). Plateau: PSA + HLD declared by T19F's design
(`docs/plans/T19F/architecture-design.md`); the seed declares none. The review checks T19F's
immutable `meeting_type` version, one `approval_decision` per qualifying seat with
`via='meeting'`, one meeting per cadence row, and the unchanged direct board path; it records
continue, pause or stop.

### 3.7 Tranche 7 — planned

- **Entry (definition):** "the tranche 6 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 7 (S06c, S15, S16) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Thirty-six earlier rows: 27 `unproven`, 1 `archived`, 5 `built`,
2 `planned`, 1 `standing`; 313 actions and 112 table sightings. S05, S06, T3, T17 and T19F are
`built`/`PROVEN`; S08 and S10 are measured, unproven; S06a is archived.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S06c | closed / built (PROVEN) | 7/7 | MCP tasks — a long-running project asks for input | none |
| S15 | closed / built (PROVEN) | 7/7 | capability, knowledge and memory | #2115 claimed |
| S16 | closed / unproven | 7/7 | inference ledger and prompt audit | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S06c | 1 action / 1 module measured | MCP tasks with input requests (approvals as task input) | `docs/plans/slices/S06c-mcp-tasks.md`; `crates/actions/src/mcp` |
| S15 | 10 actions / 3 modules / 5 table sightings | capability, knowledge and memory rows (`knowledge.query`, `retrieval.query`, `memory.*`) | `docs/plans/slices/S15-capability-knowledge-memory.md` |
| S16 | 0 actions / 2 modules / 3 table sightings | the inference ledger and prompt audit (`inference_call`) | `docs/plans/slices/S16-inference-audit.md`; `crates/actions/src/inference` |

**Exit state.** The MCP task surface and knowledge/memory are live (`future-state.md` §7.2).
Plateau: none declared. The review checks the three acceptances and records continue, pause or stop.

### 3.8 Tranche 8 — planned

- **Entry (definition):** "the tranche 7 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 8 (S06d, S13, S19) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Thirty-nine earlier rows: 28 `unproven`, 1 `archived`, 7 `built`,
2 `planned`, 1 `standing`; 324 actions and 120 table sightings. S06c and S15 are `built`/`PROVEN`;
S16 and the other measured rows are unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S06d | closed / unproven | 8/8 | interaction connector standard — web, Telegram, MCP first | none |
| S13 | closed / unproven | 8/8 | process engine, judge, map and care-bus; the process is the executor, the DAG retained as the tool-sequence engine | #2115 claimed |
| S19 | closed / built (PROVEN) | 8/8 | eval builder | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S06d | 0 actions / 4 modules / 2 table sightings | the interaction-connector standard (web, Telegram, MCP) | `docs/plans/slices/S06d-connector-standard.md` |
| S13 | 1 action / 1 module measured; two process vocabularies coexist (`current-state.md` §6.2) | the flows re-authored onto the process engine; the DAG retained as the tool-sequence engine (§2.13). G-05's closure is T0's gate (`future-state.md` §6), not S13's | `docs/plans/slices/S13-n8n-engine.md`; `crates/bus` |
| S19 | 0 actions / 1 module measured | the eval builder | `docs/plans/slices/S19-eval-builder.md`; `crates/actions/src/eval` |

**Exit state.** The interaction connector, the retained tool-sequence engine and the output-grade
instrument exist (`future-state.md` §7.2). Plateau: none declared. The review checks the three
acceptances and records continue, pause or stop.

### 3.9 Tranche 9 — planned

- **Entry (definition):** "the tranche 8 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 9 (S18, S20, S21) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Forty-two earlier rows: 30 `unproven`, 1 `archived`, 8 `built`,
2 `planned`, 1 `standing`; 325 actions and 122 table sightings. S19 is `built`/`PROVEN`; the
process engine and the other measured rows are unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S18 | closed / built (PROVEN) | 9/9 | kata continuous improvement | #2069 claimed |
| S20 | closed / unproven | 9/9 | eval hillclimb | none |
| S21 | closed / built (PROVEN) | 9/9 | message construction (the compiled prompt) | #2237 needs-human |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S18 | 1 action / 1 module measured | the kata improvement instruments (six Gets, measurement, adoption) | `docs/plans/slices/S18-kata-improvement.md`; `crates/actions/src/benchmark` |
| S20 | 0 actions / 1 module / 1 table sighting | eval hillclimb (`eval_climb`, plateau stopping) | `docs/plans/slices/S20-eval-hillclimb.md`; `crates/actions/src/eval` |
| S21 | 12 actions / 4 modules / 5 table sightings | message construction — one compiled prompt | `docs/plans/slices/S21-message-construction.md`; `crates/actions/src/executor` |

**Exit state.** The eval, benchmark and hillclimb instruments exist (`future-state.md` §7.2).
Plateau: none declared. The review checks the three acceptances and records continue, pause or stop.

### 3.10 Tranche 10 — planned

- **Entry (definition):** "the tranche 9 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 10 (S12, T5, T20) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Forty-five earlier rows: 31 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 338 actions and 128 table sightings. S18 and S21 are `built`/`PROVEN`;
S20 and the other measured rows are unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S12 | closed / unproven | 10/10 | UI build-out | 3 open: #2342 claimed; #2444, #2407 blocked |
| T5 | active / unproven | 10/10 | kata — six Gets, prediction, candidate, measurement, adoption | none |
| T20 | active / unproven | 10/5 | org charts, the chain of command and RACI | #1256 ready |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S12 | 0 measured; the V1 UI screens remain the current route set | the V1 UI build-out (design-pack screens as routes) | `docs/plans/slices/S12-ui-buildout.md`; `docs/design/v2.js` |
| T5 | 11 actions / 1 module / 5 table sightings | the kata procedure: held-out measurement, revert on regression, refused self-approval (§12 T5) | `crates/actions/src/kata.rs` |
| T20 | 29 actions / 3 modules / 6 table sightings | `position`, `position_authority`, `position_delegation`, `raci_assignment`, `collaboration_request`, `message_thread`; the `chain_of_command` view; the authority resolver (§12 T20) | `apps/web/src/screens/org_chart.rs`; `docs/plans/T20-org-charts-and-chain-of-command.md` |

**Exit state.** The second UI wave, kata and the org charts/RACI exist; the accountable seat
resolves through the chain of command (`future-state.md` §7.2). **T20's declared tranche (10) and
the coverage graph's computed level (5) disagree**; §5 explains why. Plateau: PSA + HLD + capability
declared by T20's artefact register (`docs/plans/T20/artifact-register.md`). The review checks
T20's chart resolution, `409 no_authority_in_chain`, `409 accountable_exists`, the dual-control
refusal and the vacant-seat refusal, plus the S12/T5 acceptances; it records continue, pause or stop.

### 3.11 Tranche 11 — planned

- **Entry (definition):** "the tranche 10 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 11 (S14, T6, T8) meets its acceptance with
  published evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Forty-eight earlier rows: 34 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 378 actions and 139 table sightings. T5 and T20 are measured, not proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| S14 | closed / partial | 11/11 | cutover — deploy, seed, rehearse, decommission RM / Planka (FR retired 2026-12-23) | 2 open: #2115 claimed; #2237 needs-human |
| T6 | closed / unproven | 11/11 | development project — the self-development path | none |
| T8 | closed / unproven | 11/11 | organisational memory | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| S14 | 0 measured; FR retired (2026-12-23 audit: realm `fr` removed, no `fr` workloads or DNS); RM / Planka are the V1 cutover sources | the cutover/decommission sequence | `docs/plans/slices/S14-cutover.md` |
| T6 | 9 actions / 1 module / 3 table sightings | the development project: lane → PR → CI → review → merge → deploy → live verify; rollback (§12 T6) | `crates/actions/src/development.rs` |
| T8 | 3 actions / 2 modules / 1 table sighting | organisational memory: lessons, evidence refs, review, promotion (§12 T8) | `crates/actions/src/lesson.rs` |

**Exit state.** The development project (self-development with rollback) and organisational memory
exist (`future-state.md` §7.2). Plateau: none declared; the closure/evidence documents name
`capability` only. The review checks T6's real feature landing and refused gate change, T8's
one-evidence-ref refusal, and S14's cutover evidence; it records continue, pause or stop.

### 3.12 Tranche 12 — planned

- **Entry (definition):** "the tranche 11 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 12 (T15) meets its acceptance with published
  evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Fifty-one earlier rows: 37 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 390 actions and 143 table sightings. The development project and memory
are measured, not proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| T15 | closed / unproven | 12/12 | tool authoring and BYO | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| T15 | 10 actions / 2 modules / 2 table sightings | OpenAPI draft import, service-scaffold registration, remote-MCP binding, tenant binding, promotion path (§12 T15) | `crates/actions/src/tool_authoring.rs` |

**Exit state.** Tool authoring and BYO are governed (`future-state.md` §7.2). Plateau: none
declared. The review checks T15's generated-tool publish-and-call, human-default publication
approval, narrowed BYO binding and refused effect-ceiling breach; it records continue, pause or stop.

### 3.13 Tranche 13 — planned

- **Entry (definition):** "the tranche 12 review decides continue; its exit criteria are met".
- **Exit (definition):** "every project in tranche 13 (T12) meets its acceptance with published
  evidence, and the review records continue, pause or stop".

**Entry state (measured now).** Fifty-two earlier rows: 38 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 400 actions and 145 table sightings. Tool authoring is measured, not
proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| A1 | closed / unproven | 13/4 | agent layer capability record (role prompts, first grant, wiring report, product view) | none |
| T12 | active / unproven | 13/13 | one organisation loop — the V2 acceptance | #2237 needs-human |

The definition's exit text names only T12; the seed assigns A1 to tranche 13. §5 reports the
disagreement.

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| A1 | 0 measured; the agent platform is an MCP consumer at the envelope edge (`current-state.md` §3.4) | the delivered capability record: role text for `pm`/`kanban_coach`/`sre`, the first `sre`→ops toolkit grant, the wiring gate, the usage view | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md`; dossier §15 |
| T12 | 0 actions / 1 module measured; the loop is `unproven` (`current-state.md` §2.4) | the audited request → delivery → operations → lesson loop, plus one baselined and measured benefit (§12 T12; closes G-03) | `apps/server/tests/organisation_loop.rs`; coverage row T12 |

**Exit state.** The one-organisation loop is accepted: strategy → delivery → operations → lesson,
audited and within budget (`future-state.md` §7.2). Plateau: none declared. The review checks T12's
full loop and benefit delta; it records continue, pause or stop.

### 3.14 Tranche 14 — planned

- **Entry (definition):** "the owner authorises the merqi increment; M0 is registered".
- **Exit (definition):** "M0's definition set is accepted; M1 and M2 publish their audit and design
  outputs; W1's boundary to the shared website harness is defined; the review records continue,
  pause or stop".

**Entry state (measured now).** Fifty-four earlier rows: 40 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 400 actions and 145 table sightings. The one-organisation loop is
measured (T12), not proven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| CODING-DRILL | active / unproven | 14/0 | coding-drill — the live ladder proof: an agent provisions a repo in the coding tool | none |
| M0 | active / unproven | 14/0 | programme registration — the merqi consolidation increment | none |
| M1 | closed / unproven | 14/1 | as-is audit of the merqi applications | none |
| M2 | paused / unproven | 14/1 | full capability design — content workspace and fabric orchestration | none |
| W1 | active / unproven | 14/6 | web presence — brief → reviewed page spec → publish into the shared harness | none |
| WEBSITE-PROSPECTS | active / unproven | 14/0 | website prospects — the CRM prospect intake pipeline | none |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| CODING-DRILL | no live coding-ladder proof | the live ladder probe: an agent provisions a repo in the coding tool | `docs/decisions/0035-coding-drill-decision-record.md` |
| M0 | no merqi consolidation record | the registered definition set adopted at the tranche-14 review | `docs/plans/merqi/M0-programme-registration.md`; dossier §2 |
| M1 | the five merqi sources (read-only) | the capability inventory, disposition register, duplication map and measured baselines | `docs/plans/merqi/M1/capability-inventory.md`; dossier §2 |
| M2 | no merqi architecture contract | the live architecture contract, typed ADM artefacts, reuse map, validation and the D6 implementation decision | `docs/plans/merqi/M2/architecture-design.md`; dossier §3 |
| W1 | the shared website harness is external; W1 is unproven (`current-state.md` §6.4, G-11) | the page spec, brief authoring, review gate, publication seam and site inventory (§12 W1) | `docs/plans/web-presence.md`; dossier §13 |
| WEBSITE-PROSPECTS | no CRM prospect intake pipeline | the website prospects intake pipeline holding the CRM intake cards | `docs/decisions/0039-website-prospects-decision-record.md` |

**Exit state.** The as-is audit, the target design and the publication seam's boundary are defined
(`future-state.md` §7.2). Plateau: W1 declares "Preliminary and HLD (proposed)"
(`docs/plans/web-presence.md` line 20); the seed declares none. The review checks M0's definition
set, M1's audit, M2's design, and W1's boundary; it records continue, pause or stop. W1's
declared tranche (14) and computed level (6) disagree; §5 explains why.

### 3.15 Tranche 15 — planned

- **Entry (definition):** "the tranche-14 review decides continue".
- **Exit (definition):** "M3, M4, M5A, M5B, M5C, M5T, M5V and M8 meet their BDD acceptance with
  published evidence; W1, C1, BLOG-PROGRAMME, ASSET and C2 meet theirs; M6 reopens only on a
  measured case; the review records continue, pause or stop".

**Entry state (measured now).** Sixty earlier rows: 46 `unproven`, 1 `archived`, 10 `built`,
2 `planned`, 1 `standing`; 400 actions and 145 table sightings. The merqi definition set and W1
exist as documents; the ten built rows are S05, S06, S06c, S15, S18, S19, S21, T17, T19F and T3.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| M3 | active / unproven | 15/2 | sales capability — lead as typed card; governed demo/pricing/proposal/contract steps | #2453 ready |
| M4 | active / planned | 15/2 | marketing capability — discovery, campaigns, scored lead handover | #2454 ready |
| M5A | active / planned | 15/2 | content creation — text, stills, audio | 10: #2416, #2433, #2434, #2437, #2438 ready; #2117, #2118, #2442, #2445 claimed; #2417 blocked; rollup #2415 |
| M5B | active / planned | 15/2 | content analysis — QC, performance, research | #2435, #2436 ready; #2119, #2121 blocked |
| M5C | active / planned | 15/2 | website review and redesign | #2409 claimed; #2120 blocked |
| M5T | active / unproven | 15/1 | content tool estate and per-tenant service credentials | #2441 ready |
| M5V | active / unproven | 15/1 | video editing studio — multi-track NLE | #2418 ready |
| M6 | paused / unproven | 15/3 | growth and Twenty — reopen only on a measured case | none |
| M8 | active / unproven | 15/3 | strategy and brand capability — the strategy and brand set | #3337, #3341 ready |
| C1 | active / planned | 15/2 | measurement and improvement — the CMMI-5 loop | #2458 ready |
| C2 | active / unproven | 15/5 | data governance and management — the data maturity roadmap (metadata, governance, lineage, master data) | none |
| CONTENT | active / unproven | 15/0 | content production — reviewed content package through one governed path | none |
| BLOG-PROGRAMME | draft / planned | 15/0 | blog programme — one project/run per article | rollup #1940 open |
| ASSET | active / unproven | 15/0 | asset-authoring register — every approved row resolves to a governed output | #1289 ready |

The definition's exit text names W1 (seed tranche 14) and omits CONTENT (seed tranche 15); it
names M5T, M5V and M8. §5 reports both disagreements.

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| M3 | `sales.*` family exists (`sales.advance`, `sales.approve`), but M3 measures 0 actions / 0 modules / 0 tables (`unproven`); a lead is also a typed card (`current-state.md` §2.3) | AS-33 as the target sales service; a lead card with linked contact/company cards; governed sales procedures (`future-state.md` §3.4) | `docs/plans/merqi/M0/briefs/M3-sales-capability.md`; dossier §4 |
| M4 | `campaign.*` (3) and `lead.*` (7) families exist, but M4 measures 0 actions / 0 modules / 0 tables (`planned`); C-10 is not measured (`current-state.md` §2.4) | AS-31 as the target marketing service, plus AS-32 blog; discovery/enrichment, campaigns/sequences, scored handover (`future-state.md` §3.4) | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`; dossier §5 |
| M5A | no `produce.still`; content production is not a registered action | `produce.still`, the text/document path, the audio path, converted production procedures, budget enforcement | `docs/plans/merqi/M0/briefs/M5A-content-creation.md`; dossier §6 |
| M5B | no `produce.qc`; analysis procedures are not rows | `produce.qc`, analysis procedures, performance reads, research evidence | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`; dossier §7 |
| M5C | no website review/redesign procedure | the review report and redesign specification/mockup as documents; no live change | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md`; dossier §8 |
| M5T | no published content tool catalogue; no per-tenant endpoint registry | the tool catalogue, `service_endpoint.*`, credential order, the sixteen blueprints resolved | `docs/plans/merqi/M0/briefs/M5T-content-tool-estate.md`; dossier §9 |
| M5V | no timeline document or multi-track NLE | the studio: revisioned timeline, media bin, multi-track edit, partial re-render, AI proposals | `docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md`; dossier §10 |
| M6 | no CRM facts beyond the native card model | the reopen-or-retire decision and, only on a measured gap, a closure on an existing primitive | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md`; dossier §11 |
| C1 | the instruments exist; the standing loop is `planned` (`current-state.md` §2.4, G-02) | the standing CMMI-5 loop: baseline, causal analysis, versioned change, adoption decision | `docs/plans/maturity/C1-measurement-and-improvement.md`; dossier §14 |
| C2 | the table catalogue and the ledgers exist; metadata is table-level and lineage is prose (`data-architecture-review.md` `DA-R01`–`DA-R10`) | data governance, lineage, master data and metadata management over the existing record | `docs/plans/maturity/C2-data-governance-and-management.md`; dossier §15 |
| BLOG-PROGRAMME | no blog production seam in this register | the article production seam (one project/run per article), research/evidence/check/publish tools, the register | `docs/plans/blog/00-INDEX.md`; dossier §16 |
| CONTENT | no channel-neutral content production path | a reviewed, evidence-backed content package passing deterministic checks and browser QA, delivered through one governed path | `docs/plans/content-production.md` |
| M8 | no strategy and brand set above positioning | the strategy and brand set: positioning, ICP, personas, evidence-backed claims, messaging and brand identity, with a person approving every claim and the identity | `docs/plans/merqi/M8/strategy-capability.md` |
| ASSET | approved architecture rows are not all governed outputs | every approved row model- or document-backed, rendered and live-verified; exceptions recorded; coverage instrument | `docs/plans/asset-authoring-synthesis.md`; dossier §17 |

**Exit state.** Marketing and Sales run as typed-card service contracts; content is produced and
analysed; licences and metering gate paid calls; the CMMI-5 loop is standing; the record's data is
catalogued, governed, traceable and identity-resolved; web content publishes
into the harness (`future-state.md` §7.2). Plateau: PSA + HLD + capability declared by M5T's
statement of architecture work, analysis and delivery contract; the seed declares none. The review
checks M3/M4/M5A–M5C BDD acceptance, W1's publication, C1's loop, C2's data governance acceptance, and
M6's measured-case condition;
it records continue, pause or stop.

### 3.16 Tranche 16 — planned

- **Entry (definition):** "the tranche-15 review decides continue".
- **Exit (definition):** "the remaining w2v services are retired with parity evidence, the drop
  register is signed, and live probes pass; the old applications are untouched (D4)".

**Entry state (measured now).** Seventy-four earlier rows: 54 `unproven`, 1 `archived`,
10 `built`, 8 `planned`, 1 `standing`; 441 actions and 151 table sightings. The merqi/content/web
outputs are registered or planned; the ten built rows are S05, S06, S06c, S15, S18, S19, S21,
T17, T19F and T3; S08 and S10 are unproven.

**Projects in this tranche.**

| Key | Status (seed / measured) | Tranche (declared/computed) | Delivers | Open units |
|---|---|---|---|---|
| M7 | draft / unproven | 16/3 | w2v cutover and decommission with parity evidence | #2456 ready |

**Project current → future.**

| Key | As-is element(s) it changes | Future element(s) it creates | Evidence |
|---|---|---|---|
| M7 | the remaining w2v services (capability live in conveyor) | retirement with parity evidence per service, signed drop register, release receipts and live probes; the old applications untouched | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`; dossier §12 |

**Exit state.** The remaining w2v services retire with measured parity; the old applications are
untouched (`future-state.md` §7.2). Plateau: none declared. The review checks M7's parity per
service, the untouched four applications, and the release receipt/live probe; it records continue,
pause or stop.

## 4. Consolidated per-project table

75 rows, one per `seed/programme.json` project, ordered by declared tranche. `T` is
declared/computed (coverage). Current state is the coverage row (`status` / proof, measured
actions-modules-table sightings); future state is the target element; plateau is the plan's declared
plateau or `—` (the seed declares none); open units are the labelled open issues with their status.

| Key | Project | T | Current state (measured) | Future state (target element) | Plateau | Open unit(s) |
|---|---|---|---|---|---|---|
| DESIGN-PUBLISH | Publish studio design pack live | 0/0 | unproven, 0/0/0 | the published design pack served live | — | — |
| GEMBA-WALK | Separate game-style client | 0/0 | planned, 0/0/0 | the Gemba Walk client on the same registry | PSA + HLD | #2391, #1288 ready; #2390, #2387, #2381, #1923 claimed; #2396–#1924 blocked |
| P0 | Programme definition | 0/0 | unproven, 0/0/0 | vision, blueprint, plan, briefs | — | — |
| PLATFORM | CI, runners and platform | 0/0 | standing, 0/0/0 | platform kept standing | — | #784 open (labelled `programme`) |
| S00 | Usage inventory | 0/0 | unproven, 0/0/0 | `parity/parity.yaml` | — | — |
| S01 | UI spike | 0/0 | unproven, 0/0/0 | ADR 0001 UI stack | — | — |
| SPEC-V2 | Organisational operating model | 0/0 | unproven, 0/0/0 | the V2 spec | — | — |
| T0 | Model and contracts | 0/0 | unproven, 15/3/9 | org spine, ladder types, executor contract | — | #1285 ready; #2411, #2408, #2388, #2246, #2115, #2088 claimed; #2414 blocked; #2310, #2237, #2160 needs-human |
| S02 | Skeleton | 1/1 | unproven, 0/2/11 | workspace, tenancy, auth, jobs, SSE | — | — |
| T1 | Plan spine | 1/1 | unproven, 0/0/11 | WBS, baseline, register, tranche, benefits | — | #2446 ready; #2422, #2423 claimed |
| T11 | Metrics, metering, maturity | 1/1 | unproven, 8/3/2 | metrics, C0–C5, metering, reconciliation | — | — |
| S03 | Domain and schema | 2/2 | unproven, 0/2/14 | aggregates and state machines | — | — |
| T2 | Decision ladder | 2/2 | unproven, 11/3/0 | decision ledger, policy, laya, generation split | — | — |
| S04 | Action registry | 3/3 | unproven, 20/1/1 | derive, manifest, OpenAPI, MCP, ingest | — | — |
| T13 | Tool platform | 3/3 | unproven, 0/0/4 | broker, effect classes, credentials, MinIO adapter | — | #2443, #2410 ready; #2412, #2406, #2379, #2359, #2169, #2168 claimed; #2440, #2293 needs-human; #2426 not-ready |
| T3 | PM job | 3/3 | built/PROVEN, 7/0/0 | PM charter → closure | — | — |
| S05 | Board | 4/4 | built/PROVEN, 39/1/9 | projects/boards/lists/cards/fields/webhooks/SSE | — | — |
| S07 | Requirements and search | 4/4 | unproven, 32/1/3 | catalogues, revisions, quality, search | — | — |
| S09 | Documents and integrations | 4/4 | unproven, 26/1/4 | documents, repos, secrets, reports, billing display | — | — |
| T4 | Kanban coach | 4/4 | unproven, 4/0/2 | taxonomy, remedy set, uniqueness, depth cap | — | — |
| T9 | TOGAF ADM capability | 4/4 | unproven, 29/1/11 | Preliminary, A–H, typed artefacts, compliance | — | #1286 ready |
| T10 | SAFe cadence and MSP tranches | 4/4 | unproven, 0/0/1 | backlog/WSJF/PI, tranche review, benefits | — | #2166 claimed |
| T14 | Estate toolkits | 4/4 | unproven, 3/1/0 | toolkit import wave with probes | — | — |
| T16 | SOP/RDF/OWL ingestion | 4/4 | unproven, 5/0/0 | governed ingestion to procedure drafts | — | — |
| T18 | Real V2 UI | 4/4 | planned, 0/0/0 | every V2 destination as a route + spec | — | #2342, #2115 claimed; #2444, #2407 blocked |
| T19 | Decision forums | 4/4 | unproven, 12/1/5 | meetings, quorum, three decision rules | PSA + HLD | #2237 needs-human |
| S06 | Control plane | 5/5 | built/PROVEN, 17/1/4 | claims, runs, approvals, andon, comms | — | — |
| S08 | Governance and modelling | 5/5 | unproven, 44/0/8 | governance, modelling, render, export | — | — |
| S17 | Benchmark harness | 5/5 | unproven, 0/2/4 | native benchmark harness | — | — |
| T17 | Tenant asset authoring | 5/5 | built/PROVEN, 6/1/2 | brief/documents → published catalogue | — | #2439 ready |
| T7 | Operations | 5/5 | unproven, 15/1/0 | incidents, runbooks, `ops.host_*`, postmortem | — | #2237 needs-human |
| S06a | Signed MCP channel | 6/6 | archived, 0/0/0 | none (retired) | — | — |
| S06b | Agent direct interface | 6/6 | unproven, 1/2/0 | own MCP surface | — | — |
| S10 | Copilot / AG-UI | 6/6 | unproven, 1/1/2 | one action surface, proposals, conversations | — | — |
| S11 | Processes and SOPs | 6/6 | unproven, 13/0/5 | executable process documentation | — | — |
| T19F | Forum governance | 6/6 | built/PROVEN, 5/0/0 | reviewed `meeting_type`, board/cadence binding | PSA + HLD | — |
| S06c | MCP tasks | 7/7 | built/PROVEN, 1/1/0 | long-running tasks with input requests | — | — |
| S15 | Capability, knowledge, memory | 7/7 | built/PROVEN, 10/3/5 | capability/knowledge/memory rows | — | #2115 claimed |
| S16 | Inference ledger | 7/7 | unproven, 0/2/3 | `inference_call` ledger, prompt audit | — | — |
| S06d | Connector standard | 8/8 | unproven, 0/4/2 | web, Telegram, MCP connectors | — | — |
| S13 | Process engine and map | 8/8 | unproven, 1/1/0 | one procedure executor; DAG as tool-sequence engine | — | #2115 claimed |
| S19 | Eval builder | 8/8 | built/PROVEN, 0/1/0 | eval builder | — | — |
| S18 | Kata improvement | 9/9 | built/PROVEN, 1/1/0 | kata instruments and adoption | — | #2069 claimed |
| S20 | Eval hillclimb | 9/9 | unproven, 0/1/1 | `eval_climb` | — | — |
| S21 | Message construction | 9/9 | built/PROVEN, 12/4/5 | the compiled prompt | — | #2237 needs-human |
| S12 | UI build-out | 10/10 | unproven, 0/0/0 | V1 UI build-out | — | #2342 claimed; #2444, #2407 blocked |
| T5 | Kata | 10/10 | unproven, 11/1/5 | six Gets, held-out measurement, adoption | — | — |
| T20 | Org charts and RACI | 10/5 | unproven, 29/3/6 | position graph, chain of command, RACI, resolver | PSA + HLD + capability | #1256 ready |
| S14 | Cutover | 11/11 | unproven, 0/0/0 | deploy, seed, rehearse, decommission | — | #2115 claimed; #2237 needs-human |
| T6 | Development project | 11/11 | unproven, 9/1/3 | self-development with rollback | — | — |
| T8 | Organisational memory | 11/11 | unproven, 3/2/1 | lessons, evidence, promotion | — | — |
| T15 | Tool authoring and BYO | 12/12 | unproven, 10/2/2 | OpenAPI import, scaffold, remote MCP, binding | — | — |
| A1 | Agent layer record | 13/4 | unproven, 0/0/0 | role prompts, first grant, wiring gate, usage view | — | — |
| T12 | One organisation loop | 13/13 | unproven, 0/1/0 | audited request→delivery→ops→lesson; measured benefit | — | #2237 needs-human |
| CODING-DRILL | Coding drill | 14/0 | unproven, 0/0/0 | live ladder proof: an agent provisions a repo in the coding tool | — | — |
| M0 | Merqi registration | 14/0 | unproven, 0/0/0 | the registered merqi definition set | — | — |
| M1 | Merqi as-is audit | 14/1 | unproven, 0/0/0 | inventory, dispositions, duplication map, baselines | — | — |
| M2 | Merqi capability design | 14/1 | unproven, 0/0/0 | architecture contract, typed artefacts, validation | — | — |
| W1 | Web presence | 14/6 | unproven, 0/0/0 | page spec, review gate, publication seam, inventory | HLD (proposed) | #2457 ready |
| WEBSITE-PROSPECTS | Website prospects | 14/0 | unproven, 0/0/0 | CRM prospect intake pipeline | — | — |
| ASSET | Asset-authoring register | 15/6 | unproven, 0/0/0 | governed, rendered, live-verified asset rows | — | #1289 ready |
| BLOG-PROGRAMME | Blog programme | 15/0 | planned, 0/0/0 | article production seam and publish path | — | rollup #1940 |
| C1 | CMMI-5 loop | 15/2 | planned, 0/0/0 | baseline, causal analysis, change, adoption | — | #2458 ready |
| C2 | Data governance and management | 15/5 | unproven, 0/0/0 | catalogue, governance, lineage, master data | — | #2781, #2783, #2784 ready; #2782 blocked on #2781 |
| CONTENT | Content production | 15/0 | unproven, 0/0/0 | reviewed, evidence-backed content package through one governed path | — | — |
| M3 | Sales capability | 15/2 | unproven, 0/0/0 | lead typed card; governed sales procedures | — | #2453 ready |
| M4 | Marketing capability | 15/2 | planned, 0/0/0 | discovery, campaigns, scored handover | — | #2454 ready |
| M5A | Content creation | 15/2 | planned, 0/0/0 | text/still/audio production, budget gate | — | #2416, #2433, #2434, #2437, #2438 ready; #2117, #2118, #2442, #2445 claimed; #2417 blocked |
| M5B | Content analysis | 15/2 | planned, 0/0/0 | QC, performance, research | — | #2435, #2436 ready; #2119, #2121 blocked |
| M5C | Website review/redesign | 15/2 | planned, 0/0/0 | review report and redesign documents | — | #2409 claimed; #2120 blocked |
| M5T | Content tool estate | 15/1 | unproven, 15/0/2 | tool catalogue, tenant endpoint registry | PSA + HLD + capability | #2441 ready |
| M5V | Video editing studio | 15/1 | unproven, 21/1/0 | multi-track NLE on the media executor | — | #2418 ready |
| M6 | Growth and Twenty | 15/3 | unproven, 0/0/0 | reopen-or-retire decision on measured evidence | — | #2455 ready |
| M8 | Strategy capability | 15/3 | unproven, 5/0/4 | strategy and brand set: positioning, ICP, personas, claims, messaging, identity | — | #3337, #3341 ready |
| M7 | w2v retirement | 16/3 | unproven, 0/0/0 | parity-checked retirement, signed drop register | — | #2456 ready |

## 5. What this document does not claim

1. **The declared tranche is the seed's, not the graph's.** `seed/programme.json` `meta.tranche` is
   used for membership. The coverage record's `tranche` is `scripts/build-coverage.py`'s longest
   dependency path, and it differs for **23 rows**: A1 (13/4), ASSET (15/6), BLOG-PROGRAMME (15/0),
   C1 (15/2), C2 (15/5), CODING-DRILL (14/0), CONTENT (15/0), M0 (14/0), M1 (14/1), M2 (14/1),
   M3 (15/2), M4 (15/2), M5A (15/2), M5B (15/2), M5C (15/2), M5T (15/1), M5V (15/1), M6 (15/3),
   M7 (16/3), M8 (15/3), T20 (10/5), W1 (14/6), WEBSITE-PROSPECTS (14/0). The cause is a
   seed `depends_on` set that does not chain the merqi increment to its tranche predecessors (M0 has
   no dependency; the M5* rows depend only on M0/M1/M2; T20's latest dependency is tranche-4 T19).
   The declared tranche is the review's; the computed level is the earliest the dependencies allow.
2. **The plateau is not a seed field.** `seed/programme-definition.json` records `adm_phase` and
   `programme_stage`, not a plateau; `docs/plans/T9-architecture-capability.md` §4.1 assigns the
   plateau from the tenant's `adm_profile`. This document reports only plateaus a plan declares and
   writes `—` elsewhere. It does not infer HLD or SD from `adm_phase`.
3. **Exit text and project set disagree in four places.** (a) Tranche 0's exit text lists seven
   projects and omits GEMBA-WALK (seed tranche 0). (b) Tranche 13's exit text lists only T12 and
   omits A1 (seed tranche 13). (c) Tranche 14's exit text names M0, M1, M2 and W1 and omits
   CODING-DRILL and WEBSITE-PROSPECTS (seed tranche 14). (d) Tranche 15's exit text names W1
   (seed tranche 14) and omits CONTENT (seed tranche 15); it names M5T, M5V and M8. The
   disagreements are reported, not resolved: changing a tranche set is a reviewed change to the
   seed and the definition.
4. **No live probe was run.** Current state is `docs/design/data/coverage.json` as committed; the
   last written deployment measurement is `docs/SPEC_V2.md` §1.1 (2026-11-10). "Measured now" means
   the committed record, not a live service.
5. **Entry state is not a historical snapshot.** The coverage record is current; entry paragraphs
   read today's measurement of the preceding tranches' rows. They do not claim the historical state
   at the earlier review date.
6. **Not delivery status and not a plan.** Tranche state is
   `seed/programme-definition.json` `tranches[].state`; project status is
   `docs/design/data/coverage.json` and the seed. This document neither upgrades a status nor sets
   one.
7. **Ten rows are `built`/`PROVEN` (S05, S06, S06c, S15, S18, S19, S21, T17, T19F, T3).** S08
   and S10 are `unproven`; every other `built`/`closed` seed status is `unproven` in the coverage
   record by its proof rule (`current-state.md` §1, §6.5); the document repeats that and does not
   treat a closed unit as a proof.
8. **No invented names.** Every project key is a `seed/programme.json` row; every target element is
   named in `docs/SPEC_V2.md` §10.3/§10.4/§11.8/§12, `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`,
   or the project's resolving plan. No private slug, host or email is cited.
