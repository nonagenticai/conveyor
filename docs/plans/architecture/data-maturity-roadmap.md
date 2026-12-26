# Data maturity roadmap — governance, lineage, master data and metadata

- **Status:** plan of record for C2 — Data governance and management, the standing project registered 2026-12-15 (D87, #2787; see §8)
- **Baseline:** `main@cb09be41de`, measured 2026-12-15
- **Companion review:** [`data-architecture-review.md`](data-architecture-review.md) (findings `DA-R01`–`DA-R10`, full-scope landscape)
- **Phase C reference:** [`docs/design/architecture/data-architecture.md`](../../design/architecture/data-architecture.md)
- **Spec / decisions:** SPEC_V2 §0 (D80–D86), §10.1 ownership matrix, §10.3 data-model additions, §11.8, §11.10; D37 (metrics are read-time), D57 (direct MinIO), D63 (architecture capability and artefacts); `docs/plans/maturity/C1-measurement-and-improvement.md` (the configuration CMMI-5 loop this roadmap feeds rather than duplicates).

## 1. Objective

Make the conveyor's data — the record database, the external service stores, `strata`, MinIO, the served record and the execution references — **catalogued, governed, traceable, identity-resolved and measured** to target maturity levels, through four ordered units: metadata management (H0), data governance and data lineage (H1), master data management (H2), then a standing measured loop (H3).

## 2. Maturity model

### 2.1 The five-level scale

A level is a statement about **evidence**, not ambition: a level is reached only when the artefacts below exist at the head and a gate or read model proves them.

| Level | Name | Evidence anchor |
|---|---|---|
| L1 | Initial | The fact is absent, ad hoc, or prose only. No row, catalogue field, gate or measure. |
| L2 | Repeatable | An artefact or ledger exists (catalogue, document, ledger table, generated output) but is partial or not enforced; coverage and gaps are not measured. |
| L3 | Defined | One canonical owner artefact is generated from the source (migrations/code) with a drift gate; coverage of the core domain is declared; rules exist for the core case. |
| L4 | Managed | Policy and annotations are rows or fields with gates (owner, classification, retention, quality rules); measures and lineage are computed from rows and queryable end to end; drift is refused. |
| L5 | Optimised | A standing measured loop: baselines, thresholds, deviation triggers, causal analysis and adoption decisions drive change (C1/D86); maturity is recomputed from rows. |

### 2.2 Dimensions, as-is evidence and targets

Measured at `main@cb09be41de`; re-measured at HEAD 2026-12-22. The as-is level cites the evidence in [`data-architecture-review.md`](data-architecture-review.md) §2 and §4; no dimension is rated above its evidence.

| # | Dimension | As-is | Evidence (re-measured at HEAD 2026-12-22) | Target | Horizon |
|---|---|---|---|---|---|
| 1 | Data architecture and modelling | L3 | Canonical Phase C doc, 370-table catalogue in 13 contexts, generated ERD, drift gate (`check-data-architecture.py`), ownership matrix in SPEC §10.1; no separate column-level logical model (`DA-R01` history) | L4 at H2 | H0–H2 |
| 2 | Metadata management | L2 | `data-entities/v2` carries the column dictionary (4614 columns), glossary (1755 terms) and owner, classification and retention class on every table and column; notes non-empty on 59/370 tables; 74 SQL comments (18 tables, 56 columns) across 25 migrations (`DA-R01` baseline history) | L4 at H0 | H0 |
| 3 | Data governance and ownership | L1 | Ownership, classification (4 classes with personal-data defaults) and retention-policy rows exist in `data_asset_ownership`, `data_classification` and `data_retention_policy` with served `data.*` actions; the authored register is `data-governance.json` (`DA-R03` baseline history) | L4 at H1 | H1 |
| 4 | Data lineage and provenance | L2 | 17 recorded ledger and reference tables exist (review §2.7); `data.lineage_query` is served over recorded refs and hashes; `data-lineage-gaps.json` records all 4 gaps closed: record-page→document, output-page→source-rows, loose ledger refs (migration 0251 tenant-composite FKs and the typed reference registry `crates/store/src/lineage.rs`) and fetched leaf ids (persisted in `knowledge_retrieval_leaf`) (`DA-R02`, `DA-R09`) | L4 at H1 | H1 |
| 5 | Master and reference data | L1 | Master entities exist in the record with natural keys; the master register (19 entities), source-of-truth matrix (11 rows) and identity crosswalk (5 systems) exist in `master_entity`, `source_of_truth_matrix` and `identity_crosswalk`, with `master-data.json` and `data.master_list`/`data.crosswalk_get`/`data.crosswalk_set` (`DA-R04` baseline history) | L4 at H2 | H2 |
| 6 | Data quality | L1 | `data_quality_rule`, `data_quality_threshold` and `data_incident` rows with served `data.quality_rule_*` and `data.incident_*` actions; `quality.score` remains governed-asset document quality, not data quality (`DA-R10` baseline history) | L4 at H1 | H1 |
| 7 | Security, tenancy and classification | L2 | Force RLS on 357/370 tables with a 13-table allowlist gate; classification classes (4, with personal-data defaults) and assignments in `data-governance.json`; MinIO SSE + hash + tenant prefix; sealed credentials (`DA-R03`, `DA-R05`) | L4 at H1 | H1 |
| 8 | Lifecycle and retention | L2 | Lifecycle declared on every table and verified by `--check` against derived columns (249 mutable / 110 append-only / 11 configuration / 0 soft-delete; authored exceptions on `event`, `audit_event`, `action_invocation`); 12 retention policies in `data-governance.json`, enforcement prune constants and snapshot-n=2 (`DA-R08`) | L4 at H1 | H0/H1 |
| 9 | Integration and dissemination | L3 | Transactional outbox `event`, typed actions, tool broker, pinned references, MinIO contract, served snapshot/pages and publish scripts; the seven external stores are inventoried in `external_stores`; publication provenance path closed for output pages and record pages; loose ledger refs closed by migration 0251 and the typed reference registry (`DA-R05`, `DA-R09`) | L4 at H3 | H0–H3 |
| 10 | Measurement and improvement | L1 | A read-time `metrics.data_maturity` read model exists (session-21 WP-S2, 2026-12-22) recomputing dimensions from catalogue/governance/lineage/quality rows; `metrics.maturity` is C0–C5 process maturity and `architecture.maturity_*` is TOGAF architecture maturity; the level is the recorded baseline rating pending a Board re-assessment (`DA-R07` baseline history) | L5 at H3 | H3 |

The as-is profile: L3 architecture, L2 metadata/lineage/tenancy/lifecycle, L1 governance/master data/quality/measurement, L3 integration. No dimension is at L4/L5 today.

## 3. Horizons and deliverables

Each deliverable names its observable acceptance and the issue that delivers it. Issue numbers are filed from this roadmap; the issue bodies carry the full BDD acceptance, DoR and DoD.

**Measured state at HEAD 2026-12-23.** All four units and the application surface are built and their harnesses pass (exit 0, re-run 2026-12-23): H0 `#2781` (catalogue v2 `data-entities/v2` with the column dictionary and glossary, `data.catalog_get|list`, `data.glossary_get|list`, `scripts/ci/tests/data_metadata_management.sh` `DATA-META.1–5`); H1 `#2782` (`migrations/0210_data_governance.sql`, `migrations/0211_data_quality.sql`, `data.ownership_set|list`, `data.classification_set|list`, `data.retention_set|list`, `data.quality_rule_set|list|measure`, `data.incident_open|close|list`, `data_governance.sh` `DATA-GOV.1/2/5/6`, `data_governance_quality.sh` `DATA-GOV.3/4`) and `#2783` (`data.lineage_query`, `data_lineage.sh` `DATA-LIN.1–7`); H2 `#2784` (`migrations/0206_master_data.sql` — `master_entity`, `source_of_truth_matrix`, `identity_crosswalk`; `data.master_list`, `data.crosswalk_get`, `data.crosswalk_set`; `master_data.sh` `DATA-MDM.1–6`); surface `#2796` (`apps/web/src/screens/data_governance.rs`, `data_app_surface.sh` `DATA-APP.1–5`); H3 (`migrations/0252_data_maturity_improvement.sql`, `metrics.data_maturity`, `data_maturity.sh` `DATA-MAT.1–3`).

### H0 — Catalogue truth (metadata management)

- **H0-D1 — Column dictionary and glossary.** `data-entities.json` moves to `data-entities/v2`: every table and column carries the derived physical facts (type, nullability, default, constraints from the migration replay) and the authored business definition and glossary term; the glossary table holds term, definition, owner and steward. `--write` preserves authored fields; `--check` refuses an undescribed table/column or a stale generated view. Acceptance: adding a column in a migration without a definition turns `check-data-architecture.py --check` red naming the column; a read seam returns the dictionary and glossary. Issue: #2781 (metadata management, U1). Findings: `DA-R01`, `DA-R05` (inventory), `DA-R08` (declared lifecycle class).
- **H0-D2 — Lifecycle class declared and verified.** Every catalogue entity carries a declared lifecycle class (`append-only`, `mutable`, `soft-delete`, `configuration`) and `--check` refuses a class that contradicts the columns; the outbox and evidence ledgers are labelled for what they are. Acceptance: a fixture table whose declared class contradicts its columns is refused by name; `event`, `audit_event` and `action_invocation` carry their declared class. Issue: #2781 (metadata management, U1).

### H1 — Policy and provenance (data governance, data lineage)

- **H1-D1 — Ownership, classification and retention rows.** A data owner and steward per domain/context; a classification vocabulary with per table/column assignment; a retention class per table/object/knowledge class with the enforcing path and its evidence; every row approved through the existing gate. Acceptance: every catalogued table resolves to an owner, a classification and a retention class, or is refused by the governance gate; classification and retention reads are rows, not code constants. Issue: #2782 (data governance, U2). Findings: `DA-R03`, `DA-R08` (retention).
- **H1-D2 — Data quality rules, measures and incidents.** Rules attached to table/column; measures computed at read time from the record (D37 — no stored metric); versioned thresholds; a breach records a data incident and a systemic breach can open a kata. Acceptance: a seeded quality rule measures its table read-time and a breached threshold names the incident; no metric table is added. Issue: #2782 (data governance, U2). Finding: `DA-R10`.
- **H1-D3 — End-to-end lineage read model and provenance query.** A lineage read model and query over the ledgers and reference tables of review §2.7, stored refs, hashes, snapshot/pages, documents, MinIO objects and strata pins; edges carry their evidence (table, column, value/ref); gaps are named, not hidden. Acceptance: for a document, an output page, a record page, a card/run and a strata pack, the query returns the path to sources and descendants, or the exact missing edge; an edge with no recorded ref is refused as speculation. Issue: #2783 (data lineage, U3). Findings: `DA-R02`, `DA-R09`.

### H2 — Identity (master data management)

- **H2-D1 — Master entity register and source-of-truth matrix.** One row per master entity with canonical key, system of record, owner and natural key; the SPEC §10.1 ownership matrix becomes rows. Acceptance: every master entity in the record resolves in the register; an entity with two declared systems of record is refused. Issue: #2784 (master data management, U4). Finding: `DA-R04`.
- **H2-D2 — Cross-system identity crosswalk.** `(entity, record_id) ↔ (system, external_id)` rows with a pinned reference, covering strata pack/leaf/store, inference router model/provider, licensing tenant/licence, GitHub repo/issue/PR/CI run, Kubernetes namespace/job, plus deterministic match rules and an approval for any merge; a copied row is refused. Acceptance: a crosswalk lookup returns the external identity with its source and approval, and a duplicate unresolved identity is reported rather than merged. Issue: #2784 (master data management, U4). Findings: `DA-R04`, `DA-R05` (crosswalk).
- **H2-D3 — The application surface.** The capability is a feature of the conveyor application, not only rows and documents: the Data governance destination in `apps/web` renders the Catalogue, Governance, Lineage and Master data views from the served `data.*` actions, with empty/error/happy/refusal states, a UI-map row and BDD Playwright scenarios. Acceptance: the four views render from the real actions and read no fixture; the Playwright spec passes in the required web-gate; the screen links the ArchiMate data entity catalogue, the UML derived logical data model, the BPMN delivery process and the unit BDD scenarios. Issue: #2796 (application surface, C2-D5; acceptance-blocked by #2781–#2784). Findings: `DA-R01`–`DA-R10` (the operator needs the capability in the app).

### H3 — Standing measured loop (owner decision)

- **H3-D1 — Data maturity read model.** Levels per dimension computed at read time from the catalogue, governance rows, lineage completeness and quality measures; published through an existing metrics family (`metrics.*` read model), never stored. Acceptance: every dimension's level is recomputed from rows at read time and no stored level exists. Issue: none filed yet — owner decision (§8). Built at HEAD 2026-12-23: served as `metrics.data_maturity` (`crates/actions/src/metrics/data_maturity.rs`, registered in `docs/design/data/actions.json`) with the ten dimension keys, computed by `store::data_governance::data_maturity_evidence_tx`; no maturity table or level column exists; harness `data_maturity.sh` `DATA-MAT.1`; integration test `crates/actions/tests/data_maturity.rs`.
- **H3-D2 — Thresholds, incidents and improvement.** Versioned maturity/quality thresholds; a breach opens a data incident and, when systemic, a C1 improvement loop (baseline → causal analysis → configuration change → adoption decision); retention and access evidence are reviewed on the assurance calendar. Acceptance: a breached threshold opens an incident and a systemic breach links a C1 kata. Issue: none filed yet — owner decision (§8). Built at HEAD 2026-12-23: `migrations/0252_data_maturity_improvement.sql` links `data_incident.evidence.improvement_baseline_id` to `improvement_baseline` with a tenant-composite trigger and carries the assurance-calendar review reference on the existing compliance obligation calendar; harness `data_maturity.sh` `DATA-MAT.2`.
- **H3-D3 — External-store inventory in the catalogue.** The four external service stores, strata, MinIO and the served record are named with owner, boundary, retention class and access path in the inventory and every one is governed (H0/H1 apply to them). Acceptance: every external store appears in the inventory with owner, boundary, retention class and access path. Issue: none filed yet — owner decision (§8); the H0/H1 rows (#2781, #2782) apply to them. Built at HEAD 2026-12-23: the `external_stores` inventory names all seven required stores with owner, boundary, retention class and access path and the drift gate enforces them; harnesses `data_maturity.sh` `DATA-MAT.3` and `data_metadata_management.sh` `DATA-META.4`.

## 4. Data model

**Reuse, no second store.** The record tables already carry the facts this roadmap reads: `migrations/*.sql` (286 files, highest `0291_sales_acceptance_invoice_bridge.sql`; measured 2026-12-25), `data-entities.json`, `record_snapshot`/`record_page`/`record_state`/`record_refresh`, `document`, `runner_artefact`, `capability_knowledge`, `knowledge_retrieval`, `work_package_memory`, the ledgers of review §2.7, `revision`, `trace_link`, `governance_body`, `approval`, `decision`, `metric_threshold`, `project_register_item`, `kata`.

**Built (measured at HEAD 2026-12-23).** Each roadmap row is a migration table (or, for the two H0 rows, committed catalogue data) with served actions and a passing harness; the unit designs settled the names as below.

| Row | Horizon | Built as | Purpose | Guiding constraint |
|---|---|---|---|---|
| catalogue v2 (`data-entities/v2`) | H0 | committed `data-entities/v2` catalogue + `scripts/check-data-architecture.py --check` (`DATA-META.1`, `DATA-META.3`) | table + column dictionary, glossary, authored annotations, declared lifecycle | Derived fields are replayed from migrations; authored fields survive `--write`; the drift gate refuses an undescribed column. |
| `data_glossary_term` | H0 | glossary held in `data-entities/v2` (no table), read by `data.glossary_get|list` (`DATA-META.2`, `DATA-META.5`) | term, definition, owner, steward | One definition per term; no duplicate synonyms without a relation. |
| `data_asset_ownership` | H1 | `migrations/0210_data_governance.sql` + `data.ownership_set|list` | owner/steward per domain/table/column | References the catalogue by name; approved through the gate. |
| `data_classification` | H1 | `migrations/0210_data_governance.sql` (with `data_classification_class` vocabulary) + `data.classification_set|list` | class + personal-data flag per table/column | Closed vocabulary; default deny for unknown class. |
| `data_retention_policy` | H1 | `migrations/0210_data_governance.sql` (with `data_retention_class`) + `data.retention_set|list` | retention class per table/object/knowledge class with enforcing path and evidence | A policy with no enforcing path fails the gate. |
| `data_quality_rule` | H1 | `migrations/0211_data_quality.sql` (`data_quality_rule`, `data_quality_threshold`) + `data.quality_rule_set|list|measure` | rule kind, target table/column, threshold ref | Measures computed read time; thresholds versioned like `metric_threshold`. |
| `data_incident` | H1 | `migrations/0211_data_quality.sql`; `migrations/0252_data_maturity_improvement.sql` adds the improvement-baseline index + `data.incident_open|close|list` | breach/defect record with owner and resolution | May link a `project_register_item` or a `kata`; never a second incident store. |
| `master_entity` | H2 | `migrations/0206_master_data.sql` (with `source_of_truth_matrix`) + `data.master_list` | master entity register (canonical key, system of record, owner) | One system of record per entity. |
| `identity_crosswalk` | H2 | `migrations/0206_master_data.sql` + `data.crosswalk_get|set` (write upserts on the tenant key; a create is pending only, approval/merge is a human decision) | record ref ↔ external identity, with source and approval | Pinned reference; a copied row is refused; deterministic merge only. |

Each unit first proves by composition that an existing table cannot express the row; if it can, the unit adds no migration. Any migration is forward-only and numbered from `ls migrations/` at build (the latest at baseline is `0186`).

## 5. Actions

**Served `data.*` family.** Nineteen actions are served in `docs/design/data/actions.json`: `data.catalog_get`, `data.catalog_list`, `data.glossary_get`, `data.glossary_list`, `data.ownership_set`, `data.ownership_list`, `data.classification_set`, `data.classification_list`, `data.retention_set`, `data.retention_list`, `data.quality_rule_set`, `data.quality_rule_list`, `data.quality_rule_measure`, `data.incident_open`, `data.incident_close`, `data.incident_list`, `data.lineage_query`, `data.master_list` and `data.crosswalk_get` — each declared with existing scopes (`architecture:read/write`, `documents:read`, `metrics:read` as appropriate) and present in the action mirrors the registry invariants require; the read-time maturity view is `metrics.data_maturity` (dimension 10).

**Crosswalk write (served locally).** `data.crosswalk_set` (`crates/actions/src/data_master.rs`, scope `governance:write`, effect write, idempotent upsert on `(tenant, entity, record_id, system)`) writes the pinned reference and is present in the action mirrors after the lane's registry regeneration. A create is always `pending` and must not carry `approved_by`, `approved_at` or `merged_into`; approval or a merge is a separate human decision (`actor_kind = "user"`, with `approved_by` and `approved_at`), a machine principal may only propose a pending reference, the closed input schema (`deny_unknown_fields`) refuses a copied payload, and the deterministic match rule must be declared for the named system. The live clauses stay live-pending.

**Absent (honest gaps at HEAD 2026-12-23).** `data.maturity_read` is not a served action name; the read-time maturity capability is served as `metrics.data_maturity` (`crates/actions/src/metrics/data_maturity.rs`), not a `data.*` action. No unit adds a private path or a second registry.

## 6. Gates and measures

| Gate / measure | Where | Refuses / reports |
|---|---|---|
| Catalogue drift and lifecycle check | `python3 scripts/check-data-architecture.py --check` (design-pack data list; `policy` job step) | a migration table/column not described, a stale generated block, a lifecycle class contradicting the columns (H0) |
| Governing data assertions | `bash scripts/ci/tests/data_architecture_review.sh` (design-pack data list) | the review/roadmap/diagrams missing or drifted (U0); extended by each unit with its own scenarios |
| Governance coverage | read-time measure over `data_asset_ownership` / `data_classification` / `data_retention_policy` | a catalogued table with no owner, class or retention class (H1) |
| Quality measures | read-time over `data_quality_rule` and the record | a rule measuring below its versioned threshold (H1) |
| Lineage completeness | read-time over the lineage read model | a required edge with no recorded evidence (H1) |
| Data maturity read model | read-time over the catalogue, governance rows, lineage and quality measures | dimensions and levels computed from rows, never asserted (H3) |

Every measure is read-time from rows (D37); no metric table is added. Gates join `scripts/ci/design-pack.sh` and the required `policy` job so a data change cannot merge around them.

## 7. Dependencies

- **U1 (metadata management)** lands first: U2 consumes the catalogue fields (classification, retention, quality-rule references) and U3 consumes the column/glossary identifiers.
- **U2 (data governance)** is `blocked-by` U1; **U3 (data lineage)** and **U4 (master data management)** are `related` to U1/U2 and file-disjoint; the roadmap's owns/related edges are recorded in the filed issue bodies.
- **Existing instruments the units reuse:** `architecture.maturity_assess|plan|list`, `metrics.*` read models and `metric_threshold` (T11), `trace_link` and `revision`, the approval ladder and `governance_body` (T9), `record_snapshot`/`record_page`, C1's improvement shape (H3).
- **Not blocked on:** the four units need no live deployment; H3 needs the owner's project decision and C1's first units for the improvement loop.

## 8. Programme and governance

The owner approved the standing project on 2026-12-15, answering the open question this section recorded: **C2 — Data governance and management** is registered in the maturity track at tranche 15 (SPEC_V2 §12 C2, D87; issue #2787, seed/programme.json and seed/programme-definition.json). Its project plan is `docs/plans/maturity/C2-data-governance-and-management.md` with the inception set `docs/plans/inception/C2/`; this roadmap is its standing implementation plan. The four units `#2781`, `#2782`, `#2783` and `#2784` carry the `C2` label (`T9` remains the owning slice label), are sub-issues of the T15 rollup `#2415`, and carry `Benefits: enabling — no direct benefit` with the reason that they enable B1, B3 and B7 by making the record's data governable and traceable. No benefit profile or map edge is added (the map stays 12 profiles / 15 links).

## 9. Risks

- **Second-store drift.** The roadmap must not become a second governance or metrics store; every proposed row is subject to the composition proof, and every measure is read-time (D37).
- **Gate load.** Adding gates to `design-pack.sh` lengthens every PR; the checks are cheap (catalogue replay, row queries) and must stay bounded.
- **Classification false confidence.** A classification is only as good as its approval; an unclassified column defaults to denied in publication, never to public.
- **Lineage speculation.** A lineage edge must cite its recorded evidence (table/column/ref/hash); a guessed link is refused and reported as a gap.
- **Crosswalk authority.** Merging two external identities is a human-approved decision; deterministic rules may propose, never merge silently.
- **External stores outside the repository.** The service stores' internal retention and access are their owners'; the inventory records the owner and the contract, and the units must not copy their rows.

## 10. What this roadmap does not claim

- No maturity level is claimed as achieved beyond the measured as-is in §2.2; no level is advanced by this document.
- No CMMI appraisal, no DAMA-DMBOK certification, no procurement.
- No benefit profile or map edge claimed; C2's project row is the owner's 2026-12-15 decision (D87, #2787, §8).
- No runtime change in U0 is claimed by this document; the four units (#2781–#2784), the application surface (#2796) and the H3 read model are built at HEAD 2026-12-23 as measured in §3–§5 and their harnesses pass (§3). The action name not served at HEAD is `data.maturity_read` (§5); `data.crosswalk_set` is now served locally (§4–§5) with its live clauses live-pending.

## 11. Relation to the programme's architecture artefacts and the application

The data-management capability is tied to the artefacts already produced for the conveyor development programme and is delivered as a feature of the conveyor application:

- **ArchiMate.** `docs/design/architecture/data-entities.json` is the ArchiMate `data_entity_catalog` and the single owner of the data family (`docs/design/architecture/data-architecture.md` §1.1, the Phase C data architecture); `docs/plans/architecture/capability-model.md` (ArchiMate 3.2) realizes the capability under C-07 Measurement and improvement with C1 and C2; `docs/plans/architecture/programme-architecture.md` carries the data layer; the canonical ERD and the generated ERDs are drawn from the catalogue. C2's catalogue v2 is the next version of that data entity catalogue; the governance, lineage and master-data records are the data and technology objects this roadmap adds to it.
- **UML.** The catalogue's UML `logical_data` form is **derived** from the catalogue and never authored independently (`data-architecture.md` §1.1); C2's column dictionary and glossary complete that derived model, and the typed model artefacts under `docs/architecture/*/manifest.json` cite the catalogue and the review as sources. C2 adds no second model owner.
- **BPMN.** The delivery-unit process (`docs/design/architecture/diagrams/bpmn-delivery.mmd`, SPEC_V2 §5.6–§5.7) is the process every C2 unit follows; the H1–H2 governance procedures (quality remediation, retention enforcement, identity-merge approval) are authored as procedure/BPMN drafts behind the human review gate where a unit names them, and the lineage read model supplies the procedure's evidence chain.
- **BDD Gherkin.** SPEC_V2 §5.8 and `docs/plans/07-BDD-DELIVERY.md` govern the units; every C2 unit's acceptance is Gherkin `@verify` scenarios — #2781 `DATA-META.*`, #2782 `DATA-GOV.*`, #2783 `DATA-LIN.*`, #2784 `DATA-MDM.*`, #2796 `DATA-APP.*` — and the application surface's Playwright spec carries the same flows with `@verify` tags.
- **The application surface (#2796, C2-D5).** The capability is a feature of the conveyor application (the normative `apps/web` surface, SPEC_V2 §0.3), not only rows and documents: a Data governance destination with the Catalogue, Governance, Lineage and Master data views, backed by the served `data.*` registry actions, the UI map and BDD Playwright scenarios, with empty, error, happy and refusal states.
- **The typed architecture record.** The C2 delivery authors `docs/architecture/c2/manifest.json` on the governed model-artefacts path: an ArchiMate solution concept for the data-management capability and its derived logical data and business-capability models, plus the UML and BPMN determinations the programme records through the governed model-artefacts coverage check. The manifest cites the catalogue, this roadmap and the review as sources; it is owned by #2796 (P4, `DATA-APP.5`), not invented here.
