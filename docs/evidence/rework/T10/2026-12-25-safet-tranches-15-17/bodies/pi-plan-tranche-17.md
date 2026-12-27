# PI plan - tranche-17

## Objectives

Tranche 17 (`01a29281-cf55-7e8a-82bb-903f1b6a28e5`, name `Tranche 17 - Architecture buildout`) is `authorised` (`authorised_at` `2026-12-21T20:42:25.957917Z`, `authorisation_review_id` `01a29a57-6339-7860-bf80-284235ea0fd9`) and carries 5 projects: `ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM` and `ARCH-PRINCIPLES`, all `active` (counted from `programme.json` `projects` filtered to the tranche id).

Recorded entry criteria: "the owner-authorised architecture buildout follows the 2026-12-19 architecture decisions (#3100) and the TOGAF architecture capability precedence; the 29 architecture units are opened and wave 1 (#3146-#3149) is in flight". Recorded exit criteria: "every project milestone is met with published evidence: Preliminary foundations complete, PF-1 v5 and citation truth published, capability catalogue and data truth live, Motivation/Strategy model core bound and traced, Phase B business layer and strategy artefacts authored, and the live ADM gate enforced; the review records continue, pause or stop".

| Project | Status | ADM phase | Desired outcome |
|---|---|---|---|
| `ARCH-BIZ` ARCH-BIZ - Phase B business layer, strategy artefacts & live ADM gate | active | B | The Phase B business layer and adopted strategy artefacts are authored; the live ADM gate and Preliminary approval govern the programme's architecture projects; the four T9 board and contracts P1 findings are delivered by one open unit. |
| `ARCH-DATA` ARCH-DATA - Capability catalogue, data truth & portfolio | active | C | The capability catalogue is the authoritative tenant-scoped planning and reporting surface; strategy/campaign anchors are enforced, the retired duplicate table is dropped and the architecture lives in the database. |
| `ARCH-MODEL` ARCH-MODEL - Motivation & Strategy model core and trace | active | A | The programme Motivation/Strategy model core is published, validated, traceable through benefits.trace, bound to active capabilities, campaigns, benefits and strategy sets, and surfaced through skill and console views. |
| `ARCH-PRELIM` ARCH-PRELIM - Preliminary foundations, governance & harness | active | Preliminary | The architecture capability's Preliminary foundations are complete and evidenced: a chartered Design Board and published governance procedures, enforced contract chain and waiver PDCA cycle, hardened maturity/skills surface, published RCDA procedures with an architecture runway backlog, harness skills and runtime agent wiring, mandatory artefact metadata enforcement, and closed ADM phase coverage gaps. |
| `ARCH-PRINCIPLES` ARCH-PRINCIPLES - PF-1 v5 principles & citation truth | active | Preliminary | PF-1 v5 is the single governed principles catalogue; every citation, derivation and compliance review resolves to the AP-## vocabulary and evidence truth is enforced on the phase gate. |

## Plan

The deliverables materialised for tranche-17 are the open WBS rows recorded per carrying project: 39 rows, 28 `work_package` and 11 `milestone`, all `open` (computed from `msp.json` `wbs_nodes` filtered to the five tranche-17 project ids).

