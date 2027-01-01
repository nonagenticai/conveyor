---
document: architecture/a3-rebaseline
version: 1
status: current
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-analysis
related_project: P0, T9
rationale: the A3 re-derived plan — project re-baseline, canonical solution blocks (ADM E), migration plan with a typed topological tranche sequence (ADM F + MSP), WBS skeleton and the pending owner decisions, produced from the A2 trace matrix and machine-checked by scripts/check-remediation-plan.py.
---

# A3 re-derived plan, sequence and WBS skeleton — 2026-12-26

Phase A, unit A3 of the approved 2026-12-25 remediation plan. Consumes the A2 truth pass and
trace matrix (`docs/plans/architecture/a2-trace-matrix.json`, 87 traced projects, 24
capabilities, 24 requirements, 138 owners, 14 benefit records). **Baseline:**
`origin/main@53525e96831ded9f1f1fdcbd6ca37befb8efb817`, measured 2026-12-26; 2026-12-25
design-pack snapshot `generated_at` `2026-12-25T10:10:40.957342+00:00` recorded in
`docs/evidence/architecture/a3-snapshot-input-2026-12-25.json`. No live programme or governed
record is modified; governed writes are A4.

**Artefacts.**
- `docs/plans/architecture/a3-remediation-plan.json` — schema `conveyor-remediation-plan/v1`:
  the project re-baselines, solution blocks, re-derived tranches, 203 typed `needs` edges,
  WBS skeleton (`wbs_nodes`, `wbs_dependencies`), pending owner decisions, before/after counts.
- `docs/evidence/architecture/a3-snapshot-input-2026-12-25.json` — the trimmed 2026-12-25
  snapshot input (83 projects, 18 tranches, 177 WBS nodes, 203 dependency edges, benefit and
  baseline rows), recorded as data so the before state is recomputable.
- `scripts/check-remediation-plan.py` — the machine check (`--check`, `--self-test`).
- `scripts/ci/tests/remediation_plan.sh` / `scripts/ci/tests/test_remediation_plan.py` — the
  REPLAN.1–REPLAN.7 harness.

## 1. Re-baselined projects (87 traced; 3 untranched rows registered as projects)

Every traced project (75 seed + 5 ARCH-* + 6 owner-decision projects of 2026-12-27 + 1 of 2026-12-31) carries outcome, boundary, canonical components
and interfaces it owns (from the A2 owners map), declared outputs (from the A2 trace matrix),
an architecture contract (ADM phase, plateau, mandatory artefacts and compliance gate from
the TOGAF artefact taxonomy), source requirement ids and benefit ids, and its re-baselined
tranche. The 3 untranched snapshot rows are registered as projects by owner decision DEC-PROBES
(2026-12-27), with derived tranche, WBS and owner flagged for A4 confirmation.

The architecture contract's mandatory artefacts are the taxonomy's mandatory rows for the
project's ADM phase: preliminary → psa (`principles_catalog`, `principle_derivation`,
`principle_realization`); A → psa (`driver_goal_objective`, `requirements_catalog`,
`stakeholder_map`, `solution_concept`); B → hld (`business_capability_map`); C → hld
(`data_entity_catalog`); D → hld (`technology_standards`); E → hld (`candidate_solutions`,
`gap_analysis`, `project_context_diagram`, `benefits_diagram`); F → hld
(`implementation_migration_plan`); G → hld (`compliance_review`); H → hld
(`architecture_change_request`, `architecture_requirement`).

