---
document: evidence/architecture-preliminary/maturity-reassessment-2026-12-22
version: 1
status: prepared
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: evidence
related_project: T9
rationale: prepared, Board-pending proposed re-assessment of the nine-dimension architecture maturity against the recorded 2026-11-19 baseline (architecture-maturity-model.md §3; docs/evidence/t9-live/architecture-reads-20261210T194140Z.json maturity_list); every proposed score is read from repository evidence only; no owner/Board row, no architecture_maturity row, no adoption, no live call and no approval is claimed; recording is live-pending via architecture.maturity_assess; the assessor proposes and never signs.
---

# Architecture maturity re-assessment — prepared proposal (2026-12-22, Board-pending)

**Status: PREPARED PROPOSAL — BOARD-PENDING.** This is a prepared evidence pack for a proposed
re-assessment of the conveyor programme's own enterprise architecture capability against the
adopted nine-dimension maturity model ([`../../plans/architecture/preliminary/architecture-maturity-model.md`](../../plans/architecture/preliminary/architecture-maturity-model.md)
§1–§4). **No owner/Board row, no `architecture_maturity` row, no adoption and no live call are
claimed here.** The recorded baseline of 2026-11-19 remains the adopted recorded assessment
(`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` `maturity_list`); this file
proposes a dated re-assessment from committed repository evidence only and does not replace it.
**Recording is live-pending via `architecture.maturity_assess`; the assessor proposes and never
signs** — the Board decides whether the proposed scores are adopted and recorded.

**Update note (2026-12-23).** Migration `0278_architecture_standard_diagram_types.sql` added 17
standard `artifact_type` rows (2 UML diagram types, 13 ArchiMate 3.2 viewpoint diagrams and 2
Preliminary catalogs, all `chart_extent` NULL), moving the seeded standard from 47 to 64 rows.
On the same date `ADM-C-GAP-06` was closed locally by the organisation-context conceptual
description in `docs/design/architecture/data-architecture.md` §3.11 (a documentation change, no
live act), so the 53-row ADM gap register now reads 33 closed / 20 live-pending; the static
harness `scripts/ci/tests/arch_maturity_reassessment.sh` MATR.1 checks both facts.

| Field | Value |
|---|---|
| Proposed assessment date | 2026-12-22 (prepared proposal; not recorded) |
| Recorded baseline | 2026-11-19, stage `under development (baseline 2026-11-19)`, nine dimensions (model §3; receipt `maturity_list`) |
| Model and scale | `docs/plans/architecture/preliminary/architecture-maturity-model.md` §1 (nine keys), §2 (0–5), §3 (baseline), §4 (milestones) |
| Dimension vocabulary | `crates/domain/src/architecture.rs` `MATURITY_DIMENSIONS` (`:45-55`); `migrations/0054_architecture.sql:314-318` |
| Recording action (not executed) | `architecture.maturity_assess` (`crates/actions/src/architecture.rs:3479-3563`) — **live-pending**; no invocation ran for this file |
| Assessor | programme-architect as assessor (proposes only; never writes `owner`, `approved_by`, an approval row or an adopted score) |
| Reviewer / decision | Architecture Board (`governance-baseline.md` §1) — **Board-pending** |
| Evidence rule | committed repository paths, sections and static harnesses only; no live probe, no network, no database, no clock, no cargo compile |

## 1. Proposed re-assessment — nine dimensions (baseline → proposed)

The table is the side-by-side comparison. The baseline column is the recorded 2026-11-19 baseline
(identical in both groups of the receipt `maturity_list`, see §2); the proposed column is this
prepared, Board-pending proposal. Every proposed score is an integer 0–5 on the adopted scale
(model §2: 0 None, 1 Initial, 2 Under development, 3 Defined, 4 Managed, 5 Measured).

