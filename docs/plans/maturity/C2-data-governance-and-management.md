---
document: maturity/C2-data-governance-and-management
version: 1
status: draft
owner: programme-architect
reviewer: SRO
review_date: 2027-01-15
project: C2
tranche: 15
spec_sections: ["§0.2", "§10.1", "§12 C2", "D87"]
depends_on: [T9, T11]
---

# C2 — Data governance and management (the data maturity roadmap)

## 1. Objective

Make the conveyor's data — the record database, the external service stores, `strata`, MinIO, the
served record and the execution references — **catalogued, governed, traceable, identity-resolved
and measured** to target maturity levels, through four ordered data units: metadata management
(H0), data governance and data lineage (H1), master data management (H2), and a standing measured
loop (H3), delivered as a feature of the conveyor application (#2796). C2 is the programme home for the data-management capability approved by the owner on
2026-12-15 (D87); the standing roadmap and the measured review are its plan sources.

## 2. Starting state

Measured 2026-12-15 at `main@cb09be41de` in
`docs/plans/architecture/data-architecture-review.md` (findings `DA-R01`–`DA-R10`) and
`docs/plans/architecture/data-maturity-roadmap.md` §2.2:

| Dimension | As-is | Evidence at the baseline |
|---|---|---|
| Data architecture and modelling | L3 | `docs/design/architecture/data-architecture.md`; 239-table catalogue in 13 contexts; generated ERD; `scripts/check-data-architecture.py --check` clean |
| Metadata management | L2 | `data-entities/v1` table-level only; notes on 3/239; 33 `COMMENT ON` across 19 migrations; no column dictionary, glossary or owner |
| Data governance and ownership | L1 | no owner/steward, classification, retention-policy, access-review or data-incident rows or actions |
| Data lineage and provenance | L2 | 17 recorded ledger and reference tables; `trace_links.view` is one bounded chain; record-page provenance is indirect |
| Master and reference data | L1 | master entities exist with natural keys; no register, source-of-truth matrix or cross-system crosswalk |
| Data quality | L1 | structural gates only; no data-quality rule, read-time measure, threshold or incident |
| Security, tenancy and classification | L2 | force RLS on 231/239 tables with an 8-table allowlist gate; no data classification or PII annotation |
| Lifecycle and retention | L2 | lifecycle derived by column-name regex; retention is prune constants and snapshot-n=2 |
| Integration and dissemination | L3 | transactional outbox, typed actions, pinned references, MinIO contract, served snapshot/pages |
| Measurement and improvement | L1 | no data maturity, quality or retention measures; `metrics.maturity` is C0–C5 process maturity |

The units filed from the roadmap are open: #2781 (metadata management), #2782 (data governance,
blocked by #2781), #2783 (data lineage), #2784 (master data management) and #2796 (the application
surface).

## 3. Scope