| Project | Capability | Tranche before → after | ADM phase / plateau | Mandatory artefacts | Requirements | Benefits |
|---|---|---|---|---:|---|---|
| A1 | C-17 Agent integration | 13 → 4 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | B12 |
| ARCH-BIZ | C-02 Enterprise architecture design (ADM) | 17 → 0 | b / hld | 1 | RQ-02 | — |
| ARCH-DATA | C-22 Data architecture and ownership | 17 → 0 | c / hld | 1 | CON-05, CON-07, RQ-10, RQ-14 | — |
| ARCH-MODEL | C-18 Strategy and motivation modelling | 17 → 0 | a / psa | 4 | RQ-04, RQ-12 | — |
| ARCH-PRELIM | C-02 Enterprise architecture design (ADM) | 17 → 0 | preliminary / psa | 3 | RQ-02 | — |
| ARCH-PRINCIPLES | C-19 Architecture governance and compliance | 17 → 0 | preliminary / psa | 3 | RQ-04, RQ-06 | — |
| ASSET | C-12 Content production | 15 → 6 | g / hld | 1 | CON-01, RQ-08 | — |
| BLOG-PROGRAMME | C-10 Marketing | 15 → 0 | g / hld | 1 | CON-01, RQ-08, RQ-13 | — |
| C1 | C-07 Measurement and improvement | 15 → 2 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | B11 |
| C2 | C-22 Data architecture and ownership | 15 → 5 | g / hld | 1 | CON-05, CON-07, RQ-08, RQ-09, RQ-10, RQ-14 | — |
| CODING-DRILL | C-09 Software delivery | 14 → 0 | g / hld | 1 | CON-07, CON-08 | — |
| CONTENT | C-12 Content production | 15 → 0 | a / psa | 4 | CON-01, RQ-08 | — |
| DESIGN-PUBLISH | C-02 Enterprise architecture design (ADM) | 0 → 0 | preliminary / psa | 3 | RQ-02 | B4 |
| GEMBA-WALK | C-04 Work-package completion | 0 → 0 | preliminary / psa | 3 | RQ-01, RQ-05, RQ-11 | B8-LIVE-GEMBA |
| M0 | C-01 Portfolio and programme management | 14 → 0 | preliminary / psa | 3 | CON-06, RQ-13 | — |
| M1 | C-21 Benefits realisation management | 14 → 1 | a / psa | 4 | RQ-03 | — |
| M2 | C-02 Enterprise architecture design (ADM) | 14 → 1 | a / psa | 4 | RQ-02 | — |
| M3 | C-11 Sales | 15 → 2 | a / psa | 4 | RQ-01, RQ-05 | B8 |
| M4 | C-10 Marketing | 15 → 2 | a / psa | 4 | RQ-13 | B8 |
| M5A | C-12 Content production | 15 → 2 | a / psa | 4 | CON-01, RQ-08 | B10 |
| M5B | C-13 Content analysis | 15 → 2 | a / psa | 4 | RQ-01 | — |
| M5C | C-14 Website review and redesign | 15 → 2 | a / psa | 4 | CON-01 | — |
| M5T | C-08 Tool governance | 15 → 1 | g / hld | 1 | CON-07, RQ-07 | — |
| M5V | C-12 Content production | 15 → 1 | g / hld | 1 | CON-01, RQ-08 | — |
| M6 | C-10 Marketing | 15 → 3 | a / psa | 4 | RQ-13 | — |
| M7 | C-09 Software delivery | 16 → 3 | g / hld | 1 | CON-07, CON-08 | — |
| M8 | C-18 Strategy and motivation modelling | 15 → 3 | a / psa | 4 | RQ-04, RQ-12 | — |
| P0 | C-01 Portfolio and programme management | 0 → 0 | preliminary / psa | 3 | CON-06, RQ-13 | B6 |
| PLATFORM | C-09 Software delivery | 0 → 0 | preliminary / psa | 3 | CON-07, CON-08 | — |
| S00 | C-01 Portfolio and programme management | 0 → 0 | g / hld | 1 | CON-06, RQ-13 | — |
| S01 | C-04 Work-package completion | 0 → 0 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S02 | C-09 Software delivery | 1 → 1 | g / hld | 1 | CON-07, CON-08 | — |
| S03 | C-22 Data architecture and ownership | 2 → 2 | g / hld | 1 | CON-05, CON-07, RQ-10, RQ-14 | — |
| S04 | C-04 Work-package completion | 3 → 3 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S05 | C-04 Work-package completion | 4 → 4 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S06 | C-04 Work-package completion | 5 → 5 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S06a | C-17 Agent integration | 6 → 6 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | — |
| S06b | C-17 Agent integration | 6 → 6 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | — |
| S06c | C-17 Agent integration | 7 → 7 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | — |
| S06d | C-17 Agent integration | 8 → 8 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | — |
| S07 | C-16 Knowledge and memory | 4 → 4 | g / hld | 1 | RQ-07 | — |
| S08 | C-02 Enterprise architecture design (ADM) | 5 → 5 | g / hld | 1 | RQ-02 | — |
| S09 | C-12 Content production | 4 → 4 | g / hld | 1 | CON-01, RQ-08 | — |
| S10 | C-17 Agent integration | 6 → 6 | g / hld | 1 | CON-02, CON-04, RQ-11, RQ-14 | — |
| S11 | C-08 Tool governance | 6 → 6 | g / hld | 1 | CON-07, RQ-07 | — |
| S12 | C-04 Work-package completion | 10 → 10 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S13 | C-04 Work-package completion | 8 → 8 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| S14 | C-09 Software delivery | 11 → 11 | g / hld | 1 | CON-07, CON-08 | — |
| S15 | C-16 Knowledge and memory | 7 → 7 | g / hld | 1 | RQ-07 | — |
| S16 | C-07 Measurement and improvement | 7 → 7 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| S17 | C-07 Measurement and improvement | 5 → 5 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| S18 | C-07 Measurement and improvement | 9 → 9 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| S19 | C-07 Measurement and improvement | 8 → 8 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| S20 | C-07 Measurement and improvement | 9 → 9 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| S21 | C-04 Work-package completion | 9 → 9 | g / hld | 1 | RQ-01, RQ-05, RQ-08, RQ-09, RQ-10, RQ-11 | — |
| SPEC-V2 | C-01 Portfolio and programme management | 0 → 0 | preliminary / psa | 3 | CON-06, RQ-13 | — |
| T0 | C-04 Work-package completion | 0 → 0 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | B5 |
| T1 | C-20 Capability-based planning | 1 → 1 | g / hld | 1 | CON-06, RQ-01, RQ-05, RQ-11, RQ-13 | B6 |
| T10 | C-01 Portfolio and programme management | 4 → 4 | g / hld | 1 | CON-06, RQ-01, RQ-03, RQ-06, RQ-13 | — |
| T11 | C-07 Measurement and improvement | 1 → 1 | g / hld | 1 | CON-05, CON-06, CON-07, RQ-03, RQ-08, RQ-09, RQ-10, RQ-13, RQ-14 | — |
| T12 | C-09 Software delivery | 13 → 13 | g / hld | 1 | CON-07, CON-08 | B-LOOP |
| T13 | C-08 Tool governance | 3 → 3 | g / hld | 1 | CON-07, CON-08, RQ-07 | B2 |
| T14 | C-08 Tool governance | 4 → 4 | g / hld | 1 | CON-07, RQ-07 | — |
| T15 | C-08 Tool governance | 12 → 12 | g / hld | 1 | CON-07, RQ-07 | — |
| T16 | C-16 Knowledge and memory | 4 → 4 | g / hld | 1 | CON-07, CON-08, RQ-07 | — |
| T17 | C-12 Content production | 5 → 5 | g / hld | 1 | CON-01, RQ-08 | — |
| T18 | C-04 Work-package completion | 4 → 4 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | B1 |
| T19 | C-05 Decision forums | 4 → 4 | g / hld | 1 | RQ-06 | B7 |
| T19F | C-05 Decision forums | 6 → 6 | g / hld | 1 | RQ-02, RQ-04, RQ-06 | B7 |
| T2 | C-04 Work-package completion | 2 → 2 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | B1 |
| T20 | C-06 Accountability assignment (RACI) | 10 → 5 | g / hld | 1 | RQ-02, RQ-04, RQ-05, RQ-06 | B7 |
| T3 | C-03 Project delivery | 3 → 3 | g / hld | 1 | RQ-01, RQ-06 | — |
| T4 | C-07 Measurement and improvement | 4 → 4 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| T5 | C-07 Measurement and improvement | 10 → 10 | g / hld | 1 | RQ-08, RQ-09, RQ-10 | — |
| T6 | C-09 Software delivery | 11 → 11 | g / hld | 1 | CON-07, CON-08, RQ-01, RQ-06 | B3 |
| T7 | C-09 Software delivery | 5 → 5 | g / hld | 1 | CON-07, CON-08 | — |
| T8 | C-16 Knowledge and memory | 11 → 11 | g / hld | 1 | RQ-07 | — |
| T9 | C-02 Enterprise architecture design (ADM) | 4 → 4 | g / hld | 1 | CON-05, CON-07, RQ-02, RQ-04, RQ-06, RQ-10, RQ-12, RQ-13, RQ-14 | — |
| W1 | C-15 Web presence | 14 → 6 | a / psa | 4 | CON-03 | B9 |
| WEBSITE-PROSPECTS | C-10 Marketing | 14 → 0 | g / hld | 1 | RQ-13 | — |