| Dimension key | Dimension (TOGAF) | Recorded baseline (2026-11-19) | Proposed (2026-12-22) | One-line basis |
|---|---|---:|---:|---|
| `architecture_process` | Architecture process | 3 | 3 | Adopted model, 20 drafted procedures and six bound specialised roles; procedures unpublished and no adherence measurement, so Defined holds. |
| `architecture_development` | Architecture development | 2 | 3 | ArchiMate 3.2 profile completed (61 kinds, registry matrix), 124 legal model files and authored ADM A/C/D/E/F/G/H and Preliminary content; drafts/offline only, so Defined not Managed. |
| `business_linkage` | Business linkage | 2 | 3 | Strategy model explicitly links goals, COA realization edges, stakeholder/constraint influence and capabilities; business adoption is not live-proven. |
| `senior_management` | Senior-management involvement | 3 | 3 | Owner decisions on 2026-12-19 and 2026-12-22 plus the live Board and tranche 17; no new involvement measurement, so 3 holds. |
| `operating_unit_participation` | Operating-unit participation | 1 | 2 | Responsibilities assigned across six bound architecture roles and two capability packs; procedures unpublished and live re-seed pending (Stage 1 = 2). |
| `architecture_communication` | Architecture communication | 2 | 3 | Artefact standard, 64 seeded types and the repository are built with 941 live artefacts recorded; new-artefact publication is live-pending. |
| `it_security` | IT security | 3 | 3 | No new IT-security role or assessment evidence in the buildout; baseline 3 carried forward, not re-measured live. |
| `architecture_governance` | Architecture governance | 2 | 3 | Governance baseline, live Board, four contract kinds and 175 reviews; 100/153 contracts unreviewed and waiver/Design Board live-pending. |
| `investment_strategy` | IT investment and acquisition strategy | 2 | 2 | Delivery compliance gate and plateau/RCDA artefacts exist, but 100/153 contracts unreviewed, benefits live-pending and no investment strategy evidence. |

The proposed scores move five dimensions (four 2 → 3, one 1 → 2) and hold four at the recorded
baseline. No dimension is proposed above 3 (Defined): no dimension has the periodic measurement
evidence a 4 (Managed) or 5 (Measured) score requires.

## 2. Side-by-side with the recorded 2026-11-19 baseline receipt

