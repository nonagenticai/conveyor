# DRAFT — conveyor target Motivation & Strategy ArchiMate model and viewpoints

**Status:** DRAFT machine-readable input to delivery unit **C-U9** ("Publish programme
Motivation/Strategy model core", Wave 2). It is **not a published artefact**: no `content_hash`, no
`model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no database row. The owner signed all
package decisions on 2026-12-19 (decision date and adoption date 2026-12-19; `../DECISION-REGISTER.md`);
this directory stays an offline draft until C-U9 picks it up and publishes the programme model.

## Files

| File | What it is |
|---|---|
| `conveyor-target.archimate.json` | DRAFT ArchiMate 3.2 model (`model-artefacts/v1`, `language="archimate"`, `language_version="3.2"`, `phase_code="a"`): 143 elements, 270 relationships, 4 `archimate_view` objects |
| `OUT-CATALOGUE.md` | DRAFT **OUT catalogue** authored from the package sources (#3119): four confirmed labels with sources and goal edges; undefined `OUT-xx` ids stay explicit GAP; the `seed/programme-definition.json` operational outcomes are mapped only where a source states the id |
| `STRATEGY-ARTEFACTS.md` | DRAFT **Table C strategy artefacts** authored from the package sources (#3116): Business Model Canvas by planning horizon (3 canvases `H1…H3` × 9 blocks), three-horizon planning + SWOT/Balanced Scorecard `[T]` templates, strategic-workshop sequence (4 inputs, 3 workshops), Enterprise Continuum (ABB/SBB/deployed solutions; 3 approaches) and industry capability templates (BIAN, Business Architecture Guild); 9 `TC-GAP-01…TC-GAP-09` rows; reference package content only — no model element, edge, table or migration |
| `check_strategy_artefacts.py` | Offline stdlib Python checker for `STRATEGY-ARTEFACTS.md` (`python3 05-model/check_strategy_artefacts.py`; exit 0 = PASS, exit 1 = errors). Optional path argument (negative fixtures); verifies structure, counts, source citations, the no-invented-content GAP rule and the profile facts (61 kinds / 11 relationships) |
| `KPI-HEATMAP-VIEW.md` | DRAFT **architecture KPI set, capability heat-map criteria and Goal/Objective/Service view** authored from the package sources (#3121): the slide-49 KPI/measure set under `C-07`/`C-19`/`C-20` (1 objective, 8 critical success factors, 7 example indicators `KPI-01…KPI-07`, 5 grounded measures; every frequency/method/target GAP — no target invented), the capability heat-map criteria (cost, strategic importance, maturity + efficiency/priority/complexity/adaptability; 9 required-data items; five-step method) and the Goal/Objective/Service view (12 goals `GO-01…GO-12` ↔ 21 active business services via capability, 37 derived links; service metric per goal GAP); 8 `KPI-GAP-01…KPI-GAP-08` rows; reference package content only — no model element, edge, view, table or migration |
| `check_kpi_heatmap_view.py` | Offline stdlib Python checker for `KPI-HEATMAP-VIEW.md` (`python3 05-model/check_kpi_heatmap_view.py`; exit 0 = PASS, exit 1 = errors). Optional path argument (negative fixtures); verifies structure, counts, source citations, the no-invented-target GAP rule, required data names, the derived Goal↔Service matrix recomputed from the two models, model counts unchanged and no legacy principle ids |
| `ADM-PHASES.md` | DRAFT **ADM phase coverage content** authored from the package and repository sources (#3157; session 19 2026-12-22, session 20 2026-12-22, expanded 2026-12-22 Preliminary, Phase C and Phase B): Phase D technology baseline (18 items) and technology target (12 items), `technology_standards` (20 entries), `technology_portfolio` (30 entries), the two matrices and the `CONVEYOR-TECHNOLOGY` model (37/17/3); Phase E reconciliation of prior `COA-N1…COA-N6` (6 CLOSED dispositions), `gap_analysis` (`G-01…G-12`), `candidate_solutions` (`COA-01…COA-07`, 24 realization edges), `project_context_diagram` (14) and `benefits_diagram` (14); Phase F `implementation_migration_plan` catalogue (26 entries: evolution phases 0–4 `IMP-00…04`, waves 1–4 `WAVE-1…4`, measured migration files `MIG-01…08`, plateau roadmap `PL-01…09`; highest committed migration 0349_mcp_session.sql at HEAD `ab804c052d`); Phase G `compliance_review` catalogue (13 entries `CR-01…CR-13`: six compliance levels, review/waiver/PDCA calendar, gate refusals, adopted governance baseline, prepared #3185 live acts, contract chain); Phase H change triggers (7), `CHG-01` and artefacts, prepared `request_for_architecture`, nine-block Lean Canvas; Phase A prepared Statement of Architecture Work (prepared, live-pending approval), `stakeholder_map` (8 entries, 11 authored influence edges), `requirements_catalog` (22 entries, RQ types assigned), `driver_goal_objective` (12) and `solution_concept` (8); Phase B prepared `business_capability_map` (24 active capabilities `C-01…C-24`), optional Business-layer view bindings `business_footprint`, `functional_decomposition`, `value_stream_stages` (4 entries / 5 bound views) and optional notation keys `business_use_case`/`process_flow` recorded GAP/not authored; Preliminary live-adopted `conveyor-software-delivery` v3 `adm_profile` content, 34-term terminology register (`TERM-01…TERM-34`), architecture capability project plan (5 ARCH projects, 11 milestones `MS-01…MS-11`, 28 work packages `WP-01…WP-28`, 6 roles, 2 capabilities) and the seeded mandatory `principles_catalog`, `principle_derivation` and `principle_realization` (33 entries each); Phase C `conceptual_data` (10 entries `CD-01…CD-10`), `logical_data` (12 entries `LD-01…LD-12`), `data_dissemination` (10 entries `DD-01…DD-10`) and the mandatory `data_entity_catalog` (13 bounded-context entries) with the measured committed-HEAD `ab804c052d` state (423 tables, 13 contexts, 5304 columns, 2022 glossary terms, 335 committed migration files ending 0349); 53 gap rows `ADM-P/C/D/E/F/G/H/A/B-GAP-*` (42 closed, 11 live-pending); prepared package content only — no live row, approval, table or migration; 26 authored model edges (model 143/270/4) |
| `ADM-PHASE-ARTEFACTS.json` | DRAFT machine-readable companion (`schema: adm-phase-artefacts/v1`) for `ADM-PHASES.md` (#3157): technology baseline/target, populated artefact entries, COA reconciliation, change triggers, prepared contracts, `phase_b` (`business_capability_map` 21 entries, the optional Business-layer view bindings, notation keys, 4 gaps), `phase_f` (`implementation_migration_plan`, measured migration state, gate, 4 gaps), `phase_g` (`compliance_review`, 7 gaps), `phase_preliminary` (live-adopted `adm_profile` content, terminology register, capability project plan, the three mandatory principle artefacts, 7 gaps) and `phase_c` (measured state, `conceptual_data`/`logical_data`/`data_dissemination`, `data_entity_catalog` 13 entries, 7 gaps); no `content_hash`, no DB row or approval |
| `check_adm_phases.py` | Offline stdlib Python checker for `ADM-PHASES.md` and `ADM-PHASE-ARTEFACTS.json` (`python3 05-model/check_adm_phases.py`; exit 0 = PASS, exit 1 = errors). Optional JSON path argument (negative fixtures); verifies the seeded artefact standard, contract kinds, source citations, model edges, Phase B (`ADMC.6`) artefact structure/view bindings/notation keys and gaps, Phase F/G artefact structure and grounded entries, measured migration state, COMPLIANCE_LEVELS, gate refusal codes, evidence.json counts, the Preliminary `adm_profile` content against the `profile_get` receipt and the `adm_profile` schema, the 34 terminology terms and their quotes, the capability project plan against `PROGRAMME.md`, the three mandatory Preliminary principle artefacts, the three Phase C seeded diagram types plus `data_entity_catalog` and committed-HEAD measured counts, 53-row closure state (42 closed, 11 live-pending), mandatory seeded artefact-type coverage (each mandatory key has prepared content or a named `ADM-*-GAP-NN` row), model-count prose consistency (143/270/4) and the no-invented-content / prepared-live-pending rules |
| `check_model.py` | Offline stdlib Python checker (`python3 05-model/check_model.py`; exit 0 = PASS, exit 1 = errors). Optional path argument; default is `conveyor-target.archimate.json` beside the script |
| `VIEWPOINTS.md` | 8 Mermaid viewpoints with legend and source lines: (a) Motivation overview, (b) Strategy capability map by the 7 domains, (c) value streams and stages, (d) outcome/benefit chain GO/OUT, (e) roadmap waves 1–4, (f) TOGAF ADM governance cycle with GAPs, (g) Table C strategy artefacts (non-model template, `STRATEGY-ARTEFACTS.md`), (h) Goal/Objective/Service view (non-model derivation, `KPI-HEATMAP-VIEW.md` §3) |
| `README.md` | This scope, verification, non-goals, gaps and provenance statement |

**Phase B business model companion (separate source of record):** `docs/architecture/conveyor-strategy/` (manifest, `models/business_hld.archimate.json`, one artefact binding `business_capability_map` plus four unbound draft views, README) and the Mermaid viewpoints in `BUSINESS-VIEWPOINTS.md`. It is checked by `scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY` and `05-model/check_business_model.py`.

**Table C strategy artefacts companion (package content, #3116):** `STRATEGY-ARTEFACTS.md` authors the four Table C concepts the owner adopted on 2026-12-19 — Business Model Canvas by planning horizon (3 canvases `H1…H3` × 9 blocks; `key_activities` → `capability`), three-horizon planning with SWOT and Balanced Scorecard templates (3 horizons; 4+4 `[T]` slots), the strategic-workshop sequence (4 inputs, 3 workshops × 3 items), and the Enterprise Continuum (ABB/SBB/deployed solutions; 3 ArchiMate approaches) with industry capability templates (BIAN, Business Architecture Guild; 5-step method). It is reference package content only: the model stays 143 elements, 270 relationships, 4 views; no table, migration, profile kind or live `models.*` call; 9 gaps `TC-GAP-01…TC-GAP-09` are recorded. Checked by `05-model/check_strategy_artefacts.py` and `scripts/ci/tests/table_c_artefacts.sh TABC.1…TABC.4`.

**Architecture KPI, heat-map and Goal/Objective/Service companion (package content, #3121):** `KPI-HEATMAP-VIEW.md` authors the three `P-BA-05` follow-ups the owner adopted on 2026-12-19 — the architecture KPI/measure set under `C-07`/`C-19`/`C-20` (objective; 8 critical success factors; 7 example indicators `KPI-01…KPI-07` and 5 grounded measures, every frequency/method/target GAP — no target invented), the capability heat-map criteria (cost, strategic importance, maturity plus efficiency/priority/complexity/adaptability; 9 required-data items; five-step method) and the Goal/Objective/Service view (12 goals `GO-01…GO-12` linked to the 21 active business services through the stated service→capability realization and capability→goal trace — 37 derived links; service metric per goal GAP). It is reference package content only: both models are at or above 143/270/4 and 164/318/5, no table, migration, profile kind, view or live `models.*` call; 8 gaps `KPI-GAP-01…KPI-GAP-08` are recorded. Checked by `05-model/check_kpi_heatmap_view.py` and `scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1…KPI.3`.

**ADM phase coverage companion (package content, #3157):** `ADM-PHASES.md` and its structured companion `ADM-PHASE-ARTEFACTS.json` author the ADM phase coverage content for **Phase B** (prepared `business_capability_map` over the 21 active capabilities, optional Business-layer view bindings `business_footprint`/`functional_decomposition`/`value_stream_stages`, optional notation keys `business_use_case`/`process_flow` recorded GAP/not authored), **Preliminary** (live-adopted `conveyor-software-delivery` v3 `adm_profile` content, 34-term terminology register, architecture capability project plan, and the seeded mandatory `principles_catalog`, `principle_derivation` and `principle_realization` 33-entry prepared artefacts), **Phase C** (prepared `conceptual_data`, `logical_data` and `data_dissemination` diagram views under the seeded c/hld types, the mandatory `data_entity_catalog` 13 bounded-context catalogue, with the measured committed-HEAD state), **Phase D** (technology baseline, technology target, populated `technology_standards` catalogue), **Phase E** (one reconciliation of prior `COA-N1…COA-N6` to canonical `COA-01…COA-07` or explicit GAP, populated `gap_analysis` and `candidate_solutions`), **Phase F** (prepared `implementation_migration_plan` catalogue with evolution phases 0–4, waves 1–4, measured migration files and the plateau roadmap; measured migration ledger ending 0349 at HEAD `ab804c052d`), **Phase G** (prepared `compliance_review` catalogue with six compliance levels, review/waiver/PDCA calendar, gate refusals, adopted governance baseline, prepared #3185 live acts and contract chain), **Phase H** (change triggers, change unit `CHG-01` with artefacts, prepared `request_for_architecture`) and **Phase A** (prepared Statement of Architecture Work, populated `stakeholder_map` and `requirements_catalog`). It is prepared package content only: the model is 143 elements / 270 relationships / 4 views after the 2026-12-22 session-19 edge pass (24 COA realization edges, 11 stakeholder, 8 constraint, 3 requirement edges), no live row, approval, table or migration is added; 53 gaps `ADM-P/C/D/E/F/G/H/A/B-GAP-*` are recorded (42 closed, 11 live-pending). Checked by `05-model/check_adm_phases.py` and `scripts/ci/tests/adm_phase_coverage.sh ADMC.1…ADMC.6`.

## Scope and model contents

One DRAFT Motivation + Strategy graph for the **conveyor programme**, using only the
`conveyor-archimate-3.2-v1` profile (`crates/domain/src/profile/archimate.rs`: 61 element kinds,
11 relationship kinds; extended with `plateau` and `implementation_event` by #3115). No new element kind, no new table, no second store.

**Elements (143):**

| Family | Keys | Kind | Count | Source |
|---|---|---|---|---|
| Principles | `ap-01`..`ap-20` | `principle` | 20 | `00-decisions/01-principles-authoritative.md` §2a (PF-1 v5 AP-01…AP-20) |
| Capabilities | `c-01`..`c-10`, `c-12`..`c-22` | `capability` | 21 active | `00-decisions/02-capability-catalogue-decision.md` §3/§3a/§3b; **C-11 (Sales) DEFERRED and excluded** |
| Value streams | `vs-01`..`vs-03` | `value_stream` | 3 | `01-prior/02-strategy-motivation-analysis.md` §3.10; `00-decisions/02-...` §3b |
| Stages | `st-01`..`st-14` | `value_stream` + `meta.type="stage"`, `meta.key="st-xx"` | 14 | analysis §3.10; `00-decisions/03-data-architecture-evolution.md` §3.1 (no `stage` kind) |
| Courses of action | `coa-01`..`coa-07` | `course_of_action` | 7 | analysis §3.11 |
| Stakeholders | `sh-01`..`sh-08` | `stakeholder` | 8 | analysis §3.1 |
| Drivers | `dr-01`..`dr-10` | `driver` | 10 | analysis §3.2 |
| Assessments | `as-01`..`as-08` | `assessment` | 8 | analysis §3.3 |
| Goals | `go-01`..`go-12` | `goal` | 12 | analysis §3.4 |
| Requirements | `rq-01`..`rq-14` | `requirement` (`meta.type="requirement"`) | 14 | analysis §3.6 |
| Constraints | `con-01`..`con-08` | `requirement` + `meta.type="constraint"` | 8 | analysis §3.7; `00-decisions/03-...` §3.1 |
| Resources | `res-01`..`res-14` | `resource` | 14 | analysis §3.8 |
| Outcomes | `out-04`, `out-05`, `out-07`, `out-10` | `outcome` | 4 | the four **confirmed** OUT catalogue labels (`OUT-CATALOGUE.md`; `01-prior/02` §4 chains 1–4, `00-decisions/02` §3b); undefined OUT ids stay explicit GAP |

Every element also carries `meta.key` (its stable key), `meta.id` (the canonical uppercase ID) and
documentation. Capability elements carry `meta.domain` (one of the 7 L1 default domain codes) and
`meta.domain_label`; the capability trace columns of `00-decisions/02-capability-catalogue-decision.md`
§3b are stored as `meta.value_streams`, `meta.stages`, `meta.goals`, `meta.principles`,
`meta.outcomes` (no ArchiMate edge is invented for them). C-11 is absent from every list and from
the model.

**Relationships (270) — only profile kinds and only edges supported by a source line:**

| Kind | Count | Pairs / source |
|---|---|---|
| `influence` | 39 | drivers/assessments → goals per analysis §4 chains 1–4 (`dr-02→go-04`, `dr-07→go-01`, `dr-04→go-06`, `dr-04→go-05`, `dr-05→go-08`, `as-08→go-04`, `as-04→go-08`) **plus the source-grounded pass**: `dr-02→go-01` and `as-03→go-01` from the P0 model (`docs/architecture/p0/models/preliminary_psa.archimate.json` relationships `d1`, `d2`, mapped by `01-prior/02` §3.2–§3.4), and `dr-08→go-11` from `00-decisions/01-principles-authoritative.md` §2b (the Structural tenant isolation derivation cell: `DR-08 multi-tenant boundary (GO-11)`); principles → goals from chains + `00-decisions/01-principles-authoritative.md` §2b derivation mapped to `principle -[influence]-> goal` as `03-data-architecture-evolution.md` §3.1 and the P0 model use |
| `realization` | 57 | requirement → principle (chains + analysis §3.6 evidence crosswalked by `01-...` §4a, 11 edges); requirement → goal (`rq-13→go-08`, chain 4); **outcome → goal (`out-04→go-01` chain 1, `out-04→go-04` chain 3 — both kept per owner GAP-08; `out-05→go-05`, `out-07→go-08`, `out-10→go-06`)**; value_stream → outcome (`vs-01→out-04`, `vs-02→out-10`, `vs-03→out-07`); course_of_action → goal (4); capability → course_of_action (7); capability → requirement (26) |
| `assignment` | 78 | **resource → capability** from `docs/plans/architecture/capability-model.md` §4 (Capability → resource realization matrix) through the RES ↔ R map in `01-prior/02` §3.8: RES-01…RES-10 and RES-14 to the capabilities the matrix names (C-11 deferred, excluded); the pinned edge `resource -[assignment]-> capability` per `00-decisions/03-data-architecture-evolution.md` §3.1. RES-11, RES-12 and RES-13 have no R code or pair in that source and stay GAP |
| `serving` | 25 | capability → value_stream, from `00-decisions/02-...` §3b VS/stage trace rows and the chains (mapping never uses `serves`) |
| `composition` | 14 | value_stream → its stages (`vs-01→st-01..04`, `vs-02→st-05..08`, `vs-03→st-09..14`) |
| `flow` | 11 | stage → next stage within each value stream (`st-01→02→03→04`, `st-05→06→07→08`, `st-09→10→11→12→13→14`) |

Every relationship carries `meta.source` naming the document and section (or chain) that supports it.
Source groups: `00-decisions/01-principles-authoritative.md` §§2a, 2b, 4a; `00-decisions/02-capability-catalogue-decision.md` §§3, 3a, 3b; `00-decisions/03-data-architecture-evolution.md` §3.1; `01-prior/02-strategy-motivation-analysis.md` §3.1–§3.11 and §4 chains 1–4; `docs/plans/architecture/capability-model.md` §4 (resources, via `01-prior/02` §3.8); `docs/architecture/p0/models/preliminary_psa.archimate.json` relationships `d1`, `d2` (mapped by `01-prior/02` §3.2–§3.4).

**Explicit translations (never an invented edge):**

- Old `PR-xx` SPEC principle ids in the prior chains are translated through the explicit crosswalk in
  `00-decisions/01-principles-authoritative.md` §4a (`PR-03`/SPEC P3 → `AP-02`, `PR-04`/P4 → `AP-03`,
  `PR-05`/P5 → `AP-04`, `PR-07`/P7 → `AP-06`; SPEC P2→`AP-01`, P8→`AP-07`, P9→`AP-08`, P10→`AP-09`,
  P11→`AP-10`; PF-1 P3→`AP-13`).
- Old `CAP-01`…`CAP-14` ids in the prior chains are translated through the explicit table in
  `01-prior/02-strategy-motivation-analysis.md` §3.9 (`CAP-01`→`C-01`, `CAP-02`→`C-02`,
  `CAP-03`→`C-03`, `CAP-04`→`C-04`, `CAP-06`→`C-07`, `CAP-08`→`C-09`, `CAP-09`→`C-10`,
  `CAP-10`→`C-11` **excluded**, `CAP-11`→`C-12` and `C-13`, `CAP-12`→`C-14` and `C-15`). A chain's
  `CAPS` group is expanded only to those active mapped capabilities.
- **Chain 4 RQ-id anomaly:** chain 4 labels `RQ-14` with RQ-12's definition ("M8 claim evidence and
  person approval"). The model translates that edge to `rq-12` by explicit definition match and does
  **not** create an `rq-14 → ap-03` edge; `rq-14` (tenant isolation) realizes `ap-13` from the
  inventory §3.6 evidence "PF-1 P3". This anomaly is a gap for C-U7/C-U9 to confirm.
- `requirement -[realization]-> goal` is included only for `rq-13 → go-08`, which chain 4 draws
  explicitly; the pinned target graph in `03-...` §3.1 names `requirement -[realization]-> principle`.
- **Resources (source-grounded pass, #3119):** the package inventory (`01-prior/02` §3.8) maps each
  `RES-xx` to its `R-*` codes in `docs/plans/architecture/capability-model.md` §3; `capability-model.md`
  §4 states which capabilities each `R-*` is related to. Those pairs are translated to the pinned
  Strategy edge `resource -[assignment]-> capability` (`00-decisions/03` §3.1; `01-prior/01` §4
  legal corrections). No pair is added for a `RES-xx` without an R code (RES-11, RES-12, RES-13 stay
  GAP). Capabilities C-18…C-22 are not in the 17-capability draft matrix, so no assignment edge is
  invented for them.
- **P0 model influence edges (source-grounded pass, #3119):** the P0 exemplar
  `docs/architecture/p0/models/preliminary_psa.archimate.json` states `d1` (`drv-benefits → goal-audit`)
  and `d2` (`asm-record → goal-audit`), cited by `01-prior/02` §2.2 row 12 and mapped through the
  inventory identities (§3.2 DR-02 = `drv-benefits`; §3.3 AS-03 = `asm-record`; §3.4 GO-01 = `goal-audit`).
  The `DR-08 → GO-11` pair is stated in the `00-decisions/01-principles-authoritative.md` §2b
  structural tenant-isolation derivation cell (`B1 + DR-08 multi-tenant boundary (GO-11)`). `d3` (`out-reviewed →
  goal-audit`) needs no separate mapping: the confirmed `OUT-04 → GO-01` edge is already sourced
  from chain 1.

**Views (4 `archimate_view` objects, each `meta.viewpoint` + `meta.metamodel="ArchiMate 3.2"`):**

| View | Objects | Connections | Viewpoint |
|---|---|---|---|
| `view-motivation-overview` | 84 (all Motivation + stakeholders + constraints) | 56 | Motivation |
| `view-strategy-capability-map` | 61 (21 capabilities, 3 VS, 7 COA, 12 goals, 4 outcomes, 14 resources) | 122 | Strategy |
| `view-value-stream-stages` | 21 (3 VS, 14 stages, 4 outcomes) | 28 | Value Stream |
| `view-principles-requirements` | 46 (20 principles, 14 requirements, 12 goals) | 41 | Motivation |

Every view object references an existing element; every connection references an existing
relationship and both endpoints are placed in that view (checked).

## What `check_model.py` verifies — and what it does not

Run from the package directory:

```sh
python3 05-model/check_model.py
```

It parses the 61 element kinds + layers, the 11 relationship kinds + rules and the registry
relationship matrix from `crates/domain/src/profile/archimate.rs` when the repo file is present (exact 61/11 fallback
embedded otherwise) and verifies:

- JSON shape and header: `schema="model-artefacts/v1"`, `language="archimate"`,
  `language_version="3.2"`, `phase_code="a"`, DRAFT title/description, list fields;
- unique element, relationship and view keys; no duplicate `(kind, source, target)` edge;
- every element kind and relationship kind is in the repo profile; forbidden kind strings
  `constraint`, `stage`, `restricts`, `serves` are rejected;
- ID bounds and completeness: AP 1-20, C 1-22 **excluding C-11** (explicit rejection if present),
  VS 1-3, ST 1-14, COA 1-7, plus inventory families SH 1-8, DR 1-10, AS 1-8, GO 1-12, RQ 1-14,
  CON 1-8, RES 1-14; OUT ids restricted to the four documented labels; stage elements must be
  `value_stream` with `meta.type="stage"` and `meta.key="st-xx"`; constraints must be `requirement`
  with `meta.type="constraint"`; capability elements must state a `meta.domain`;
- relationship endpoints exist and every relationship has `meta.source`;
- the **ArchiMate 3.2 registry matrix** rule (`relationship_allowed`; 11,443 allowed triples) for every relationship;
  `specialization`, `association`;
- views: 3–4 `archimate_view` objects with `meta.viewpoint` and `meta.metamodel="ArchiMate 3.2"`;
  bounded objects with unique positions; connections exist and both endpoints are placed.

**Explicit scope line printed by the checker:** "Scope: profile + reference legality only; not
ArchiMate certification, render, hash, DB or publish."

**Explicit non-goals:** no rendering/SVG/PNG/PDF, no `content_hash` or graph hash, no database row,
no `models.publish` / `architecture.artifacts_*` call, no HTTP/MCP call, no ArchiMate 3.2
certification, no full metamodel conformance. The repo profile enforces the ArchiMate 3.2 registry
relationship matrix (11,443 allowed triples over the 61 × 11 × 61 grid): the earlier permissive
the four structural kinds have a layer rule; the 32×11×32 standard relationship table, direction
rules and semantic viewpoint conformance are **not** enforced. Green means "profile + reference
legality only", never "ArchiMate conformance certified".

## Unresolved gaps (carried forward, not invented away)

1. **OUT catalogue — authored (#3119, 2026-12-21).** `05-model/OUT-CATALOGUE.md` records the four
   documented labels confirmed from the package sources: **OUT-04** (O3 every decision auditable),
   **OUT-05** (O5 conveyor runs itself), **OUT-07** (O8 marketing and sales run on governed runs),
   **OUT-10** (O11 configuration changes measured). The ids named only by an inventory range or a
   narrative range (`OUT-02`, `OUT-03`, `OUT-08`, `OUT-09`) have no label or definition in any
   source and stay explicit **GAP**; `OUT-01`, `OUT-06`, `OUT-11`+ are named by no source and are
   excluded. `seed/programme-definition.json`'s 12 operational outcomes `O1…O12` are matched to an
   OUT id only where a source states it; the other eight are not mapped by guesswork. The checker
   rejects any `out-*` element outside the four confirmed keys.
2. **OUT-04 → GO-01 vs GO-04 — resolved by the owner decision (GAP-08, #3119).** Both edges are
   now in the model: `out-04 -[realization]-> go-01` (chain 1) and
   `out-04 -[realization]-> go-04` (chain 3), each with its chain citation in `meta.source`.
3. **Disconnected element families — source-grounded edge pass (#3119, 2026-12-21).** Edges were
   authored **only where a stated source names the pair**; the rest stays explicit GAP:
   - **Connected by the pass:**
     - Resources `RES-01…RES-10`, `RES-14` → capabilities `c-xx`, 78 `assignment` edges (71 at the #3119 pass; the 7 RES-03→C-13/C-14/C-15 and RES-07→C-10/C-12/C-13/C-14 edges complete the §4 matrix), from
       `docs/plans/architecture/capability-model.md` §4 via the `RES ↔ R` map in `01-prior/02` §3.8
       (C-11 deferred/excluded; C-18…C-22 absent from the 17-capability draft matrix);
     - `dr-02 → go-01` and `as-03 → go-01` (`influence`) from the P0 model `d1`, `d2` as mapped in
       `01-prior/02` §3.2–§3.4 and §2.2 row 12;
     - `dr-08 → go-11` (`influence`) from `00-decisions/01-principles-authoritative.md` §2b
       structural tenant-isolation derivation cell (`B1 + DR-08 multi-tenant boundary (GO-11)`).
   - **Still GAP at the #3119 pass (2026-12-21) — no source states a pair (no edge invented); for the ADM gap families this list is superseded by the 2026-12-22 session-19 update below:**
     - **Stakeholders SH-01…SH-08 (8)** — no source states a stakeholder → goal pair; the skill pin
       `stakeholder -[influence]-> goal` is a legal kind, not a pair;
     - **Constraints CON-01…CON-08 (8)** — `requirement` tagged `meta.type="constraint"`, no source
       states a constraint → goal/principle edge;
     - **Resources RES-11, RES-12, RES-13 (3)** — strategy/brand set, campaign/lead/sales rows and
       procedures/knowledge/catalogue are not in the capability-model §3 R-code map and no other
       source states a capability pair;
     - **Courses of action COA-03, COA-04, COA-05, COA-07 (4)** — no explicit
       realization/realized-by line in the chains or in the definitions;
     - **Drivers DR-01, DR-03, DR-06, DR-09, DR-10 (5)** and **Assessments AS-01, AS-02, AS-05,
       AS-06, AS-07 (5)** — no explicit influence line in the sources or P0 model for these ids;
     - **Goal GO-09 (1)** — appears in the `02 §3b` capability meta trace (`meta.goals`) but no
       source states a driver/outcome/COA relationship edge; goals GO-02, GO-03, GO-07, GO-10,
       GO-12 also have no source-stated driver/outcome/COA edge (only principle influences / meta
       traces), and GO-11 gains only the DR-08 edge;
     - **Requirements RQ-04 and RQ-11 (2)** — no principle/realization line in the chains or
       evidence crosswalk;
     - **OUT-05** — `out-05 → go-05` exists but no value stream realizes `OUT-05` (GAP-07; no
       source states the pair).
   - Every capability (21 active) is connected via `serving`; every principle (20), value stream
     (3), stage (14) and outcome (4) has at least one relationship edge; every goal except GO-09
     (11) has at least one edge; requirements except RQ-04/RQ-11 (12) have at least one edge;
     resources RES-01…10 and RES-14 have at least one `assignment` edge.

   **Update 2026-12-22 (session 19, owner decision — close the offline ADM gaps).** The model is
   now 143 elements / 270 relationships / 4 views. Authored edges: 11 `stakeholder -[influence]->
   goal` edges for `SH-01…SH-08` (§4.2 of `ADM-PHASES.md`), 8 `constraint -[influence]->
   goal/principle` edges for `CON-01…CON-08` and 14 RQ types (§4.3); the earlier `RQ-05`→`AP-01`,
   `RQ-07`→`AP-07`, `RQ-08`→`AP-08`, `RQ-10`→`AP-10` edges were already present and `RQ-04`→`GO-01`,
   `RQ-11`→`GO-11`, `RQ-12`→`AP-14` were added; 24 `realization` edges give `COA-03`, `COA-04`,
   `COA-05`, `COA-07` capability and goal realization (§2.3). `GO-09` now has edges (`SH-01`,
   `SH-04`). Still edge-less: `RES-11…13`, `DR-01/03/06/09/10`, `AS-01/02/05/06/07`, `OUT-05`
   (no value stream realizes it), and the `sh`/`con`/`COA` gap rows of `TRACEABILITY.md` read
   GAP-01/03/05/10 as resolved 2026-12-22.
4. **Business layer moved to a separate Phase B draft (this file stays Motivation/Strategy).**
   The package's inventory in *this* model still defines only Motivation (7 kinds) and Strategy
   (4 kinds) elements; no Business-layer element is added here. The Phase B Business-layer draft is
   in `../BUSINESS-ARCHITECTURE.md` and `docs/architecture/conveyor-strategy/` (164-element model
   with `business_actor`, `business_role`, `business_process`, `business_function`,
   `business_service`, `business_object`; 5 views; decided by the owner 2026-12-19
   (`P-BA-01…P-BA-08`: adopt the Business layer, extend C-U9/C-U6; separate Phase B draft; 3
   `artifact_type` rows via DB/migration); not published in this package, no `content_hash`). The
   Application and Technology layers remain an open gap in both drafts.
5. **C-11 excluded.** C-11 Sales is DEFERRED (merqi ruling 26; owner decision O-11) and is not
   seeded active until M3 opens; it is excluded from the model and all views (22 defined / 21
   active capabilities). Adding it to the model requires M3 opening plus the owner decision.
6. **Chain 4 RQ-14/RQ-12 anomaly** (translated to `rq-12` by definition match; see above) and
   **GO-09 meta-only trace** need confirmation during C-U9 authoring.
7. **ADM governance gaps marked in `VIEWPOINTS.md` (f):** Board charter (organisational role and
   updated charter undefined — deck slide 11); compliance categories and waiver cycle (formal
   review process, waiver approval and ongoing waiver management to define — deck slide 13; plus
   G-07: 100 of 151 live contracts have no compliance review); contract chain (SAW → delivery
   contract → business usage agreement / Statement of Intent → Request for Architecture Work not
   wired as a documented chain — deck slides 14–16); maturity/skills baseline (9 dimensions / 7
   skill categories tables+actions exist, but AS-06 is CLAIMED and P0 baseline documents are only
   proposed — deck slides 19–23); Phase D/E facilitation is thin (D = C-02 + C-08
   `technology_standards`; E = C-20 + C-21 + C-02 artefacts; no dedicated capability/unit/artefact
   chain — deck slides 5–6; **authored #3157** in `ADM-PHASES.md`, see the addendum). **Owner decisions 2026-12-19:** Board charter, Design Board, the six
   compliance categories with waiver/PDCA cycle, the full contract chain, RCDA, the 9-dimension
   maturity model and the 7-category Skills Framework are adopted as follow-ups (`P-BA-06`,
   `P-BA-07`, Table B #2/#3/#4/#5).
8. **Stages and constraints are not kinds.** ST-01…ST-14 are `value_stream` elements tagged
   `meta.type="stage"` (with `meta.key="st-xx"`); CON-01…CON-08 are `requirement` elements tagged
   `meta.type="constraint"`. No `stage`, `constraint`, `restricts` or `serves` string is used.
9. **No `content_hash` / published binding.** Capability rows ↔ elements, stakeholder_profile,
   benefit_profile, governed_asset principle/requirement and SAFe `value_stream` row bindings in
   `00-decisions/03-...` §3.1/§3.3 are not applied here (C-U6/C-U2); this model has no
   `meta.governed_asset_id`, `meta.stakeholder_profile_id` or `trace_link` rows.
10. **Other owner decisions 2026-12-19 (framework):** Table B #6 (TOGAF taxonomy + mandatory
   metadata standard), Table B #7 (extend the profile with the `plateau` kind and transition /
   Implementation & Migration elements), and Table C (Business Model Canvas, three-horizon + SWOT /
   Balanced Scorecard, Enterprise Continuum + industry templates) adopted — Table C is **authored
   (#3116, 2026-12-21)** in `STRATEGY-ARTEFACTS.md` as reference package content (no model
   element/edge, table or migration; 9 `TC-GAP` rows); rp-05/rp-07 uncited principles remain a
   follow-up. `OUT-04`, OUT catalogue and disconnected-family follow-ups as items 1–3 above.
11. **Architecture KPI set, capability heat-map criteria and Goal/Objective/Service view — authored
   (#3121, 2026-12-21).** `KPI-HEATMAP-VIEW.md` authors the three `P-BA-05` follow-ups from the
   package sources (owner decision 2026-12-19; Table B #8/#9): the 7 slide-49 indicators
   `KPI-01…KPI-07` with indicator, frequency, method and target columns whose unsourced cells stay
   explicit GAP (no target invented); the heat-map criteria (cost, strategic importance, maturity,
   efficiency, priority, complexity, adaptability) with 9 named required-data items; and the
   Goal/Objective/Service view (12 goals `GO-01…GO-12` ↔ 21 active business services, 37 derived
   links via `business_service -[realization]-> capability` and capability `meta.goals`; `BS-11`
   deferred). 8 gaps `KPI-GAP-01…KPI-GAP-08`: the KPI frequency/method/target values, the
   cost/importance weights and four-dimension maturity data, a rendered heat map, the service
   metric per goal and a live model-backed view all remain GAP. Neither model changes
   (143/270/4; 164/318/5). Checked by `05-model/check_kpi_heatmap_view.py` and
   `scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1…KPI.3`.

## Provenance

- **Authorship:** authored 2026-12-19 as the `05-model/` output of the
  `docs/conveyor-strategy-architecture-2026-12-19` package for issue/intake #3100; draft input to
  C-U9. No live DB, network, render or publish was used.
- **Source documents (priority order):**
  1. `00-decisions/01-principles-authoritative.md` (AP-01…AP-20 catalogue §2a, derivation §2b, crosswalk §4a);
  2. `00-decisions/02-capability-catalogue-decision.md` (C-01…C-22 / 7 domains, §3/§3a/§3b, ADM facilitation §4B);
  3. `00-decisions/03-data-architecture-evolution.md` §3 (target Motivation/Strategy graph, pinned edges, identifiers);
  4. `01-prior/02-strategy-motivation-analysis.md` §3 (inventory SH/DR/AS/GO/RQ/CON/RES/VS/ST/COA) and §4 (chains 1–4);
  5. `INDEX.md` (canonical units, waves) and `00-decisions/06-final-review-readiness.md` §1 (wave table);
  6. `00-decisions/04-consistency-audit.md`, `00-decisions/05-final-review-adversarial.md` (profile legality, gaps G-07 etc.);
  7. `03-sources/01-deck-togaf-adm-non-agentic.md` and `03-sources/02-deck-adm-applied-architecture-capability.md` (ADM GAP sources);
  8. `crates/domain/src/profile/archimate.rs` (profile 61 kinds / 11 relationships and the registry matrix, parsed by the checker) and `docs/architecture/p0/models/preliminary_psa.archimate.json` (JSON shape).
- **Baseline noted in the package:** `origin/main` `719bff5352` (2026-12-19); docs originally
  measured at `d1e3b86951`. No file outside `05-model/` was edited by this authoring task.
- **Verification:** `python3 05-model/check_model.py` exits 0; see its printed PASS summary for
  counts. The checker verifies profile + reference legality only, not certification, render, hash,
  DB or publish.
- **#3119 addendum (2026-12-21):** the OUT catalogue (`OUT-CATALOGUE.md`), both `OUT-04` goal edges
  and the source-grounded edge pass were authored from the package sources above (no invented
  pairs; undefined ids and unsupported families remain explicit GAP). `check_model.py` now requires
  the full confirmed OUT catalogue and rejects undefined OUT ids. Verification harness:
  `bash scripts/ci/tests/out_catalogue_edges.sh OUTG.1|OUTG.2|OUTG.3`.

- **#3116 addendum (2026-12-21):** the Table C strategy artefacts (Business Model Canvas by
  planning horizon; three-horizon planning, SWOT and Balanced Scorecard; the strategic-workshop
  sequence; the Enterprise Continuum and industry capability templates) are authored in
  `STRATEGY-ARTEFACTS.md` from the package sources (no invented content; every unsourced cell is
  a GAP `TC-GAP-01…TC-GAP-09`). The model is 143 elements, 270 relationships, 4 views (24 COA realization edges added 2026-12-22 session 19)
  and no schema, migration or live call is added. Verification harness:
  `bash scripts/ci/tests/table_c_artefacts.sh TABC.1|TABC.2|TABC.3|TABC.4`; checker:
  `python3 05-model/check_strategy_artefacts.py`.

- **#3121 addendum (2026-12-21):** the architecture KPI/measure set (`KPI.1`), capability
  heat-map criteria (`KPI.2`) and Goal/Objective/Service view (`KPI.3`) are authored in
  `KPI-HEATMAP-VIEW.md` from the package sources (no invented targets, weights or links; every
  unsourced value is a GAP `KPI-GAP-01…KPI-GAP-08`). Both models are 143 elements, 270
  relationships, 4 views; 164 elements, 318 relationships, 5 views) and no schema, migration or
  live call is added. Verification harness:
  `bash scripts/ci/tests/arch_kpi_heatmap_view.sh KPI.1|KPI.2|KPI.3`; checker:
  `python3 05-model/check_kpi_heatmap_view.py`.

- **#3157 addendum (2026-12-21, expanded 2026-12-22 session 20, Preliminary/Phase C and Phase B):**
  the ADM phase coverage content for Phase B, Preliminary, Phase C, Phase D, Phase E, Phase F,
  Phase G, Phase H and Phase A is authored in `ADM-PHASES.md` and `ADM-PHASE-ARTEFACTS.json` from
  the package and repository sources (no invented target, COA mapping, edge, type, Lean Canvas
  cell, migration id, compliance level, profile row, live review or approval; every prepared item
  is live-pending; 53 recorded gaps `ADM-P/C/D/E/F/G/H/A/B-GAP-*`, 42 closed (2 by migration 0285,
  30 by authored content 2026-12-22, 9 live-executed 2026-12-25) and 11 live-pending). Phase B adds the prepared
  `business_capability_map` (21 active capabilities) sourced from `BUSINESS-ARCHITECTURE.md` §1–§6,
  `BUSINESS-VIEWPOINTS.md` and `docs/architecture/conveyor-strategy/` (164/318/5 DRAFT model), the
  optional Business-layer view bindings `business_footprint`, `functional_decomposition` and
  `value_stream_stages`, and the optional notation keys `business_use_case` and `process_flow`
  recorded as GAP/not authored; `ADM-B-GAP-01/03` closed and `ADM-B-GAP-02/04` live-pending.
  Preliminary adds the live-adopted
  `conveyor-software-delivery` v3 `adm_profile` content grounded in the 2026-12-10 `profile_get`
  receipt and migration 0054, the 34-term terminology register (`TERM-01…TERM-34`, each a verbatim
  quote from a committed source; no seeded type, so no live row), the architecture capability
  project plan from `PROGRAMME.md` (5 ARCH projects, 11 milestones, 28 work packages, roles and
  capabilities) and the seeded mandatory `principles_catalog`, `principle_derivation` and
  `principle_realization` prepared artefacts (33 entries each, grounded in the PF-1 v5 catalogue
  snapshot and the P0 preliminary derivation/realization views). Phase C adds the prepared
  `conceptual_data` (10), `logical_data` (12) and `data_dissemination` (10) diagram views under
  seeded c/hld types, the mandatory `data_entity_catalog` (13 bounded-context entries) and the
  measured committed-HEAD state (2027-01-02 measurement at HEAD `ab804c052d`: 423 tables, 13 contexts, 5304 columns, 2022 glossary terms, 335 committed migration files ending 0349). Phase F adds the 26-entry
  `implementation_migration_plan` catalogue and the measured migration ledger (committed highest `0349_mcp_session.sql`, added 2027-01-02 above the live reservations 0340–0348); Phase G adds the 13-entry `compliance_review` catalogue with the six
  `COMPLIANCE_LEVELS`, the 0054 review/waiver tables, the 0280/0283 PDCA review calendar, the
  Phase-G gate refusals, the adopted governance baseline and the read-only 2026-12-22 PT-2
  measurement (100 of 153 live contracts without a review). The model is 143 elements, 270
  relationships, 4 views (24 COA realization edges and 26 motivation edges added 2026-12-22
  session 19; 11 stakeholder, 8 constraint and 3 requirement edges authored) and no schema,
  migration or live call is added. Verification harness:
  `bash scripts/ci/tests/adm_phase_coverage.sh ADMC.1|ADMC.2|ADMC.3|ADMC.4|ADMC.5|ADMC.6`; checker:
  `python3 05-model/check_adm_phases.py`.