| RESEARCH | C-23 Research | new → 7 | g / hld | 1 | RQ-15 | — |
| PROMPT-PARTS | C-04 Work-package completion | new → 9 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING | C-10 Marketing | new → 0 | g / hld | 1 | RQ-13 | — |
| OPENPLANNER-V2-DEMO-PACKAGE-ASSE | C-04 Work-package completion | new → 4 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| PROCESS-FLOW-PROBE-2026-12-24 | C-04 Work-package completion | new → 8 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| REMED | C-04 Work-package completion | new → 0 | g / hld | 1 | RQ-01, RQ-05, RQ-11 | — |
| 2013-THE-RESEARCHER-TOOL-SCHEMAS | C-23 Research | new → 0 | g / hld | 1 | RQ-15 | — |

Three projects have empty `declared_outputs`: `CODING-DRILL` and `WEBSITE-PROSPECTS` carry a
recorded `output_class: none` (their seed `expected_outputs` are empty and their decision
records 0035/0039 record no standard outputs), and `REMED` (admitted by OD-49, 2026-12-27) is
enabling with no declared output of its own. Three projects have no recorded `adm_phase`
in the seed or snapshot (`BLOG-PROGRAMME`, `CODING-DRILL`, `WEBSITE-PROSPECTS`); the re-baseline
proposes ADM Phase G for them and records the source as a proposed default (A4 accepts).