The recorded baseline is the one dated assessment in the live receipt
`docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`actions` →
`architecture.maturity_list` → `output.items`), assessed 2026-11-19, stage
`under development (baseline 2026-11-19)`. The receipt carries **two `assessment_id`s with
identical nine-dimension rows** — `01a1f2ca-fdf6-7698-b685-e1e94dd454be` and
`01a1f2c2-3e8c-730f-906d-cd2baf65722a` — recorded as **ART.16** in
`docs/evidence/t9-live/README.md`; both measure the same single baseline state:

| key | Recorded 2026-11-19 (receipt `maturity_list`) | Proposed 2026-12-22 |
|---|---:|---:|
| `architecture_process` | 3 | 3 |
| `architecture_development` | 2 | 3 |
| `business_linkage` | 2 | 3 |
| `senior_management` | 3 | 3 |
| `operating_unit_participation` | 1 | 2 |
| `architecture_communication` | 2 | 3 |
| `it_security` | 3 | 3 |
| `architecture_governance` | 2 | 3 |
| `investment_strategy` | 2 | 2 |

**The 2026-11-19 baseline is the adopted recorded one; this file is a proposal only.** The
baseline scores above are `architecture-maturity-model.md` §3's recorded baseline, not re-typed
from memory; the proposed column is this prepared proposal and is not adopted, not recorded and
not live-measured. The duplicate ART.16 group is still measured as present live: the removal path
`architecture.assessments_remove` exists in code with a behavioural test
(`crates/api/tests/architecture_capability.rs::a_duplicate_maturity_group_is_removed_against_its_identical_twin`),
and its live removal is pending deployment and the governed act — no removal is claimed here.

## 3. Per-dimension evidence

Each dimension cites the committed repository evidence supporting the proposed score, states what
the evidence proves and what stays prepared, draft or live-pending, and never claims a live
measurement this file did not perform. Static counts were measured at the committed tree at
`d89a876a4b` (branch `lane/architecture-buildout`, 2026-12-22; this evidence file was first
committed in `96641cac87` and the measured counts refreshed in `242554bef3`); recorded live-read
evidence is cited by its committed path, not as a probe run here.

### 3.1 `architecture_process` — proposed 3 (baseline 3)

- **Adopted method.** The nine-dimension model, 0–5 scale, baseline and Stage 1 / Stage 2
  definitions were adopted by the owner on 2026-12-19 (`architecture-maturity-model.md` §1–§4;
  `architecture-skills-framework.md` §1–§6).
- **Procedures authored.** 20 distinct procedure drafts exist: `PR-ARCH-01…PR-ARCH-14`
  (`docs/plans/procedures/architecture-and-pm-procedures.md` §2 — 14 procedures, 96 steps, 55
  scenarios), `PR-LMA-01…PR-LMA-03`
  (`docs/plans/procedures/line-management-architecture-procedures.md` §2) and `PR-CMA-01…PR-CMA-03`
  (`docs/plans/procedures/change-management-architecture-procedures.md` §2). All are drafts: no
  `procedures.publish` row exists (`architecture-and-pm-procedures.md` §1, §5;
  `docs/evidence/governance-baseline/procedures-publication-prepared.md`, pending).
- **Roles and responsibilities.** `docs/plans/architecture/architecture-roles-and-capabilities.md`
  §1 and §5 split architecture into six specialised active roles (`strategic_architect`,
  `enterprise_architect`, `programme_architect`, `solution_architect`, `domain_architect`,
  `system_architect`) beside the generalist `architect` (`seed/organisation.json` active jobs;
  `seed/role-dispositions.json`: 21 bound / 5 governance-only / 12 standby; `seed/role-agents.json`
  least-privilege allowlists and separation-of-duties text; `architecture-roles-and-capabilities.md`
  §6 records the role texts as `agent_id` null, live-pending).
- **Why not 4.** The process documents and roles are adopted/built and statically verified, but no
  procedure is published live, no live re-seed has run and no adherence measurement of the
  process exists. Built and documented supports Defined (3); Managed (4) needs measurement
  evidence this file does not have.

### 3.2 `architecture_development` — proposed 3 (baseline 2)

- **ArchiMate 3.2 profile completed 2026-12-22.** All 61 registry element kinds across eight
  layers and all 11 relationship kinds with the transcribed registry matrix — 671 `(source,
  relationship)` rows, 11,443 allowed triples, ruleset version 2 — are in
  `crates/domain/src/profile/archimate.rs`; static proof `scripts/ci/tests/archimate_profile_full.sh`
  `ARCHPROF.1`–`ARCHPROF.4`; independent cross-check PASS, 0 mismatches
  (`docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/README.md`;
  `docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md` §2.1–§2.2).
- **Models.** 124 committed `*.archimate.json` model files (64 project manifests) carry 0
  matrix-illegal edges after the 2026-12-22 re-authoring of 42 projects' 47 legacy files (244
  illegal edges converted; `docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md`;
  `STATE.md` session 19); `model-artefacts.py --self-test` and
  `model-artefacts.py --check --project CONVEYOR-TECHNOLOGY` pass. The Phase D Technology
  Architecture model `CONVEYOR-TECHNOLOGY` is 37 elements / 17 relationships / 3 views
  (`docs/architecture/conveyor-technology/models/technology_hld.archimate.json`;
  `ADM-PHASES.md` §1.4; `scripts/ci/tests/arch_technology_model.sh` `ARCHTECH.1`–`ARCHTECH.4`);
  the Motivation/Strategy model is 143 elements / 263 relationships / 4 views (`ADM-PHASES.md`
  §1.4; session 19).
- **Standards, baseline and target.** `docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`
  (artefact taxonomy and mandatory metadata), 64 seeded `artifact_type` rows
  (`crates/store/src/architecture.rs:722-726` `seed_standard_tx`; migration
  `0277_phase_d_technology_artifact_types.sql` adds the six Phase D types and
  `0278_architecture_standard_diagram_types.sql` adds 17 diagram and Preliminary types),
  PF-1 v5 principles
  `AP-01…AP-33` adopted 2026-12-19 (`docs/architecture/principles/catalogue.v5.json`; the
  committed 2026-12-22 read-only journal records 33 matching live entries,
  `docs/evidence/architecture-buildout/live-reads-2026-12-22/journal.md` §1), and the
  as-is/target documents (`docs/plans/architecture/current-state.md`, `future-state.md`,
  `programme-architecture.md`, `plateau-plan.md`).
- **Authored ADM content.** `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md`
  §1–§9 and `ADM-PHASE-ARTEFACTS.json` author the Phase A/C/D/E/F/G/H and Preliminary content;
  the 53-row ADM gap register records 33 rows closed (2 by migration 0276, 30 by authored content
  2026-12-22, and 1 closed-locally 2026-12-23: `ADM-C-GAP-06` by the organisation-context
  conceptual description in `docs/design/architecture/data-architecture.md` §3.11 — a
  documentation change, no live act) and 20 rows live-pending (`ADM-D-GAP-04`, `ADM-E-GAP-09`,
  `ADM-H-GAP-01`, `ADM-H-GAP-02`, `ADM-H-GAP-04`, `ADM-A-GAP-01`, `ADM-A-GAP-06`, `ADM-F-GAP-03`,
  `ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`, `ADM-P-GAP-04`,
  `ADM-P-GAP-05`, `ADM-P-GAP-06`, `ADM-P-GAP-07`, `ADM-C-GAP-05`,
  `ADM-C-GAP-07`, `ADM-B-GAP-02`, `ADM-B-GAP-04`; `ADM-PHASES.md` §5; `ADM-D-GAP-04` stays open live-pending).
- **Why not 4.** The models and artefacts are offline drafts or prepared package content; no live
  artefact row, Board approval or `models.publish` exists for this buildout (ADM-D-GAP-04;
  `architecture-roles-and-capabilities.md` §6). Baseline/target states, documents and standards
  exist and link to targets (statically checked) → Defined (3), not Managed (4).

### 3.3 `business_linkage` — proposed 3 (baseline 2)

- **Explicit strategy links.** The Motivation/Strategy model
  `docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json`
  (143 elements / 263 relationships / 4 views) carries 17 COA realization edges (COA-01…COA-07
  → goals GO-01…GO-12, measured in the committed model), 11 stakeholder `influence` edges, 8
  constraint `influence` edges (CON-01…CON-08 → principles/goals) and 15 requirement edges
  (RQ-01…RQ-14 realization to AP-01…AP-14 and influence to goals; measured in the committed
  model; `STATE.md` session 19; `ADM-PHASES.md` §1.4; package checkers `check_model.py` /
  `check_adm_phases.py`). The separate programme strategy model is 156 elements / 230
  relationships and the business model 164 elements (`TOGAF-ARCHIMATE-GAP-INVENTORY.md` §3.4).
- **Capability and value context.** Capability catalogue `C-01…C-22` (21 active, C-11 deferred),
  value streams `VS-01…VS-03` (stages `ST-01…ST-14`) and courses of action `COA-01…COA-07`
  (`docs/plans/architecture/capability-model.md`;
  `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §3).
