---
document: architecture/plateau-plan
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0, T10
rationale: the programme, tranche and project plateaus the ADM baseline defines, each with the architecture description it fixes, the projects that deliver it and its exit evidence, derived from the as-is and target models and the per-tranche state analysis so every tranche review and every delivery design gate reads one baseline.
---

# Plateau plan — programme, tranche and project plateaus

This is the plateau schedule for the programme. It reads three records and adds none:

- the as-is architecture, [`current-state.md`](current-state.md) §2–§6;
- the target and its transition, [`future-state.md`](future-state.md) §2–§7;
- the per-tranche entry and exit states, [`state-by-tranche.md`](state-by-tranche.md) §2–§4,
  derived from `seed/programme.json` (75 project rows) and `seed/programme-definition.json`
  (tranches 0–16).

It is a **plan of plateaus**, not a delivery status, not a full ADM run and not a live
measurement. Status is the coverage record (`docs/design/data/coverage.json`) and the programme
seed, per `docs/SPEC_V2.md` §0.2 and §0.7.

## 1. The plateau concept used here

### 1.1 Definition

A **plateau** is a stable, baselined architecture description at a point in time. A **transition**
moves the estate from one plateau to the next. A plateau is defined by three things, and by nothing
else:

1. **the views and artefacts it fixes** — which business, application, data and technology views,
   and which typed artefacts, are approved and baselined;
2. **the projects that deliver it** — a seed project key is a work package (ArchiMate
   `work_package`), never a capability (`future-state.md` §7.1);
3. **its exit evidence** — the seed tranche exit, the project acceptance, or the as-is
   measurement, whichever the level requires.

A plateau is **not** a project status, a maturity score, a release or a `development_projects` row.
It is the architecture description the next tranche is assessed against.

### 1.2 The three levels

| Level | Key format | What it covers | Delivered by | Exit evidence |
|---|---|---|---|---|
| **Programme** | `P-programme-2026` (as-is), `P-programme-D1-spine`…`D5-product`, `P-programme-TARGET` | the four domain views (business, application, data, technology) across a group of tranches, plus the Implementation & Migration mapping | every seed project in the group's tranches | every tranche in the group records its seed exit; the coverage record is regenerated (G-04) |
| **Tranche** | `P-tranche-00` … `P-tranche-16` | the architecture description at a tranche's exit, read from `state-by-tranche.md` §3 | the seed projects whose `meta.tranche` is that tranche | the seed's tranche exit text plus the declared artefact set of its projects |
| **Project** | `P-<KEY>-PSA`, `P-<KEY>-HLD`, `P-<KEY>-SD` | the typed artefacts one project's own plan requires at a plateau | one seed project key | the project's own acceptance (`docs/SPEC_V2.md` §12 or its resolving plan) |

A plateau key is unique, and once baselined it is immutable: a change is a new version, as an
approved `architecture_artifact` is immutable and a change supersedes it (`docs/plans/T9-architecture-capability.md` §4.1).

### 1.3 What a plateau fixes

A plateau fixes the views it names and the artefacts it approves. It does **not** fix:

- the delivery status of a project (that is the coverage record and the seed);
- a second store, a second procedure engine or a new action family (`docs/SPEC_V2.md` §3, AP-11/AP-09);
- anything a later plateau owns (the ownership rule is validation rule **V3**, §5.1).

### 1.4 The three artefact plateaus (PSA, HLD, SD)

The artefact standard names three plateaus. Their content is fixed by `docs/SPEC_V2.md` §8.1 and
their mechanics by `docs/plans/T9-architecture-capability.md` §4.1: every artefact is a
**catalog**, **matrix** or **diagram** row (`architecture_artifact`) with the common metadata
(title, status, version, author and date, reviewer and review date, related project, purpose,
stakeholders, scope, published document or contract), a `phase_code` (Preliminary, A–H) and a
`plateau` (`psa | hld | sd`); entries are `architecture_artifact_entry` rows; links are
`derivation | realization | reuse | dependency`.

| Set code | Plateau | Artefacts the set fixes (`docs/SPEC_V2.md` §8.1) |
|---|---|---|
| **PSA-set** | Project Start Architecture | drivers/goals/objectives, principles, stakeholders, requirements, actors/roles, application portfolio, solution concept, benefits |
| **HLD-set** | High-Level Design | business service/function, data entity/component, business interaction, application organisation/data, business footprint, functional decomposition, conceptual data, technology standards |
| **SD-set** | Solution Design | process flows, logical data, interfaces, application communication/migration, technology portfolio, platform decomposition, processing, project context |

The tenant's `adm_profile` decides which plateau a phase requires, and the phase gate refuses
until every mandatory artefact for that phase and plateau is approved and the phase contract is
live (`docs/plans/T9-architecture-capability.md` §4.2–§4.3). A project's own plan, not its
`adm_phase` value, says which plateau it reaches.

### 1.5 How a project's plateau is read