### Untranched snapshot rows (dispositioned)

| Row | Status | Disposition |
|---|---|---|
| `BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING` | active | archive-in-A4 — non-programme snapshot row (A2-F-16); owner decision DEC-PROBES pending; not in the traced 80 or the re-derived sequence |
| `OPENPLANNER-V2-DEMO-PACKAGE-ASSE` | active | archive-in-A4 — non-programme snapshot row (A2-F-16); owner decision DEC-PROBES pending; not in the traced 80 or the re-derived sequence |
| `PROCESS-FLOW-PROBE-2026-12-24` | active | archive-in-A4 — non-programme snapshot row (A2-F-16); owner decision DEC-PROBES pending; not in the traced 80 or the re-derived sequence |

## 2. Canonical solution blocks (ADM E)

Every capability (22) and every owner subject (138: 44 application services, 17 business
services, 6 application components, 9 technology nodes/services, 12 data objects, 5 external
systems, 13 data contexts, 20 technology standards, 12 interfaces) maps to **exactly one**
canonical delivering/owner project; the other delivering projects are recorded as candidate
contributing solutions. `R-E04` is reference-only (no owner project) and records its gap.

| Capability | Name | State | Canonical owner | Candidate solutions | Gaps |
|---|---|---|---|---:|---|
| C-01 | Portfolio and programme management | active | T1 | 7 | — |
| C-02 | Enterprise architecture design (ADM) | active | T9 | 8 | — |
| C-03 | Project delivery | active | T3 | 3 | — |
| C-04 | Work-package completion | active | T0 | 12 | — |
| C-05 | Decision forums | active | T19 | 2 | — |
| C-06 | Accountability assignment (RACI) | active | T20 | 1 | — |
| C-07 | Measurement and improvement | active | T11 | 11 | — |
| C-08 | Tool governance | active | T13 | 5 | — |
| C-09 | Software delivery | active | T6 | 10 | — |
| C-10 | Marketing | active | M4 | 4 | — |
| C-11 | Sales | deferred | M3 | 1 | capability-deferred |
| C-12 | Content production | active | M5A | 7 | — |
| C-13 | Content analysis | active | M5B | 1 | — |
| C-14 | Website review and redesign | active | M5C | 1 | — |
| C-15 | Web presence | active | W1 | 1 | — |
| C-16 | Knowledge and memory | active | T8 | 4 | — |
| C-17 | Agent integration | active | A1 | 6 | — |
| C-18 | Strategy and motivation modelling | active | T9 | 3 | — |
| C-19 | Architecture governance and compliance | active | T9 | 4 | — |
| C-20 | Capability-based planning | active | T1 | 3 | — |
| C-21 | Benefits realisation management | active | T10 | 3 | — |
| C-22 | Data architecture and ownership | active | C2 | 5 | — |

Owner subjects by kind: application-component 6, application-service 44, business-service 17, data-context 13, data-object 12, external-system 5, interface 12, technology-node-service 9, technology-standard 20.

### Duplicate and overlap resolutions