- **Role and procedure.** `strategic_architect` is an active bound role (`seed/organisation.json`;
  `seed/role-dispositions.json`) with the `strategic-architect` skill
  (`.claude/skills/strategic-architect/SKILL.md`); `PR-LMA-01` strategic architecture review
  names the strategic intent→capabilities→value streams→target flow
  (`line-management-architecture-procedures.md` §2–§3).
- **Why not 4.** The strategy model and links are authored drafts (no live strategy-set adoption
  or Board approval claimed); the PT-1 benefit-baseline pack is prepared-live-pending with all
  five baselines unavailable and no live benefit row
  (`docs/evidence/architecture-buildout/pt1-benefit-baselines/README.md` §1). The connection is
  explicit and statically checked → Defined (3); not measured/managed.

### 3.4 `senior_management` — proposed 3 (baseline 3)

- **Sponsorship decisions.** Owner decisions signed 2026-12-19 — R-01…R-17, P-BA-01…P-BA-08,
  Table B #1–#10, Table C (`preliminary-phase-assessment.md` §3;
  `docs/conveyor-strategy-architecture-2026-12-19/DECISION-REGISTER.md`) — and owner directions
  on 2026-12-22 (role split, Phase D model, legacy re-author, ADM gap closure; `STATE.md`
  sessions 17–19; `architecture-roles-and-capabilities.md` frontmatter).
- **Live Board and portfolio rows.** The Architecture Board is a live active
  `governance_body(kind='architecture_board')` row, version 2, with charter and decision limits
  (`governance-baseline.md` §1; `docs/evidence/audit-2904/t4-board-decide.out`; live PF-1
  principles approval `docs/evidence/t9-live/pf1-20261211T114712Z.json`). The recorded 2026-12-22
  read-only journal shows tranche 17 authorised and the five ARCH projects active
  (`docs/evidence/architecture-buildout/live-reads-2026-12-22/journal.md` §2).