| Project | WBS node | Kind | Status | Title |
|---|---|---|---|---|
| `ARCH-BIZ` | `01a29286-336b-7d6a-871e-dc2119aa6e84` | work_package | open | P5.M1.1 - adopt the Phase B Business layer in C-U9/C-U6 with new roles, RACI and bound views (P-BA-01/02/03/04/08) (#3111) |
| `ARCH-BIZ` | `01a29286-3c13-7663-ad8c-d8e7940a02df` | work_package | open | P5.M1.2 - extend the profile with the plateau kind and transition/Implementation & Migration elements (Table B #7) (#3115) |
| `ARCH-BIZ` | `01a29286-451c-77cd-b3bb-10eb831f1d1d` | work_package | open | P5.M1.3 - author the adopted Table C strategy artefacts - BMC, three-horizon, SWOT/Balanced Scorecard, workshop sequence, Enterprise Continuum and industry templates (#3116) |
| `ARCH-BIZ` | `01a29286-4e4f-78a0-ba00-63b54840e628` | work_package | open | P5.M1.4 - author the OUT catalogue, keep both OUT-04 goal edges and run the source-grounded edge pass (GAP-06/GAP-08) (#3119) |
| `ARCH-BIZ` | `01a29286-57bf-7520-8eb0-175910c847dc` | work_package | open | P5.M1.5 - author the architecture KPI set, capability heat-map criteria and Goal/Objective/Service view (P-BA-05) (#3121) |
| `ARCH-BIZ` | `01a29286-604c-7f58-9cf3-b108d442465a` | work_package | open | P5.M2.1 - apply the ADM phase gate and Preliminary approval on the programme's architecture-governed projects (#3137) |
| `ARCH-BIZ` | `01a29286-690d-7b02-a1cf-599eed95b1bd` | work_package | open | P5.M2.2 - T9 board and contracts owns the four P1 findings v1-p81-4, v1-p81-5, v1-w2a-3 and v1-w2a-4 (#3067) |
| `ARCH-BIZ` | `01a29284-ef14-7fa9-a725-6e905f091ab5` | milestone | open | M1 - Phase B business layer and strategy artefacts authored |
| `ARCH-BIZ` | `01a29285-2880-72a0-a252-d6ef135d87a8` | milestone | open | M2 - Live ADM gate enforced and T9 closure findings delivered |
| `ARCH-DATA` | `01a29285-c3d5-7bb4-bd5c-80ade6d877a4` | work_package | open | P3.M1.1 - C-U1 domain vocabulary 9->7 and DB-truth 21-capability catalogue (0232) (#3147) |
| `ARCH-DATA` | `01a29285-cd84-7454-a61c-e1862ba04dd7` | work_package | open | P3.M1.2 - database-is-the-truth refactor - drop the capability seed import, add the trace meta column, drop business_capability, archive the retired seed script and fold DP-1...DP-13 (R-02/R-04/R-12/R-14/R-15/R-16/R-17) (#3117) |
| `ARCH-DATA` | `01a29285-d715-7adf-8335-b14811d6fd6d` | work_package | open | P3.M1.3 - C-U0 capability definition reconciliation docs, SPEC 8.2/D79 and framework map re-point (#3150) |
| `ARCH-DATA` | `01a29285-e0cc-769d-b293-afe50696f170` | work_package | open | P3.M2.1 - C-U4 0226 join anchors, strict campaign.create and campaign.get\|list (#3159) |
| `ARCH-DATA` | `01a29285-ea4c-785b-9895-03addbc3d138` | work_package | open | P3.M2.2 - DU4 contract migration 0228 drop business_capability (#3165) |
| `ARCH-DATA` | `01a29284-5131-7813-a75e-aaac584b8498` | milestone | open | M1 - Capability catalogue and data truth live |
| `ARCH-DATA` | `01a29284-78d2-73d6-b727-2a622a92045f` | milestone | open | M2 - Strategy anchors and legacy contract convergence |
| `ARCH-MODEL` | `01a29285-f697-74db-8ee7-ab502082c3df` | work_package | open | P4.M1.1 - C-U2 trace_link END_TYPES 10->18 and trace meta column (0233) (#3148) |
| `ARCH-MODEL` | `01a29285-ffca-78c9-b9b5-2f20145c8c58` | work_package | open | P4.M1.2 - C-U3 model-backed ADM artefacts, phase-gate staleness and Board subject_kind=model (#3149) |
| `ARCH-MODEL` | `01a29286-0896-7bee-9824-e7213c6365d2` | work_package | open | P4.M2.1 - C-U9 publish the programme Motivation/Strategy model core (COA/VS/ST/21 capabilities/AP-01...AP-20) (#3151) |
| `ARCH-MODEL` | `01a29286-111d-79d1-ac9c-b85a11a7746c` | work_package | open | P4.M2.2 - C-U5 benefits.trace read and benefit_link text-ref resolution (#3160) |
| `ARCH-MODEL` | `01a29286-19b2-78a6-a668-8caa5d7ac047` | work_package | open | P4.M3.1 - C-U7 strategy-architect skill, viewpoints and allowlist tests (#3162) |
| `ARCH-MODEL` | `01a29286-225f-7b5a-8844-acd37b120b75` | work_package | open | P4.M3.2 - C-U8 console Motivation & Strategy tab, benefit rail and Playwright (#3163) |
| `ARCH-MODEL` | `01a29286-2ad6-7b9b-9a90-900a405105ac` | work_package | open | P4.M3.3 - C-U6 bind published model to campaigns, benefits and strategy sets with live authoring, mirror and binding check (#3164) |
| `ARCH-MODEL` | `01a29284-93c6-735c-b5cb-c2459e1dd554` | milestone | open | M1 - Model-backed ADM artefacts and trace bridge |
| `ARCH-MODEL` | `01a29284-aefa-78ec-bf45-0937b4422a88` | milestone | open | M2 - Programme Motivation/Strategy model core and benefit trace |
| `ARCH-MODEL` | `01a29284-cac9-70b7-a2ee-aef6ec089127` | milestone | open | M3 - Strategy skill, console and model binding |
| `ARCH-PRELIM` | `01a29285-63db-7537-923e-1a3f220f19c7` | work_package | open | P1.M1.1 - complete the architecture governance baseline - Design Board, procedures, contract chain and waiver PDCA (#3153) |
| `ARCH-PRELIM` | `01a29285-7014-71e5-989b-67a38bea59b3` | work_package | open | P1.M1.2 - harden the maturity and skills assessment surface - duplicate group, maturity plan, job linkage and owner (#3154) |
| `ARCH-PRELIM` | `01a29285-7ba5-7230-9190-10280b0161d1` | work_package | open | P1.M1.3 - publish the RCDA procedure drafts and exercise the architecture runway backlog (#3155) |
| `ARCH-PRELIM` | `01a29285-859b-7762-948c-750832b070b1` | work_package | open | P1.M1.4 - give the Preliminary foundations their Claude Code harness skills and runtime agent-layer wiring (#3156) |
| `ARCH-PRELIM` | `01a29285-8f6b-718a-ba93-fc8d3fb874a7` | work_package | open | P1.M2.1 - enforce the mandatory artefact metadata in the C-02/C-U3 artefact unit (#3152) |
| `ARCH-PRELIM` | `01a29285-990e-7914-82a4-ec9b28887f7d` | work_package | open | P1.M2.2 - close the ADM phase coverage gaps - Phase D, Phase E, Phase H and Phase A content (#3157) |
| `ARCH-PRELIM` | `01a29283-ca0b-77f4-bee7-ef687407ebb1` | milestone | open | M1 - Preliminary governance and capability baseline complete |
| `ARCH-PRELIM` | `01a29284-08ce-772c-b69a-9d024a4f4f1b` | milestone | open | M2 - Artefact metadata and ADM phase coverage enforced |
| `ARCH-PRINCIPLES` | `01a29285-a3a2-75b5-9ef4-319f28a55b44` | work_package | open | P2.M1.1 - P-U1 re-author PF-1 v5 principles catalogue (AP-01...AP-33) with repo re-key (#3146, absorbs #3158) |
| `ARCH-PRINCIPLES` | `01a29285-aed5-7357-bf53-3bd7321e4864` | work_package | open | P2.M1.2 - refactor compliance reviews that cite old P# IDs from written reports into GitHub issues (R-03) (#3120) |
| `ARCH-PRINCIPLES` | `01a29285-ba79-71f6-bf67-2b16f1f39799` | work_package | open | P2.M2.1 - P-U3 derivation/realization refresh, phase-gate refusal and evidence truth (#3161) |
| `ARCH-PRINCIPLES` | `01a29284-23ea-73f0-97d5-99ac2b445fc8` | milestone | open | M1 - PF-1 v5 published and citations re-keyed |
| `ARCH-PRINCIPLES` | `01a29284-3f91-7ee5-8902-30498a255185` | milestone | open | M2 - Derivation, realization and evidence truth |

## WSJF order

Every tranche-17 WBS row records the four typed WSJF inputs as business value 0, time criticality 0, risk reduction 0 and job size 1 (sums over the 39 rows: 0, 0, 0, 39; computed score 0.0 per row from (0 + 0 + 0) / 1; computed from `msp.json` `wbs_nodes` filtered to the five tranche-17 project ids). With equal recorded scores, the order is the recorded WBS sequence per project (M1, M2, M3 as titled) and the wave sequence in the canonical plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` (waves 1 to 4; critical paths P-U1 -> C-U0 -> P-U2 -> P-U3, C-U2 -> C-U9 -> C-U4 -> C-U5 -> C-U7 -> C-U6 and C-U1 -> C-U9 -> C-U4).

## Capacity and WIP

Carrying work in progress measured in the installed snapshot: 5 projects - 5 active (`ARCH-BIZ`, `ARCH-DATA`, `ARCH-MODEL`, `ARCH-PRELIM`, `ARCH-PRINCIPLES`), 0 draft, 0 paused (counted from `programme.json` `projects` filtered to the tranche id). Open WBS rows: 39. No PI cadence row for tranche-17 is recorded in the installed snapshot (`msp.json` `cadences` filtered to `meta.tranche_number` 17 = 0 rows); the capacity statement is the measured carrying-project WIP above.

## Evidence

- Tranche 17 row `01a29281-cf55-7e8a-82bb-903f1b6a28e5`: state `authorised`, `authorised_at` `2026-12-21T20:42:25.957917Z`, `authorisation_review_id` `01a29a57-6339-7860-bf80-284235ea0fd9`, in `docs/design/data/msp.json`.
- Project rows: `ARCH-BIZ` `01a29282-a9f9-7212-8798-0311e8be4fc7`, `ARCH-DATA` `01a29282-637c-76e6-8ce2-c2f8c39a71f4`, `ARCH-MODEL` `01a29282-86e1-788b-8aaf-0b0dae1aa37d`, `ARCH-PRELIM` `01a29281-ea0a-765f-8ef6-2b5f0d015b7e`, `ARCH-PRINCIPLES` `01a29282-42d1-725f-b781-b520b50b6b6b`; all `active`.
- WBS nodes and states: `msp.json` `wbs_nodes`; 39 rows (28 `work_package`, 11 `milestone`), all `open`; plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.
- No `architecture.json` contract, artefact or compliance-review row and no `project_baselines` row is recorded for the five tranche-17 project ids in the installed snapshot (each filter = 0 rows).
- Audit issue #2890 (T10 SAFe cadence and MSP tranches); packages `pi_plan_missing:tranche-17`, `pi_objectives_missing:tranche-17`, `pi_cadence_missing:tranche-17`, `backlog_refinement_missing:tranche-17`; acceptance `acceptance/programme/T10.toml`.

## Dependencies

No cross-project dependency edge is recorded for the five tranche-17 projects in `msp.json` `project_dependencies` or in project `meta.depends_on` (both filtered to the five project ids = 0 rows). The dependency order is the one recorded in the canonical plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`: waves 1 to 4 with critical paths P-U1 -> C-U0 -> P-U2 -> P-U3, C-U2 -> C-U9 -> C-U4 -> C-U5 -> C-U7 -> C-U6 and C-U1 -> C-U9 -> C-U4.

## Backlog refinement

No refinement cadence row for tranche-17 is recorded in the installed snapshot (`msp.json` `cadences` filtered to `meta.tranche_number` 17 = 0 rows); the tranche-17 backlog is the 39 open WBS rows listed under Plan, refined through the canonical plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md` and the linked unit issues recorded in the WBS titles.

## Links

- Programme project `P0` `01a1dcb8-d24b-76de-b901-56fd56e001bc`; tranche 17 `01a29281-cf55-7e8a-82bb-903f1b6a28e5`.
- Plan: `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.
- PI objectives: PI Objectives - tranche-17 (published 2026-12-25; recorded in `docs/evidence/rework/T10/2026-12-25-safet-tranches-15-17/journal.md`).
- Acceptance: `acceptance/programme/T10.toml`; evidence `docs/evidence/rework/T10/`.