| A2 finding | Subject | Disposition | Resolution |
|---|---|---|---|
| A2-F-04 | B8 reference collision | one-owner-per-record | B8 (seed, M3/M4) and B8-LIVE-GEMBA (GEMBA-WALK) are separate benefit records; one canonical meaning per record; A4 re-labels the live profile |
| A2-F-05 | B7 mis-filed inference-ledger link | excluded-from-benefit | the T13 tool-platform deliverable link 01a20277-... is excluded from B7; B7 traces T19/T19F/T20 |
| A2-F-06 | B7 link 01a26f28-... is a T20 work_package, not a deliverable | retained-work-package-output | retained as real output wbs:01a26f28...; A4 links the deliverable once T20 delivers |
| A2-F-07 | T13 duplicate WBS deliverable title | merge-into-canonical | canonical accepted deliverable 01a20277-8d10-702f-a975-4dd6469e7b1d; the open duplicate 01a20279-82b3-77d7-abf4-19c99e62330b is superseded/merged and the A3 skeleton regenerates T13's deliverable |
| A2-F-10 | TS-nn namespace collision | separate-namespaces | technology services stay TS-01..TS-09 (capability-model §3.2); technology standards are TECH-STD-01..TECH-STD-20 in the owners map; one canonical owner per namespace |
| A2-F-16 | untranched snapshot rows | archive-routed-A4 | BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, OPENPLANNER-V2-DEMO-PACKAGE-ASSE and PROCESS-FLOW-PROBE-2026-12-24 are non-programme snapshot rows dispositioned archive in A4 (owner decision DEC-PROBES pending) |
| A2-F-19 | multi-project delivering sets | one-owner-per-subject | one canonical owner project per subject from the owners map; other delivering projects are supporting candidates |
| A2-F-20 | 6 benefit projects without WBS deliverables | deliverable-created | A3 WBS skeleton creates a deliverable node per project for M3, M4, W1, M5A, C1 and A1 |
| A2-F-24 | T9 vs the five ARCH-* projects claim the architecture capability | one-canonical-owner | T9 is canonical owner of C-02, C-18 and C-19; the five ARCH-* projects are contributing projects (tranche 0 roots; placement pending OD-27) |

## 3. Migration plan (ADM F + MSP)

### Typed `needs` edges

All 203 project dependency edges (`seed/programme.json` `meta.depends_on`) carry kind
`needs`: the 175 already-typed `needs` edges plus the 28 previously untyped strings now typed
`needs` with their source recorded. The graph is acyclic.

The 28 previously untyped edges: `A1→T13`, `ASSET→T17`, `C1→T11`, `C2→T11`, `C2→T9`, `M1→M0`, `M2→M0`, `M3→M2`, `M4→M2`, `M5A→M1`, `M5A→M2`, `M5B→M1`, `M5B→M2`, `M5C→M1`, `M5C→M2`, `M5T→M0`, `M5V→M0`, `M6→M3`, `M6→M4`, `M7→M3`, `M7→M4`, `M7→M5A`, `M7→M5B`, `M7→M5C`, `M8→M2`, `M8→M4`, `W1→M2`, `W1→T17`.

### Tranche sequence = topological order of the typed `needs` graph

The re-baselined tranche number is the canonical longest-path layer of the `needs` graph:
`layer(project) = 0` when it has no prerequisite, else `1 + max(layer(prerequisite))` over its
`needs` edges. Every edge therefore crosses from a strictly earlier tranche to a later one:
**zero inversions and zero same-tranche edges by construction**, so the three claimed-status
violation clusters (M6→M3/M4, M8→M4, M7→M3/M4/M5*) cannot recur — the prerequisite is
delivered in an earlier tranche before the dependent can be claimed. The 14 tranches replace
the 0–17 table; all are `planned`, and A4 re-baselines the tranche rows and authorises
tranche 0.

| Tranche | Projects | Capabilities delivered/proven | Benefit transitions realised |
|---|---|---|---|
| 0 | 2013-THE-RESEARCHER-TOOL-SCHEMAS, ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES, BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, BLOG-PROGRAMME, CODING-DRILL, CONTENT, DESIGN-PUBLISH, GEMBA-WALK, M0, P0, PLATFORM, REMED, S00, S01, SPEC-V2, T0, WEBSITE-PROSPECTS | C-04, C-24 | B4, B5, B8-LIVE-GEMBA |
| 1 | M1, M2, M5T, M5V, S02, T1, T11 | C-01, C-07, C-20 | B6 |
| 2 | C1, M3, M4, M5A, M5B, M5C, S03, T2 | C-10, C-11, C-12, C-13, C-14 | B10, B11, B8 |
| 3 | M6, M7, M8, S04, T13, T3 | C-03, C-08 | B2 |
| 4 | A1, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, S05, S07, S09, T10, T14, T16, T18, T19, T4, T9 | C-02, C-05, C-17, C-18, C-19, C-21 | B1, B12 |
| 5 | C2, S06, S08, S17, T17, T20, T7 | C-06, C-22 | — |
| 6 | ASSET, S06a, S06b, S10, S11, T19F, W1 | C-15 | B7, B9 |
| 7 | RESEARCH, S06c, S15, S16 | C-23 | — |
| 8 | PROCESS-FLOW-PROBE-2026-12-24, S06d, S13, S19 | — | — |
| 9 | PROMPT-PARTS, S18, S20, S21 | — | — |
| 10 | S12, T5 | — | — |
| 11 | S14, T6, T8 | C-09, C-16 | B3 |
| 12 | T15 | — | — |
| 13 | T12 | — | B-LOOP |