- **Hold at 3.** No new measurement of senior-management involvement was recorded for this
  proposal; the baseline 3 ("management understands and is involved") is corroborated by the
  owner decisions and live Board, not increased to Managed (4) without measurement evidence.

### 3.5 `operating_unit_participation` — proposed 2 (baseline 1)

- **Responsibilities assigned across two capabilities.** Six specialised architecture roles are
  active and bound — `strategic_architect`, `enterprise_architect` (line-management) and
  `programme_architect`, `solution_architect`, `domain_architect`, `system_architect`
  (change-management), beside the generalist `architect` (`seed/organisation.json`;
  `seed/role-dispositions.json` 21 bound / 5 governance-only / 12 standby;
  `architecture-roles-and-capabilities.md` §1, §5). The line-management (continuous) and
  change-management (non-continuous) capability packs carry their own procedures and artefact
  standards `LMA-AS-1` / `CMA-AS-1` (`architecture-roles-and-capabilities.md` §2–§3;
  `line-management-architecture-procedures.md` §2, §4;
  `change-management-architecture-procedures.md` §2, §4).
- **Seats named.** Every procedure draft names its lead seat and approver, with separation of
  duties (`architecture-and-pm-procedures.md` §2; `architecture-roles-and-capabilities.md` §4);
  the Board membership names the programme-architect, domain-architect and delivery-lead
  positions (`governance-baseline.md` §1); the Design Board charter is prepared
  (`docs/plans/architecture/preliminary/design-board-charter.md`).
- **Why 2 and not 3.** Stage 1's definition is "responsibilities assigned" (model §4). The
  assignment exists in the committed seed, role documents and procedure seats, so the move from
  1 to 2 is evidenced. Acceptance beyond the technology function is not live-proven: procedures
  are unpublished, role-text evidence carries `agent_id` null, the live re-seed is owner-approved
  and pending, and no Design Board row is live (`architecture-roles-and-capabilities.md` §6;
  `governance-baseline.md` §2, §7).

### 3.6 `architecture_communication` — proposed 3 (baseline 2)

- **Artefact standard and repository.** The artefact taxonomy and mandatory metadata standard are
  authored (`artifact-taxonomy-and-metadata.md`); 64 seeded `artifact_type` rows
  (`crates/store/src/architecture.rs:722-726`; migration 0277); the repository actions
  `architecture.artifacts_create|get|update|list|entries|links|link|approve|supersede|retire|delete`,
  `architecture.types_create` and `architecture.repository_search` are declared within the 45
  `architecture.*` actions (`crates/actions/src/architecture.rs`;
  `docs/design/data/actions.json` 45 `architecture.*` actions of 1243).
- **Shared artefacts.** The architecture documents and package are maintained and regenerated
  (`docs/plans/architecture/current-state.md`, `future-state.md`, `plateau-plan.md`,
  `programme-architecture.md`; `docs/conveyor-strategy-architecture-2026-12-19/` package,
  `ADM-PHASES.md` / `ADM-PHASE-ARTEFACTS.json` rebuilt 2026-12-22). The committed 2026-12-22
  read-only journal records 941 live `architecture_artifact` rows, including 9
  `principles_catalog` rows and the approved v5 catalogue with 33 entries matching the committed
  snapshot (`live-reads-2026-12-22/journal.md` §1).
- **Publication route.** `PR-ARCH-08` studio publication and verification is drafted
  (`architecture-and-pm-procedures.md` PR-ARCH-08); its publication evidence is prepared and
  pending (`docs/evidence/governance-baseline/procedures-publication-prepared.md`).
- **Why not 4.** Publication of the new buildout artefacts is live-pending (ADM-D-GAP-04; no
  `models.publish`, artefact approval or procedure publication ran for this buildout) and no
  periodic communication cadence was measured; the standard and repository are built and
  statically tested → Defined (3), not Managed (4).

### 3.7 `it_security` — proposed 3 (baseline 3)

- **Recorded baseline only.** The recorded 2026-11-19 baseline scores `it_security` 3
  (`architecture-reads-20261210T194140Z.json` `maturity_list`; model §3).