The seed declares **no plateau**: `seed/programme-definition.json` `projects` records
`adm_phase` and `programme_stage` only. `state-by-tranche.md` §1 rule 2 therefore reports a
plateau only where the project's own plan declares one in its frontmatter (a `plateau:` line) or
its ADM phase/plateau line; every other cell is `—` and means "the seed and the plan declare none".
No plateau is inferred from `adm_phase` (55 of 75 seed rows carry `adm_phase: G`) or from
`programme_stage`.

Six projects declare a plateau in the PSA/HLD/SD vocabulary; they are the only project plateaus in
this plan:

| Project | Declared plateau | Resolving declaration |
|---|---|---|
| GEMBA-WALK | PSA + HLD (`P-GEMBA-WALK-PSA`, `P-GEMBA-WALK-HLD`) | `docs/plans/inception/GEMBA-WALK/02-architecture-design.md` (`plateau: PSA + HLD`); set split across `06-statement-of-architecture-work.md` (PSA) and `07-governance-and-evidence.md` (HLD) |
| T19 | PSA + HLD (`P-T19-PSA`, `P-T19-HLD`) | `docs/plans/T19/architecture-design.md` (`plateau: PSA + HLD`) |
| T19F | PSA + HLD (`P-T19F-PSA`, `P-T19F-HLD`) | `docs/plans/T19F/architecture-design.md` (`plateau: PSA + HLD`) |
| T20 | PSA + HLD (`P-T20-PSA`, `P-T20-HLD`) (+ capability) | `docs/plans/T20/artifact-register.md` (`plateau: PSA + HLD + capability`) |
| M5T | PSA + HLD (`P-M5T-PSA`, `P-M5T-HLD`) (+ capability) | `docs/plans/merqi/M5T/statement-of-architecture-work.md` (PSA), `architecture-analysis.md` and `delivery-contract.md` (HLD + capability) |
| W1 | HLD (proposed) (`P-W1-HLD`) | `docs/plans/web-presence.md` line 20 ("Preliminary and HLD (proposed)") |

The other 69 projects are `—` under this rule (§4).

## 2. Programme plateaus

Seven programme plateaus: the as-is baseline, five delivery plateaus after grouped tranches, and
the target at tranche 16. The **grouping is this plan's reading of the seed's tranche order**; the
seed itself names no programme plateau. The Board ratifies or re-cuts the grouping (§6, Q2).

| Key | Tranches | Projects | Views fixed | Definition of done | Gap to the next plateau |
|---|---|---|---|---|---|
| `P-programme-2026` | none (as-is) | none — the baseline reads every seed row | business, application, data, technology as measured (`current-state.md` §2–§5) | the as-is description resolves and the coverage record is committed (82 rows) | the tranche-0 outputs are not yet baselined |
| `P-programme-D1-spine` | 0–3 | 16 | organisation spine, plan spine, decision ledger, action registry, tool platform, PM job | seed exits T0–T3; coverage regenerated (G-04) | governance, forums, cadence, operations, UI and the agent interface are absent |
| `P-programme-D2-governance` | 4–6 | 20 | ADM/artefacts, forums, cadence, board/card, requirements, documents, operations incl. `ops.host_*`, agent direct interface, procedures | seed exits T4–T6; coverage regenerated | knowledge/memory, MCP tasks, connectors, process engine, instruments |
| `P-programme-D3-knowledge` | 7–9 | 9 | knowledge and memory, MCP tasks, connectors, one procedure engine, eval/benchmark/hillclimb, compiled prompt | seed exits T7–T9; coverage regenerated; G-05 one-run-path evidence (T0 gate) | RACI, UI build-out, self-development, tool authoring/BYO, the one loop |
| `P-programme-D4-loop` | 10–13 | 9 | accountability/RACI, kata, development project, organisational memory, tool authoring/BYO, one-organisation loop, agent layer record | seed exits T10–T13; T12 acceptance (G-03) with one baselined and measured benefit; coverage regenerated | marketing, sales, content, web, maturity and the product services |
| `P-programme-D5-product` | 14–15 | 20 | merqi definition/audit/design, web presence, sales/marketing services, content production/analysis/redesign, content tool estate and video, CMMI-5 loop, blog and asset registers | seed exits T14–T15; coverage regenerated; licences/metering (TS-09) gate paid calls | the w2v estate is still running |
| `P-programme-TARGET` | 16 | 1 | retirement with parity evidence; the four product applications untouched (D4) | seed exit T16: parity per service, signed drop register, live probes pass | none |

### 2.1 Programme plateau detail

**`P-programme-2026` — as-is.**
Views: business — 3 industries, 14 departments, 61 jobs (21 active), 17 business services
(BS-10/BS-11 have served action families; M3/M4 measure 0/0/0) (`current-state.md` §2);
application — 10 apps, 25 crates, 1420 actions across 221 family prefixes, two executor kinds
(§3); data — the aggregate groups and 286 migration files, 370 tables in 13 bounded contexts, 151
table sightings (32 projects) / 444 action declarations (34 projects) / 57 module sightings (34
projects), 37 zero-measured rows (§4); technology — one binary on `:8930`, PostgreSQL 19, Redis, MinIO,
TS-01…TS-09 (§5); gaps G-01…G-13 (§6). Projects: none — this is the baseline every seed row is read against. DoD: the as-is claims
resolve and the coverage record is committed. Gap: the tranche-0 outputs are not baselined as a
plateau.