Entry criteria: the prior tranche's review records continue on recorded evidence and every
`needs` prerequisite of the tranche's projects is FULLY DONE on the nine-gate standard.
Exit criteria: every project in the tranche is FULLY DONE on the nine-gate standard, the
capabilities it owns are delivered and proven, and its benefit transitions are realised.

### Benefit realisation schedule

| Benefit | Tranche | Projects | Linked outputs |
|---|---:|---|---|
| B-LOOP | 13 | T12 | 1 linked output(s) |
| B1 | 4 | T18, T2 | 2 linked output(s) |
| B10 | 2 | M5A | 18 linked output(s) |
| B11 | 2 | C1 | 18 linked output(s) |
| B12 | 4 | A1 | 18 linked output(s) |
| B2 | 3 | T13 | 1 linked output(s) |
| B3 | 11 | T6 | 1 linked output(s) |
| B4 | 0 | DESIGN-PUBLISH | 1 linked output(s) |
| B5 | 0 | T0 | 1 linked output(s) |
| B6 | 1 | P0, T1 | 2 linked output(s) |
| B7 | 6 | T19, T19F, T20 | 3 linked output(s) |
| B8 | 2 | M3, M4 | 36 linked output(s) |
| B8-LIVE-GEMBA | 0 | GEMBA-WALK | 1 linked output(s) |
| B9 | 6 | W1 | 18 linked output(s) |

## 4. WBS skeleton

Every one of the 87 traced projects has 2 phases (architecture/contract and delivery), at
least one `work_package` per requirement plus a contract work package, and one deliverable:
**174 phases, 323 work packages, 87
deliverables**. Each work package names its requirement id(s), declared output(s) and
`@verify` scenario ids (from the committed project documents and the service catalogue's 177
`svc-NN.x` scenarios); the WBS carries 3155 typed `needs` edges, one
per dependent/prerequisite work-package pair, mirroring the 203 project edges. The artefact
carries the sequencing-table shape R2 (#3788, `scripts/ci/sequencing.py` /
`scripts/ci/issue_contract.py`) reads: `tranches`, `projects` (id/key/tranche), `wbs_nodes`
(kind `work_package`), `wbs_dependencies` (`{from, to, kind: needs}`) and `dependencies`.

### Orphan phases and benefit deliverables

The 9 orphan WBS phase nodes in the snapshot belong to project id
`01a261bc-c5c6-7f96-a596-26dae0a56d1c`, absent from the 83 projects. The owner decision
DEC-ORPHAN-WBS (2026-12-27) re-homes them to owning project `M5V` (owner-confirmed 2026-12-27);
the skeleton carries none of them and has zero orphan phases. BLOG-PROGRAMME's 9 snapshot ADM
phases are re-homed into the standard two-phase skeleton.

The 6 benefit projects without a deliverable (A2-F-20) each get a WBS deliverable:

| Project | Deliverable id |
|---|---|
| A1 | `b1a87ae3-11f4-5034-acd3-da19d384351b` |
| C1 | `853a2cfc-d0cd-5a79-8c3f-fc0ef9eb7539` |
| M3 | `8f9cf906-7dfc-5dd0-a39d-85bdc8fb5283` |
| M4 | `dc62aa47-a1c2-59f4-aaf9-42166516c232` |
| M5A | `d63956bf-adf0-56b9-956a-7649ce6f6cf8` |
| W1 | `a2206037-02c5-56b2-9c9f-e0a378d05591` |

The 71 projects that had no work package each receive their work-package set; no traced
project is left without one. The 5 owner-decision projects (RESEARCH, PROMPT-PARTS, the 3
registered probe rows) receive the standard two-phase skeleton. The 6th owner-decision
project, REMED (OD-49, 2026-12-27), carries 2 phases, 11 work packages — WP0..WP10, one per
open remediation PR stream — and 1 deliverable, with deterministic uuid5 ids
(`wp-REMED-<stream>`) and the readable titles of the 2026-12-27 title convention. The 7th,
2013-THE-RESEARCHER-TOOL-SCHEMAS (OD-50, 2026-12-31), carries the standard two
phases. Its delivery work package `01a2cd37-0480-7111-a201-8dd3f2af3888` and its deliverable
`01a2c52c-5448-7d4e-90c4-6578d5386544` keep their ids from the programme record. Its first-phase
package `e90b570a-7eda-5ce7-bb9f-69ad3384ee6e` (architecture contract and scope baseline) exists in
this plan only. The project needs no project and no project needs it, so it adds no dependency edge.

## 5. Owner decisions — decided 2026-12-27

