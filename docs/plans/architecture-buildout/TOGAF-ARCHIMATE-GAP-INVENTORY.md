# TOGAF / ArchiMate feature inventory — measured 2026-12-22

**Question (owner, 2026-12-22):** are there still a lot of TOGAF / ArchiMate features to
implement in conveyor — and if not, focus on the split of architecture roles (strategic,
enterprise, programme, solution) and the line-management / change-management architecture
capabilities.

**Method.** Every row below cites the committed source or recorded decision it is measured
from at `lane/architecture-buildout` (first measured at HEAD `1d904f54fc`; re-measured and
completed in session 18, 2026-12-22: the 29-kind ArchiMate deferral was lifted and the registry
matrix transcribed, the architecture roles activated, and the Phase D artefact types seeded —
see §6). Nothing is inferred from a plan where the code or record can be read directly. The
classification is one of:

| Class | Meaning |
|---|---|
| `built` | present in the tree and statically covered by a test or harness |
| `decided-deferred` | deliberately out of scope by a recorded owner decision (not a gap) |
| `live-pending` | built, but its live act (publish/approval/live row) has not run |
| `absent-buildable` | genuinely absent and buildable locally without a live act |

## 1. Answer at a glance

| Surface | State | Class |
|---|---|---|
| ArchiMate 3.2 element kinds | **all 61** registry concepts in the profile across 8 layers (the 29-kind deferral lifted by owner decision 2026-12-22) | `built` |
| ArchiMate 3.2 relationship legality | 11 relationship kinds; the ArchiMate 3.2 registry relationship matrix transcribed (`RELATIONSHIP_MATRIX`, 11,443 allowed triples over the 61 × 11 × 61 grid, `relationship_allowed`; ruleset version 2) | `built` |
| ArchiMate views / viewpoints | 2 view kinds (`diagram`, `archimate_view`); the 25 registry viewpoints catalogued (`crates/domain/src/profile/viewpoints.rs`, snapshot `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/`, all 25 mapped to seeded conveyor keys — 0 GAP, the 13 formerly open viewpoints seeded by migration 0286), 5 authored strategy viewpoints in `archimate-modeller`, pinned by `crates/domain/tests/profile_viewpoints.rs` | `built` |
| ArchiMate exchange | `models.export_xmi`, `models.import_xmi`, `models.export_bpmn` (`crates/actions/src/model/exchange.rs`) | `built` |
| TOGAF ADM phases Preliminary…H | phase gate, `architecture.phases_advance`, phase artefacts, tailored profile (`architecture.profile_tailor`) | `built` |
| TOGAF governance | Architecture Board, 4 contract kinds, 6 compliance levels, waivers + PDCA review calendar, iterations, maturity (9 dims), skills framework (7 cats), repository search | `built` |
| TOGAF artefact standard | 64 seeded `artifact_type` rows (`crates/store/src/architecture.rs`, `seed_standard_tx`; six Phase D types added by migration 0285 on 2026-12-22, 17 diagram/Preliminary rows added by migration 0286 on 2026-12-23), mandatory metadata standard + taxonomy | `built` |
| ADM phase content (A/B/C/D/E/F/G/H/Preliminary) | authored (#3157): phase D/E/H/A artefacts (2026-12-22 session 19), F/G/Preliminary/C artefacts (2026-12-22 session 20) and Phase B capability/view content (2026-12-22 session 21), with **53 recorded GAP rows — 42 closed and 11 open live-pending** after the session-30 live acts (2026-12-25: 31 architecture artefacts approved, ADM-A-GAP-01 SoAW and ADM-H-GAP-02 RfAW approved, closing ADM-A-GAP-01, ADM-A-GAP-06, ADM-C-GAP-05, ADM-D-GAP-04, ADM-E-GAP-09, ADM-H-GAP-04, ADM-P-GAP-04, ADM-P-GAP-05, ADM-P-GAP-07; the 11 open are ADM-B-GAP-02, B-GAP-04, C-GAP-07, F-GAP-03, F-GAP-04, G-GAP-05, G-GAP-06, G-GAP-07, H-GAP-01, H-GAP-02, P-GAP-06; evidence `docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`) | `built` content / `live-pending` rows |
| Architecture procedures | 14 procedure drafts `PR-ARCH-01…14` (96 steps, 55 scenarios) in `docs/plans/procedures/architecture-and-pm-procedures.md` | authored drafts / `live-pending` publication |
| ArchiMate model content | 143-element programme target model; 156-element programme strategy model; 164-element business model; 37-element CONVEYOR-TECHNOLOGY Phase D model (17 relationships, 3 bound Phase D views, 2026-12-22); 5 bound views | `built` / model publish `live-pending` |
| **Architecture role split & capabilities** | six active bound architecture roles — `strategic_architect`, `enterprise_architect`, `domain_architect`, `programme_architect`, `system_architect`, `solution_architect`; line-management and change-management capability packs with their own procedures and artefact standards (LMA-AS-1 / CMA-AS-1) | **`built`** — role split `e7dcfc43d1`, runtime activation session 18 (§4) |

**Conclusion.** The TOGAF / ArchiMate surface is built. The two items that were absent or
deferred on 2026-12-22 — the **29 deferred ArchiMate kinds + relationship matrix** and the
**architecture role and capability split** — were both built in sessions 17–18 (owner decision
2026-12-22): the profile now carries all 61 kinds and the registry matrix (`scripts/ci/tests/
archimate_profile_full.sh`), the role split landed in `e7dcfc43d1`, and the three remaining
architecture roles were activated (21 bound / 5 governance-only / 12 standby; §4). What stays
open is live pending (publication, approvals, live re-seed) and the recorded ADM content gaps
(§3, §6).

## 2. ArchiMate 3.2 surface

### 2.1 Element kinds — all 61 (owner decision 2026-12-22; 61 element kinds / 11 relationship kinds)

Source: `crates/domain/src/profile/archimate.rs` `ELEMENT_KINDS`; pins
`crates/domain/src/profile/mod.rs` tests and `scripts/ci/tests/archimate_profile_full.sh`
ARCHPROF.1.

| Layer | In profile | Notes |
|---|---|---|
| Business | 13 | incl. the 7 previously deferred (`business_collaboration`, `business_interface`, `business_interaction`, `business_event`, `contract`, `representation`, `product`) |
| Application | 9 | incl. the 5 previously deferred (`application_collaboration`, `application_function`, `application_interaction`, `application_process`, `application_event`) |
| Technology | 13 | incl. the 9 previously deferred (`device`, `technology_collaboration`, `technology_interface`, `path`, `communication_network`, `technology_function`, `technology_process`, `technology_interaction`, `technology_event`) |
| Physical | 4 | the whole physical layer (`equipment`, `facility`, `distribution_network`, `material`); `Layer::Physical` added |
| Strategy | 4 | — |
| Motivation | 10 | incl. `constraint`, `meaning`, `value` |
| Implementation & Migration | 5 | `work_package`, `deliverable`, `implementation_event`, `plateau`, `gap` |
| Composite / other | 3 | `grouping`, `location`, `junction` |

Every one of the 61 registry concepts is in profile; none is invented (test
`every_registry_kind_is_in_profile_and_none_is_invented`). `ArchimateModeller`'s XMI element
type table maps all 61 (`ARCHPROF.3`).

### 2.2 Relationships — 11 kinds, the registry legality matrix

Source: `crates/domain/src/profile/archimate.rs` `RELATIONSHIP_KINDS`, `MATRIX_TARGETS`,
`RELATIONSHIP_MATRIX`, `relationship_allowed`; `crates/domain/src/validate.rs`
(`RelationshipRule::Matrix`); `scripts/ci/tests/archimate_profile_full.sh` ARCHPROF.2.

- 11 relationship kinds: `composition`, `aggregation`, `assignment`, `realization`, `serving`,
  `access`, `influence`, `triggering`, `flow`, `specialization`, `association`.
- Legality: the ArchiMate 3.2 registry relationship matrix (`archimate-3.2/archi-5.10.0`,
  transcribed from the Archi source `relationships.xml`), 671 `(source, relationship)` rows,
  **11,443 allowed triples** over the 61 × 11 × 61 grid, enforced by
  `relationship_allowed(relationship, source_kind, target_kind)` — replacing the 2026-12-19
  permissive same-layer stance. `ruleset_version` `2`.
- **Legacy models — re-authored 2026-12-22 (session 19, owner decision).** 42 projects' committed
  source models (47 files) authored under ruleset version 1 carried **244 matrix-illegal edges**
  (measured 2026-12-22 after the CONVEYOR-PLATEAU conversion). The owner decided to re-author
  them under the matrix: the 244 edges were converted in place to matrix-legal kinds (12 edges
  reversed; mapping table `docs/plans/architecture-buildout/LEGACY-MODEL-REAUTHOR-2026-12-22.md`),
  and `LEGACY_PERMISSIVE_MODELS` (the exact-path exemption) is removed from
  `scripts/model-artefacts.py` — the matrix is enforced on every committed `*.archimate.json`
  (124 model files, 0 illegal edges after). The live rows and the `docs/evidence/asset-authoring/`
  journals still record the historical ruleset-version-1 content; re-publishing is live-pending.
  After the CONVEYOR-PLATEAU fix (23 `plateau -[aggregation]-> work_package|deliverable` edges
  converted) the legacy files held 244 illegal edges in 47 files (267 in 48 before that fix).
  The runtime validator enforces the matrix on every model it validates.

### 2.3 Views, viewpoints, exchange, render

- View kinds: `diagram`, `archimate_view` (`archimate.rs:216`); no ArchiMate named diagram kinds.
- Viewpoints: all 25 ArchiMate 3.2 registry viewpoints are catalogued (`crates/domain/src/profile/viewpoints.rs`) and name a seeded conveyor key, 0 GAP (the 13 formerly open keys were seeded by migration 0286). The `archimate-modeller` skill's `### Viewpoints` tables carry the 5 strategy
  viewpoint keys (`stakeholder_map`, `driver_goal_objective`, `business_capability_map`,
  `value_stream_map`, `benefits_diagram`), the three Phase D technology-layer keys
  (`platform_decomposition`, `processing`, `environments_locations`), and the authored edge rows for the 13 new standard viewpoints; every edge row is checked
  against the ArchiMate 3.2 registry matrix by `crates/domain/tests/profile_viewpoints.rs`.
- Exchange: `models.export_xmi`, `models.import_xmi`, `models.export_bpmn`, `models.render`
  (`crates/actions/src/model/exchange.rs:1-31`).
- Model action surface (measured in `crates/actions/src/model/`): `models.*` 16, `model_elements.*`
  4, `model_relationships.*` 4, `model_views.*` 6, `view_objects.*` 3.

## 3. TOGAF ADM and governance surface

### 3.1 Actions and tables

- `architecture.*` actions: **45** declared in `crates/actions/src/architecture.rs` (artefacts,
  types, profile, iterations, contracts, phases advance, reviews, waivers, board, maturity,
  skills, assessments_remove, repository search).
- Registry census: **1537 served actions** across 221 distinct family prefixes
  (`check-registry-invariants.py --check`; measured 2026-12-26 from `docs/design/data/actions.json`),
  **419 tables / 5264 columns** (`check-data-architecture.py --check`, 326 migration files through
  `0331_tranche_reopen.sql`; next free 0332).
- `artifact_type` rows: **64** seeded in `crates/store/src/architecture.rs` `seed_standard_tx`
  (18 mandatory across Preliminary…H; 46 optional across Preliminary and phases A–D).
- Contract kinds (4): `statement_of_architecture_work` (a), `delivery_contract` (f),
  `statement_of_intent` (g), `request_for_architecture` (h)
  (`docs/plans/architecture/preliminary/governance-baseline.md` §5).
- Compliance levels: 6 (`COMPLIANCE_LEVELS`, `crates/domain/src/architecture.rs`;
  `migrations/0054_architecture.sql:247-279`).
- Waiver + PDCA review calendar: `migrations/0054_architecture.sql:281-306`,
  `0280_waiver_review_calendar.sql`, `0283_waiver_review_calendar_tenant_fk.sql`.
- Architecture Board: `governance_body(kind='architecture_board')`, actions `board_*` /
  `board_sit_*`.

### 3.2 ADM phase content (authored #3157, rows live-pending)

Source: `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` and
`ADM-PHASE-ARTEFACTS.json`.

| Phase | Authored content | Gaps recorded |
|---|---|---|
| Preliminary | principles catalogue AP-01…AP-33, profile, tailored ADM profile, 34-term terminology register, architecture capability project plan (§8) | `ADM-P-GAP-01…03` closed 2026-12-22; `ADM-P-GAP-04/05/07` closed session 30 (live-approved); `ADM-P-GAP-06` open live-pending |
| A Architecture Vision | Statement of Architecture Work (prepared), `stakeholder_map` (8 entries, 11 authored influence edges), `requirements_catalog` (22 entries, RQ types assigned), `driver_goal_objective` (12 entries), `solution_concept` (8 entries) | `ADM-A-GAP-02…05, 07` closed 2026-12-22; `ADM-A-GAP-01, 06` closed session 30 (live-approved) |
| B Business Architecture | capability model, value streams, 64-row artefact standard (#3111/#3151; six Phase D types added 2026-12-22; 17 diagram/Preliminary rows added by migration 0286 on 2026-12-23) | `ADM-B-GAP-01/03` closed 2026-12-22; `ADM-B-GAP-02` open live-pending (optional notation keys not authored); `ADM-B-GAP-04` four artefacts live-approved session 30, business model publish refused 422 (revision cap raised locally to 512 KiB, live publish pending) |
| C Data & Application Architecture | data entity catalogue, application matrices; prepared `conceptual_data` (10), `logical_data` (12) and `data_dissemination` (10) views with the committed-HEAD `f316a34613` measured state (§9) | `ADM-C-GAP-01…04` closed 2026-12-22; `ADM-C-GAP-06` closed locally 2026-12-23; `ADM-C-GAP-05` closed session 30 (live-approved); `ADM-C-GAP-07` catalogue approved, DA-R findings open |
| D Technology Architecture | technology baseline (18), target (12), `technology_standards` (20), `technology_portfolio` (30), `application_technology_matrix` (17 cells), `system_technology_matrix` (13 cells); six Phase D `artifact_type` rows seeded by migration 0285 (2026-12-22); migration 0286 (2026-12-23) seeds the thirteen ArchiMate 3.2 standard-viewpoint rows across phases a/b/c/d/preliminary (including the Technology `physical` viewpoint), two UML diagram types at c/hld and two Preliminary catalogs; `CONVEYOR-TECHNOLOGY` model `docs/architecture/conveyor-technology/` (37 elements / 17 relationships / 3 views: `platform_decomposition`, `processing`, `environments_locations`; session 19 2026-12-22) | `ADM-D-GAP-01`/`02` closed (types seeded); `ADM-D-GAP-03` closed 2026-12-22 (technology model authored); `ADM-D-GAP-04` closed session 30 (7 artefacts live-approved) |
| E Opportunities & Solutions | COA reconciliation (6 closed dispositions), `gap_analysis` (12), `candidate_solutions` (7, 24 realization edges), `project_context_diagram` (14 entries), `benefits_diagram` (14 entries) | `ADM-E-GAP-01…08` closed 2026-12-22; `ADM-E-GAP-09` closed session 30 (4 artefacts live-approved) |
| F Migration Planning | prepared `implementation_migration_plan` catalogue (26 entries: evolution phases 0–4, waves 1–4, measured migration files, plateau roadmap); measured ledger ends `0291_sales_acceptance_invoice_bridge.sql` (285 migration files; §9) | `ADM-F-GAP-01/02` closed 2026-12-22; `ADM-F-GAP-03/04` open live-pending (`F-04` plan artefact approved session 30; plateau content and delivery-contract body authored in the pack; contract request/phases_advance pending) |
| G Implementation Governance | prepared `compliance_review` catalogue (13 entries: six compliance levels, review record, waiver, PDCA calendar, gate refusals, governance baseline, prepared #3185 acts, contract chain) (§7) | `ADM-G-GAP-01…04` closed 2026-12-22; `ADM-G-GAP-05…07` open live-pending (G-06 catalogue approved session 30, reviews/waivers not recorded; G-05 SoI body authored in the pack, Design Board/waiver cycle live-pending; G-07 live coverage 100 of 153) |
| H Architecture Change Management | 7 change triggers, `CHG-01`, `request_for_architecture` prepared, Lean Canvas (9 blocks, 7 sourced) | `ADM-H-GAP-03` closed 2026-12-22; `ADM-H-GAP-04` closed session 30 (2 artefacts live-approved); `ADM-H-GAP-01` open live-pending (payload shape corrected, live baseline_id pending); `ADM-H-GAP-02` RfAW live-approved session 30, Design Board owner placeholders remain open |

**53 GAP rows are recorded across the nine ADM phases (Preliminary, A–H) — 42 closed and 11 live-pending** (2 closed by migration 0285: D-01/02; 30 closed by authored content 2026-12-22: D-03, E-01…08, H-03, A-02…05, A-07, F-01/02, G-01…04, ADM-P-GAP-01…03, C-01…04, B-01, B-03; C-06 closed locally 2026-12-23 by a documentation change; 9 closed by the session-30 live acts 2026-12-25: A-01, A-06, C-05, D-04, E-09, H-04, ADM-P-GAP-04, ADM-P-GAP-05, ADM-P-GAP-07; the 11 open — ADM-B-GAP-02, ADM-B-GAP-04, ADM-C-GAP-07, ADM-F-GAP-03, ADM-F-GAP-04, ADM-G-GAP-05, ADM-G-GAP-06, ADM-G-GAP-07, ADM-H-GAP-01, ADM-H-GAP-02, ADM-P-GAP-06 — are owner/Board live acts; §9). Open-row state: ADM-B-GAP-02 optional Business notation keys not authored; ADM-B-GAP-04 four artefacts approved, business model publish refused 422 at session 30 (cap raised locally to 512 KiB, live publish pending); ADM-C-GAP-07 catalogue approved, DA-R findings open; ADM-F-GAP-03 plateau row content authored in the prepared live-act pack, live rows pending; ADM-F-GAP-04 plan artefact approved, delivery contract body authored in the pack, contract request/phases_advance pending; ADM-G-GAP-05 SoI body authored in the pack, Design Board/waiver cycle live-pending; ADM-G-GAP-06 catalogue approved, reviews/waivers not recorded; ADM-G-GAP-07 live coverage 100/153; ADM-H-GAP-01 payload shape corrected, live baseline_id pending; ADM-H-GAP-02 RfAW live, Design Board owner placeholders; ADM-P-GAP-06 profile tailor pending.

### 3.3 Procedures

`docs/plans/procedures/architecture-and-pm-procedures.md`: 14 procedure drafts
`PR-ARCH-01…14`, 96 steps, 55 scenarios. All are drafts; no procedure row is published by the
lane (T17 authoring route publishes them with a distinct approver). The owner seats follow the
role split in `docs/plans/architecture/architecture-roles-and-capabilities.md` §2–§3:
PR-ARCH-01/02/03/04/06/07/08/14 lead under `enterprise_architect` (line-management,
`line-management-architecture-procedures.md`); PR-ARCH-05/09/10/11/12/13 under
`programme manager` / `solution architect` / `programme architect` (change-management,
`change-management-architecture-procedures.md`), with PR-ARCH-05 naming the programme manager
(with programme/solution architect). `R-H03`/`R-H04` are the same roles by their earlier
responsibility ids.

Evidence/drafts for publication: `docs/evidence/governance-baseline/procedures-publication-prepared.md`,
`docs/evidence/architecture-preliminary/rcda-procedures-publication-prepared.md`.

### 3.4 Model bindings (WP-14, #3164 C-U6)

- `models.traceability` returns `bindings` (`BindingCompletenessOut`): 21 active capabilities,
  3 value streams, campaigns/outcomes/strategy sets; `unbound[]`, `duplicates[]`; element counts
  21/3/14/7/33 (`crates/store/src/model_binding.rs`, `crates/actions/src/model/tools.rs`).
- Committed mirror `docs/architecture/programme/manifest.json`: `status: live-pending`,
  `content_hash: null` — no live `models.publish` has run. CU6.1's live clause is **pending**;
  `scripts/ci/tests/arch_programme_model_bindings.sh CU6.1` prints `LIVE-PENDING` and is not
  recorded as accepted.
- 5 Business-layer views bound in `docs/architecture/conveyor-strategy/manifest.json`.

## 4. The remaining gap: architecture roles and capabilities

**Update (same session, `e7dcfc43d1`).** This section records the pre-split state measured
when the inventory was committed. The role split and the two capability packs landed after it:
`strategic_architect` and `enterprise_architect` active roles + draft `domain_architect`,
skills `strategic-architect` and `enterprise-architect`,
`docs/plans/architecture/architecture-roles-and-capabilities.md`,
`docs/plans/procedures/line-management-architecture-procedures.md` (LMA-AS-1) and
`docs/plans/procedures/change-management-architecture-procedures.md` (CMA-AS-1), harness
`scripts/ci/tests/architecture_roles_split.sh`. The table below is the measurement that
justified that work.

Measured in the seeds and skills:

| Thing | State |
|---|---|
| `seed/organisation.json` architecture jobs | `architect` (active, bound, generic), `solution_architect` (active, bound), `system_architect` (draft), `programme_architect` (draft, standby escalation target), `architecture_board` (draft, governance-only), `guideline_methodologist` (draft) |
| Harness skills | `strategy-architect` (Motivation/Strategy model authoring), `programme-architect`, `solution-architect`, `archimate-modeller`, `architecture-board-operation`, `architecture-maturity`, `architecture-rcda`, `artifact-taxonomy`, `principles-author` |
| Role split (strategic / enterprise / programme / solution) | **absent** — no strategic architect, no enterprise architect, no domain architect; `architect` carries both line and change duties |
| Line-management architecture capability | **absent** as a named capability — no own procedure set, no artifact standard, no role ownership |
| Change-management architecture capability | **absent** as a named capability — no JIT-architecture procedure, no architecture-runway enabler intake procedure, no separate artifact standard |
| Game reference floors | `.worktrees/gemba-cinematic-ui/crates/walk-game/data/building.json`: S2 Strategic 2 (C-level: BMC/OM/GTM), S1 Strategic 1 (Enterprise architecture, Architecture Board), T2 Tactical 2 (Central change office, Portfolio offices), T1 Tactical 1 (Programme offices), O2 (Domain architecture, Solution architecture) |
| Owner direction recorded | `DECISION-REGISTER.md` R-15: line management (continuous) beside the architecture/portfolio/programme/project change machine (non-continuous) |

This was the only `absent-buildable` block of size in the measured surface; it was built in
the same session (`e7dcfc43d1`) as `docs/plans/architecture/architecture-roles-and-capabilities.md`
with its seed, skill, procedure and standard landing (`scripts/ci/tests/architecture_roles_split.sh`).

**Session 18 update (`2a08eeb4a0`).** The three remaining architecture roles are active bound
`internal_agent` roles: `programme_architect` (change-management programme seat),
`domain_architect` and `system_architect` — role texts and allowlists (60/66/56 actions — programme_architect's destructive `trace_links.delete` removed by the audit fix — incl.
`surfaces.show`, no approve/decide), dispositions **21 bound / 5 governance-only / 12 standby**
(38 roles), skills `domain-architect` and `system-architect`, `programme-architect` updated to
the change-management seat, CLAUDE.md § Roles rows, harness-role-skills rows and role-text
evidence (agent_id null, live-pending). `architecture_roles_split.sh` ARCHROLE.1 now asserts the
five roles.

## 5. Formerly deferred items — completed 2026-12-22

Owner decision 2026-12-22 lifted the 2026-12-19 deferral; session 18 built all three:

1. **29 ArchiMate kinds** — `ELEMENT_KINDS` carries all 61 registry concepts across 8 layers
   (`Layer::Physical` added, XMI maps all 61; `ab178a29ed`); `archimate_profile_full.sh` ARCHPROF.1–3.
2. **Relationship-legality matrix** — `RelationshipRule::Matrix` and the transcribed registry
   matrix (671 rows, 11,443 allowed triples, `relationship_allowed`, ruleset version 2); the
   validator and offline checkers consult it (`ab178a29ed`). **Consequence resolved:** 42
   projects' source models authored under ruleset version 1 (244 matrix-illegal edges in 47
   model files measured 2026-12-22, after the CONVEYOR-PLATEAU draft model's 23
   `plateau -[aggregation]-> work_package|deliverable` edges became `association`; 267 in 48
   before) were **re-authored under the matrix on 2026-12-22 (session 19, owner decision)**;
   the former `LEGACY_PERMISSIVE_MODELS` exemption is removed and 0 illegal edges remain in the
   124 committed model files (`LEGACY-MODEL-REAUTHOR-2026-12-22.md`).
3. **Phase D artefact types** — migration `0285_phase_d_technology_artifact_types.sql` and
   `seed_standard_tx` add the six types (41→47; `916ead0796`); ADM-D-GAP-01/02 closed.

Remaining live-pending at session 18 (superseded by the session-20 gap register in §6): publish
the architecture procedures and the live ADM phase artefacts (owner/Board acts, not this
session); `ADM-D-GAP-04` and the A/E/H live rows.


## 6. Session 20 update (2026-12-22)

Re-measured at committed HEAD `46c16f2652` (the catalogue/registry mirrors were regenerated when
migrations `0247`–`0257` landed):

- **ADM Phase F and Phase G content** — commit `71a57e4380` authors the prepared
  `implementation_migration_plan` catalogue (§6, 26 entries) and the `compliance_review` catalogue
  (§7, 13 entries: six compliance levels, review record, waiver, PDCA calendar, gate refusals,
  adopted governance baseline, prepared #3185 acts and contract chain) under `ADMC.4`; no live
  artefact row, contract, approval, review or waiver is claimed.
- **Preliminary and Phase C content** — in `0dbe772032`: Preliminary adds the tailored
  `adm_profile` content (live adopted `conveyor-software-delivery` v3 cited from the 2026-12-10
  receipt), the 34-term terminology register and the architecture capability project plan;
  Phase C adds the prepared `conceptual_data` (10), `logical_data` (12) and
  `data_dissemination` (10) diagram views under the seeded c/hld types and the measured
  committed-HEAD state; checked by `ADMC.5`.
- **Gap register now 49 rows — 30 closed, 19 live-pending**: the prior 24 rows (17 closed, 7
  live-pending) plus Phase F 4 (`ADM-F-GAP-01/02` closed, `03/04` live-pending), Phase G 7
  (`ADM-G-GAP-01…04` closed, `05…07` live-pending), Preliminary 7 (`ADM-P-GAP-01…03` closed,
  `04…07` live-pending) and Phase C 7 (`ADM-C-GAP-01…04` closed, `05…07` live-pending). The two
  harnesses are `scripts/ci/tests/adm_phase_coverage.sh ADMC.4` and `ADMC.5`, with
  `05-model/check_adm_phases.py`.
- **ArchiMate matrix cross-check** — commit `4e7f26ad97`: independent cross-check of the
  transcribed registry matrix against the local registry source found **0 mismatches over 61
  kinds / 11 relationships / 671 rows / 11,443 triples**; the snapshot and report are in
  `docs/evidence/architecture-buildout/archimate-matrix-crosscheck-2026-12-22/`, checked by
  `scripts/ci/tests/archimate_matrix_crosscheck.sh ARCHMTX.1` and `ARCHMTX.2`.
- **Prepared Board-pending maturity re-assessment** — commit `96641cac87`:
  `docs/evidence/architecture-preliminary/maturity-reassessment-2026-12-22.md` records nine
  dimensions with proposed scores, the recorded 2026-11-19 baseline and a prepared,
  Board-pending status (no approval, adoption or live `architecture_maturity` row claimed),
  checked by `scripts/ci/tests/arch_maturity_reassessment.sh MATR.1`.
- **Measured counts at HEAD `46c16f2652`**: **1273 served actions** across **219 distinct family
  prefixes** (`docs/design/data/actions.json`); **339 tables in 13 bounded contexts**, 4221
  columns, 28 core entities, 1645 glossary terms, 13 `tenancy_allowlist` tables (326 force-RLS,
  13 none), 789 foreign-key relationships on 301 entities, lifecycle 233 mutable / 97
  append-only / 9 configuration; 253 committed migration files ending
  `0257_locale_catalog.sql` (`migrate.rs` vector pin 257, next free 0258). Coverage sums:
  151 table sightings across 32 projects, 441 action declarations across 34 projects and 57
  module sightings across 34 projects.

## 7. Session 22 update (2026-12-22)

Capability depth, prepared live-act payloads and the Stream D refresh after the session-21 integration
(`46c16f2652`); all local, no push, no live rows.

- **Strategic-artefact output standard** — commit `8d8b80fb91`: `seed/output-standard.json` 86 → **93
  categories**, adding the seven LMA-AS-1 strategic-artefact categories (`business-model-canvas`,
  `target-operating-model`, `go-to-market`, `three-horizon-planning`, `enterprise-continuum`,
  `swot-balanced-scorecard`, `strategic-workshop-sequence`) with grounded templates (unanswered cells
  explicit GAP, `due: false`), standards-coverage entries, LMA-AS-1 and design-doc pins; harness
  `architecture_roles_split.sh ARCHROLE.LMA.4` with fail-closed fixtures. The recorded #3116 Table C
  category gap is closed locally; no live output/artefact row is claimed.
- **ArchiMate 3.2 standard viewpoints** — commit `6856039df9`: all **25 registry viewpoints**
  catalogued (snapshot `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/`, ruleset
  `archimate-3.2/archi-5.10.0`, source sha256 `8f4494b0…`): allowed concepts per viewpoint, 12 mapped
  to existing conveyor rows (10 seeded diagram keys; 2 non-diagram rows: `stakeholder_map` matrix,
  `driver_goal_objective` catalog), 13 explicit GAP (8 no seeded key, 5 exact-name/partial GAP), edge kinds governed by the profile matrix
  (registry `allowed_relationships: []`, none invented); `profile_viewpoints.rs` 25-viewpoint test;
  harness `archimate_viewpoints.sh` ARCHVP.1–3 with tampered-edge negative fixtures.
- **Prepared live-act payloads** — `3ee910e32e`: 18 re-author payloads
  (`p-series-refactor/re-authors/`, #3299–#3316) rewriting only retired SPEC §3 P-id citations through
  `crosswalk.spec_v2_s3` (S06c/S16 replay text explicit GAP), harness REF.3; `d633faeb08`: R-04
  capability-catalogue adoption measured satisfied by committed sources at HEAD (#3298; pack +
  harness R04.1–2); both live DB verification pending, no live claim.
- **Stream D** — origin/main merged (`589399e610`); compile fixes `e9c55835ea` (two session-21 Rust
  errors surfaced by the cargo-guard build); `served-spec.lock.json` refreshed from the cargo-guard
  binary (`e61a61cec9`, 1292 → **1328 operations**, `--check` 0); walk census re-frozen
  (`d3a44baca4`, **87 routes / 1273 actions**, 5 new session-21 routes surfaced as walk destinations
  with specs/features/game rows, 30 exemptions); claims ledger rebuilt (`47c15e398f`, 3661 rows, 30 new
  action rows, 227 residuals); design-pack DATA **335 commands** (111/112/112) incl. R04/ARCHVP/REF/
  ARCHROLE (`4fec94bec2`); count pins refreshed (`8c0fd9e601`, 253 migrations / 339 tables / 1273
  actions); GEMBA-WALK gate re-recorded on a fresh local stack (`b25ec07b94`, 55/55); docs/pack fixes
  `a01364a0bc`, `56340dd3ff`.
- **Independent audit** — validator-deep on the session-22 diff: PASS-WITH-FINDINGS; the two medium
  stale-count findings (data-maturity-roadmap §2.2, programme-architecture) and the re-author wording
  low were closed in `56340dd3ff`; remaining notes are documented (ARCHVP.1/R04.1 fixture strength) or
  live/CI pending.
- **Still open (live/CI pending, unchanged)**: 21 live-pending ADM gap rows; model/ADM publications and
  Board re-assessment; ADR-0042 live seed (3 design-pack reds: register_review, seed_adr_register,
  record_hygiene); RUP-SHORTCUT.6 T16/T2/T4 gate evidence stale after session-21 code changes
  (gate-evidence.yml `--run` on GitHub at ship time); Rust compile/tests via preflight; migrations
  0247–0266 not executed; procedures/agent rows/live artefacts not published.

## 8. Session 23 update (2026-12-22)

Modelling capability, diagram-development procedures and alignment; local only, no push, no live rows.

- **Modelling-surface hardening** — `a80c54f2ed`, `91f6dfbb26`: `crates/domain/src/profile/viewpoints.rs`
  (the 25 registry viewpoints plus the 5 authored strategy viewpoints, `is_known_viewpoint`), exported; new
  `validate.rs` FindingCodes `UnknownViewpoint`, `ViewObjectMissingElement`, `ViewObjectMissingParent`,
  `FlowEndpointNotFlowNode`, `DiagramElementNotInFamily` with tests; XMI view metadata carried as a
  schema-legal XML comment `<!-- conveyor-view: viewpoint=...; metamodel=... -->` (percent-encoded) parsed for
  ArchiMate/UML round-trips (`crates/render/src/xmi.rs`, `xmi_roundtrip.rs`); `models.export_xmi` /
  `import_xmi` map `RenderError::XmiLanguage` to a typed 422 `wrong_language` with `errors[]`
  field/code/detail (`model/exchange.rs`, `crates/api/src/models.rs`, `model_render.rs`); `binding_report` is
  ArchiMate-only (`not_applicable_bindings` for UML/BPMN; `model_bpmn.rs`).
- **Diagram-development procedures** — `a565fa627e`: new
  `docs/plans/procedures/diagram-development-procedures.md` — authoring matrix for the 24 seeded diagram keys
  (family, seeded phase/plateau, mandatory flag, when/trigger, lead role, skill, PR-DIAG route, gate),
  PR-DIAG-01 ArchiMate 11-step lifecycle, PR-DIAG-02 UML, PR-DIAG-03 BPMN (model + procedure route),
  PR-DIAG-04 BDD; Gherkin `@verify=DIAG.1…6`; harness `scripts/ci/tests/diagram_development_process.sh` with
  fail-closed fixtures.
- **Docs/skills alignment and audit fixes** — `fdf4182385`: modeller skills (`archimate-modeller`,
  `uml-modeller`, `bpmn-modeller`, `bdd-delivery`), role skills (strategic/enterprise/domain/system/
  solution/programme/strategy-architect, artifact-taxonomy), `architecture-roles-and-capabilities.md`,
  `artifact-taxonomy-and-metadata.md`, `preliminary-phase-assessment.md`, `harness-role-skills.md`,
  `capability-model.md`, LMA/CMA/architecture-and-pm procedures, `scripts/ci/check-modelling-skills.py`;
  corrected audit findings (empty-entries and distinct-approver wording, §10.2→§10.1, seed growth wording,
  mandatory-coverage rule strengthened in `check_adm_phases.py` with ADMC.6 negative fixtures, Verify lines
  in the LMA/CMA scenarios).
- **Count pins refreshed to HEAD `f316a34613`** — `fdf4182385`: ADM-PHASE-ARTEFACTS.json, ADM-PHASES.md,
  `check_adm_phases.py`, 05-model README, ARCHITECTURE-VISION/GLOSSARY/TRACEABILITY, package rebuild
  (`build_package.py`): 357 tables / 13 contexts / 4438 columns / 1704 glossary terms / 344 force-RLS /
  866 FK on 319 entities / lifecycle 240-108-9 / classification 232-112-12-1 / retention 246-99-10-2 /
  work 86, knowledge 46 / 261 migrations highest `0266_campaign_budget_fk_and_role_check.sql`
  (vector pin 266, next free 0267); gap register 53 rows (32 closed / 21 live-pending); `current-state.md`,
  `data-architecture-review.md` (notes on 58 tables; 74 `COMMENT ON` statements across 25 migrations),
  `data-maturity-roadmap.md`, `plateau-plan.md`, `future-state.md`, this inventory (1327 actions / 220
  prefixes); `architecture-and-pm-procedures.md` 1327; `adm_phase_coverage.sh` and
  `data_architecture_review.sh` pins; the ledger pin check tolerates rustfmt-wrapped vector entries.
- **Verification (local static)** — `check_package.py` 0, `check_adm_phases.py` 0, ADMC.1–6 0, MATR.1 0,
  PU3.5 0, ARCH3100.1–2 0, KPI.1–3 0, WFK.1–2 0, SKLAS.1–2 0, MAT.1/SKL.1 0, ARCHVP.1–3,
  ARCHPROF.1–4, ARCHMTX.1–2, CU6.1–12, CU7.1–4, ARCHROLE.1–4/LMA.1–4/CMA.1–3, DIAG.1–6,
  `data_architecture_review.sh` 10/10, check_model, check_business_model, check_kpi_heatmap_view,
  check_strategy_artefacts, check-modelling-skills `--all`/`--self-test`, check-skills,
  check-principles, check-registry-invariants, check-migration-ledger, check-data-architecture,
  verify_id_audit; `build-docs.py` 2427 documents + `check-docs` 13 checks 0 failures; early-gate OK;
  `git diff --check` 0.
- **Open / blocked (honest)** — Rust compile/clippy/runtime tests after `91f6dfbb26` pending preflight
  (no local compile gate); CU1.12 walk grounding red: 54 new census actions not yet in
  `served-spec.lock.json` (needs a served-spec rebuild from a built binary); peer-scope measured reds
  reported to `conveyor-architecture-gtm-buildout`: `c1_baseline_model_decision.sh` C1BL.1 negative
  fixture, `studio_roadmap.sh` REM.2 scope.js drift, `architecture_record_invariants.sh` default-pack
  supersession row `01a25035-037d-7e7c-a58a-9317d5faa1df`; 21 live-pending ADM gap rows unchanged; no
  push/PR/GitHub/live writes.
- **Re-pin after peer commit `f316a34613`** — `2052a24f46`: migration 0266 (campaign budget FK and
  role check) and honest lifecycle classes move the pins to **261 migrations** (highest
  `0266_campaign_budget_fk_and_role_check.sql`, vector pin 266, next free 0267), **866 FK
  relationships on 319 entities**, lifecycle **240 mutable / 108 append-only / 9 configuration**;
  tables 357, columns 4438, glossary 1704, force-RLS 344, contexts work 86 / knowledge 46,
  classification 232-112-12-1, retention 246-99-10-2, 1327 actions / 220 prefixes and the 53-row
  gap register (32 closed / 21 live-pending) are unchanged. `check_adm_phases.py` additionally
  rejects a stale highest-migration ending or a stale 0258-range and validates the ADM-PHASES.md
  §9.2/§9.5 context tables; `adm_phase_coverage.sh` mandatory-coverage rule aligned to the checker.

## 9. Session 24 update (2026-12-23)

Re-measured at lane HEAD `3a262b510d` (session-24 commits `fd9c713b03`, `03309ce688`,
`e100c32c6c`, `3a262b510d` and the local session-24 work): the architecture diagram standard
and the pins moved. Counts below were re-measured on 2026-12-25 at HEAD `7485a542b2` after PR
#3449 merged as `b9b96f9849` and deployed (session 30; §10).

- **Seeded artifact standard — 64 rows (47 before migration 0286).** Migration
  `0286_architecture_standard_diagram_types.sql` and `seed_standard_tx` add 17 rows: two UML
  2.5.1 diagram types (`component_diagram`, `package_diagram`), thirteen ArchiMate 3.2 standard
  viewpoints (`organization`, `business_process_cooperation`, `product`,
  `application_cooperation`, `application_structure`, `application_usage`, `service_realization`,
  `physical`, `requirements_realization`, `strategy`, `outcome_realization`, `resource`,
  `layered`) and two Preliminary catalogs (`terminology_register`, `project_plan`). Seeded
  diagram keys: **39** (32 ArchiMate 3.2, 6 UML 2.5.1, 1 BPMN 2.0); 18 mandatory rows and 46
  optional; `chart_extent` unchanged (13 core, 6 extension, 45 NULL).
- **Viewpoints — 25 mapped, 0 GAP.** The thirteen formerly open standard viewpoints now map to
  their seeded keys (addendum in `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/`
  and `archimate_viewpoints.sh`); `profile_viewpoints.rs` asserts all 25.
- **UML profile — 25 kinds / 8 families.** `crates/domain/src/profile/uml.rs` adds `activity`,
  `state_machine` and `deployment` (and their 15 element kinds), taking the profile from 10
  kinds / 5 families to 25 kinds / 8 families; `diagram-development-procedures.md` and
  `diagram_development_process.sh` cover the 39 seeded diagram keys and 8 families.
- **Migrations — 326 files, highest `0331_tranche_reopen.sql`**, ledger vector pin 331,
  next free 0332 (re-measured 2026-12-26 at HEAD `f9ad84ff53`; `ls migrations/*.sql | wc -l` =
  326, `git ls-files migrations/*.sql | wc -l` = 326).
- **Measured record — 419 tables / 5264 columns / 1537 served actions** across 221 family
  prefixes; **44 service BDD documents with 177 `@verify` scenarios** under
  `docs/plans/architecture/services/` (session 24 recorded 18 documents / 73 scenarios).
  Re-measured 2026-12-26 from `docs/design/data/actions.json` and
  `docs/design/architecture/data-entities.json`: 28 core entities, 13 bounded contexts, 2000
  glossary terms, 13 `tenancy_allowlist` tables (406 force-RLS, 13 none), lifecycle 262 mutable
  / 146 append-only / 11 configuration, 1121 foreign-key relationships on 381 entities.
- **Gap register — 53 rows: 42 closed and 11 live-pending** after the session-30 live acts
  (2026-12-25; §10): closed ADM-A-GAP-01, ADM-A-GAP-06, ADM-C-GAP-05, ADM-D-GAP-04,
  ADM-E-GAP-09, ADM-H-GAP-04, ADM-P-GAP-04, ADM-P-GAP-05, ADM-P-GAP-07; open
  ADM-B-GAP-02, ADM-B-GAP-04, ADM-C-GAP-07, ADM-F-GAP-03, ADM-F-GAP-04, ADM-G-GAP-05,
  ADM-G-GAP-06, ADM-G-GAP-07, ADM-H-GAP-01, ADM-H-GAP-02, ADM-P-GAP-06.
- **T9 acceptance record and taxonomies refreshed** to the 64-row standard; harness pins
  (`togaf_taxonomy_metadata.sh`, `business_layer_extension.sh` BA1.3, `diagram_development_process.sh`,
  `arch_waiver_calendar_fk.sh`, `arch_artifact_type_extent.sh`, `adm_phase_coverage.sh`,
  `w2v_ui_artefacts.sh`) aligned. Historical session sections above keep their recorded HEAD and
  measurements.

## 10. Session 30 / 31 update (2026-12-25) — PR #3449 merged and deployed, live ADM acts

- **Ship and deploy.** PR #3449 merged into `main` 2026-12-25T02:57:09Z as
  `b9b96f98498a9100e40c5ad7c14a1a578d8c70e9`; deployed image
  `sha256:554abea0beb74c5bcb2cc744ce914001ffbe0a34db9104282cf3858a2e8b12bf`, 284 migrations
  applied, `/health` and `/health/ready` 200 (`docs/evidence/RELEASE-b9b96f98498a9100e40c5ad7c14a1a578d8c70e9.md`).
  Main later advanced through `eed4db4e81`, `5c60e87679`, `e1da7b1dc8` (merged into this lane at
  `6244962f7e`); the lane HEAD is `7485a542b2`.
- **Live acts executed and read back** (`docs/evidence/architecture-buildout/session-30-live-acts-2026-12-25/README.md`):
  31 architecture artefacts approved; ADM-A-GAP-01 SoAW and ADM-H-GAP-02 RfAW approved; PROGRAMME
  and CONVEYOR-TECHNOLOGY models published with Board decisions; 12 P-series document citation
  refactors; CONVEYOR-STRATEGY model validated but publish refused 422 (revision cap; raised
  locally to 512 KiB — live publish pending); 42 ADM gap rows closed and 11 open (see §3.2).
- **Measured counts (2026-12-25).** 1420 served actions / 221 family prefixes; 370 tables /
  4613 columns / 28 core entities / 13 bounded contexts / 1754 glossary terms / 357 force-RLS;
  migration files 286 through `0291_sales_acceptance_invoice_bridge.sql` at HEAD `7485a542b2`,
  next free 0292; coverage 82 projects — built 16, planned 14, unproven 50, standing 1, archived 1.

## 11. Session 33 update (2026-12-26) — current-record refresh and source-deck gap check

- **Current record:** 326 migrations through `0331_tranche_reopen.sql` (next free `0332`),
  1537 served actions across 221 family prefixes, 419 tables / 5264 columns, 64 seeded
  `artifact_type` rows, 39 seeded diagram keys, 25 mapped ArchiMate viewpoints; measured at
  HEAD `f9ad84ff53` from `check-migration-ledger.py --check`,
  `check-registry-invariants.py --check` and `check-data-architecture.py --check`.
- **Fresh design-pack record:** installed immutable bundle
  `0637672469` (manifest sha256 `23d6a6a4…`, generated 2026-12-26T08:06:21Z, snapshot git_sha
  `9657884d…`, 2258 published outputs, 317 governed assets, 122 ADR rows, 84 projects, 326
  contracts). The design-pack-publish reds (T10 stale receipt, `choice_analysis` 12 vs 15,
  REM.2 claims) are reconciled on the branch; evidence
  `docs/evidence/rework/3817/snapshot-refresh/` and
  `docs/evidence/rework/T10/scenario-runs.json`.
- **Source-deck gap check (owner-supplied decks and BizzDesign articles):** re-checked
  2026-12-26; `docs/evidence/architecture-buildout/source-decks-2026-12-26/` records the deck
  hashes (both 59 slides, byte-identical to `docs/conveyor-strategy-architecture-2026-12-19/04-originals/`),
  eight unique article URLs (Horizzon unreadable), the 12-theme gap register and ten
  deck-grounded absent-buildable items A1–A10. The grounded draft artefact is
  `docs/plans/architecture/preliminary/architecture-capability-practice.md` (status draft for
  Board review; no live row, adoption or approval claimed), checked by
  `scripts/ci/tests/architecture_capability_practice.sh` ARCHPRAC.1–3. Design Board
  (`ADM-H-GAP-02`), typed plateau rows (`ADM-F-GAP-03`), waiver/SoI live proof and G-07 coverage
  remain live-pending.
- **Acceptance truth carry-over:** merged PR #3824 (wave-2 acceptance truth) and PR #3822
  (live record refresh) into the branch; T10 alone is PROVEN on its behavioural harness at the
  fresh snapshot (992 PROVEN rows carry evidence), while T1/T2 and the other open projects stay
  honestly UNPROVEN — the T1/T2 declared-rules harness is a static source grep, which
  `scripts/ci/claim_truth.py` now excludes from behavioural proof; 12 P-series refactors
  completed and SPEC-V2 completed; live-pending refactors #3301/#3308/#3312/#3313/#3315 and
  the needs-human #3186 benefit baseline remain open.