**`P-programme-D1-spine` — after tranches 0–3.**
Views: business — the organisation spine (T0), plan spine (T1), metrics/metering (T11) and the
decision ladder (T2) (`future-state.md` §7.2); application — the skeleton (S02), domain/schema
(S03), action registry (S04), PM job (T3) and tool platform (T13); data — organisation spine, plan
spine, decision ledger and tool-estate rows (§10.3); technology — unchanged, broker in-process.
Projects: DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2, T0, S02, T1, T11, S03, T2,
S04, T13, T3. DoD: the seed exits for T0–T3 record continue/pause/stop with published evidence, and
the coverage record is regenerated (G-04). Gap: no governance, forums, cadence, operations, UI or
agent interface.

**`P-programme-D2-governance` — after tranches 4–6.**
Views: business — ADM (T9), decision forums (T19/T19F), SAFe/MSP cadence (T10), operations (T7),
tenant asset authoring (T17); application — board (S05), control plane (S06), requirements (S07),
governance/modelling (S08), documents (S09), agent direct interface (S06b), copilot/AG-UI (S10),
procedures (S11), coach (T4), toolkits (T14), ingestion (T16), real UI (T18); data —
`architecture_*`, `meeting_*`, `document`, board/card/run/approval; technology — the ops toolkit
including `ops.host_*` through the broker, no new port. Projects: T4's 10 + T5's 5 + T6's 5.
DoD: T4–T6 exits; coverage regenerated. Gap: knowledge/memory, MCP tasks, connectors, the retained
tool-sequence engine and the instruments.

**`P-programme-D3-knowledge` — after tranches 7–9.**
Views: business — knowledge/memory (S15), process engine (S13), kata (S18), eval builder (S19),
hillclimb (S20), message construction (S21); application — MCP tasks (S06c), connectors (S06d),
the one procedure engine, `inference_call`; data — `procedure`/`procedure_step`, `inference_call`,
`eval*`/`benchmark*`; technology — TS-04/TS-06 edges, one run path (G-05). Projects: S06c, S15,
S16, S06d, S13, S19, S18, S20, S21. DoD: T7–T9 exits; coverage regenerated; the T0 one-run-path
gate holds. Gap: RACI, UI build-out, self-development, tool authoring/BYO and the one loop.

**`P-programme-D4-loop` — after tranches 10–13.**
Views: business — RACI and chain of command (T20), kata (T5), development project (T6),
organisational memory (T8), tool authoring/BYO (T15), the one-organisation loop (T12), the agent
layer record (A1); application — positions/authority, `tool_authoring.*`, the agent layer wiring;
data — `position`/`position_authority`/`position_delegation`/`raci_assignment`, `message_thread`,
`lesson`; technology — unchanged, dev/ops through the broker. Projects: S12, T5, T20, S14, T6, T8,
T15, A1, T12. DoD: T10–T13 exits; T12's audited loop within budget and one baselined benefit
(G-03); coverage regenerated. Gap: marketing, sales, content, web, maturity, product services.

**`P-programme-D5-product` — after tranches 14–15.**
Views: business — merqi registration/audit/design (M0–M2), web presence (W1), sales (M3),
marketing (M4), content production/analysis/redesign (M5A–M5C), content tool estate (M5T), video
studio (M5V), growth/Twenty (M6), CMMI-5 loop (C1), data governance (C2), blog programme and asset register; application
— `produce.*`, `media.*`, `studio.*`, `analyse.*`, `webdesign.*`, `publish.*`,
`service_endpoint.*`, `campaign.*`, `lead.*`, `sales.*`; AS-31/AS-33 have served families while
the M3/M4 delivery projects measure 0/0/0, and the M3/M4 design gate still decides the typed-card
contract (`future-state.md` §3.4); data — tenant endpoints, produced assets,
`document` + one MinIO object, the tool catalogue; technology — licences/metering gate paid calls,
media path, external harness. Projects: CODING-DRILL, M0, M1, M2, W1, WEBSITE-PROSPECTS, ASSET,
BLOG-PROGRAMME, C1, C2, CONTENT, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M8. DoD: the T14 exit (M0's
set accepted, M1/M2 publish, W1's boundary defined) and the T15 exit (M3/M4/M5A–M5C/M5T/M5V/M8 BDD
acceptance; W1/C1/C2/BLOG-PROGRAMME/ASSET; M6 only on a measured case); coverage regenerated.
Gap: the w2v estate still runs.

**`P-programme-TARGET` — after tranche 16.**
Views: business — the four product applications untouched (D4); application — the remaining w2v
services retired; data — no new aggregate, retirement evidence only; technology — parity-checked
retirement and live probes. Projects: M7. DoD: the seed T16 exit — parity evidence per service, a
signed drop register and passing live probes (`state-by-tranche.md` §3.16). Gap: none.