Every one of the 27 decisions is recorded `decided` with the owner's verbatim answer and the date
2026-12-27 (`docs/plans/architecture/owner-decisions-2026-12-27.md`); `owner_decisions_pending` is 0.
The `blocks` column names the sequence or skeleton part each decision unblocked. OD-49 (the
REMED project admission, decided 2026-12-27) is recorded in the same document §5 and the A1
register; it adds the `REMED` project and its 11 work packages in tranche 0 under C-04. OD-50 (the
registration of `2013-THE-RESEARCHER-TOOL-SCHEMAS`, decided 2026-12-31) is recorded in
`docs/plans/architecture/owner-decisions-2026-12-29.md` §5 and the A1 register.

| Decision | Topic | Status | Owner answer (2026-12-27) | Blocks |
|---|---|---|---|---|
| OD-01 | GEMBA-WALK | decided | Keep GEMBA-WALK in scope, tranche 0 | blocks projects GEMBA-WALK in tranche(s) 0 |
| OD-14 | M2 | decided | Confirm M2 in tranche 1 (C-02) | M2 is a prerequisite of M3, M4, M5A, M5B, M5C, M6, M7, M8, W1; blocks projects M2, M3, M4, M5A, M5B, M5C, M6, M7, M8, W1 in tranche(s) 1, 2, 3, 6 |
| OD-22 | M6 | decided | Resume M6 in tranche 3 | blocks projects M6 in tranche(s) 3 |
| OD-27 | ARCH-* placement | decided | Confirm the five ARCH-* projects in tranche 0 | blocks projects ARCH-BIZ, ARCH-DATA, ARCH-MODEL, ARCH-PRELIM, ARCH-PRINCIPLES in tranche(s) 0 |
| OD-33 | SAFe 6.0 conformance | decided | Keep SAFe 6.0 conformance under T10, tranche 4 | blocks projects T10 in tranche(s) 4 |
| OD-34 | research capability | decided | New capability C-23 (research) | blocks no programme project in the dependency graph |
| OD-35 | Strategy contract | decided | Fold Strategy contract into M8 / C-18 | blocks projects M8 in tranche(s) 3 |
| OD-36 | HR staffing contract | decided | New capability C-24 (HR staffing) | blocks no programme project in the dependency graph |
| OD-37 | conversation surface | decided | Fold conversation surface / principal presence into GEMBA-WALK | blocks no programme project in the dependency graph |
| OD-38 | prompt-parts loop | decided | Own project under C-04 (prompt-parts loop) | blocks no programme project in the dependency graph |
| OD-39 | marketing/GTM core | decided | Fold marketing/GTM core into M4 / C-10 | blocks no programme project in the dependency graph |
| OD-40 | architecture companion items | decided | Register all architecture companion items | blocks no programme project in the dependency graph |
| OD-41 | conveyor replaces fr/n8n/kanban/w2v | decided | Record conveyor-replaces-fr/n8n/kanban/w2v as an in-tree scope decision | blocks no programme project in the dependency graph |
| OD-42 | MinIO retirement | decided | No retirement — MinIO stays in scope (REVERSES the A3-recorded retire disposition; the record must carry the reversal) | blocks no programme project in the dependency graph |
| OD-43 | tenant-only licences | decided | Record tenant-only licences, map to T11 / C-07 | blocks projects T11 in tranche(s) 1 |
| OD-44 | MCP grant surface | decided | Confirm broad MCP grant surface (narrowing declined) | blocks projects A1 in tranche(s) 4 |
| DEC-M3-DEFERRAL | M3 deferral | decided | Open M3 now — needs its own design/requirements session (precondition); prior sales implementation re-architected | M3 deferral blocks C-11 and the M6/M7 prerequisites; blocks projects M3, M6, M7 in tranche(s) 2, 3 |
| DEC-M7 | M7 | decided | Narrow M7 to non-render (video/render deferred until M5V proves parity) | blocks projects M7 in tranche(s) 3 |
| DEC-W1 | W1 | decided | Build W1 in tranche 6 | blocks projects W1 in tranche(s) 6 |
| DEC-ASSET | ASSET | decided | Build ASSET in tranche 6 | blocks projects ASSET in tranche(s) 6 |
| DEC-ORPHAN-WBS | orphan WBS project | decided | Re-home the 9 orphan phases to owning project M5V (owner-confirmed 2026-12-27) | blocks the disposition of the 9 orphan WBS phases under project id 01a261bc-c5c6-7f96-a596-26dae0a56d1c (A3 records cancel-pending-owner; the skeleton carries none of them) |
| DEC-PROBES | probes | decided | Register the 3 untranched snapshot rows as projects (need tranche, WBS and owner — derive from A3 and flag for confirmation) | blocks the A4 archive disposition of the 3 untranched snapshot rows: BLOG-B-023-VISUAL-MANAGEMENT-VISIBLE-WITHOUT-ASKING, OPENPLANNER-V2-DEMO-PACKAGE-ASSE, PROCESS-FLOW-PROBE-2026-12-24 |
| ADR-0043-1 | GitHub Project topology | decided | One Projects v2 board per project | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 1) |
| ADR-0043-2 | anchor issue | decided | Required work-package anchor issue | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 2) |
| ADR-0043-3 | branch convention | decided | wp/<project-key>-<wp8>-<slug> branch convention | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 3) |
| ADR-0043-4 | GitHub Projects v2 write route | decided | GitHub App org Projects permission | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 4) |
| ADR-0043-5 | merge-queue ruleset and ADR adoption | decided | Merge queue HEADGREEN/build-1 + Claude architect agent signs ADR adoption | blocks the delivery-lineage projection and the work-package/task mapping in the Phase B scope baselines (ADR 0043 decision 5) |
| OD-49 | REMED — Programme remediation | decided | Record the REMED project as an owner decision — REMED — Programme remediation, tranche 0, C-04, 11 work packages | admits the REMED project and its 11 work packages in tranche 0 under C-04 |
| OD-50 | 2013 The Researcher project registration | decided | As its own project (2026-12-31) | registers the existing project 2013-THE-RESEARCHER-TOOL-SCHEMAS in tranche 0 |