- **Evidence reviewed.** The 2026-12-22 buildout covered the ArchiMate profile/registry matrix,
  ADM phases A/D/E/H, architecture roles and capability packs, and governance (contracts,
  reviews, waivers, Board). No IT-security role, security architecture artefact, security
  assessment or security-control evidence was added by that buildout; the governance baseline's
  six compliance categories and waiver cycle (`governance-baseline.md` §3–§4) and the physical
  and technology ArchiMate layers (`archimate.rs`; `ADM-PHASES.md` §1) do not by themselves
  evidence clear security roles and responsibilities.
- **Hold at 3.** With no new evidence either way, the baseline score 3 is carried forward as a
  proposal and expressly **not** re-measured live; moving to 4 would need security measurement
  evidence that does not exist in this tree.

### 3.8 `architecture_governance` — proposed 3 (baseline 2)

- **Adopted baseline and mechanics.** The governance baseline was adopted 2026-12-19 — Board
  charter, Design Board hand-off, six compliance categories mapped to the review level, waiver /
  PDCA cycle, four-kind contract chain (`governance-baseline.md` §1–§5) — with revisions on
  2026-12-21 recording the prepared Design Board charter, governance procedure drafts
  PR-ARCH-11…PR-ARCH-14, the contract-chain `trace_link` and Phase-G SoI gate, and the stored
  waiver/PDCA review calendar (`migrations/0272_waiver_review_calendar.sql`;
  `migrations/0275_waiver_review_calendar_tenant_fk.sql`;
  `scripts/ci/tests/governance_followup.sh` `GOVP.2`/`GOVP.3`). Board, contract, review, waiver,
  phase-advance and duplicate-removal actions are declared (`crates/actions/src/architecture.rs`;
  `architecture.board_*`, `contracts_*`, `reviews_*`, `waivers_*`, `phases_advance`,
  `assessments_remove` within the 45 `architecture.*` actions).
- **Recorded live state (read-only 2026-12-22, cited not re-probed).** The committed read-only
  measurement `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md` §1
  records: 153 live contracts across the four kinds (`delivery_contract` 54,
  `statement_of_architecture_work` 53, `statement_of_intent` 41, `request_for_architecture` 5),
  175 compliance reviews, 53 live contracts with a review, **100 live contracts without a review**
  (G-07), 0 waivers and 0 self-reviews. The Board row is live active v2 with recorded decisions
  (`governance-baseline.md` §1; `t4-board-decide.out`).
- **Why not 4.** The gaps are explicit and measured: 100 of 153 live contracts carry no review,
  no live waiver receipt exists (`architecture.waivers_close` / `waivers_renew` UNPROVEN), no
  Design Board row is live (charter prepared), four governance procedures are drafts, and the
  prepared live proofs for the SoI gate, waiver PDCA and procedure publication are pending
  (`governance-baseline.md` §7; `docs/evidence/governance-baseline/*-prepared.md`). Governance
  now covers standards, contracts, reviews, Board and the waiver mechanism and is built/tested →
  Defined (3), not Managed (4).

### 3.9 `investment_strategy` — proposed 2 (baseline 2)

- **What exists.** Delivery adherence to the standards is gated: the four-kind contract chain is
  live, the Phase-G design gate requires a live delivery contract, its compliance review, the
  live statement of intent and an active waiver where the level is `non_conformant`/`irrelevant`
  (`governance-baseline.md` §3, §5); the recorded live read is 153 live contracts and 175 reviews
  (`phase-g-compliance-coverage/README.md` §1). Plateau/tranche planning
  (`docs/plans/architecture/plateau-plan.md`), the resource-gap analysis
  (`docs/plans/architecture/resource-gap-analysis.md`), the RCDA decision cycle and architecture
  runway (`docs/plans/architecture/preliminary/rcda-practice.md` §1–§3; `PR-ARCH-09`/`PR-ARCH-10`
  drafts) and the modelled gap closure / candidate solutions (Phase E content in
  `ADM-PHASES.md` §2) exist as authored drafts.
- **Why it holds at 2.** 100 of 153 live contracts still lack a compliance review and 0 waivers
  are live; no explicit IT investment and acquisition strategy document or investment-decision
  evidence exists in the tree; the PT-1 benefit-baseline pack is prepared-live-pending with all
  five baselines `unavailable` and no live benefit row (`pt1-benefit-baselines/README.md` §1);
  the runway backlog is prepared with status pending / live-pending
  (`docs/evidence/architecture-preliminary/rcda-runway-backlog-prepared.md`). Adherence to
  patterns and standards is partial and mostly drafted → 2 holds.