## 3. Tranche plateaus

One plateau per tranche, 0–16. The **architecture at exit** column is `state-by-tranche.md` §2–§3,
which reads the seed's own exit text and the coverage record. The **exit criteria** are the seed's
tranche exit **plus the artefact set**: for every project in the tranche that declares a plateau,
the PSA/HLD rows of §1.4 must be approved and their links resolve (T9 §4.1); a project marked `—`
carries no artefact obligation. "No declared artefact" is not a waiver from the seed exit.

| Key | T / seed state | Architecture at exit | Projects that transition to it (seed `meta.tranche`) | Exit criteria (seed exit + artefact set) | Next plateau |
|---|---|---|---|---|---|
| `P-tranche-00` | 0 / closed | envelope, ownership matrix, plan-spine contract and one-executor rule exist; coverage instrument and seed agree; most rows code-present, proof-thin | DESIGN-PUBLISH, GEMBA-WALK, P0, PLATFORM, S00, S01, SPEC-V2, T0 | T0 exit: every tranche-0 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: GEMBA-WALK PSA-set + HLD-set | `P-tranche-01` |
| `P-tranche-01` | 1 / authorised | plan-spine rows (WBS, baseline, register, dependency, tranche, benefits) and first metrics; the portfolio view reads them | S02, T1, T11 | T1 exit: every tranche-1 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-02` |
| `P-tranche-02` | 2 / planned | decision ladder live: rule, laya and human decisions share one audit shape | S03, T2 | T2 exit: every tranche-2 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-03` |
| `P-tranche-03` | 3 / planned | tool platform (broker, effect classes, credential profiles, MinIO adapter) and the PM job exist | S04, T13, T3 | T3 exit: every tranche-3 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-04` |
| `P-tranche-04` | 4 / planned | ADM capability and typed artefacts, SAFe/MSP cadence, forums, estate toolkits and the real UI exist; `ops.host_*` still absent | S05, S07, S09, T4, T9, T10, T14, T16, T18, T19 | T4 exit: every tranche-4 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: T19 PSA-set + HLD-set | `P-tranche-05` |
| `P-tranche-05` | 5 / planned | operations complete, including the host mechanism; tenant asset authoring exists | S06, S08, S17, T7, T17 | T5 exit: every tranche-5 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-06` |
| `P-tranche-06` | 6 / planned | agent direct interface exists; forum governance is versioned | S06a, S06b, S10, S11, T19F | T6 exit: every tranche-6 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: T19F PSA-set + HLD-set | `P-tranche-07` |
| `P-tranche-07` | 7 / planned | MCP task surface and knowledge/memory are live | S06c, S15, S16 | T7 exit: every tranche-7 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-08` |
| `P-tranche-08` | 8 / planned | interaction connector, retained tool-sequence engine and output-grade instrument exist | S06d, S13, S19 | T8 exit: every tranche-8 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-09` |
| `P-tranche-09` | 9 / planned | eval, benchmark and hillclimb instruments exist | S18, S20, S21 | T9 exit: every tranche-9 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-10` |
| `P-tranche-10` | 10 / planned | second UI wave, kata and org charts/RACI exist; the accountable seat resolves through the chain of command | S12, T5, T20 | T10 exit: every tranche-10 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: T20 PSA-set + HLD-set (register adds capability) | `P-tranche-11` |
| `P-tranche-11` | 11 / planned | development project (self-development with rollback) and organisational memory exist | S14, T6, T8 | T11 exit: every tranche-11 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-12` |
| `P-tranche-12` | 12 / planned | tool authoring and BYO are governed | T15 | T12 exit: every tranche-12 project meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-13` |
| `P-tranche-13` | 13 / planned | one-organisation loop accepted: strategy → delivery → operations → lesson, audited and within budget | A1, T12 | T13 exit (as seeded): T12 meets its acceptance with published evidence; review records continue/pause/stop. Artefacts: none declared | `P-tranche-14` |
| `P-tranche-14` | 14 / planned | as-is audit, target design and the publication seam's boundary are defined | CODING-DRILL, M0, M1, M2, W1, WEBSITE-PROSPECTS | T14 exit: M0's definition set accepted; M1 and M2 publish; W1's boundary defined; review records continue/pause/stop. Artefacts: W1 HLD-set (proposed) | `P-tranche-15` |
| `P-tranche-15` | 15 / planned | Marketing and Sales run as typed-card service contracts; content is produced and analysed; licences and metering gate paid calls; the CMMI-5 loop is standing; the record's data is catalogued, governed, traceable and identity-resolved; web content publishes into the harness | ASSET, BLOG-PROGRAMME, C1, C2, CONTENT, M3, M4, M5A, M5B, M5C, M5T, M5V, M6, M8 | T15 exit: M3, M4, M5A, M5B, M5C, M5T, M5V and M8 meet their BDD acceptance with published evidence; W1, C1, BLOG-PROGRAMME, ASSET and C2 meet theirs; M6 reopens only on a measured case; review records continue/pause/stop. Artefacts: M5T PSA-set + HLD-set (SAW adds capability) | `P-tranche-16` |
| `P-tranche-16` | 16 / planned | the remaining w2v services retire with measured parity; the old applications are untouched (D4) | M7 | T16 exit: parity evidence per service, signed drop register, live probes pass, old applications untouched. Artefacts: none declared | none |

**Seed text and project set disagree in four places** (`state-by-tranche.md` §5 item 3). This plan
uses the seed's `meta.tranche` membership and quotes the seed exit text; it does not resolve a
disagreement:

- T0's exit names seven projects and omits GEMBA-WALK (seed tranche 0; this plateau includes it).
- T13's exit names only T12 and omits A1 (seed tranche 13; this plateau includes both).
- T14's exit names M0, M1, M2 and W1 and omits CODING-DRILL and WEBSITE-PROSPECTS (seed tranche 14).
- T15's exit names W1 (seed tranche 14) and omits CONTENT (seed tranche 15); it names M5T, M5V and
  M8.

## 4. Project plateaus

Every seed project is listed once, grouped by `meta.track`. **Declared plateau** is the PSA/HLD/SD
plateau the project's own plan requires it to reach; `—` means the seed declares no plateau and the
plan declares none in that vocabulary. **Artefact set** is the set of §1.4 the plateau fixes (T9
§4.1); `—` means no artefact obligation is declared. **Acceptance that moves it** is the source of
the project's acceptance — it is cited, never restated or invented. For every S-slice the
acceptance is the slice plan's own acceptance read at the tranche review; for every T-project it is
the `docs/SPEC_V2.md` §12 gate; for every other project it is the cited plan plus the seed tranche
exit (`seed/programme-definition.json`).

### 4.1 Track `v1` — the 26 slice projects

| Key | T | Declared plateau | Artefact set | Acceptance that moves it |
|---|---|---|---|---|
| S00 | 0 | — | — | `docs/plans/slices/S00-usage-inventory.md` |
| S01 | 0 | — | — | `docs/plans/slices/S01-ui-spike.md` |
| S02 | 1 | — | — | `docs/plans/slices/S02-skeleton.md` |
| S03 | 2 | — | — | `docs/plans/slices/S03-domain-schema.md` |
| S04 | 3 | — | — | `docs/plans/slices/S04-action-registry.md` |
| S05 | 4 | — | — | `docs/plans/slices/S05-board.md` |
| S06 | 5 | — | — | `docs/plans/slices/S06-control-plane.md` |
| S06a | 6 | — | — | none — archived (coverage `archived`, seed `status=archived`) |
| S06b | 6 | — | — | `docs/plans/slices/S06b-agent-direct-interface.md` |
| S06c | 7 | — | — | `docs/plans/slices/S06c-mcp-tasks.md` |
| S06d | 8 | — | — | `docs/plans/slices/S06d-connector-standard.md` |
| S07 | 4 | — | — | `docs/plans/slices/S07-requirements-search.md` |
| S08 | 5 | — | — | `docs/plans/slices/S08-governance-modelling.md` |
| S09 | 4 | — | — | `docs/plans/slices/S09-documents-integrations.md` |
| S10 | 6 | — | — | `docs/plans/slices/S10-copilot-ag-ui.md` |
| S11 | 6 | — | — | `docs/plans/slices/S11-procedures.md` |
| S12 | 10 | — | — | `docs/plans/slices/S12-ui-buildout.md` |
| S13 | 8 | — | — | `docs/plans/slices/S13-n8n-engine.md` |
| S14 | 11 | — | — | `docs/plans/slices/S14-cutover.md` |
| S15 | 7 | — | — | `docs/plans/slices/S15-capability-knowledge-memory.md` |
| S16 | 7 | — | — | `docs/plans/slices/S16-inference-audit.md` |
| S17 | 5 | — | — | `docs/plans/slices/S17-benchmark-harness.md` |
| S18 | 9 | — | — | `docs/plans/slices/S18-kata-improvement.md` |
| S19 | 8 | — | — | `docs/plans/slices/S19-eval-builder.md` |
| S20 | 9 | — | — | `docs/plans/slices/S20-eval-hillclimb.md` |
| S21 | 9 | — | — | `docs/plans/slices/S21-message-construction.md` |

### 4.2 Track `v2` — the 22 capability projects

| Key | T | Declared plateau | Artefact set | Acceptance that moves it |
|---|---|---|---|---|
| T0 | 0 | — | — | `docs/SPEC_V2.md` §12 T0 |
| T1 | 1 | — | — | `docs/SPEC_V2.md` §12 T1 |
| T2 | 2 | — | — | `docs/SPEC_V2.md` §12 T2 |
| T3 | 3 | — | — | `docs/SPEC_V2.md` §12 T3 |
| T4 | 4 | — | — | `docs/SPEC_V2.md` §12 T4 |
| T5 | 10 | — | — | `docs/SPEC_V2.md` §12 T5 |
| T6 | 11 | — | — | `docs/SPEC_V2.md` §12 T6 |
| T7 | 5 | — | — | `docs/SPEC_V2.md` §12 T7 |
| T8 | 11 | — | — | `docs/SPEC_V2.md` §12 T8 |
| T9 | 4 | — | — | `docs/SPEC_V2.md` §12 T9 |
| T10 | 4 | — | — | `docs/SPEC_V2.md` §12 T10 |
| T11 | 1 | — | — | `docs/SPEC_V2.md` §12 T11 |
| T12 | 13 | — | — | `docs/SPEC_V2.md` §12 T12 |
| T13 | 3 | — | — | `docs/SPEC_V2.md` §12 T13 |
| T14 | 4 | — | — | `docs/SPEC_V2.md` §12 T14 |
| T15 | 12 | — | — | `docs/SPEC_V2.md` §12 T15 |
| T16 | 4 | — | — | `docs/SPEC_V2.md` §12 T16 |
| T17 | 5 | — | — | `docs/SPEC_V2.md` §12 T17 |
| T18 | 4 | — | — | `docs/SPEC_V2.md` §12 T18 |
| T19 | 4 | **PSA + HLD** (`P-T19-PSA`, `P-T19-HLD`) | PSA-set + HLD-set | `docs/SPEC_V2.md` §12 T19; declaration `docs/plans/T19/architecture-design.md` |
| T19F | 6 | **PSA + HLD** (`P-T19F-PSA`, `P-T19F-HLD`) | PSA-set + HLD-set | `docs/SPEC_V2.md` §12 T19F; declaration `docs/plans/T19F/architecture-design.md` |
| T20 | 10 | **PSA + HLD** (`P-T20-PSA`, `P-T20-HLD`) | PSA-set + HLD-set | `docs/SPEC_V2.md` §12 T20; declaration `docs/plans/T20/artifact-register.md` |

### 4.3 Track `merqi` — the 13 projects

| Key | T | Declared plateau | Artefact set | Acceptance that moves it |
|---|---|---|---|---|
| M0 | 14 | — | — | `docs/plans/merqi/M0-programme-registration.md` |
| M1 | 14 | — | — | `docs/plans/merqi/M1/capability-inventory.md` |
| M2 | 14 | — | — | `docs/plans/merqi/M2/architecture-design.md` |
| M3 | 15 | — | — | `docs/plans/merqi/M0/briefs/M3-sales-capability.md` |
| M4 | 15 | — | — | `docs/plans/merqi/M0/briefs/M4-marketing-capability.md` |
| M5A | 15 | — | — | `docs/plans/merqi/M0/briefs/M5A-content-creation.md` |
| M5B | 15 | — | — | `docs/plans/merqi/M0/briefs/M5B-content-analysis.md` |
| M5C | 15 | — | — | `docs/plans/merqi/M0/briefs/M5C-website-review-redesign.md` |
| M5T | 15 | **PSA + HLD** (`P-M5T-PSA`, `P-M5T-HLD`) | PSA-set + HLD-set | `docs/plans/merqi/M5T/statement-of-architecture-work.md`, `architecture-analysis.md`, `delivery-contract.md` |
| M5V | 15 | — | — | `docs/plans/merqi/M0/briefs/M5V-video-editing-studio.md` |
| M6 | 15 | — | — | `docs/plans/merqi/M0/briefs/M6-growth-and-twenty.md` |
| M7 | 16 | — | — | `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md` |
| M8 | 15 | — | — | `docs/plans/merqi/M8/strategy-capability.md` |

### 4.4 Track `programme` — the 9 projects

| Key | T | Declared plateau | Artefact set | Acceptance that moves it |
|---|---|---|---|---|
| DESIGN-PUBLISH | 0 | — | — | `docs/design/STUDIO-SPEC.md` |
| GEMBA-WALK | 0 | **PSA + HLD** (`P-GEMBA-WALK-PSA`, `P-GEMBA-WALK-HLD`) | PSA-set + HLD-set | `docs/plans/GEMBA-WALK.md`; declaration `docs/plans/inception/GEMBA-WALK/02-architecture-design.md` |
| P0 | 0 | — | — | `docs/plans/P0-programme-definition.md` |
| PLATFORM | 0 | — | — | `.github/workflows/ci-public.yml` (seed `standing`; no open unit by label) |
| SPEC-V2 | 0 | — | — | `docs/SPEC_V2.md` |
| BLOG-PROGRAMME | 15 | — | — | `docs/plans/blog/00-INDEX.md` |
| ASSET | 15 | — | — | `docs/plans/asset-authoring-synthesis.md` |
| CODING-DRILL | 14 | — | — | `docs/decisions/0035-coding-drill-decision-record.md` |
| WEBSITE-PROSPECTS | 14 | — | — | `docs/decisions/0039-website-prospects-decision-record.md` |

### 4.5 Tracks `agent`, `maturity`, `web` and `content` — the 5 projects

| Key | Track | T | Declared plateau | Artefact set | Acceptance that moves it |
|---|---|---|---|---|---|
| A1 | agent | 13 | — | — | `docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md` |
| C1 | maturity | 15 | — | — | `docs/plans/maturity/C1-measurement-and-improvement.md` |
| C2 | maturity | 15 | — | — | `docs/plans/maturity/C2-data-governance-and-management.md` |
| W1 | web | 14 | **HLD (proposed)** (`P-W1-HLD`) | HLD-set | `docs/SPEC_V2.md` §12 W1; declaration `docs/plans/web-presence.md` |
| CONTENT | content | 15 | — | — | `docs/plans/content-production.md` |

## 5. Validation

### 5.1 The rules a plateau must satisfy

| ID | Rule | Source |
|---|---|---|
| **V1** | Every artefact a plateau claims resolves: a path that exists at the cited ref, or a typed `architecture_artifact` row; a build output is not a source | T9 §4.1; `scripts/ci/tests/architecture_sources.sh` |
| **V2** | Every project names **at most one current plateau**: the highest declared in the chain PSA → HLD → SD; a project may carry a chain but only the highest is current; `—` means none declared | T9 §4.1; `state-by-tranche.md` §1 rule 2 |
| **V3** | A plateau cannot claim an artefact a later plateau owns: PSA owns drivers/principles/stakeholders/requirements/actors/application portfolio/solution concept/benefits; HLD owns the business/data/application/technology high-level views; SD owns process flows/logical data/interfaces/communication/migration/technology portfolio/platform decomposition/processing/project context. A higher plateau reuses a lower artefact by link; it never re-owns it | `docs/SPEC_V2.md` §8.1; T9 §4.1 |
| **V4** | Monotonicity: a tranche plateau contains every artefact fixed by the prior tranche plateau; a project plateau retires only by an archived/superseded record, never silently | seed `meta.tranche`; T9 §4.1 |
| **V5** | A programme plateau is baselined only when every tranche in its group records a seed review outcome (continue/pause/stop) and the coverage record is regenerated | seed `tranches[].state`; G-04 (`future-state.md` §6) |
| **V6** | No plateau is inferred from `adm_phase` or `programme_stage` | `state-by-tranche.md` §1; `docs/SPEC_V2.md` §8.1 |
| **V7** | A plateau key is unique and immutable once baselined; a change is a new version | T9 §4.1 (approved artefact immutable, supersession) |
| **V8** | Every plateau names exit evidence: a seed tranche exit, a project acceptance, or the as-is measurement | `seed/programme-definition.json`; `current-state.md` |
| **V9** | A plateau is an architecture description, never a delivery-status claim; a delivery status is the coverage record and the seed | `docs/SPEC_V2.md` §0.2, §0.7 |

### 5.2 The gaps the model reveals

1. **69 of 75 projects have no declared plateau.** Six declare one: GEMBA-WALK, T19, T19F, T20,
   M5T and W1. By track: `v1` 0 of 26, `v2` 3 of 22, `merqi` 1 of 13, `programme` 1 of 9,
   `agent` 0 of 1, `maturity` 0 of 2, `content` 0 of 1, `web` 1 of 1. The seed declares none for
   any row. A delivery project therefore reaches a design gate without a recorded plateau
   obligation unless its own plan adds one.
2. **No project declares SD.** The deepest declared plateau is HLD; T20 and M5T add a
   `capability` word outside the PSA/HLD/SD vocabulary. The SD-set of §1.4 is owned by no project
   and appears in no exit criterion.
3. **No programme or tranche plateau has a typed artefact row.** All seven programme and seventeen
   tranche plateaus are documents only; no `architecture_artifact` row with a programme/tranche
   key exists. T9's repository, its links and its reuse search cannot yet answer across them.
4. **Exit evidence is prospective for tranches 2–16.** The seed records T0 `closed` (with a
   review date) and T1 `authorised`; T2–T16 are `planned` with `review_at: null`. Only tranche 0
   has a recorded review outcome.
5. **Four seed exit/project-set disagreements** (§3): T0 omits GEMBA-WALK, T13 omits A1, T14
   omits CODING-DRILL and WEBSITE-PROSPECTS, and T15 names W1 and omits CONTENT. The plateau
   membership follows the seed; the exit text does not.
6. **The computed tranche disagrees for 23 rows** (A1, ASSET, BLOG-PROGRAMME, C1, C2,
   CODING-DRILL, CONTENT, M0–M2, M3–M5V, M6, M7, M8, T20, W1, WEBSITE-PROSPECTS), because the
   seed `depends_on` graph does not chain the merqi increment and T20 to their declared tranches
   (`state-by-tranche.md` §5 item 1). The plateau membership uses the declared tranche, not the
   computed level.
7. **A paused definition gates tranche 15.** M2 is `paused` while measured `unproven`, and M3,
   M4, M5A–M5C and W1 depend on it (`future-state.md` §7.3 item 1). M6 is `paused` and may retire
   without a build. `P-tranche-15` has no exit path while M2 stays paused.
8. **A second vocabulary is already in the tree.** Project documents use `plateau: definition`
   (briefs, inception analyses, WBS/baseline) and `plateau: capability` (closure reviews,
   evidence) beside PSA/HLD/SD. `programme_stage` in the seed uses `definition`, `delivery` and
   `capability` too. The two vocabularies are not reconciled.
9. **Proof is programme-wide thin (G-13).** Sixteen rows are `built` (S05, S06, S06c, S15,
   S18, S19, S21, T13, T14, T15, T16, T17, T19F, T3, T6, T7) and 19 are `PROVEN`; 39 are `UNPROVEN`
   and 24 `NONE`. Of 82 rows 50 are `unproven`, 14 `planned`, 1 `standing` and 1 `archived`. No plateau's exit evidence can be a live proof
   today; the best available evidence is a seed review record and the coverage record.
10. **`adm_phase` cannot distinguish plateaus.** 55 of 75 seed rows carry `adm_phase: G`; 11
    carry `A`, six `Preliminary`, three `None`. A plateau derived from `adm_phase` would collapse
    most of the programme into one cell.

## 6. Decisions and open questions

These are the Board's or the owner's to settle; no session decides them.

- **Q1 — Plateau vocabulary for the non-Togaf tracks.** Do `merqi`, `web`, `maturity`, `agent`
   and `content`
   get their own plateau vocabulary (the `definition`/`capability` words already in their plans),
   or is every track required to declare PSA/HLD/SD only? This plan uses PSA/HLD/SD and records
   the extra words only where a declaration names them.
- **Q2 — Programme plateau grouping.** Ratify the five delivery plateaus (D1 spine, D2
  governance, D3 knowledge, D4 loop, D5 product) or re-cut them at different tranche boundaries.
- **Q3 — When a tranche plateau is baselined.** At the seed review outcome (`continue`), or only
  after the coverage record is regenerated and the declared artefacts are approved?
- **Q4 — Archived projects.** Does S06a, the archived signed MCP channel, hold a plateau record
  (as an archived/superseded row) or is it excluded from `P-tranche-06`?
- **Q5 — SD ownership.** Must any project reach SD, and if so which one owns the SD-set? No project
  declares it today.
- **Q6 — `capability` and `definition` as plateaus or stages.** Are the words already in project
  frontmatter (`plateau: definition`, `plateau: capability`) plateaus or `programme_stage` values
  that the frontmatter mislabels?
- **Q7 — W1's wording.** Is "Preliminary and HLD (proposed)" in `docs/plans/web-presence.md` to be
  recorded as PSA + HLD (Preliminary read as the phase), or does W1 reach HLD only?
- **Q8 — Ownership of the programme and tranche rows.** Who authors and approves the 24 typed
  plateau rows in `architecture_artifact` (7 programme + 17 tranche), and under which contract?
- **Q9 — The four seed disagreements.** Are they resolved by a reviewed change to
  `seed/programme-definition.json` and the seed, or left reported as they are?
- **Q10 — The computed tranche.** Is `scripts/build-coverage.py`'s longest-path tranche to be
  reconciled with the declared tranche, or kept as a separate reported number?

**Status 2026-12-25 (session 31).** Q5 stays open — no project reaches SD in this pack. Q8 stays
open — the author is the architecture role per this plan and the approval is a live Board act.
The plateau row content for the 7 programme and 17 tranche plateaus was authored 2026-12-25 in
`docs/evidence/architecture-buildout/live-acts-prepared-2026-12-23/ADM-F-GAP-03-plateau-rows-create.json`
(prepared, live-pending; no live row, project id, type or approval claimed).

## 7. What this plan does not claim

1. **No full ADM run.** This is not an `architecture` project executing Preliminary and A–H; it
   is the plateau schedule read from existing records. The ADM run is T9's capability and each
   delivery project's own unit (`docs/SPEC_V2.md` §8.1, `docs/plans/T9-architecture-capability.md`).
2. **No live rows.** No `architecture_artifact`, `architecture_artifact_entry` or
   `architecture_artifact_link` row is created, and no `models.*` row is claimed. Every plateau
   here is a document until a delivery project's ADM unit authors the typed rows.
3. **No status change.** No project is marked delivered, baselined or proven. Status is
   `docs/design/data/coverage.json` and `seed/programme.json` (§0.2, §0.7); this plan repeats
   them.
4. **No live probe.** No service, run or probe was made. The last written deployment measurement
   is `docs/SPEC_V2.md` §1.1 (2026-11-10); the live state is `to measure`.
5. **No invented artefact or acceptance.** Every artefact set is `docs/SPEC_V2.md` §8.1; every
   acceptance is `docs/SPEC_V2.md` §12 or a cited project plan; every project key is a
   `seed/programme.json` row. `—` is written where no plateau is declared.
6. **No resolved disagreements.** The four seed exit/set disagreements and the 23
   declared/computed tranche differences are reported, not resolved; changing either is a reviewed
   seed change.
7. **No programme or tranche plateau is reached.** Only tranche 0 is `closed`; the delivery
   plateaus are prospective and their definitions of done are conditions, not results.

The roadmap diagram is
[`plateau-roadmap.mmd`](../../design/architecture/diagrams/plateau-roadmap.mmd).