Sources: the 16 A1 owner-confirmation rows (`docs/plans/owner-direction-register-2026-12-26.md`
§3: OD-01, OD-14, OD-22, OD-27, OD-33–OD-44); the named plan decisions (M2 = OD-14, M6 =
OD-22, M3 deferral, M7, W1, ASSET, orphan WBS project, probes); and ADR 0043's 5 open
decisions (PR #3804 head `b9d6b7a854`). The research capability code merged in PR #3720
while OD-34 remains a pending capability-placement decision.

## 6. Before and after (measured)

| Metric | Before | After |
|---|---:|---:|
| Traced projects re-baselined | 80 | 87 |
| Untranched snapshot rows dispositioned | 3 | 3 |
| Projects with ≥1 work package | 12 | 87 |
| Projects without a work package | 71 | 0 |
| Work packages | 54 | 323 |
| Deliverables | 71 | 87 |
| Benefit projects without a deliverable | 6 | 0 |
| WBS phases | 18 | 174 |
| Orphan WBS phases | 9 | 0 |
| Dependency edges | 203 | 203 |
| Typed `needs` edges | 175 | 203 |
| Untyped edges | 28 | 0 |
| Tranche inversions | 0 | 0 |
| Same-tranche edges | 6 | 0 |
| Claimed-status violation clusters | 3 | 0 |
| Claimed-status violation edges | 8 | 0 |
| Tranches | 18 | 14 |
| Capabilities scheduled per tranche | 0 | 24 |
| Benefit records scheduled per tranche | 0 | 14 |
| Owner decisions pending (recorded) | 0 | 0 |

Before counts are recomputed from the committed snapshot extract and seed; after counts are
recomputed by `scripts/check-remediation-plan.py` from the plan itself. The 3 claimed-status
violation clusters before were M6→M3/M4, M8→M4 and M7→M3/M4/M5* (8 edges); after they are
zero by construction because every prerequisite is in a strictly earlier tranche.

### Evidence commands

| Command | Result |
|---|---|
| `python3 -I scripts/check-remediation-plan.py --check` | exit 0 — `ok: remediation plan clean` |
| `python3 -I scripts/check-remediation-plan.py --self-test` | exit 0 — `ok: self-test` (inversion, untyped edge, cycle, orphan phase, project without WP, missing requirement/output/benefit trace, duplicate owner, decided decision, before/after drift) |
| `python3 -I scripts/check-architecture-trace.py --check` | exit 0 — the A2 trace matrix is unchanged and clean |
| `bash scripts/ci/tests/architecture_trace_matrix.sh all` | exit 0 — all A2 scenarios ok |
| `bash scripts/ci/tests/remediation_plan.sh all` | exit 0 — REPLAN.1–REPLAN.7 ok |
| `bash scripts/ci/early-gate.sh` | exit 0 |
| `bash scripts/ci/gate-affected.sh` | exit 0 (diff-scoped pre-PR gate) |

## 7. What A3 does not do (A4)

No governed write: the plan artefact is the proposal A4 records through change control —
projects, tranches, architecture contracts, WBS skeleton, scope baselines and benefit links.
The owner decisions in §5 are recorded decided on 2026-12-27; A4 records the re-baseline live and
authorises tranche 0.