## 4. Prepared recording path (not executed, live-pending)

If the Board decides to record the proposed re-assessment, the governed route is
`architecture.maturity_assess` (`POST /api/actions/architecture.maturity_assess/invocations`),
with one stage, all nine dimension keys exactly once, each score 0–5 and evidence references.
**No input is executed and no `assessment_id` is invented here.** The assessor prepares the
input; the Board/authorised caller decides and records; the assessor never signs.

| Step | Content | Status |
|---|---|---|
| Proposed scores | Table in §1 (nine keys, scores 0–5) | prepared — Board-pending |
| Evidence refs | commits/harnesses and committed paths in §3 | prepared |
| Recording call | `architecture.maturity_assess` | **live-pending — not invoked** |
| Recorded row | `architecture_maturity` rows | **none written by this file** |
| Board decision | reviewer `Board`, review date 2027-01-15 | **pending** |
| Duplicate group ART.16 | `architecture.assessments_remove` (live-pending) | **not removed** |

## 5. What this does not claim

- **No live probe.** No network call, database query, tenant read, live action or cost was run
  for this file; the recorded live reads cited in §3 are committed evidence packs produced on
  2026-12-22 and are not re-probed here.
- **No Board decision, approval or adoption.** No owner/Board row, no `approved_by`, no signature,
  no approval decision and no adoption of any proposed score exists; the assessor proposes and
  never signs.
- **No `architecture_maturity` row.** No assessment row is written; recording is **live-pending**
  via `architecture.maturity_assess`; the proposed scores are a prepared proposal only.
- **No replacement or supersession of the recorded baseline.** The 2026-11-19 baseline
  (`architecture-reads-20261210T194140Z.json` `maturity_list`; model §3) remains the adopted
  recorded baseline; this file is a proposal and does not demote, rewrite or replace it.
- **No target plan.** Target scores and milestones are the Board's dated decision through
  `architecture.maturity_plan` (`maturity-target-plan-prepared.md` is a separate prepared
  template, status pending).
- **No duplicate-group removal claim.** The ART.16 twin assessment groups remain measured as
  present; the removal path `architecture.assessments_remove` exists in code with a behavioural
  test, and any live removal is pending deployment and the governed act (model §3, §6;
  `docs/evidence/t9-live/README.md` ART.16).
- **No Skills Framework re-assessment.** The seven-category `architecture_skill_assessment`
  baseline (`architecture-skills-framework.md` §2) is not re-assessed here.
- **No claim of live publication or approval of authored artefacts.** Procedures are drafts, ADM
  content is offline prepared content, and the 20 ADM gap rows (`ADM-D-GAP-04`, `ADM-E-GAP-09`, `ADM-B-GAP-02`, `ADM-B-GAP-04`,
  `ADM-H-GAP-01`, `ADM-H-GAP-02`, `ADM-H-GAP-04`, `ADM-A-GAP-01`, `ADM-A-GAP-06`,
  `ADM-F-GAP-03`, `ADM-F-GAP-04`, `ADM-G-GAP-05`, `ADM-G-GAP-06`, `ADM-G-GAP-07`,
  `ADM-P-GAP-04`, `ADM-P-GAP-05`, `ADM-P-GAP-06`, `ADM-P-GAP-07`, `ADM-C-GAP-05`,
  `ADM-C-GAP-07`) stay live-pending.
- **No measured score above Defined.** Every proposed score is at most 3; no dimension is claimed
  Managed (4) or Measured (5), and held dimensions are carried at the recorded baseline, not
  re-measured live.

## 6. Sources