**In.** The full data scope of `docs/plans/architecture/data-architecture-review.md` §1: the record
DB (239 tables, 13 contexts), the four external service stores (24 migration files, 88 tables),
`strata`, MinIO, the served record and design pack, and the execution references; the ten maturity
dimensions of `docs/plans/architecture/data-maturity-roadmap.md` §2: metadata management, data
governance and ownership, data lineage and provenance, master and reference data, data quality,
security/tenancy and classification, lifecycle and retention, integration and dissemination, data
architecture and modelling, and measurement and improvement. The capability is also a **feature of the conveyor application**: the
Data governance destination in `apps/web` renders the catalogue, governance coverage, lineage and
master data from the served data actions (C2-D5, #2796).

**Out.** A second metrics store, decision store or shadow history (D37; `data-architecture.md` §8);
a new runtime, model vendor or executor; a CMMI or DAMA appraisal or certification; video and
render production (D7, SPEC_V2 §0.6); any copy of an external system's rows (SPEC_V2 §10.1).

C2 adds no private path. Its units consume the action registry or add the proposed rows and actions
in `docs/plans/architecture/data-maturity-roadmap.md` §4–§5 through the normal contract; a unit that
proves composition can express a row adds no migration.

## 4. Deliverables

| ID | Deliverable | Acceptance | Unit |
|---|---|---|---|
| C2-D1 | Metadata management: catalogue v2 (column dictionary, glossary, annotations fields) and the declared lifecycle class check | a column added without a definition is refused by `check-data-architecture.py --check`; the glossary carries one definition per term; a lifecycle class that contradicts the columns is refused; the external-store inventory names every store with owner, boundary, retention class and access | #2781 |
| C2-D2 | Data governance: ownership, classification, retention classes and quality rules with a gate and read-time measures | every catalogued table resolves to an owner, a classification and a retention class or is refused by the governance gate; a retention class without an enforcing path is refused; quality rules measure at read time (no stored metric) and a breach records an incident; a systemic breach links a kata | #2782 |
| C2-D3 | Data lineage: an end-to-end lineage read model and provenance query | for a document, output page, record page, card/run and strata pack the query returns the path with each edge's recorded evidence, or names the missing edge; an edge with no recorded ref is refused as speculation; the served-record and loose-reference gaps are closed by evidence or named | #2783 |
| C2-D4 | Master data management: master entity register, source-of-truth matrix and cross-system identity crosswalk | every master entity resolves with its canonical key, natural key and one system of record; a duplicate unresolved identity is reported, never merged silently; no external row is copied | #2784 |
| C2-D5 | Application surface: the Data governance destination in `apps/web` — Catalogue, Governance, Lineage and Master data views, backed by the served `data.*` actions, the UI map row and BDD Playwright scenarios | the four views render empty, error, happy and one refusal state from the real actions and read no fixture; the Playwright spec passes in the required web-gate; the screen links the ArchiMate data entity catalogue, the UML derived logical data model, the BPMN delivery process and the unit BDD scenarios | #2796 |

Each deliverable is one unit with its own issue, lane and PR at build; C2 is the standing project,
not a single feature. The detailed horizon tables, acceptance lines and proposed rows are in
`docs/plans/architecture/data-maturity-roadmap.md` §3–§6.

## 5. Data model

**Reuse, no second store.** The record tables already carry the facts the units read:
`migrations/*.sql` (183 files), `data-entities.json`, `record_snapshot`/`record_page`/`record_state`/
`record_refresh`, `document`, `runner_artefact`, `capability_knowledge`, `knowledge_retrieval`,
`work_package_memory`, the ledgers of `data-architecture-review.md` §2.7, `revision`, `trace_link`,
`governance_body`, `approval`, `decision`, `metric_threshold`, `project_register_item`, `kata`.

**Proposed (not built; names are the roadmap's, settled at each unit's design).** Catalogue v2
(`data-entities/v2`), `data_glossary_term`, `data_asset_ownership`, `data_classification`,
`data_retention_policy`, `data_quality_rule`, `data_incident`, `master_entity`,
`identity_crosswalk`. Each unit first proves composition cannot express the row; any migration is
forward-only and numbered from `ls migrations/` at build.

## 6. Actions

**Existing families only at H0.** The catalogue and glossary are read through the existing
design/record read path or a read seam added by #2781; no new write family is claimed here.

**Proposed names (planned; no handler claimed).** `data.catalog_get|list`, `data.glossary_get|list`,
`data.ownership_set|list`, `data.classification_set|list`, `data.retention_set|list`,
`data.quality_rule_set|list|measure`, `data.incident_open|close|list`, `data.lineage_query`,
`data.master_list`, `data.crosswalk_get|set`, `data.maturity_read` — each declared by its unit with
existing scopes and added to the action mirrors the registry invariants require.

## 7. Programme

| Field | Value |
|---|---|
| Project | C2 — Data governance and management (the data maturity roadmap) |
| Tranche | 15 |
| Track | maturity |
| Kind | standing project — its exit is a measured data-management capability, not a feature |
| Benefits | enabling — no direct benefit; it enables B1, B3 and B7 |
| ADM | Preliminary / HLD |
| Spec | §0.2, §10.1, §12 C2; D87 |

C2 is enabling, not a benefit: it makes the record's data governable, traceable and catalogued. No
benefit profile or map edge is added; the benefit map stays 12 profiles / 15 links.

## 8. Dependencies

- **T9** — the architecture capability, governance bodies, approvals and the maturity instrument
  (`architecture.maturity_*`, `governance_body`, `revision`, `trace_link`).
- **T11** — metrics, metering and maturity: the read-time metric discipline (D37) and the versioned
  `metric_threshold` the quality measures reuse.
- **C1** — the CMMI-5 improvement loop: a systemic data-quality breach may open a kata through C1;
  C2 does not duplicate the loop.

## 9. Acceptance

The project gate, recorded in the roadmap and D87:

> every catalogued table resolves to an owner, classification and retention class; every column
> has a definition; a lineage query returns the provenance path or names the missing edge; every
> roadmap unit is accepted through its own Gherkin scenarios

Verify at build, per deliverable: the five acceptance lines in §4, each as the named test or
harness of its unit's issue. No test is claimed to pass here.

## 10. Programme artefacts and the application surface

C2 relates to the architecture artefacts already produced for the programme and to the application:

- **ArchiMate.** `docs/design/architecture/data-entities.json` is the ArchiMate `data_entity_catalog`
  and the single owner of the data family (`docs/design/architecture/data-architecture.md` §1.1);
  `docs/plans/architecture/capability-model.md` (ArchiMate 3.2) realizes the capability under C-07
  Measurement and improvement with C1 and C2, and `docs/plans/architecture/programme-architecture.md`
  carries the data layer; the canonical ERD and the data diagrams are generated from the catalogue.
  C2's catalogue v2 is the next version of that data entity catalogue; the governance, lineage and
  master-data records are the data and technology objects the roadmap adds to it.
- **UML.** The catalogue's UML `logical_data` form is **derived** from the catalogue and never
  authored independently (`data-architecture.md` §1.1); C2's column dictionary and glossary complete
  that derived model, and the typed model artefacts under `docs/architecture/*/manifest.json` cite
  the catalogue and this review as sources. C2 adds no second model owner.
- **BPMN.** The delivery-unit process (`docs/design/architecture/diagrams/bpmn-delivery.mmd`, SPEC_V2
  §5.6–§5.7) is the process every C2 unit follows; the H1–H2 governance procedures (a quality
  remediation, a retention enforcement, an identity-merge approval) are authored as procedure/BPMN
  drafts behind the human review gate where a unit names them, and the lineage read model supplies
  the procedure's evidence chain.
- **BDD Gherkin.** SPEC_V2 §5.8 and `docs/plans/07-BDD-DELIVERY.md` govern the units; every C2 unit's
  acceptance is Gherkin `@verify` scenarios (#2781 `DATA-META.*`, #2782 `DATA-GOV.*`, #2783
  `DATA-LIN.*`, #2784 `DATA-MDM.*`, #2796 `DATA-APP.*`), and the application surface's Playwright spec
  carries the same flows with `@verify` tags.
- **The application surface (C2-D5, #2796).** The capability is a feature of the conveyor
  application, not only rows and documents: the Data governance destination in `apps/web` (the
  normative web UI, SPEC_V2 §0.3) renders the Catalogue, Governance, Lineage and Master data views
  from the served `data.*` actions, with empty/error/happy/refusal states, a UI-map row and BDD
  Playwright scenarios; every action it reads is a served registry operation.
- **The typed architecture record (#2796).** C2's typed record is authored at
  `docs/architecture/c2/manifest.json` through the governed model-artefacts path: an ArchiMate
  solution concept for the data-management capability (data objects: catalogue, glossary, ownership,
  classification, retention, quality rule, incident, master entity, crosswalk, lineage read model;
  application components: the `data.*` API family and the Data governance destination), a linked
  logical-data / business-capability artefact derived from `docs/design/architecture/data-entities.json`
  (which remains the single owner of the data family), and a recorded UML and BPMN determination
  with its reason and sources. The manifest and its determination are verified by
  `scripts/model-artefacts.py --check --project C2` and the coverage gate; no second data-model
  owner is created.

## 11. Not claimed

- **No CMMI appraisal, DAMA-DMBOK certification or procurement.** C2 implements the roadmap's
  evidence-anchored maturity levels; it does not claim an external assessment.
- No runtime change, migration or live publish in the registration unit; the seed installs on the
  next `migrate --seed` and the design pack rebuilds from source.
- No unit is claimed built; the five units (#2781–#2784 and #2796) are open in the queue.
- No benefit profile, map edge or tranche authorisation is created by C2's registration.