| Source | What it supports |
|---|---|
| `docs/plans/architecture/preliminary/architecture-maturity-model.md` §1–§4, §6 | dimension keys, 0–5 scale, recorded baseline, milestones, instrument |
| `docs/plans/architecture/preliminary/architecture-skills-framework.md` §1–§6 | seven-category framework (not re-assessed here) |
| `docs/plans/architecture/preliminary/preliminary-phase-assessment.md` §2–§3 | six foundations, capability catalogue, decided baseline |
| `docs/plans/architecture/preliminary/governance-baseline.md` §1–§7 | Board charter, Design Board hand-off, compliance categories, waiver/PDCA, contract chain, open gaps |
| `docs/evidence/t9-live/architecture-reads-20261210T194140Z.json` (`maturity_list`, `profile_get`, `skills_list`) | recorded 2026-11-19 baseline scores, stage, duplicate assessment ids |
| `docs/evidence/t9-live/README.md` ART.16; `docs/evidence/t9-live/duplicate-group-20261210T194219Z.json` | duplicate maturity group defect and measured duplicate state |
| `crates/domain/src/architecture.rs` `MATURITY_DIMENSIONS` (`:45-55`) | the nine-key vocabulary |
| `migrations/0054_architecture.sql:309-335`; `migrations/0279_skill_assessment_links.sql`; `migrations/0272_waiver_review_calendar.sql`; `migrations/0275_waiver_review_calendar_tenant_fk.sql`; `migrations/0277_phase_d_technology_artifact_types.sql`; `migrations/0278_architecture_standard_diagram_types.sql` | maturity schema, skill links, review calendar, Phase D artifact types, 2026-12-23 standard diagram types |
| `crates/actions/src/architecture.rs` (`architecture.*` 45 actions; `architecture.maturity_assess`, `maturity_plan`, `maturity_list`, `assessments_remove`) | governance and maturity action surface |
| `crates/store/src/architecture.rs:722-726` `seed_standard_tx` (64 `artifact_type` rows) | seeded artefact standard |
| `docs/plans/architecture/architecture-roles-and-capabilities.md` §1–§6 | six specialised roles, two capability packs, LMA-AS-1/CMA-AS-1, what is not claimed |
| `docs/plans/procedures/architecture-and-pm-procedures.md`; `line-management-architecture-procedures.md`; `change-management-architecture-procedures.md` | 20 procedure drafts (PR-ARCH-01…14, PR-LMA-01…03, PR-CMA-01…03) |
| `seed/organisation.json`; `seed/role-dispositions.json`; `seed/role-agents.json` | active architecture jobs, dispositions (21 bound / 5 governance-only / 12 standby), role texts |
| `crates/domain/src/profile/archimate.rs`; `scripts/ci/tests/archimate_profile_full.sh`; `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/README.md` | 61 kinds, 11 relationships, 671 matrix rows / 11,443 triples, cross-check PASS |
| `docs/architecture/conveyor-technology/models/technology_hld.archimate.json`; `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §1.4–§1.8, §5; `ADM-PHASE-ARTEFACTS.json`; `scripts/ci/tests/arch_technology_model.sh` | Phase D model (37/17/3), three views, ADM A/C/D/E/F/G/H and Preliminary authored content, 53 gap rows (33 closed / 20 live-pending) |
| `docs/conveyor-strategy-architecture-2026-12-19/05-model/conveyor-target.archimate.json`; `docs/conveyor-strategy-architecture-2026-12-19/TRACEABILITY.md` | Motivation/Strategy model (143/263/4) with 17 COA realization, 11 stakeholder influence, 8 constraint influence and 15 requirement edges |
| `docs/plans/architecture-buildout/STATE.md` sessions 17–19; `docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md` §1–§5; `docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md` | buildout record: role activation, profile completion, legacy re-author, ADM gap closure, verified counts |
| `docs/evidence/architecture-buildout/phase-g-compliance-coverage/README.md` §1 | recorded 2026-12-22 read-only measurement: 153 contracts, 175 reviews, 53 covered, 100 uncovered, 0 waivers |
| `docs/evidence/architecture-buildout/live-reads-2026-12-22/journal.md` §1–§2 | recorded 2026-12-22 read-only reads: 941 live artefacts, 33 principles entries, tranche 17 and ARCH projects |
| `docs/evidence/architecture-buildout/pt1-benefit-baselines/README.md` §1; `docs/evidence/architecture-preliminary/rcda-runway-backlog-prepared.md` | benefit baselines prepared-live-pending; runway backlog prepared |
| `docs/plans/architecture/current-state.md` §4.1 and the `to measure` register item 3 | 324 tables in 13 bounded contexts, 4031 columns, 28 core entities, 246 committed migrations |
| `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md` | separate prepared target-plan template (pending; not adopted) |
| `scripts/ci/tests/arch_maturity_reassessment.sh` `MATR.1` | static check of this pack and the current-state register items 3/9/10 |
