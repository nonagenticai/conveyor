# ALL DOCUMENTS — conveyor strategy, motivation & business architecture review (2026-12-19)

Concatenation in reading order of the markdown documents in this package. `INDEX.md` is the landing page and `MANIFEST.sha256` carries the hashes.


---

# ===== FILE: ARCHITECTURE-VISION.md =====

# Architecture Vision — conveyor strategy, motivation and business architecture

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 ·
**Status:** decision content in `00-decisions/01–03`; **owner-signed 2026-12-19** — 17 canonical decisions and the Phase B positions decided (decision date and adoption date 2026-12-19; see `DECISION-REGISTER.md` §1a, §2a, §2b). No repo code, branch or PR was created from this package; the follow-up unit issues approved by the owner are opened on #3100.

**How to read this page.** This is a Phase-A style consolidation for the owner and Architecture Board; it makes no new decision. Tags: **`[S]`** = synthesis or consolidation of text already in `00-decisions/01–03` (cited by §); **`[N]`** = new framing or consolidation wording authored for this vision, with no new decision. Every `00-decisions/` reference is to a file in this package (`01` = `00-decisions/01-principles-authoritative.md`, `02` = `00-decisions/02-capability-catalogue-decision.md`, `03` = `00-decisions/03-data-architecture-evolution.md`, `04` = `00-decisions/04-consistency-audit.md`, `05` = `00-decisions/05-final-review-adversarial.md`, `06` = `00-decisions/06-final-review-readiness.md`). Where this page and a decision doc differ, the decision doc wins. The package's own decision headers say the recommendation was prepared acting on the owner's delegated decision; formal Board/owner sign-off of the catalogue text, decision row and adoption date remains with the owner (`01 §3`).

---

## 1. Purpose, scope and boundary `[N]`

**Purpose.** State, in one place, the target architecture for conveyor's own enterprise capability in the ArchiMate 3.2 Motivation and Strategy layers and the business architecture they govern: one authoritative principle catalogue, one capability catalogue, one Motivation/Strategy graph in `models.*`, and the data-architecture evolution that materialises them (`01 §1`, `02 §1`, `03 §1`). This page is the Architecture Vision (TOGAF Phase A consolidation) for the #3100 intake; it is not a new decision document.

| In scope (decided in `00-decisions/01–03`, owner-signed 2026-12-19) | Source |
|---|---|
| Principle catalogue PF-1 v5 — `AP-01…AP-20` in a fresh namespace, carried by `architecture_artifact(type='principles_catalog')` with `SPEC_V2 §3` as a checked projection | `01 §1`, `§3` |
| Capability catalogue `C-01…C-22` (22 defined, 21 active seeded; `C-11` DEFERRED), 7 L1 default domains, value streams `VS-01…VS-03` + stages `ST-01…ST-14`, courses of action `COA-01…COA-07` | `02 §1`, `§3`, `§7` |
| Data architecture: one `models.*` Motivation/Strategy graph; typed rows authoritative and bound by `trace_link`; `architecture_artifact` as ADM deliverable layer; migrations `0226`/`0227`/`0228`; no new tables | `03 §1`, `§3`, `§4` |
| 14 canonical delivery units in waves 1–4; parallel programme tracks `PT-1`/`PT-2` | `UNITS.md`; `06 §1`; `04 §9 MF-4` |

| Out of scope / excluded | Source |
|---|---|
| No new per-kind Motivation/Strategy tables; no second capability or value-stream store; no new `trace_link` meta column or `architecture_artifact_entry` end; no FK rewrite of `benefit_link` text columns; **no new tables at all** | `03 §1` |
| Profile expansion: the profile stays **30 element kinds / 11 relationship kinds**, permissive (no 30×11×30 matrix). `constraint` is a `requirement` tagged `meta.type='constraint'`; each stage `ST-xx` is a `value_stream` element with `meta.key='st-xx'` (there is no `stage` kind, no `restricts` kind); `outcome` stays Motivation | `03 §3.1`, `02 §3d`, `04 §6` |
| No new service or product runtime (AP-20); no full ArchiMate 3.2 certification or full TOGAF conformance claim — the claim is profile-scoped legality | `01 §2a`, `§6`; `04 §5` |
| Deferred: `C-11` Sales is DEFERRED and **not seeded active** until M3 opens (catalogue defines 22; active seed is 21; `c-11` element absent) | `02 §3`, `§3d`, `§7` O-11; `03 §3.1` |
| TOGAF standard's own evolution (The Open Group Architecture Forum, how TOGAF's own artefacts change) — conveyor implements the ADM, Architecture Board and governance for the enterprise's own architecture records; the framework's governance does not transfer and is deliberately out of scope. Expected scope, not a gap: "If you expect TOGAF's governance — that the framework controls how its own artefacts evolve — you will find the ADM structure in conveyor, but no mechanism for the standard's own evolution. The artefacts are there; the framework's governance is missing." | owner direction 2026-12-20 |

## 2. Stakeholders and concerns `[S]` (inventory `01-prior/02 §3.1`; concern mapping `[N]`)

Stakeholders are the `SH-01…SH-08` inventory from `01-prior/02 §3.1` (source: prior analysis, not re-decided). The concern→view column is new framing `[N]`.

| ID | Stakeholder | Definition (from `01-prior/02 §3.1`) | Primary concern → view `[N]` |
|---|---|---|---|
| SH-01 | Programme owner / sponsoring group / SRO | Accountable for coherent capability and benefits; authorises mandate, brief, tranches | Capability and benefit realisation → this vision, roadmap, benefits |
| SH-02 | BCM (Business Change Manager) | Owns benefit profile, measurement and realisation transition | Benefit traceability → `benefits.trace` (C-U5), C-21 |
| SH-03 | Architecture Board | Approves principles catalogue, contracts, compliance, waivers; charter + decision limits | Principles, phase gates, compliance → §5, §8, `DECISION-REGISTER.md` |
| SH-04 | Programme governance seats | Programme board, PMO lead, programme manager/architect, quality manager | Planning/reporting unit and traceability → §6, `TRACEABILITY.md` |
| SH-05 | Delivery teams and agent sessions | Implementers bound via `job_binding`; claim units as issues/lanes | Target graph and unit waves → §4, §9, `UNITS.md` |
| SH-06 | Tenant operators and client tenants | Tenants (`nonagentic`, `AHTAPol`, `w2v`) and `app_user` seats | Tenant-scoped defaults and catalogue rows → §6, §7 |
| SH-07 | Operations / on-call | Incident, runbook, postmortem, andon; release gate | C-09 Software delivery → §6 |
| SH-08 | Marketing/sales staff and product-application audiences | Operating staff and target audiences of merqi.nl, raisemytickets.com, w2v | VS-03 and C-10…C-15 → §6 |

**GAP (from `01-prior/02` §4; findings-method Trace-chain gap 4):** `SH-01…SH-08` carry zero graph edges in all four prior trace chains; the skill pin `stakeholder -[influence]-> goal` is not yet applied. No `stakeholder_map` edges are planned in C-U9/C-U6. Recorded as a GAP row in `TRACEABILITY.md`; not filled here.

## 3. Baseline architecture (as-is) `[S]`

**Tool and record today (`02 §2`, `03 §2`, verified at `origin/main` `719bff5352`):** the profile `conveyor-archimate-3.2-v1` admits 30 element kinds and 11 relationship kinds (`crates/domain/src/profile/archimate.rs`); `models.*` has 7 FORCE-RLS tables and `models.publish` freezes a graph to a `revision` with `content_hash`; `architecture_artifact` is the deliverable layer with 44 `architecture.*` actions; the P0 model `docs/architecture/p0/models/preliminary_psa.archimate.json` carries 10 principle elements `p1…p10` citing a stale row id (`01 §7` item 3; `03 §2`).

**Gaps that matter (`01-prior/02 §5` — G-01…G-12; `02 §2`; `03 §2`):**

| Gap | As-is state | Source |
|---|---|---|
| G-01 | Motivation/Strategy elements exist only as `model_element` kinds or generic artefact entries, never typed rows; no programme Motivation/Strategy model (G-10) | `01-prior/02 §5`; `02 §2` |
| G-02 | `strategy_set`, `campaign`, `lead` carry no anchor to programme/portfolio/project/capability/goal/outcome/benefit | `01-prior/02 §5`; `03 §2` |
| G-03 | `benefit_link.capability_ref`, `operational_outcome`, `strategic_objective` are TEXT, not relational | `01-prior/02 §5`; `03 §2` |
| G-04 | Two conflicting principle catalogues: SPEC §3 P1–P11 vs PF-1 P1–P10; `programme-architecture.md` claims PF-1 = SPEC §3 unchanged | `01-prior/02 §5`; `01 §1` |
| G-05 | SAFe `value_stream` is flat/portfolio-scoped (no stages); no `course_of_action` table; 7 COAs exist only in the strategy analysis | `01-prior/02 §5`; `02 §2` |
| G-06 | Benefits baselines mostly unmeasured (`B1–B12`, `BL-01…BL-05`); 13 profiles / 31 measurements / 13 transitions snapshot (2026-12-16) | `01-prior/02 §5`; `02 §3a` C-21 |
| G-07 | Phase-G governance incomplete: 100 of 151 live contracts carry no compliance review (measured 2026-12-16) | `01-prior/02 §5`; `02 §3b` C-19 |
| Capability state | `capability` aggregate BUILT; `capability-model.md` C-01…C-17 is a static draft; `capability_domain` has 9 codes; `business_capability` table still in schema; `seed/capability.json` has 20 agent-capability codes | `02 §2`; `03 §2` |
| Trace bridge | `trace_link` `END_TYPES` = 10, no `model_element` write path; `models.traceability` counts ends that cannot be written | `02 §2`; `03 §2` |
| Ledger/evidence | latest migration `0225_autonomy_ceiling.sql` (216 `.sql`); `data-entities.json` 296 entities, 13 contexts, 1471 glossary terms; `0217`–`0222` held by the memory lane `issue/3044-memory-defects` | `03 §2`, `§4`, `§9` |

```mermaid
flowchart LR
  subgraph BASE["Baseline as-is"]
    B1["P0 preliminary_psa p1..p10"]
    B2["Two principle catalogues: SPEC P1-P11 vs PF-1 P1-P10"]
    B3["capability-model.md static C-01..C-17"]
    B4["capability_domain 9 codes; flat SAFe value_stream; no COA rows"]
    B5["trace_link END_TYPES 10; no model_element write"]
    B6["No programme Motivation/Strategy model"]
  end
  subgraph TGT["Target to-be"]
    T1["PF-1 v5 AP-01..AP-20 in governed principles_catalog and snapshot"]
    T2["Catalogue C-01..C-22, 21 active, in 7 L1 default domains"]
    T3["Programme Motivation/Strategy model core in models.* (C-U9)"]
    T4["trace_link END_TYPES 10 to 18; typed rows authoritative"]
    T5["0226 anchors; 0227 7 domains; 0228 drop business_capability"]
    T6["Model-backed ADM artefacts; Board subject_kind=model"]
  end
  B1 --> T1
  B2 --> T1
  B3 --> T2
  B4 --> T2
  B4 --> T5
  B5 --> T4
  B6 --> T3
  T2 --> T3
  T4 --> T3
  T3 --> T6
```

## 4. Target architecture (to-be) `[S]`

**One record, one graph.** The target is one Postgres record database with one Motivation/Strategy graph in `models.*` (one model anchored by **at most one** of `project_id | programme_id | portfolio_id`, CHECK `num_nonnulls(...) <= 1`; the conveyor programme model is `programme_id`-anchored), existing typed rows authoritative and bound by `trace_link`, and `architecture_artifact` as the ADM deliverable layer (`03 §1`, `§3.1`, `§3.2`). No new table is added; the evolution is two expand-only migrations (`0226`, `0227`), one later contract migration (`0228`), code-only trace-end and Board-subject changes, seeded contents and committed hash-bound mirrors (`03 §1`).

**Target graph layers.** Legal relationship kinds only (11-kind profile); the pins used are `driver|assessment|principle -[influence]-> goal`, `outcome -[realization]-> goal`, `requirement -[realization]-> principle`, `resource -[assignment]-> capability`, `capability -[realization]-> course_of_action`, `capability -[serving]-> value_stream`, `value_stream -[composition]-> stage`, `stage -[flow]-> stage`, `value_stream -[realization]-> outcome`, `course_of_action -[realization]-> goal|outcome` (`03 §3.1`). The draft model in `05-model/` additionally uses two profile-legal edges from the source chains and discloses both: `capability -[realization]-> requirement` and one `requirement -[realization]-> goal` (`rq-13→go-08`); see `05-model/README.md`.

```mermaid
flowchart TB
  subgraph MOT["Motivation layer"]
    SH["SH-01..08 stakeholders"]
    DR["DR-01..10 drivers"]
    AS["AS-01..08 assessments"]
    GO["GO-01..12 goals"]
    OUT["OUT-xx outcomes; catalogue missing"]
    RQ["RQ-01..14 requirements; constraints meta.type=constraint"]
    AP["AP-01..20 principles ap-01..ap-20"]
  end
  subgraph STR["Strategy layer"]
    RES["RES-01..14 resources"]
    CAP["C-01..C-22 capability elements c-01..c-22; c-11 absent until M3"]
    VS["VS-01..03 value_stream elements vs-01..vs-03"]
    STG["ST-01..14 stage elements meta.key st-xx"]
    COA["COA-01..07 course_of_action elements coa-01..coa-07"]
  end
  subgraph DEL["Typed rows and deliverable layer"]
    PRJ["project / programme / portfolio"]
    CMP["campaign / lead"]
    SS["strategy_set"]
    BEN["benefit_profile / benefit_link"]
    ART["architecture_artifact with meta.model_id/view_id/graph_hash"]
    TL["trace_link: 18 ends after C-U2"]
  end
  DR -->|influence| GO
  AS -->|influence| GO
  AP -->|influence| GO
  OUT -->|realization| GO
  RQ -->|realization| AP
  RES -->|assignment| CAP
  CAP -->|serving| VS
  CAP -->|realization| COA
  VS -->|composition| STG
  VS -->|realization| OUT
  COA -->|realization| GO
  CAP -.->|traces| TL
  TL -.->|realises| PRJ
  TL -.->|realises| CMP
  TL -.->|derives| SS
  TL -.->|realises| BEN
  ART -.->|renders| CAP
```

| Canonical identifier | Canonical home | Named reader (AP-09) | Source |
|---|---|---|---|
| `C-01…C-22` (22 defined / 21 active) | `capability.code` + `model_element.meta.key='c-01'…` (`c-11` only at M3) | `capabilities.list\|get`, `capabilities.portfolio`, tranche review | `03 §3.4` |
| `AP-01…AP-20` | `architecture_artifact_entry.axis_a` (PF-1 v5) + `model_element.meta.key='ap-01'…` | `architecture.artifacts_entries`, `phases_advance(preliminary)`, `check-principles.py` | `03 §3.4` |
| `VS-01…VS-03`, `ST-01…ST-14`, `COA-01…COA-07` | `model_element` `value_stream` / `course_of_action`, `meta.key` | `models.validate\|traceability\|gaps`, `benefits.trace`, `capabilities.portfolio`, `campaign.create` | `03 §3.4` |
| `GO/OUT/DR/AS/RQ/SH-##` | `model_element` `meta.key` | `benefits.trace`, `models.completeness`, tranche review | `03 §3.4` |

## 5. Architecture principles `[S]`

PF-1 v5 is one catalogue of **20 entries in a fresh `AP-01…AP-20` namespace**, carried by the governed `architecture_artifact(type='principles_catalog')` row (superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`) with `docs/SPEC_V2.md` §3 as a checked projection and a committed hash-bound snapshot `docs/architecture/principles/catalogue.v5.json` (`01 §1`, `§3`). It keeps two groups in one namespace: **System invariants `AP-01…AP-10`** from SPEC §3 and **Architecture principles `AP-11…AP-20`** from PF-1; SPEC P1 and PF-1 P1 merge into `AP-11` (`01 §1`, `§2a`). No old `P#` series survives as authority; old citations map by source namespace through the crosswalk in `01 §4a` (`01 §1`, `§4a`).

- **Citation:** normative references are `AP-##` (optionally `AP-##@v5`); model element keys are `ap-01…ap-20` carrying `meta.pf1_entry_uid` + `meta.pf1_version='v5'`; rows cite via `capability.meta.principles` (`[{id, entry_uid}]`) and the graph expresses `principle -[influence]-> goal|outcome` and `requirement -[realization]-> principle`; per D-8 there is **no** `architecture_artifact_entry` trace end; the owner decided on 2026-12-19 (R-17) to **add the trace meta column** (`01 §3`).
- **Data principles** `DP-1…DP-13` are a subordinate domain extension crosswalked to AP-11/13/15/16/17; owner decision R-02 (2026-12-19) folds `DP-1…DP-13` into v5 now (`01 §3`, `§4a`; `03 §8` D-1).
- **Enforcement/realization** is one entry per AP in `01 §2b`; derivation must cover all 20 entries against benefits `B1–B6` and realization must name a path existing at HEAD (P-U3; `01 §5`). Full catalogue text lives only in `01 §2a` / `§2b` and is not restated here.

## 6. Business architecture: capability catalogue `[S]`

**Catalogue.** 22 capabilities `C-01…C-22` are defined in **7 L1 capability domains** (per-tenant seeded defaults, tenant-editable labels and extension); **21 are active seeded** (`C-01…C-10`, `C-12…C-22`) and **`C-11` Sales is DEFERRED**, not seeded active until M3 opens (`02 §1`, `§3`, `§3d`, O-2/O-3/O-11). The catalogue replaces the "17 capability-envelope projects" as the unit of planning and reporting: all 75 `seed/programme.json` project rows (including the 17) stay delivery work packages linked by `trace_link`, and one NEW read `capabilities.portfolio` aggregates by `C-ID` over existing tables (`02 §4B`; `02 §7` O-6).

**One definition, two usages.** The `capability` aggregate (0187) is the authoritative definition for both the business catalogue (`meta.catalogue_id='business'`) and the AI-agent capability usage (`seed/capability.json` 20 codes, no `catalogue_id`); the ArchiMate Strategy `capability` element (`c-01`…`c-22`) is the representation of the same fact, bound one-to-one by a `trace_link` kind `traces` (row → element), never copied (`02 §3d`; `03 §3.3`). Uniqueness: exactly one active `traces` trace_link per capability row↔element, and unique `model_element.meta.key` per model (`02 §3d`; `03 §3.3`; `04 §9 SF-6`).

```mermaid
flowchart LR
  D1["strategy_architecture"] --> C18["C-18 Strategy and motivation modelling"]
  D1 --> C02["C-02 Enterprise architecture design (ADM)"]
  D1 --> C19["C-19 Architecture governance and compliance"]
  D1 --> C20["C-20 Capability-based planning"]
  D2["programme_benefits"] --> C01["C-01 Portfolio and programme management"]
  D2 --> C21["C-21 Benefits realisation management"]
  D3["organisation_governance"] --> C05["C-05 Decision forums"]
  D3 --> C06["C-06 Accountability assignment (RACI)"]
  D4["delivery_operations"] --> C03["C-03 Project delivery"]
  D4 --> C04["C-04 Work-package completion"]
  D4 --> C09["C-09 Software delivery"]
  D5["market_content"] --> C10["C-10 Marketing"]
  D5 --> C11["C-11 Sales DEFERRED"]
  D5 --> C12["C-12 Content production"]
  D5 --> C13["C-13 Content analysis"]
  D5 --> C14["C-14 Website review and redesign"]
  D5 --> C15["C-15 Web presence"]
  D6["measurement_data"] --> C07["C-07 Measurement and improvement"]
  D6 --> C16["C-16 Knowledge and memory"]
  D6 --> C22["C-22 Data architecture and ownership"]
  D7["platform_tools"] --> C08["C-08 Tool governance"]
  D7 --> C17["C-17 Agent integration"]
```

**Value streams and courses of action.** `VS-01…VS-03` with stages `ST-01…ST-14` and `COA-01…COA-07` are defined in `01-prior/02 §3.10–§3.11` and carried in `02 §3b`. Stages are model-only (`value_stream` elements, `meta.key='st-xx'`). Owner clarification 2026-12-19 (R-05, R-10): the SAFe `value_stream` row is the value stream inside a project and the ArchiMate `value_stream` element is the enterprise/domain value stream related to the Business Model Canvas — distinct concepts. `course_of_action` is model-only, no table (`02 §3d`; `03 §3.3`). The Phase B Business layer (actors `BA-nn`, roles `BR-nn`, services `BS-nn`, functions `BF-nn`, processes `BP-nn`, objects `BO-nn`, capability×stage matrix and RACI) is **DECIDED 2026-12-19** in `BUSINESS-ARCHITECTURE.md` and `docs/architecture/conveyor-strategy/` (`P-BA-01…P-BA-08`; extend C-U9/C-U6); the model stays an offline draft until the units land.

## 7. Data and information architecture `[S]`

**Target in one sentence.** One Postgres record DB, one Motivation/Strategy graph in `models.*`, typed rows authoritative and bound by `trace_link`, `architecture_artifact` as the ADM deliverable layer, and the `data-entities.json` catalogue (296 tables, 13 contexts) + governance rows regenerated after every schema change; **no new table** (`03 §1`).

| Change | What | Source |
|---|---|---|
| `0226_strategy_architecture_join.sql` (C-U4, absorbs DU1) | Expand-only: nullable scope anchors on `model` (`programme_id`, `portfolio_id`), `strategy_set` (`programme_id`, `portfolio_id`), `campaign` (`programme_id`, `project_id`, `strategy_set_id`) with **tenant-composite FKs**, `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio`, composite `model_project_fk`, at-most-one CHECKs, partial indexes | `03 §4.1`; `04 §9 MF-3` |
| `0227_capability_domain_vocabulary.sql` (C-U1, absorbs DU2) | Nine `capability_domain` codes → 7 seeded per-tenant default codes; remap `operations`→`organisation_governance` (and content/website/marketing/sales_crm→`market_content`, fulfilment→`delivery_operations`, conversation→`platform_tools`, research/money→`measurement_data`); legacy 9 deleted only when unreferenced; FORCE RLS lifted/restored in-transaction; trigger ensures defaults only | `03 §4.2`; `04 §9 MF-5` |
| `0228_drop_business_capability.sql` (DU4) | Contract migration in a later release (≥1 release after seed live): `DROP TABLE business_capability`; re-point list incl. `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability`, `safe_work_items.rs:639-643`, `check-data-architecture.py:112`; `data-entities.json --write` → 295 tables | `03 §4.3`; `04 §9 SF-3` |
| Code-only | `trace_link::END_TYPES` 10→18 (adds `model_element`, `benefit_profile`, `programme`, `capability`, `value_stream`, `nonfunctional_requirement`, `strategy_set`, `campaign`); Board `subject_kind='model'`; model-backed artefact validation (422 `artifact_model_unpublished\|artifact_model_stale\|artifact_view_mismatch`); strict `campaign.create`; `campaign.get\|list`; `benefits.trace`; `capabilities.portfolio`; changed create-only `seed_catalogue` importer | `03 §4.4`; `04 §9 MF-2` |
| Contents | PF-1 v5 artefact + 20 entries + snapshot; 7 default domains per tenant; 21 active `capability` rows from NEW `seed/capability-catalogue.json` (file defines 22; `C-11` DEFERRED); published programme model core (C-U9); bindings + mirror (C-U6); `data-entities.json`/`data-architecture.md` §10 + ERD regenerated by `--write` | `03 §5`; `02 §6` C-U9/C-U6 |

`benefit_link` text columns stay authoritative-until-resolved: `benefits.trace` resolves `capability_ref` → `capability.code` and `strategic_objective`/`operational_outcome` → model element key/name at read time, returning `unlinked[]` for anything unresolved — never guessed, no FK rewrite, `seed/programme-definition.json` stays frozen (`03 §3.3`). Ownership, lifecycle and classification are inherited from each table; business accountability is `capability.meta.owner_role` (`03 §3.3`; `03 §3.4` reader table).

## 8. Traceability and governance model `[N]` (consolidating `03 §3.1–§3.4`, `01 §3`)

**How the chain links.** Motivation → Strategy → delivery rows → benefits: typed rows are authoritative; the graph in `models.*` carries the legal ArchiMate edges; `trace_link` (polymorphic, 18 ends after C-U2, unique per `(tenant, from, to, kind)`, append-only in place) binds rows to model elements and operational records (`C-U2`, `C-U3`, `C-U4`, `C-U5`); `benefits.trace` returns the outcome→goal→driver→principle→capability→value-stream→campaign path and states `unlinked` (`02 §6` C-U5; `03 §3.3`). The full matrices, gaps and unresolved edges are in `TRACEABILITY.md`.

**Governance gates (already BUILT mechanisms unless marked NEW):** `architecture.artifacts_approve` and `board_decide` with `subject_kind='model'` (NEW, C-U3) approve a named published revision (`content_hash`); `architecture.phases_advance` refuses a stale or unpublished model binding (NEW, C-U3); a Phase-G `architecture_compliance_review` records one level per project against AP entries; a deviation is only an `architecture_waiver` naming owner, reason, cost/risk and review date (`01 §3`); every new row/column names a reader under **AP-09** (`03 §3.4`). Sessions prepare evidence and recommendation only; the Board/owner signs (`01 §3`).

**TOGAF ADM coverage of this package.** Status is what the package contains today; every GAP is "not in this pack — proposed follow-up", not a decision.

| ADM item / phase | Covered by (in this pack) | Status; not in this pack — proposed follow-up |
|---|---|---|
| Preliminary — establishment | `01` AP-01…AP-20, §2–§4; `02 §3` C-18/C-19/C-02, `§4B` Preliminary; `06 §1` waves | Partial — principles covered; tailored `adm_profile` content, terminology register and architecture capability project plan not in this pack — proposed follow-up |
| Architecture Board | `02 §3` C-19; `02 §7` O-6 Board `subject_kind='model'`; `01 §3` approval actors; C-U3 | Partial — mechanics; owner decided 2026-12-19 to adopt Board charter, Design Board and decision limits in C-19/C-02/C-U3 (P-BA-06) |
| Architecture compliance & waivers | `02 §3b` C-19, G-07; `01 §3` waiver owner/review date; `06 §3` row 3 | Partial — owner decided 2026-12-19 to adopt the six compliance categories and the waiver/PDCA cycle in C-19/C-02 (P-BA-06) |
| Architecture contracts | `02 §4B` names `statement_of_architecture_work` and `delivery_contract` per phase | Partial — owner decided 2026-12-19 to adopt the full four-contract chain in C-19/C-02/C-U3 (P-BA-06) |
| Architecture maturity model | prior AS-06 (`01-prior/02 §3.3`) names 9 maturity dimensions (0–5) | DECIDED 2026-12-19 — adopt the 9-dimension maturity model under Preliminary (follow-up; deconflict AS-06) |
| Architecture Skills Framework | prior AS-06 names 7 skill categories; `02 §3` C-U7 `strategy-architect` skill; O-8 | DECIDED 2026-12-19 — adopt the 7-category Skills Framework under Preliminary (follow-up) |
| Phase A — Architecture Vision | this `ARCHITECTURE-VISION.md`; `02 §4B` (stakeholder_map, driver_goal_objective, requirements_catalog, solution_concept, SoAW); `01-prior/02 §3` inventory | Partial — no SoAW content/approval, populated stakeholder-map edges or requirements catalogue content in this pack — proposed follow-up |
| Phase B — Business Architecture | `02 §3` C-01…C-22, `§3b` VS/stages; C-U9; `BUSINESS-ARCHITECTURE.md` (decided 2026-12-19) + `docs/architecture/conveyor-strategy/` | DECIDED 2026-12-19 — actors/roles/services/functions/processes/objects, capability×stage matrix, RACI and 5 model views adopted (`P-BA-01…P-BA-08`); extend C-U9/C-U6; model stays offline draft until the DB-created `artifact_type` rows and units land; KPI set, Board charter, compliance/waiver cycle, contract chain, RCDA and Business Model Canvas adopted as follow-ups |
| Phase C — Data Architecture | `03` §2 as-is, §3 target, §4 migrations, §5 contents, §6 phases, §7 units; `04 §6` | Covered — strongest phase; conceptual/logical/dissemination views beyond the ER diagram not planned — proposed follow-up |
| Phase D — Technology Architecture | `02 §4B` one row (`technology_standards`); C-08/C-09 | GAP / thin — no technology baseline/target, standards catalogue or technology-layer elements in this pack — proposed follow-up |
| Phase E — Opportunities & Solutions | `02 §4B`; G-01…G-12 `01-prior/02 §5`; COA-01…COA-07 `01-prior/02 §3.11`; prior COA-N1…N6 | Partial — gap analysis and COA content live only in prior analysis; two COA schemes not reconciled in this pack; no `gap_analysis`/`candidate_solutions` artefact content — proposed follow-up |
| Phase F — Migration Planning | `03 §6` phases 0–4; `03 §7` DU units; `UNITS.md`; `06 §1` | Covered — waves, dependency order and migration plan specified; plateau profile extension decided 2026-12-19 (Table B #7); `implementation_migration_plan` artefact remains a follow-up |
| Phase G — Implementation Governance | `02 §4B` compliance review, waiver, `pm.route_gate`; C-U3 staleness; P-U3 | Partial — compliance categories/waiver cycle adopted 2026-12-19 as follow-up (P-BA-06); G-07's 100 live contracts is parallel track `PT-2` (`06 §3`; `02 §7`) |
| Phase H — Architecture Change Management | `02 §4B` (`project_register_item(kind='change')` or kata, `request_for_architecture`, end-of-tranche review) | Partial — one table row; no change triggers, Request for Architecture Work contract or phase-H artefact/unit in this pack — proposed follow-up |
| Requirements management (continuous) | `02 §4B` (`governed_asset(kind='requirement')`, `requirements.*`, types condition/constraint/assumption/delta); prior RQ-01…14, CON-01…08 | Partial — mechanisms BUILT; no requirements catalogue content in this pack; only 7 of 14 RQs appear in chains and constraints are unconnected — see `TRACEABILITY.md` GAP |
| Architecture KPIs | `02 §3b` C-19 refusal counts, G-07 coverage | DECIDED 2026-12-19 — author the KPI set and heat-map criteria as follow-up under C-07/C-19/C-20 (P-BA-05); no targets invented |
| Enterprise/domain/solution levels, RCDA | `02 §3` C-02/C-19/C-03 | DECIDED 2026-12-19 — adopt RCDA under C-02/C-19 (P-BA-07); level split not mapped |

## 9. Transition architecture and roadmap `[N]` (from `UNITS.md`; `06 §1`, `§5`; `03 §6`)

**14 canonical units in four waves** (canonical set = `06 §1` as amended by `04 §9 MF-4` adding `C-U9`; `06` was reconciled to 14 units and corrected migrations in the 2026-12-19 enhancement pass, logged in `04 §10`; see `UNITS.md`). Wave 1: `P-U1`, `C-U1`, `C-U2`, `C-U3` (owner sign-off signed 2026-12-19). Wave 2: `C-U0` (after P-U1; recorded `1b/2`), `P-U2` (after C-U0), `C-U9` (after C-U1, C-U2, C-U3, P-U1), `C-U4` (after C-U2, C-U1, C-U9; file-sequenced with C-U1 on `migrate.rs`/data catalogue). Wave 3: `C-U5`, `C-U7`, `C-U8`, `P-U3`. Wave 4: `C-U6` (after C-U7) and `DU4` (later release, after C-U1/C-U4 shipped). Migration order: `0226` = C-U4, `0227` = C-U1, `0228` = DU4 (the earlier swapped assignment is corrected in `06 §6` and logged in `04 §10`; ids re-checked at pickup because `0217`–`0222` are held by the memory lane). Parallel programme tracks `PT-1` (benefit baselines `BL-01…BL-05`) and `PT-2` (100 live contracts without compliance review) are governed programme work, not delivery units (`INDEX.md`; `06 §1`; `03 §6`). The package produces no separate plateau artefact (Phase F gap above); `plateau` appears as the `architecture_artifact` field (`plateau='psa'`, `01 §3`), and the owner decided 2026-12-19 (Table B #7) to extend the profile with the `plateau` kind in a follow-up unit.

```mermaid
flowchart LR
  subgraph W1["Wave 1"]
    PU1["P-U1 publish PF-1 v5"]
    CU1["C-U1 0227 domains and seed"]
    CU2["C-U2 trace_link ends"]
    CU3["C-U3 model-backed artefacts"]
  end
  subgraph W2["Wave 2"]
    CU0["C-U0 reconciliation docs"]
    PU2["P-U2 AP namespace and lint"]
    CU9["C-U9 programme model core"]
    CU4["C-U4 0226 join anchors and strict campaign"]
  end
  subgraph W3["Wave 3"]
    CU5["C-U5 benefits.trace"]
    CU7["C-U7 strategy-architect skill"]
    CU8["C-U8 console tab and benefit rail"]
    PU3["P-U3 derivation, gates, evidence truth"]
  end
  subgraph W4["Wave 4"]
    CU6["C-U6 bindings, mirror, live authoring"]
    DU4["DU4 0228 drop business_capability"]
  end
  PU1 --> CU0
  CU0 --> PU2
  PU2 --> PU3
  CU1 --> CU4
  CU2 --> CU9
  CU3 --> CU9
  CU9 --> CU4
  CU4 --> CU5
  CU5 --> CU7
  CU7 --> CU6
  CU5 --> CU8
  CU1 --> DU4
  CU4 --> DU4
```

## 10. Benefits and success measures `[N]` (basis: `02 §3b` C-21, `§7`; `03 §6`, `§8`; `01 §2b`; `01 §5`)

**What acceptance proves — and does not.** The units prove graph legality, binding completeness and that named readers work; **linkage is not benefit realisation** (`02 §7`; `03 §8`). `benefits.trace` reports `unlinked` rather than guessing; `BL-01…BL-05` baselines are unmeasured (G-06) and `PT-1` baselines are a prerequisite before any realisation claim (`03 §6`, `§8`). No benefit target is invented in this pack.

| Measure (from the decided units) | Acceptance evidence | Source |
|---|---|---|
| One principle catalogue, 20 entries; SPEC §3 projection matches snapshot | P-U1 `principles-v5-1…4`; P-U2 `principles-ns-1…4`; P-U3 `principles-der-1…4` | `01 §5` |
| 21 active capability rows, 22 defined, 7 default domains; C-11 excluded | C-U1 `cap-cat-1…5`; DU2/DU3 `data-cap-domain-1…5`, `data-cap-seed-1…4` | `02 §6`; `03 §7` |
| Published model core: COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements, Motivation spine, AP-01…AP-20; `models.validate` 0 errors; `content_hash` returned | C-U9 `arch-model-core-1…3` | `02 §6` |
| All 21 active capability rows and 3 SAFe value-stream rows bound; zero unbound reported; uniqueness enforced; Phase A/B advance; mirror hash equals published revision | C-U6 `arch-model-1…4`; DU6 `data-mirror-1…5` | `02 §6`; `03 §7` |
| Stale/unpublished model binding refused at artefact create and phase advance | C-U3 `arch-bind-1…4`; P-U3 `principles-der-2` | `02 §6`; `01 §5` |
| Strict `campaign.create` refuses missing/foreign/unpublished COA; `campaign.get\|list` derived counts | C-U4 `arch-join-1…5` | `02 §6` |
| `benefits.trace` returns the full path or states `unlinked`; no storage on read | C-U5 `arch-benefit-trace-1…4` | `02 §6` |
| Every active capability names a real consumer procedure/metric (AP-09) | `02 §3b` consumer column; `capabilities.portfolio` | `02 §3b` |
| AP-04 instrument rule for new procedures (`benefits.trace`, `capabilities.portfolio`) | Owner decision R-12 (2026-12-19): frozen fixture set + version pin, noise band N/A; seed import rejected (R-14) | `02 §7` O-12; `03 §8` D-12 |

## 11. Risks and mitigations `[S]` (merged and de-duplicated from `01 §6`, `02 §7`, `03 §8`)

| Risk | Source | Guardrail (from the decisions) |
|---|---|---|
| Namespace collisions / blind `P#` replace | `01 §6` | `check-principles.py` scans the declared set (`docs/**` incl. `docs/SPEC_V2.md`, `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`) with a named allowlist, refuses ambiguous `P<n>` with `file:line`, migrates by source namespace; `DP-1…DP-13`; retire `P-01…P-06` fixture |
| Breaking citations in decisions/contracts | `01 §6` | Mechanical alias + review; approved artefact bodies and contracts are immutable — re-key only in new versions/annotations |
| PF-1 evidence defects | `01 §6`; `03 §8` | Re-point, not hide: stale row id, 7/10 derivation edges, retired `scripts/build-programme-seed.py` re-pointed to `seed_programme.rs`, `build-coverage.py --check`, `audit-programme-conformance.py`; no entry-level trace end; the trace meta column is added per owner decision R-17 (2026-12-19) |
| Re-issue integrity of the approved artefact | `01 §6` | v4 immutable; v5 is a new version + fresh verifier + receipt/measure + supersession via sanctioned action; re-author page via `documents.publish`; keep v4 evidence/test |
| Retroactive traceability | `01 §6` | Old designs were not authored against AP; the crosswalk is the record; facts snapshots regenerate from source |
| Governance theatre (approved row/model with no consequence) | `01 §6`; `02 §7`; `03 §8` | Snapshot↔SPEC↔model↔views↔evidence CI check; phase-advance refusal on stale binding; strict `campaign.create` refusal; refusal-count instrument; waiver owner+date; Board decision names revision hash |
| Standards cosplay / profile expansion | `01 §6`; `02 §7` | Profile-scoped claim (30 kinds / 11 relationships); constraints = requirement tagged `constraint`; stages = `value_stream` elements; no `constraint`/`stage` element kinds or `restricts` relationship kind invented; owner decided 2026-12-19 (Table B #7) to extend the profile with the `plateau` kind and transition/Implementation & Migration elements (follow-up); §8.6 wording stands |
| Catalogue bloat / executive wallpaper | `02 §7` | 22 defined / 21 active (`C-11` DEFERRED); every active capability names a real consumer (AP-09); zero-use report retires; no L3 decomposition yet |
| Capability vs process/value-stream conflation | `02 §7` | Capability = enduring ability; stages on `value_stream` elements; procedures in `procedure`; only 11 profile relationship kinds |
| Capability vs AI-capability confusion | `02 §7` | `meta.catalogue_id` marks the business catalogue; one definition two usages; domain migration documented |
| Duplication with SAFe rows (`value_stream`, `strategic_theme`, `epic.value_stream_id`) | `02 §7` | Explicit `trace_link`; keep both concepts; never auto-merge; naming rule |
| Breaking project/benefit FKs or churn | `02 §7` | Keep `C-01…C-17` IDs/names; additive migration; resolve text refs by `trace_link`, no FK rewrite; 0187 ids preserved |
| Unmeasured benefits (G-06); `coverage.json` mistaken for a gap (G-12) | `02 §7`; `03 §8` | PT-1 baselines; `benefits.trace` states `unlinked`; `coverage.json` is a gitignored build product (`.gitignore:45-47`) built and checked by `scripts/build-coverage.py --check`; linkage is not benefit |
| FORCE RLS backfill/remap | `03 §8` | `0227` lifts FORCE on `capability`/`capability_domain` inside the transaction and restores it; migration fixture runs as non-superuser table owner; count assertion per tenant |
| 9→7 collapse & rollback | `03 §8` | Corrected map (`operations`→`organisation_governance`); assert zero rows left on legacy ids; delete legacy rows only when unreferenced; tenant custom codes preserved; prior release re-ensures lazily; store default fallback changed in the same PR |
| Expand/contract window | `03 §8` | `0226`/`0227` nullable/additive; `0228` after one release; rollback plan `backward_compatible=false`; re-point list executed before drop |
| Polymorphic `trace_link` fidelity | `03 §8` | Tenant resolution in same transaction; per-end tests (foreign → 404, unknown → 422); duplicate edge 409; bounded `view` unchanged, `list` covers new ends |
| Migration-ledger conflict | `03 §8` | Allocate ids at pickup; re-check `migrations/README.md`; renumber filename + `migrate.rs` vector; `check-migration-ledger.py --check`; never edit applied files |
| Seed vs live tenant drift | `03 §8` | Changed importer: `CapabilityImport` gains `domain`/`owner_role`; create-only `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from seed row; tenant changes via `capabilities.update`; direct store write under D-9 |
| Catalogue generator drift | `03 §8` | Each migration PR runs `--write` then authors definition/glossary/owner/classification/retention; `--check` red otherwise; never hand-edit generated blocks/ERD |
| Ownership confusion | `03 §8` | Keep table context/owner; business accountability in `capability.meta.owner_role`; C-22 owns the data-architecture procedure; no second table |
| `principles.list` duplicate | `03 §8` | Guard/test refuses a PF-1 duplicate in `governed_asset(kind='principle')`; if mirrored, bind by `meta.pf1_entry_uid` + hash |
| Owner/Board formal sign-off still required (AP-03/AP-12 seed bootstrap; AP-11; AP-09 C-11; AP-04) | `01 §6`; `02 §7` | Put to the owner in `DECISION-REGISTER.md` (R-09…R-12); recommendation recorded per row |

## 12. Decisions recorded and adoption path `[N]` (from `06 §3`; owner decisions 2026-12-19)

**Decisions recorded.** `DECISION-REGISTER.md` carries the **17 canonical owner decisions** as register rows `R-01…R-17` (a new register ID, not an owner numbering) and the eight Phase B positions `P-BA-01…P-BA-08`. **All 17 are signed by the owner on 2026-12-19; decision date and adoption date are 2026-12-19** (`DECISION-REGISTER.md` §1a, §2a, §2b, §3). Deviations and directions recorded: `DP-1…DP-13` folded into v5 now (R-02); no waiver — commitment to refactor from written reports that become GitHub issues (R-03); full catalogue adoption with a GitHub issue (R-04); SAFe value stream (project) and ArchiMate value stream (enterprise/domain, BMC-linked) as distinct concepts (R-05); TOGAF capability-based planning operating model (R-06); no seed import — the database is the truth (R-12, R-14); drop and refactor `business_capability` (R-15); add the trace meta column (R-17); Business layer adopted by extending C-U9/C-U6 (P-BA-01); 3 `artifact_type` rows via DB/migration (P-BA-08); Table B #2/#3/#6/#7 and Table C adopted; OUT catalogue authored now; OUT-04 keeps both goal edges; disconnected families get a source-grounded follow-up pass. Two non-blocking prior decisions — the profile stays permissive and content provenance is deferred — are recorded as "answered/deferred — not blocking", with the `plateau` profile extension noted (Table B #7).

**Authority.** The Architecture Board approves the artefact under `SPEC_V2 §8.1`; the owner signs the decision record and adoption date. The session recorded the owner's answers; Architecture Board approval of the artefact remains under C-19 / `SPEC_V2 §8.1` and no Board approval row is claimed.

**Adoption path (order from `06 §3`, now signed).**
1. Signed: PF-1 v5 (`AP-01…AP-20`) with `DP-1…DP-13` folded in (R-01, R-02).
2. Signed: `C-01…C-22`, the 7 L1 domains and "one definition, two usages" with a GitHub issue to adopt fully; `C-11` excluded until M3 (R-04, R-11).
3. Signed: value streams distinct by level (R-05), citation rule (R-10), trace meta column added (R-17).
4. Signed: planning/reporting unit, Board model subject and `capabilities.portfolio` (R-06); anchors, strict campaign, SoR and approved-strategy-set rule (R-07).
5. Signed: `strategy-architect` skill and role/skill rows (R-08).
6. Signed: no seed import — database is truth (R-12, R-14); delete after remap (R-13); drop and refactor (R-15); retired script archived (R-16); AP-04 fixture+pin instrument for `benefits.trace` / `capabilities.portfolio` (R-12).
7. Signed: no old-`P#` waiver — refactor from written reports that become GitHub issues (R-03); Phase B positions `P-BA-01…P-BA-08` decided; Table B/C dispositions recorded.

**After sign-off.** Re-baseline to the current `origin/main`, renumber/confirm migrations `0226`/`0227`/`0228` against `migrations/README.md` at pickup, rewrite the 14 unit skeletons into issue-contract bodies (not the skeletons) and pass `python3 scripts/ci/board.py --contract-body <body>` / `--dor` before creating any unit issue (`06 §2`, `§3`, `§6`). The follow-up unit issues approved by the owner (2026-12-19) are opened on #3100.

## 13. Glossary and references `[N]`

- **Glossary:** `GLOSSARY.md` (terms, canonical ID formats, do-not-confuse pairs).
- **Matrices and gaps:** `TRACEABILITY.md`; **unit set:** `UNITS.md`; **decisions:** `DECISION-REGISTER.md`; **landing page and source URLs:** `INDEX.md`.
- **Decided sources:** `00-decisions/01` (principles), `02` (capability catalogue), `03` (data architecture); review trail `04` (audit + fixes), `05` (adversarial review), `06` (readiness review) — reviews are review trail, not decisions.
- **Prior and inputs:** `01-prior/01–03` (report plan, analysis A inventory/chains, analysis B capability design — superseded where later decisions differ); `02-inputs/01–02` (advocate arguments).
- **Sources:** `03-sources/01–02` (two TOGAF ADM deck transcripts, 59/59 slides each), `03-sources/03-articles-digest.md` (8 URLs: 7 readable, 1 JS-only unreadable — Horizzon), `03-sources/04-gemini-model-ideas.md` (stimulus under critique, illegal kinds/edges), `03-sources/05-repo-evidence.md` (read-only repo survey); original decks in `04-originals/`.
- **Repo evidence baseline:** `origin/main` `719bff5352` (2026-12-19); line citations were originally measured at `d1e3b86951` and are to be refreshed at issue pickup (NT-1, `04 §9`).


---

# ===== FILE: BUSINESS-ARCHITECTURE.md =====

# Business Architecture — conveyor (TOGAF Phase B)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 ·
**Status:** **DECIDED — owner, 2026-12-19.** The owner signed the 17 canonical decisions and
decided the Phase B positions (`P-BA-01…P-BA-08`) on 2026-12-19 (decision date and adoption date
2026-12-19; `DECISION-REGISTER.md` §1a, §2a, §2b). The Business-layer content, its catalogues and
matrices are adopted as the Phase B baseline. The ArchiMate model stays an offline draft (no
`content_hash`, model_id, view_id, render, database row or live
`models.*`/`architecture.artifacts_*` apply) until the C-U9/C-U6 extension and the DB-created
`artifact_type` rows land; this page is not an ArchiMate certification or full TOGAF conformance
claim.

**Shorthand used in this page.** `01`–`06` = `00-decisions/01-principles-authoritative.md` …
`00-decisions/06-final-review-readiness.md`; `prior` = `01-prior/02-strategy-motivation-analysis.md`;
`SPEC V2 §…` = `docs/SPEC_V2.md`; `capability-model §…` =
`docs/plans/architecture/capability-model.md`; `service-catalogue §…` =
`docs/plans/architecture/service-catalogue.md`; `current-state §…` / `future-state §…` =
`docs/plans/architecture/current-state.md` / `future-state.md`; `deck N slide M` =
`03-sources/01-deck-togaf-adm-non-agentic.md` (same slide numbering as `02-deck-…`);
`articles §N` = `03-sources/03-articles-digest.md`. Tags: **`[S]`** = sourced from a decided doc or
verified repository evidence; **`[N]`** = new framing or synthesis authored for this Phase B page;
**DECIDED 2026-12-19** = position decided by the owner on 2026-12-19 (decision and adoption date 2026-12-19);
**PROPOSED** = still-open proposal awaiting an owner decision; **GAP** = not evidenced in
the sources; **UNVERIFIED** = named but not measurable offline.

**Reading companion.** The profile-legal ArchiMate 3.2 Phase B model and its three bound views are
in the conveyor-tool project `docs/architecture/conveyor-strategy/` (manifest, model, bindings — one declared binding plus four unbound draft views;
checked offline by `scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`). Mermaid
viewpoints mirrored from that model are in `05-model/BUSINESS-VIEWPOINTS.md`. The Motivation +
Strategy model is unchanged in `05-model/conveyor-target.archimate.json`.

---

## 1. Purpose, scope and method

**Purpose.** Give the conveyor programme its TOGAF Phase B business architecture: the business
actors, roles, capabilities, value streams and stages, business services, functions, processes,
business objects, contracts and measures that the enterprise uses to deliver strategy → completed
work package, in the ArchiMate 3.2 Business layer, with every element traceable to a source.

| In scope (this page; Business-layer content adopted 2026-12-19) | Source |
|---|---|
| Business model / operating model, boundaries and consumers | `SPEC V2 §0.1–§0.4`, `§0.6`; `02 §3d` |
| Business actors `BA-nn`, roles `BR-nn`, assignment and RACI accountability | `prior §3.1`; `SPEC V2 §0.1`, `§4.7`, `§6`, `§8.1`, `§8.3`; `02 §3a`; `capability-model §3.4` |
| Canonical capabilities `C-01…C-22` in 7 domains (21 active; `C-11` DEFERRED) | `02 §3`, `§3a`, `§3b` |
| Value streams `VS-01…VS-03`, stages `ST-01…ST-14`, capability × stage matrix | `prior §3.10`; `02 §3b`; `03 §3.1` |
| Business services `BS-01…BS-22` (21 active; `BS-11` deferred), functions `BF-nn`, processes `BP-nn`, objects `BO-nn` | `service-catalogue §2–§4`; `capability-model §5`; `SPEC V2 §8.1`, `§8.3`, `§10.3`; repo tables/actions |
| Interactions, contracts, measures; Phase B deliverable coverage; gaps and `P-BA` positions | `SPEC V2 §8.1`, `§8.3`; `deck 1 slide 4`, `slide 41`, `slide 42`, `slide 58`; `articles §3`, `§6`; `03-sources/06-framework-application.md` |

| Out of scope / excluded | Source |
|---|---|
| `C-11` Sales and `BS-11` Sales: **DEFERRED**, not seeded active and excluded from the active model/views until M3 opens | `02 §3a`, `§3d`, O-11; `03 §3.1` |
| Stage `ST-14` Sales is deferred: its Strategy reference element stays in the model for composition/flow continuity, but no active process or business service realizes it; the other 13 stages carry active process realization | `prior §3.10`; `03 §3.1` |
| No new element kind; the profile stays `conveyor-archimate-3.2-v1` (30 kinds / 11 relationships). `business_event`, `business_interaction`, `product`, `contract`, `representation` are deferred profile kinds and are not used; events are expressed by `triggering`/`flow` between existing elements | `crates/domain/src/profile/archimate.rs`; `archimate-modeller` skill |
| No new table, second store or runtime; no change to `003/0009/0054/0144/0187/0200/0208` schemas; business objects are described over the existing tables | `03 §1`, `§3`; `SPEC V2 §10.3` |
| No live `models.*` / `architecture.artifacts_*` create, validate-as-live, render, publish or approval; no model hash is claimed | `03 §1`; `archimate-modeller` skill transport rules |
| No full ArchiMate 3.2 metamodel or TOGAF conformance claim; profile + reference legality only | `04 §5`, `§6`; `SPEC V2 §8.6` |

**Method and notation.**

- **ArchiMate 3.2 Business layer** uses the six profile kinds: `business_actor`, `business_role`,
  `business_process`, `business_function`, `business_service`, `business_object`
  (`crates/domain/src/profile/archimate.rs`). Relationship direction is semantic
  `source -[kind]-> target`: `realization` realizer → realized; `serving` provider → consumer;
  `assignment` holder → held; `access` user → object; `triggering` predecessor → successor;
  `composition` whole → part (same layer only) (`archimate-modeller` skill).
- **BIZBOK → ArchiMate mapping** (articles §6, §2, §3, matched by definition not name):
  Organization and Business Unit → `business_actor` (composed when hierarchical);
  Stakeholder → `stakeholder` generally, `business_role` for an operational role;
  Value Stream and Value Stream Stage → `value_stream` (stage is a lower-level `value_stream`, not a
  kind); Business Process → realizes a value stream stage; Business Function → realizes a
  capability; Business Service → externally visible behaviour offered to consumers; Business
  Object → passive structure accessed by behaviour. A process may be realized by application
  processes/components in later layers (not modelled here beyond the action-family reference).
- **Status discipline.** A business service is called served only where the cited action family
  exists in the repository evidence; built state is the coverage record's, never this page. Every
  `PROPOSED` item names the owner decision it needs; positions decided 2026-12-19 are recorded in
  §13 and `DECISION-REGISTER.md` §2a. Where the sources are silent the row says
  `GAP` or `UNVERIFIED` rather than filling it.

---

## 2. Business model and operating model

**What conveyor is.** One multi-agent framework that carries a real outcome from strategy to a
completed work package, for conveyor's own estate and for the tenant product applications it
serves (`SPEC V2 §0.1`, `§0.4`). The framework's model is one record and one gate set across four
layers — Strategy, Tactical programme/architecture management, Operational project execution,
Operational work-package completion — and a layer never invents a second store of the layer above
(`SPEC V2 §0.1`).

**Consumers, products and channels.**

| Concept | What the sources state | Source |
|---|---|---|
| Tenants | `nonagentic` (software), `AHTAPol` (health-technology-assessment), `w2v` (media); future tenants add their own | `SPEC V2 §4.6`; `seed/organisation.json`; `prior §3.1` SH-06 |
| Product applications | conveyor itself, merqi.nl (marketing), raisemytickets.com (ticketing sales, conversation runtime is the separate agent platform), w2v media estate | `SPEC V2 §0.4`; `prior §3.1` SH-08 |
| Value proposition `[N]` | Carry strategy → completed work package on positions, gates, baselines and evidence; measure benefits against frozen baselines; run the CMMI-5 improvement loop standing | `SPEC V2 §0.1`, `§0.5`; `prior §3.2` DR-01, DR-02, DR-07; `02 §3a` |
| Channels / surfaces | Exactly three: Leptos web UI (`apps/web`), Bevy game UI / Gemba Walk client (`apps/walk`), MCP (`/mcp`). The agent platform is an MCP client, not a fourth surface | `SPEC V2 §0.3` |
| External boundaries | The agent platform (separate product, MCP consumer, no shared runtime/decision store); shared website scaffolding/hosting harness (conveyor authors/publishes content, does not own it); product application runtimes (not absorbed); video/render deferred; customer care and tenant provisioning outside conveyor | `SPEC V2 §0.6`; CON-01…CON-06 `prior §3.7`; D80–D82 |
| Operating structure | One `position` graph, two chains: line (tenant → department → job, permanent) and change (portfolio → programme → project → work package, temporary); RACI assignments name a position, never a user; vacant seat keeps authority and loses its vote | `SPEC V2 §4.7` |
| Outcome chain | Strategy rows → tactical architecture rows → project execution rows → work-package completion rows; top-down objectives/baselines/gates and bottom-up coach/kata improvement write one decision ledger | `SPEC V2 §0.1` |
| Commercial model (price, revenue, unit cost) | **GAP** — not stated as a business model in the sources; the only cost measures named are benefit-profile cost groups (`SPEC V2 §8.3`) and metering/billing rows (RES-05, TS-09). No price or revenue model is invented here | `SPEC V2 §8.3`; `capability-model §5.4` |

**Operating model in one sentence `[N]`.** Strategy and scope are held in portfolio, programme,
tranche, benefit-profile and architecture-artifact rows; projects and work packages execute through
cards, runs, approvals and evidence; every gate is a typed approval; the CMMI-5 loop turns measured
deviation into a versioned configuration change; and every layer reports to the same tenant-scoped
record (`SPEC V2 §0.1`, `§0.5`, `§8.1`, `§8.3`).

---

## 3. Business actors, roles and accountability `[DECIDED 2026-12-19]`

**Distinction used.** A **business actor** is an organisation, unit or party that can perform
behaviour (tenant, governance body, programme office, delivery team, owner). A **business role** is
a duty/seat/position holder (SRO, programme architect, implementer, meeting chair). The prior
`capability-model.md` §3.4 R-H01…R-H12 typed all twelve as "business actor", and `SH-01` conflates
owner, sponsoring group and SRO while `SH-04` conflates four programme seats — those conflations
are recorded as GAPS, not silently copied. **External systems are not business actors:** the agent
platform (R-E01) and shared website harness (R-E02) are envelope-edge external systems
(`capability-model.md` §3.5; `SPEC V2 §0.4`, `§0.6`); the model does not give them a Business-layer
kind.

### 3.1 Business actors `BA-nn`

| Actor | Definition / role | Grounding (existing ID / source) |
|---|---|---|
| **BA-01** Tenant `nonagentic` | First tenant; industry `software` (IT development and operations); own departments and jobs | `seed/organisation.json` `industries[0]`; `SPEC V2 §4.6`; SH-06 |
| **BA-02** Tenant `AHTAPol` | Tenant in industry `health-technology-assessment`; own departments and jobs | `seed/organisation.json` `industries[1]`; `SPEC V2 §4.6`; SH-06 |
| **BA-03** Tenant `w2v` | Tenant in industry `media`; own departments and jobs | `seed/organisation.json` `industries[2]`; `SPEC V2 §4.6`; SH-06 |
| **BA-04** Programme owner (the owner) | Human party; signs the decision record and adoption date; may hold any human seat in a forum; sessions never write `owner`/`approved_by`/`SRO` on the owner's behalf | `01 §3`; `SPEC V2 §6.8`; part of SH-01 |
| **BA-05** Sponsoring group | Programme governance body; authorises the mandate, approves the programme brief and authorises definition; approves the tranche review (`gate='tranche_review'`) | `SPEC V2 §8.3`; `seed/programme-definition.json` `jobs`; `seed/role-dispositions.json`; part of SH-01 |
| **BA-06** Programme Board | Decision forum; "programme board is the SRO's decision forum"; approves the refined vision and governance baseline | `SPEC V2 §8.3`; `seed/programme-definition.json` `board`; SH-04 |
| **BA-07** Architecture Board | Architecture governance body (`governance_body(kind='architecture_board')` + membership/charter/commissioning authority/decision limits — charter absent, GAP); approves principles catalogue, contracts, compliance levels and waivers; has sittings | SH-03; `SPEC V2 §8.1`; `00-decisions/02 §3a` C-19 |
| **BA-08** Programme office / PMO and governance seats | Programme office unit; programme governance roles are positions/job keys with authority rows (programme manager/architect, PMO lead, quality manager) | SH-04; `SPEC V2 §0.1`, `§8.3`; `P0-programme-definition §3` |
| **BA-09** Delivery teams and agent sessions | Implementers bound via `job_binding`; claim units as issues/lanes; development projects staffed by delivery/verification jobs | SH-05; `SPEC V2 §0.1`, `§6.4`; `seed/role-dispositions.json` `bound_roles` |
| **BA-10** Operations / on-call | Operations function/on-call: detect, triage, mitigate, resolve and learn from incidents; release gate | SH-07; `SPEC V2 §6.5` |
| **BA-11** Marketing/sales staff and product-application audiences | Operating staff and target audiences of merqi.nl, raisemytickets.com, w2v; plan profiles only (CLAIMED) | SH-08; `SPEC V2 §0.4`; `merqi/M0/stakeholders.md` |

**Actor→role assignment (model edges, selected):** BA-01/02/03 → BR-13 tenant seat holder;
BA-04 → BR-38 owner signatory; BA-05 → BR-01 SRO, BR-02 BCM, BR-31 Sponsoring Group seat;
BA-06 → BR-32 Programme Board seat; BA-07 → BR-16 Board chair, BR-17 Board member, BR-34 asset
owner; BA-08 → BR-02, BR-03, BR-04, BR-05, BR-06, BR-19, BR-25; BA-09 → BR-11, BR-14, BR-24,
BR-36, BR-37; BA-10 → BR-10, BR-23, BR-35; BA-11 → BR-26…BR-30. The model carries every edge with
`meta.source`; no unsourced assignment is drawn.

### 3.2 Business roles `BR-nn`

| Role | Duty / seat | Holder / grounding |
|---|---|---|
| **BR-01** SRO | Sponsoring-group seat; accountable for coherent capability and benefits; accepts benefit realisation | R-H01; `SPEC V2 §8.3`; `02 §3a` C-01 |
| **BR-02** BCM | Owns benefit profile, measurement and realisation transition; signs benefit profile with SRO | R-H02; `SPEC V2 §8.3`; `benefit_owner_job_key=bcm` |
| **BR-03** Programme manager | Programme definition management, tranche evidence, programme cadence; Strategy layer | R-H03; `SPEC V2 §0.1`; `02 §3a` C-01/C-20 |
| **BR-04** Programme architect | Runs tailored ADM; authors artefacts/model; staffs Architecture Board | R-H04; `SPEC V2 §8.1`; `02 §3a` C-02/C-18 |
| **BR-05** PMO lead | Programme office leadership; tactical programme/architecture management layer | R-H05 (bundled); `SPEC V2 §0.1`, `§8.3` |
| **BR-06** Quality manager | Standards conformance, closure evidence, CMMI-5 loop | R-H05 (bundled); `02 §3a` C-07 |
| **BR-07** Project manager | Work-package plan, WBS, assignment, positions, RACI, registers, baselines; requests approvals | R-H06 (bundled); `SPEC V2 §0.1`; `02 §3a` C-03 |
| **BR-08** Kanban coach | Flow protection; one coach card per interruption; closed triage/remedy sets; bounded remedy or escalate | R-H07; `SPEC V2 §6.2` |
| **BR-09** Kata owner | Six Gets; proves change with instrument; adoption handed to a person | R-H08; `SPEC V2 §6.3`; seed key `kata_facilitator` |
| **BR-10** Operations / on-call engineer | Detect, triage, mitigate, resolve, postmortem; gated ops writes | R-H09; `SPEC V2 §6.5`; seed key `sre` |
| **BR-11** Implementer / bound job | Carries a work package through card, run, approval, evidence | R-H10; `SPEC V2 §5.8`; `02 §3a` C-04 |
| **BR-12** Accountable seat (RACI A) | One accountable seat per subject; authority solver and delegation | R-H12; `SPEC V2 §4.7`; `02 §3a` C-06 |
| **BR-13** Position holder / tenant seat holder | Position on line/change chain; tenant `app_user` seat; vacant seat keeps authority and loses vote | R-H11; `SPEC V2 §4.7` |
| **BR-14** Independent approver | Approver ≠ assignee/executor; D77 sole-holder exception recorded | AP-03; `SPEC V2 §5.4`; RQ-06 |
| **BR-15** Meeting chair | Adopts agenda, closes items, publishes minutes behind chair gate | `SPEC V2 §6.8`; T19F |
| **BR-16** Architecture Board chair | Chairs Board sittings; records decisions | `02 §3a` C-02/C-19; T19F |
| **BR-17** Architecture Board member | Qualifying seat per department; records position and dissent | `SPEC V2 §8.1`; T19F |
| **BR-18** Benefit owner | Owns benefit profile and measurement | `SPEC V2 §8.3`; `benefit_owner_job_key` |
| **BR-19** Data owner / steward | Data entity ownership, classification, retention, lineage, quality; `data_asset_ownership` rows and `data.*` actions exist (`02 §3a` C-22 BUILT; `migrations/0210_data_governance.sql`); data governance body target H1 not built | `02 §3a` C-22; `migrations/0210_data_governance.sql`; `data-architecture-review §3.7` |
| **BR-20** Toolkit owner (per service) | Toolkit versions, bindings, credentials, effect classes, `tool_call` ledger | `02 §3a` C-08; `SPEC V2 §11` |
| **BR-21** Knowledge owner | Pins packs, queries knowledge, promotes lessons | `02 §3a` C-16; `SPEC V2 §7.6`, `§9.1` |
| **BR-22** Channel owner / A1 seat | Binds agent capabilities through channels without runtime absorption | `02 §3a` C-17; D81 |
| **BR-23** Release manager / release gate | Holds release gate; deployed identity verification | `02 §3a` C-09; `future-state §2.2`; seed `release_manager` (draft) |
| **BR-24** Development job | Lane → PR → CI → review → merge → deploy → live verify | `SPEC V2 §6.4`; `02 §3a` C-09 |
| **BR-25** Strategy architect (PROPOSED, C-U7 skill) | Owns `strategy_set` links, course-of-action elements, campaign provenance; excludes approve/decide | `01-prior/03 §2`; `02 §3a` C-18, `§6` C-U7 |
| **BR-26** M4 marketing accountable seat | Accountable for C-10 | `02 §3a` C-10 (a project key used as owner-seat placeholder — gap P2-04) |
| **BR-27** Content production seats (M5A/M5T/M5V/ASSET) | Produce text, documents, stills, audio, website content | `02 §3a` C-12 |
| **BR-28** Content analysis seat (M5B) | Analyses content for QC, performance, research | `02 §3a` C-13 |
| **BR-29** Website review seat (M5C) | Reviews site/application; produces redesign | `02 §3a` C-14 |
| **BR-30** Web presence seat (W1) | Authors page spec; publishes versioned content to shared harness | `02 §3a` C-15 |
| **BR-31** Sponsoring Group seat | Authorises mandate, approves brief/definition, approves tranche review | `seed/programme-definition.json` `sponsoring_group`; `SPEC V2 §8.3` |
| **BR-32** Programme Board seat | SRO decision forum; approves refined vision and governance baseline | `seed/programme-definition.json` `board`; `SPEC V2 §8.3` |
| **BR-33** PM job (meta-job) | Turns a request into a governed project; only job that may create/close a project; never sole approver | R-H06; `SPEC V2 §6.1` |
| **BR-34** Asset owner (waiver accepting owner) | Accepts a time-boxed deviation with reason, cost/risk, reassessment date | `SPEC V2 §8.1`; `02 §4B` Phase G |
| **BR-35** Incident commander | May hold a tenant-configured break-glass path with post-hoc review | `SPEC V2 §6.5` |
| **BR-36** Solution architect | Delivery-level design and architecture inception; definition expert panel | `seed/definition-panel.json`; `CLAUDE.md` role table |
| **BR-37** Business analyst | Project brief and analysis/architecture inception; always on the definition expert panel | `seed/definition-panel.json`; `CLAUDE.md` role table |
| **BR-38** Owner (decision record signatory) | Signs the decision record and adoption date | `01 §3`; `SPEC V2 §6.8` |

**Role naming/source GAPS.** `seed/organisation.json` has 56 jobs (16 active, 40 draft; software
37, HTA 9, media 10), while older `current-state §2.1` measured 50 jobs / 5 active; there is no
`programme_architect` or `pmo_lead` seed job key; `kata owner` (capability-model §3.4) vs `kata_facilitator` (seed; SPEC §6.3 calls the role kata);
`media_producer` has a role agent but no disposition entry; `sro`, `bcm`, `sponsoring_group`,
`board` are governance-only with no executor; `benefits_manager` job vs `bcm` role split duties.
These are recorded, not resolved.

### 3.3 RACI accountability matrix `[DECIDED 2026-12-19]`

**Reading rule.** No input seeds a live `raci_assignment` row per capability, and an owner role in
`02 §3a` is **not** a RACI `A` cell (`SPEC V2 §4.7`; `02 §3d` business accountability is
`capability.meta.owner_role`). The **target** accountable seat below is from `future-state §2.2`
(applies P2-04…P2-08 as target accountability; the edit to `capability-model.md` is the Board's)
for C-01…C-17 only; C-18…C-22 have no target row. **R and C/I are `not stated in source` for every
capability** — no per-capability `R`/`C`/`I` seat is named; by `SPEC V2 §4.7` every subject needs
≥1 `R`, so each blank is a real GAP to assign, not an implicit value.

**Owner decision (2026-12-19, P-BA-04).** Adopt the RACI matrix and assign the seats now: derive
and create new roles and RACI as part of the business architecture of the conveyor development
programme — fill the R/C/I cells and the C-18…C-22 target accountable seats from the existing
owner roles and new roles where needed. The cells below remain the as-authored baseline until
that follow-up unit lands.

| Capability | Owner role (`02 §3a`) | Target accountable seat `[T, not live]` (`future-state §2.2`) | R | C / I |
|---|---|---|---|---|
| C-01 | SRO, BCM, programme manager | SRO/BCM/programme manager (R-H01–R-H03) | GAP (not stated) | GAP (not stated) |
| C-02 | programme architect; Board chair | programme architect (R-H04); Board chair seat at the sitting | GAP | GAP |
| C-03 | project manager; PM job | project manager / PM job (R-H06) | GAP | GAP |
| C-04 | bound job; implementer seat | implementer / bound job (R-H10) | GAP | GAP |
| C-05 | meeting chair; `governance_body` | accountable seat (R-H12); `governance_body` is convener, not the seat | GAP | GAP |
| C-06 | accountable seat (RACI `A`); position holder | RACI `A` (R-H12) | GAP | GAP |
| C-07 | quality manager; kata owner | quality manager / kata owner (R-H05, R-H08) | GAP | GAP |
| C-08 | toolkit owner per service | accountable seat (R-H12) | GAP | GAP |
| C-09 | development job; release gate | release-manager seat (R-H12), not the gate | GAP | GAP |
| C-10 | M4 accountable seat | accountable seat (R-H12); M4 | GAP | GAP |
| C-11 | M3 accountable seat (DEFERRED) | — deferred, not seeded active (`O-11`) | — | — |
| C-12 | M5A/M5T/M5V/ASSET seat | accountable seat (R-H12); M5A/M5T/M5V | GAP | GAP |
| C-13 | M5B seat | accountable seat (R-H12); M5B | GAP | GAP |
| C-14 | M5C seat | accountable seat (R-H12); M5C | GAP | GAP |
| C-15 | W1 seat | accountable seat (R-H12); W1 | GAP | GAP |
| C-16 | knowledge owner; T8 job | accountable seat (R-H12); S15/T8/T16 | GAP | GAP |
| C-17 | A1/channel owner | accountable seat (R-H12); S06b–d, A1 | GAP | GAP |
| C-18 | programme architect (lead); strategy-architect; Board approves | no target row (C-18 new) | GAP | GAP |
| C-19 | Architecture Board; programme architect staffs; independent approver | no target row | GAP | GAP |
| C-20 | programme manager + programme architect; SRO/BCM; Board | no target row | GAP | GAP |
| C-21 | BCM owns; SRO accepts realisation | no target row | GAP | GAP |
| C-22 | data owner/steward; C2 owner; programme architect | no target row | GAP | GAP |

**Architecture-process accountability facts (sourced).**

| Activity | Accountable / approver | Responsible / staffs | Source |
|---|---|---|---|
| Architecture artefact authoring (Motivation + Strategy + Business model) | Architecture Board approves the artefact/model; a distinct approver (`architecture.artifacts_approve`, `board_decide(subject_kind='model')`) | programme architect (lead), `archimate-modeller`; `strategy-architect` (NEW C-U7); solution architect / business analyst on the definition panel | `SPEC V2 §8.1`; `02 §4A`; `02 §6` C-U7 |
| ADM phase advance | phase-gate approval is human/dual (authority matrix); `architecture.phases_advance` refuses missing mandatory artefacts; stale/unpublished model-binding refusal is **NEW C-U3** (not yet built) | programme architect prepares; Board/owner decides | `SPEC V2 §6.7`, `§8.1`; `02 §4B`; C-U3 |
| Architecture principles gate | Architecture Board approves the `principles_catalog` artefact | programme architect authors | `SPEC V2 §8.1`; `02 §4A` |
| ADM profile adoption | Architecture Board adopts the tailored `adm_profile` | programme architect drafts | `SPEC V2 §8.1` |
| Compliance review | records exactly one of six levels per delivery project; **reviewer seat not named in inputs — GAP** | programme architect staffs; independent approver (AP-03) | `SPEC V2 §8.1`; `02 §4B` Phase G |
| Waiver | accepting asset owner (named owner, reason, cost/risk, reassessment date); no owner+date → refused | programme architect requests | `SPEC V2 §8.1`; `02 §4B` Phase G |
| Design gate | `pm.route_gate` only against a live approved `delivery_contract`; requester cannot approve own contract | PM route's the gate; independent approver decides | `SPEC V2 §8.1`; `programme-architect` skill |
| Project create/close | only the PM job may create/close; never sole approver | PM job; human/independent approver | `SPEC V2 §6.1`, `§6.7` |
| Merge gate, destructive ops, kata adoption, procedure publish | human approval (dual where marked); defaults are tenant-configured `approval_policy` rows | executor proposes; never approves own work (AP-03) | `SPEC V2 §6.7`, `§6.4`, `§6.5`, `§6.3` |

**RACI model rules that bind every matrix cell** (`SPEC V2 §4.7`, `§5.4`; AP-03; D72/D77):
one `A` per subject and at least one `R`; `R ≠ A` unless the recorded D77 sole-holder exception;
`raci_assignment` names a position, never a user; a vacant seat keeps its authority and loses its
vote (`409 position_vacant`); a benefit resolves to the `A` over its subject, else the change
chain's lowest approve seat; dual control requires ≥2 distinct approvers; a participant whose own
work an item judges is excluded.

---

## 4. Capability catalogue `[S]`

The canonical catalogue is `C-01…C-22` defined in 7 L1 domains; **21 are active** (`C-01…C-10`,
`C-12…C-22`) and **`C-11` Sales is DEFERRED** (`02 §3a`, `§3d`, O-11). Full definitions, maturity
and delivery units are in `02 §3a`; this table is the business-architecture crosswalk to
`BS-nn`/`BF-nn`/`BP-nn` (sections 6–8). Domain codes are per-tenant seeded defaults, tenant-editable
(`02 §3`; `03 §4.2`).

| Capability | Domain (`meta.domain`) | Definition (short, from `02 §3a`) | Owner role (`02 §3a`) | Business service | Realising function(s) |
|---|---|---|---|---|---|
| C-01 | `programme_benefits` | Hold portfolio, programme, tranche, WBS and baseline rows that set what is in flight and how it is reviewed | SRO, BCM, programme manager | BS-01 | BF-03 |
| C-02 | `strategy_architecture` | Run the tailored TOGAF ADM over the profile-legal `models.*` graph and `architecture_artifact` repository | programme architect; Board chair | BS-02 | BF-01 |
| C-03 | `delivery_operations` | Charter, plan, baseline, gate and close a project of any project type | project manager; PM job | BS-03 | BF-05 |
| C-04 | `delivery_operations` | Carry a §5.8 work package through card, run, approval and evidence | bound job; implementer seat | BS-04 | BF-06 |
| C-05 | `organisation_governance` | Convene a typed meeting resolving agenda items into approvals with quorum, rule and minutes; Board sittings | meeting chair; `governance_body` | BS-05 | BF-07 |
| C-06 | `organisation_governance` | Name one accountable and ≥1 responsible seat per subject with authority solver and delegation | accountable seat (RACI `A`); position holder | BS-06 | BF-07 |
| C-07 | `measurement_data` | Baseline process performance, analyse measured deviation, version a configuration change and record adoption (CMMI-5 loop) | quality manager; kata owner | BS-07 | BF-08 |
| C-08 | `platform_tools` | Own the tool estate through one broker (toolkit versions, bindings, credentials, effect classes, `tool_call` ledger) | toolkit owner per service | BS-08 | BF-09 |
| C-09 | `delivery_operations` | Run a development project lane → PR → CI → review → merge → deploy → live verify with rollback; operate incidents/runbooks/postmortems | development job; release gate | BS-09 | BF-10 |
| C-10 | `market_content` | Turn a tenant brief into pull-based campaign and content work whose leads are typed cards | M4 accountable seat | BS-10 | BF-11 |
| C-11 | `market_content` | **DEFERRED** — turn a qualified lead into a governed typed sales card and run the sales procedure; not active until M3 opens (`O-11`) | M3 accountable seat | BS-11 (deferred; excluded) | — |
| C-12 | `market_content` | Produce text, documents, stills, audio and website content and the asset/editing studio | M5A/M5T/M5V/ASSET seat | BS-12 | BF-11 |
| C-13 | `market_content` | Analyse content for QC, performance and research as evidence for a gate | M5B seat | BS-13 | BF-11 |
| C-14 | `market_content` | Review a site/application and produce a redesign without owning the runtime | M5C seat | BS-14 | BF-11 |
| C-15 | `market_content` | Author a page spec, review it and publish versioned content into the shared website harness | W1 seat | BS-15 | BF-11 |
| C-16 | `measurement_data` | Pin knowledge packs, query domain knowledge, promote lessons into reviewed memory | knowledge owner; T8 job | BS-16 | BF-12 |
| C-17 | `platform_tools` | Serve the agent platform as an MCP consumer and bind agent capabilities through channels without absorbing its runtime | A1/channel owner | BS-17 | BF-13 |
| C-18 | `strategy_architecture` | Author, validate and publish the Motivation + Strategy layers in one profile-legal `models.*` graph and trace each element to its operational record | programme architect (lead); `strategy-architect`; Board approves | BS-18 | BF-01 |
| C-19 | `strategy_architecture` | Decide and enforce architecture: Board sittings, phase gates, Phase-G compliance reviews, waivers with owner + review date, principle conformance | Architecture Board; programme architect staffs; independent approver (AP-03) | BS-19 | BF-02 |
| C-20 | `strategy_architecture` | Hold the capability catalogue, value streams and courses of action as the planning unit and trace COA → contract → work package → delivery unit → evidence → benefit | programme manager + programme architect; SRO/BCM; Board | BS-20 | BF-03 |
| C-21 | `programme_benefits` | Define benefit profiles and benefits map, measure baselines/targets, plan transitions and record realised improvement | BCM owns; SRO accepts realisation | BS-21 | BF-04 |
| C-22 | `measurement_data` | Hold the canonical data entity catalogue, ownership, classification, retention, lineage, master-data identity and quality rules as one governed Phase-C model | data owner/steward (`data_asset_ownership`); C2 owner; programme architect | BS-22 | BF-14 |

**Status note.** Maturity, built state and delivery units are not restated here; they remain the
`02 §3a`/`§3b` values and the coverage record (`SPEC V2 §0.7`). `C-11` is not in the active model,
services or views.

---

## 5. Value streams, stages and capability × stage matrix

**Value streams** (`prior §3.10`; `02 §3b`; `03 §3.1`). Each stage `ST-nn` is a `value_stream`
element with `meta.type='stage'` and `meta.key='st-nn'` (no `stage` kind exists); stages compose
their value stream and flow in sequence.

| Value stream | Stages | Outcome (documented chain) | Business processes mapped (section 8) |
|---|---|---|---|
| VS-01 Concept-to-realized-benefit | ST-01 Strategy → ST-02 Tactical architecture → ST-03 Project execution → ST-04 Work-package completion | OUT-04 (every decision auditable) | BP-01, BP-02, BP-03, BP-04, BP-05, BP-06, BP-07, BP-08, BP-09, BP-10, BP-11, BP-13, BP-14, BP-18, BP-19 |
| VS-02 Telemetry-to-configuration improvement (CMMI-5 loop) | ST-05 Detect/escalate → ST-06 Diagnose → ST-07 Change → ST-08 Measure & adopt | OUT-10 (configuration changes measured) | BP-07, BP-12, BP-14, BP-17, BP-19 |
| VS-03 Brief-to-published campaign/site | ST-09 Strategy + brand set → ST-10 Prospecting/reconnaissance → ST-11 Content plan & production → ST-12 Placement & demand → ST-13 Lead qualification & handover → ST-14 Sales (deferred) | OUT-07 (marketing and sales run on governed runs) | BP-15, BP-16 |

| Stage | Name | Value stream | Source |
|---|---|---|---|
| ST-01 | Strategy | VS-01 | `prior §3.10` |
| ST-02 | Tactical architecture | VS-01 | `prior §3.10` |
| ST-03 | Project execution | VS-01 | `prior §3.10` |
| ST-04 | Work-package completion | VS-01 | `prior §3.10` |
| ST-05 | Detect/escalate | VS-02 | `prior §3.10` |
| ST-06 | Diagnose | VS-02 | `prior §3.10` |
| ST-07 | Change | VS-02 | `prior §3.10` |
| ST-08 | Measure & adopt | VS-02 | `prior §3.10` |
| ST-09 | Strategy + brand set | VS-03 | `prior §3.10` |
| ST-10 | Prospecting/reconnaissance | VS-03 | `prior §3.10` |
| ST-11 | Content plan & production | VS-03 | `prior §3.10` |
| ST-12 | Placement & demand | VS-03 | `prior §3.10` |
| ST-13 | Lead qualification & handover | VS-03 | `prior §3.10` |
| ST-14 | Sales (deferred, M3) | VS-03 | `prior §3.10`; `02 §3b` |

**Capability × value-stream stage matrix** (closes the `02` enhancement-addendum §B gap "capability↔stage
matrix absent"; derived only from the text trace in `02 §3b`). `●` = capability serves that stage;
blank = no trace line in the source. `C-11` is excluded (DEFERRED). `ST-14` is deferred.

| Capability | ST-01 | ST-02 | ST-03 | ST-04 | ST-05 | ST-06 | ST-07 | ST-08 | ST-09 | ST-10 | ST-11 | ST-12 | ST-13 | ST-14 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| C-01 | ● | | ● | | | | | | | | | | | |
| C-02 | | ● | | | | | | | | | | | | |
| C-03 | | | ● | | | | | | | | | | | |
| C-04 | | | | ● | | | | | | | | | | |
| C-05 | | | ● | | | | | | | | | | | |
| C-06 | | | ● | | | | | | | | | | | |
| C-07 | | | | | ● | ● | ● | ● | | | | | | |
| C-08 | | | | ● | | | | | | | | | | |
| C-09 | | | | ● | | | ● | | | | | | | |
| C-10 | | | | | | | | | ● | ● | ● | ● | ● | |
| C-12 | | | | | | | | | | | ● | | | |
| C-13 | | | | | | | | | | | ● | | | |
| C-14 | | | | | | | | | | ● | | | | |
| C-15 | | | | | | | | | | | | ● | | |
| C-16 | | | | ● | | ● | | | | | | | | |
| C-17 | | | | ● | | | | | | | | | | |
| C-18 | ● | ● | | | | | | | ● | | | | | |
| C-19 | | ● | | | | | | | | | | | | |
| C-20 | ● | ● | | | | | | | | | | | | |
| C-21 | ● | | | ● | | | | | | | | | | |
| C-22 | | ● | | | | | | ● | | | | | | |

Sources by row: `02 §3b` (all rows); `ST-xx` names `prior §3.10`. Gaps: the matrix has no
`C-11` row (deferred) and no `ST-14` mark; the earlier `02 §4B` claim that a matrix existed was a
GAP (now supplied as PROPOSED from the existing text, not a new trace).

---

## 6. Business services `BS-nn` (DECIDED catalogue, 2026-12-19)

A business service is what a seat or job invokes to get a capability outcome; it is realized by
application services/actions and never calls a technology service directly (`service-catalogue §1`,
§5 rule B2; `capability-model §5`). The draft `service-catalogue.md` names `BS-01…BS-17` for the
17-capability draft; this section keeps those IDs aligned to the canonical catalogue (`C-01…C-17`
are the same seven-plus-ten capability set in `02 §3a`) and **adds `BS-18…BS-22`** for the five new
canonical capabilities `C-18…C-22`. `BS-11` Sales is **DEFERRED** with `C-11` and is excluded from
the active model. Status is `exposed`/`partial`/`absent`/`gap` from the cited decision and draft
service catalogue; built state remains the coverage record's (`SPEC V2 §0.7`).

| Service | Capability | Consumer actor / role | Realising processes / function | Realising application service / action-family evidence | Status |
|---|---|---|---|---|---|
| **BS-01** Portfolio and programme management | C-01 | SRO, BCM, programme manager; operator UI, PM | BP-01, BP-04, BP-10 / BF-03 | `portfolios.*`, `portfolio.in_flight`, `programmes.*`, `tranches.*`, `wbs.*`, `baselines.*`, `benefits.*` (AS-01–AS-05) | exposed (`02 §3a` BUILT) |
| **BS-02** Enterprise architecture design (ADM) | C-02 | programme architect; Architecture Board chair | BP-02 / BF-01 | `architecture.*`, `models.*` (AS-06, AS-07) | exposed (`02 §3a` BUILT) |
| **BS-03** Project delivery | C-03 | project manager; PM job | BP-05 / BF-05 | `projects.*`, `pm.*`, `development_projects.*` (AS-08, AS-09) | exposed (`02 §3a` BUILT) |
| **BS-04** Work-package completion | C-04 | implementer seat / bound job | BP-06 / BF-06 | `cards.*`, `boards.*`, `runs.*`, `approvals.*`, `proofs.*` (AS-10–AS-13) | exposed (`02 §3a` BUILT) |
| **BS-05** Decision forums | C-05 | meeting chair; `governance_body`; Board | BP-08 / BF-07 | `meetings.*`, `architecture.board_*` (AS-14, AS-15) | exposed (`02 §3a` BUILT) |
| **BS-06** Accountability assignment (RACI) | C-06 | accountable seat (RACI `A`); position holder | BP-09 / BF-07 | `positions.*`, `authority.*`, `raci.*`, `collaboration.*`, `messages.*`, `queues.*` (AS-16–AS-19) | exposed (`02 §3a` BUILT) |
| **BS-07** Measurement and improvement | C-07 | quality manager; kata owner; coach | BP-12 / BF-08 | `metrics.*`, `evals.*`, `eval_*`, `benchmark_*`, `coach.*`, `kata.*`, `lessons.*` (AS-20–AS-24) | partial — instruments BUILT, loop CLAIMED (`02 §3a`) |
| **BS-08** Tool governance | C-08 | toolkit owner per service | BP-13 / BF-09 | `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*`, `tool_authoring.*`, `procedures.*`, `authoring.*` (AS-25–AS-28) | exposed (`02 §3a` BUILT) |
| **BS-09** Software delivery and operations | C-09 | development job; release gate; operations/on-call | BP-07, BP-17 / BF-10 | `dev.*`, `ops.*` (AS-29, AS-30) | exposed (`02 §3a` BUILT) |
| **BS-10** Marketing | C-10 | M4 accountable seat | BP-15, BP-16 / BF-11 | `campaign.create`, `lead.capture\|intake\|qualify\|handover`, `strategy.*`, `blog.*` (AS-31 target, AS-32) | partial — canonical `02 §3a` PARTIAL; `actions.json` has `campaign.create` (1) and `lead.*` (7) while draft `service-catalogue §2`/`current-state §2.3` mark the service ABSENT (stale); `campaign.get\|list` absent (NEW C-U3) |
| **BS-11** Sales | C-11 | M3 accountable seat | — | `sales.advance\|approve` exist but **DEFERRED**; excluded from active model | deferred (`02 §3a` O-11) |
| **BS-12** Content production | C-12 | M5A/M5T/M5V/ASSET seats | BP-16 / BF-11 | `produce.*`, `media.*`, `studio.*`, `documents.*`, `decks.*`, `sheets.*`, `music.*`, `speech.*` (AS-34–AS-37) | partial (`02 §3a`) |
| **BS-13** Content analysis | C-13 | M5B seat | BP-16 / BF-11 | `analyse.*`, `produce.qc` (AS-38) | exposed (`02 §3a` BUILT) |
| **BS-14** Website review and redesign | C-14 | M5C seat | BP-16 / BF-11 | `webdesign.*`, `webscraper.*` (AS-39) | exposed (`02 §3a` BUILT) |
| **BS-15** Web presence | C-15 | W1 seat | BP-16 / BF-11 | `publish.start\|status`, `site.plan\|publish` (AS-40) | partial (`02 §3a`) |
| **BS-16** Knowledge and memory | C-16 | knowledge owner; T8 job | BP-14 / BF-12 | `knowledge.query`, `retrieval.query`, `memory.*` (AS-41, AS-42) | exposed (`02 §3a` BUILT) |
| **BS-17** Agent integration | C-17 | A1/channel owner; agent platform (MCP consumer) | BP-18 / BF-13 | `projects.execute`, `channels.*`, `capability_agents.*` (AS-43, AS-44) | exposed (`02 §3a` BUILT) |
| **BS-18** Strategy and motivation modelling | C-18 | programme architect; `strategy-architect`; Architecture Board | BP-02, BP-15 / BF-01 | `models.validate\|publish\|traceability\|impact`, `models.gaps`, `strategy.*` (NEW model core C-U9; AS-06/AS-07 family) | partial — `models.*` BUILT, programme model ABSENT (`02 §3a`) |
| **BS-19** Architecture governance and compliance | C-19 | Architecture Board; programme architect; independent approver | BP-03 / BF-02 | `architecture.reviews_*`, `architecture.waivers_*`, `architecture.board_decide`, `architecture.phases_advance` | exposed mechanism (`02 §3a` BUILT; G-07 coverage gap) |
| **BS-20** Capability-based planning | C-20 | programme manager; programme architect; SRO/BCM; Board | BP-01, BP-04 / BF-03 | `capabilities.list\|get`, `capability_domains.list`, `value_streams.*`, `portfolio.in_flight`; NEW `capabilities.portfolio`; COA elements model-only | partial (`02 §3a`) |
| **BS-21** Benefits realisation management | C-21 | BCM; SRO accepts realisation | BP-01, BP-10, BP-11 / BF-04 | `benefits.*` (profile, baseline, measure, transition, realization_plan, report) — 13 profiles / 31 measurements / 13 transitions (2026-12-16) | exposed mechanism; baselines mostly unmeasured G-06 (`02 §3a`) |
| **BS-22** Data architecture and ownership | C-22 | data owner/steward (`data_asset_ownership`); C2 owner; programme architect | BP-19 / BF-14 | `data.catalog_list\|ownership_list\|classification_list\|retention_list\|quality_rule_measure\|lineage_query`; `scripts/check-data-architecture.py --check` | exposed (`02 §3a` BUILT) |

**Service composition rules inherited** (`service-catalogue §5`): A1 one service = one capability
slice = one action family; A2 mutation only through the action registry; B1 a business service is
realised by application services; B2 a business service never bypasses the application layer; T1 a
technology service is reached only through an application service or broker.

---

## 7. Business functions `BF-nn` (DECIDED catalogue, 2026-12-19)

A **business function** groups behaviour by capability or expertise (articles §2, §6) and realizes
the capability it serves (`function -[realization]-> capability`, BIZBOK mapping articles §6). The
functions below are a PROPOSED grouping of the canonical 7 capability domains and the processes in
§8; they are not new capabilities and do not restate `02 §3a` definitions.

| Function | Grouping (domain) | Realizes capability(ies) | Processes (section 8) | Source basis |
|---|---|---|---|---|
| **BF-01** Strategy and architecture design | `strategy_architecture` | C-02, C-18 | BP-02, BP-15 | `02 §3a`; `deck 1 slide 58` |
| **BF-02** Architecture governance and compliance | `strategy_architecture` | C-19 | BP-03 | `02 §3a`, `§4B`; `deck 1 slide 11, 13` |
| **BF-03** Programme, portfolio and capability planning | `programme_benefits` / `strategy_architecture` | C-01, C-20 | BP-01, BP-04, BP-10 | `02 §3a`, `§4B` |
| **BF-04** Benefits realisation management | `programme_benefits` | C-21 | BP-10, BP-11 | `02 §3a`; `SPEC V2 §8.3` |
| **BF-05** Project delivery management | `delivery_operations` | C-03 | BP-05 | `02 §3a`; `SPEC V2 §6.1` |
| **BF-06** Work-package delivery | `delivery_operations` | C-04 | BP-06 | `02 §3a`; `SPEC V2 §5.8` |
| **BF-07** Decision and accountability management | `organisation_governance` | C-05, C-06 | BP-08, BP-09 | `02 §3a`; `SPEC V2 §4.7`, `§6.8` |
| **BF-08** Measurement and improvement | `measurement_data` | C-07 | BP-12 | `02 §3a`; `SPEC V2 §0.5`, `§9.4` |
| **BF-09** Tool governance | `platform_tools` | C-08 | BP-13 | `02 §3a`; `SPEC V2 §11` |
| **BF-10** Software delivery and operations | `delivery_operations` | C-09 | BP-07, BP-17 | `02 §3a`; `SPEC V2 §6.4`, `§6.5` |
| **BF-11** Marketing and market content | `market_content` | C-10, C-12, C-13, C-14, C-15 | BP-15, BP-16 | `02 §3a`; `SPEC V2 §0.2`; `prior §3.10` |
| **BF-12** Knowledge and memory | `measurement_data` | C-16 | BP-14 | `02 §3a`; `SPEC V2 §7.6`, `§9.1` |
| **BF-13** Agent integration | `platform_tools` | C-17 | BP-18 | `02 §3a`; `SPEC V2 §10.2` |
| **BF-14** Data architecture and ownership | `measurement_data` | C-22 | BP-19 | `02 §3a`; `SPEC V2 §8.1` Phase C |

---

## 8. Business processes `BP-nn` (DECIDED catalogue, 2026-12-19)

Each process is grounded in an existing row/action family or decision text; where a step is
`CLAIMED` or `ABSENT` the row says so. Full step sources are the cited sections, not restated here.
`ST-nn` maps the process to the value-stream stage(s) in §5.

| Process | Purpose | Trigger / input | Steps (summary from source) | Gates / controls | Owner role | Capability(ies) | Stage(s) | Key objects / action evidence | Source |
|---|---|---|---|---|---|---|---|---|---|
| **BP-01** Strategy, portfolio and tranche definition | Turn a mandate/request into programme, portfolio, tranche, benefit profiles and courses of action | Mandate, brief, tranche request | Author mandate → programme brief → blueprint/business case → benefit profiles/links → portfolio/programme/tranches → authorise first tranche | Sponsoring-group authorisation; tranche gate; benefit profile needs baseline/target/method/owner | SRO, BCM, programme manager | C-01, C-18, C-20, C-21 | ST-01 | `programme`, `portfolio`, `programme_tranche`, `benefit_profile`, `benefit_link`, `governed_asset`; `portfolios.*`, `programmes.*`, `tranches.*` | `SPEC V2 §0.1`, `§8.3`; `02 §3b` C-01/C-21 |
| **BP-02** Architecture development (ADM) cycle | Run Preliminary and phases A–H as WBS nodes over the profile-legal model + artefact repository | Request for architecture / approved strategy | Tailor `adm_profile` → author typed artefacts (catalog/matrix/diagram) → bind model/views → validate → Board/contract approval → phase advance → repeat on change | Mandatory artefact set per phase/plateau refuses advance; published model hash; contract approved; no self-approval | programme architect; Board chair | C-02, C-18, C-19, C-20 | ST-02 (also ST-01 input) | `architecture_artifact`, `architecture_contract`, `adm_profile`, `model`, `models.*`, `architecture.*` | `SPEC V2 §8.1`; `02 §4B`; `T9-architecture-capability.md` §4 |
| **BP-03** Architecture governance, compliance and waiver | Decide architecture, record compliance level, issue/renew waivers, advance/refuse phases | Phase-gate submission, delivery contract, deviation | Board sitting decision → compliance review (exactly one level) → waiver (accepting owner + reason + cost/risk + reassessment date) → close/renew; phase advance or refusal | Board quorum/rule; one compliance level per review; waiver owner+date; dual control (AP-03) | Architecture Board; programme architect staffs; independent approver | C-19 | ST-02 | `governance_body`, `architecture_board`, `architecture_compliance_review`, `architecture_waiver`, `architecture_contract`; `architecture.reviews_*`, `waivers_*`, `board_decide`, `phases_advance` | `SPEC V2 §8.1`; `02 §4B`; `02 §3b` C-19 |
| **BP-04** Capability-based planning and portfolio review | Hold capabilities/value streams/COAs as the planning unit and trace COA → contract → work package → evidence → benefit | Capability catalogue; portfolio review cadence; tranche | Maintain catalogue/domains → assign projects and benefits to C-IDs → read `portfolio.in_flight`/`capabilities.portfolio` → review in-flight work against capability/COA | AP-09 zero-use rule; one active `traces` link per capability row↔element; C-11 blocked until M3 | programme manager + programme architect; SRO/BCM; Board | C-20, C-01 | ST-01, ST-02 | `capability`, `capability_domain`, `value_stream`, `course_of_action` element, `portfolio.in_flight`, NEW `capabilities.portfolio` | `02 §4B`; `02 §3b` C-20; `03 §3.3` |
| **BP-05** Project chartering, baseline and closure | Turn a request into a governed project with scope, WBS, plan, baseline, risks and closure | Request, portfolio priorities, architecture contract, constraints | PM job classifies/creates project → charter → WBS/plan/baseline → gates (charter, baseline, change, closure) → closure with evidence | Charter/baseline/change/closure gates; PM never sole approver; approved baseline changes only via change request | project manager; PM job | C-03 | ST-03 | `project`, `wbs_node`, `project_baseline`, `project_register_item`; `projects.*`, `pm.*` | `SPEC V2 §6.1`; `02 §3a` C-03 |
| **BP-06** Delivery-item completion | Carry one work package from claim to accepted evidence | Claimed issue (or request), work-package spec | Create issue/lane branch (claim marker) → write §5.8 spec (BDD story, Gherkin `@verify`, INVEST DoR) → card/run → approval → proof/evidence → DoD check → complete/merge | No transition without an action; no completion without evidence; dual control/approver ≠ executor; BDD/DoD gate | implementer/bound job; accountable approver | C-04 | ST-04 | `card`, `run`, `approval`, `proof`, `action_invocation`, `event`, `work_package_spec`; `cards.*`, `runs.*`, `approvals.*`, `proofs.*` | `SPEC V2 §5.8`; `02 §3b` C-04; `03-DELIVERY.md` claim/issue contract |
| **BP-07** Software delivery, release and rollback | Deliver a development project change to live with rollback | Project charter (development project), kata candidate, security/eval finding, dependency upgrade | Design note (structural changes) → lane branch → implement via coding jobs → CI green (fmt, clippy `-D warnings`, tests, betterleaks) → independent review → merge gate → deploy → live verify → close; rollback plan required | Design gate if architecture/contract change; merge gate; deploy gate; never merge red CI, force-push, modify own gates; rollback tested | development job; release gate; operations/on-call | C-09 | ST-04, ST-07 | `development_projects`, `card`, `run`, `approval`, `proof`; `dev.*`, `ops.*`; coding fleet actions | `SPEC V2 §6.4`; `02 §3a` C-09 |
| **BP-08** Decision forum sitting | Resolve agenda items into typed approvals with quorum, rule and minutes | Typed meeting opened (agenda items, participants/positions) | Open meeting → collect positions on each item → compute quorum/decision rule → write one decision row per qualifying seat → close item with minutes/approval | Quorum/decision rule; vacant seat loses vote; one decision row per qualifying seat | meeting chair; `governance_body` | C-05 | ST-03 | `meeting`, `meeting_type`, `approval`, `approval_decision`, `governance_body`; `meetings.*`, `architecture.board_*` | `SPEC V2 §6.8`, `§8.1`; `02 §3b` C-05 |
| **BP-09** Position, authority and RACI assignment | Establish who may decide and perform each subject | Organisation spine, subject scope, delegation request | Create positions on line/change chain → assign job/authority → grant/delegate scope → record RACI `R/A/C/I` on subject → resolve authority in precheck; escalate through chain | One `A` per subject; `R ≠ A` unless D77 exception; same-chain parent/scope rules; vacant seat may not decide | accountable seat (RACI `A`); position holder; tenant seat holder | C-06 | ST-03 | `position`, `position_authority`, `position_delegation`, `raci_assignment`, `job_binding`; `positions.*`, `authority.*`, `raci.*` | `SPEC V2 §4.7`; `02 §3b` C-06 |
| **BP-10** Tranche review and continuation decision | Review tranche evidence and decide continue/pause/stop/close | Tranche baselines, benefit status, risk register | Convene review gate → read baselines/benefits/risks → record continue/pause/stop (last tranche closes terminally) → prepare next tranche | `gate='tranche_review'` with sponsoring group as approver; re-baseline goes through change control | SRO; programme manager; BCM | C-01, C-21 | ST-01 | `programme_tranche`, `programme_baseline`, `benefit_profile`, `approval` | `SPEC V2 §8.3`; `02 §3b` C-01/C-21 |
| **BP-11** Benefits baseline, transition and realisation | Measure a benefit before and after an operational change and record realisation | Approved benefit profile and realization plan | Measure baseline while old practice observable → monitor against profile → plan transition → assess readiness → enact → measure post-transition → retire superseded practice → continue measurement | Baseline must exist before transition; benefit profile six field groups mandatory; BCM/SRO approval; realisation accepted by SRO | BCM; SRO accepts | C-21 | ST-01, ST-04 | `benefit_profile`, `benefit_link`, `benefit_transition`, `benefit_measurement`; `benefits.*` | `SPEC V2 §8.3`; `02 §3b` C-21 |
| **BP-12** Measurement, coach and kata improvement loop | Turn telemetry into a measured configuration change and adoption decision | Alerts, failed runs, eval deltas, benchmark regressions, coach escalation, postmortems | Detect/evaluate → coach triage (closed triage/remedy sets) → kata (Go to See → Grasp Situation → Get to Solution → Standardization → Sustainability → Stretch) → versioned configuration change → measure with instrument/held-out/noise band → adoption gate → propagate | Instrument and success threshold required; never edit the judging instrument; adoption gate; same-signature uniqueness; andon until released | quality manager; kata owner; kanban coach | C-07 | ST-05–ST-08 | `lesson`, `kata`, `coach card`, `metric`; `metrics.*`, `evals.*`, `coach.*`, `kata.*` | `SPEC V2 §0.5`, `§6.2`, `§6.3`, `§9.4`; `02 §3b` C-07 |
| **BP-13** Tool governance and broker invocation | Make every tool call a governed, ledgered row | Tool/service need; request to call a tool | Register toolkit/version → bind per service/credential profile/effect class → broker validates schema/authority → call backend → write one `tool_call` row → usage read/retire zero-call toolkit | Schema-invalid input refused before backend; one `tool_call` per call; no prompt holds raw host/bucket/credential | toolkit owner per service | C-08 | ST-04 | `tool`, `toolkit`, `tool_binding`, `tool_call`; `tools.*`, `toolkits.*`, `tool_bindings.*`, `tool_calls.*` | `SPEC V2 §11`; `02 §3b` C-08; `capability-model §5.2` |
| **BP-14** Knowledge query, lesson and memory promotion | Pin knowledge, answer queries with provenance and promote reviewed lessons | Knowledge pack; query; lesson candidate | Pin pack/layer → query domain knowledge/retrieval → return hit with pack+layer → lesson requires two evidence refs → promote to reviewed organisational memory | Hit carries pack and layer; lesson without two evidence refs refused | knowledge owner; T8 job; kata owner | C-16 | ST-04, ST-06 | `knowledge` pack/query, `lesson`, `memory`; `knowledge.query`, `retrieval.query`, `memory.*`, `lessons.*` | `SPEC V2 §7.6`, `§9.1`; `02 §3b` C-16 |
| **BP-15** Strategy and brand set authoring and approval | Author and approve a governed strategy/brand set used by marketing | Strategy brief; subject (e.g. conveyor, commonpractice) | `strategy.set_create` → add claims → `strategy.claim.approve` → set brand identity → `strategy.brand_identity.approve` | Claim/brand approval; anchors to programme/portfolio via 0226; campaign creation requires approved source | M4 accountable seat; programme architect / strategy architect (C-18); approver | C-18, C-10 | ST-09 | `strategy_set`, `strategy_claim`, `strategy_brand_fact`, `strategy_brand_identity`; `strategy.*` | `01-prior/03 §1.4`; `0200_strategy_capability.sql`; `prior §3.10` ST-09 |
| **BP-16** Campaign, content, publication and lead qualification | Turn an approved brief/brand set into published content and qualified leads | Approved strategy set/brand; tenant brief reviewed | `campaign.create` (reviewed brief + published COA element + anchors; **0226/C-U4 NEW, not yet built**) → content plan/production (`produce.*`, media, documents) → content analysis/QC → placement (`publish.*`, `site.publish`) → lead capture/intake → qualify → handover → sales (ST-14 **deferred**) | `campaign.create` strict requires reviewed brief, published COA, programme/project (0226 **NEW, C-U4**); publish gated; lead handover action; sales deferred | M4/M5A/M5B/M5C/M5T/M5V/W1 seats; sales M3 deferred | C-10, C-12, C-13, C-14, C-15 | ST-09–ST-13 (ST-14 deferred) | `campaign`, `lead`, `lead_qualification`, `lead_handover`, `site_publish`, `document`; `campaign.create`, `lead.*`, `produce.*`, `analyse.*`, `webdesign.*`, `publish.*` | `01-prior/03 §1.4`; `0208`, `0212`, `0191`; `prior §3.10`; `02 §3b` |
| **BP-17** Incident, runbook and postmortem response | Detect, mitigate and learn from operational incidents | Alert, webhook, schedule, user report, cluster event, CI failure | Detect → incident card/severity → select runbook → mitigate (gated write: restart/scale/rollback/feature flag, dry-run, approval, read-back) → resolve → postmortem → kata candidate | `ops:write`; dry-run; tenant-configured approvals (default human dual control); no cluster-admin; no evidence deletion | operations/on-call; incident commander | C-09 | ST-07 | incident card, runbook run, `action_invocation`, `event`; `ops.*` | `SPEC V2 §6.5`; `02 §3b` C-09 |
| **BP-18** Agent task execution through MCP | Let the agent platform invoke conveyor tasks without a shared runtime | Task-level request from agent platform over `/mcp` | Agent platform calls `projects.execute` with task inputs → conveyor creates/executes under its own record → approvals exposed as task input requests → result returned; no fourth surface | MCP-only boundary; no shared decision store; approvals remain conveyor's | A1/channel owner; external agent platform | C-17 | ST-04 | `projects.execute`, `channels.*`, `capability_agents.*`; model/channel records | `SPEC V2 §0.3`, `§10.2`; `02 §3b` C-17; `D81` |
| **BP-19** Data architecture and ownership governance | Keep the data-entity catalogue, ownership, classification, retention, lineage and quality rules governed | Schema change, data governance review, Phase-C artefact need | Maintain `data-entities.json` (296 entities, 13 contexts) → record ownership/classification/retention/quality rules/lineage → run `check-data-architecture.py --check` → report in Phase C artefact set | `--check` refuses stale/missing catalogue; ownership/data asset rules; no new table from business architecture | data owner/steward; C2 owner; programme architect | C-22 | ST-02, ST-08 | `data-entities.json`, `data-architecture.md`, `data_asset_ownership`, `data.*`, `check-data-architecture.py` | `02 §3a`, `§3b` C-22; `03 §4`; `SPEC V2 §8.1` Phase C |

**Process hand-offs / triggering edges** (from the sequences above; `BP-a -[triggering]-> BP-b`):

| Edge | Meaning | Source |
|---|---|---|
| BP-01 → BP-02 | Approved strategy/portfolio input commissions architecture work | `SPEC V2 §0.1`; `02 §4B` |
| BP-01 → BP-04 | Portfolio/capability set feeds capability-based planning | `02 §4B` |
| BP-01 → BP-10 | Tranche setup/decision cycle | `SPEC V2 §8.3` |
| BP-01 → BP-11 | Approved benefit profile opens baseline/transition | `SPEC V2 §8.3` |
| BP-02 → BP-03 | A phase gate/compliance decision is governance work | `SPEC V2 §8.1`; `02 §4B` |
| BP-02 → BP-05 | Approved architecture contract opens project execution | `SPEC V2 §8.1`; `02 §4B` |
| BP-05 → BP-06 | Project baseline/WBS materialises delivery-item cards | `SPEC V2 §6.1`, `§5.8` |
| BP-06 → BP-07 | Completed work package enters delivery/release where software changes | `SPEC V2 §6.4`, `§5.8` |
| BP-12 → BP-07 | A kata/change decision can open a development project | `SPEC V2 §6.4` |
| BP-07 → BP-12 | CI/telemetry/eval results feed the improvement loop | `SPEC V2 §0.5`, `§9.4` |
| BP-17 → BP-12 | A postmortem opens a kata candidate | `SPEC V2 §6.5` |
| BP-15 → BP-16 | Approved strategy/brand set feeds campaign/content/placement | `prior §3.10`; `0200` |
| BP-04 → BP-05 | Capability plan assigns work to projects | `02 §4B`; `02 §3b` C-20 |
| BP-19 → BP-02 | Data architecture artefact feeds the ADM Phase C set | `SPEC V2 §8.1`; `02 §3a` C-22 |

---

## 9. Business objects `BO-nn` (DECIDED catalogue, 2026-12-19)

A **business object** is the passive business information that behaviour reads or changes
(articles §2: passive structure). Each row names the authoritative record/table family the business
object is held in; the Phase-C data entity catalogue remains the authority for schema detail
(`SPEC V2 §8.1`; `data-entities.json`), and no second store is created (`03 §1`). Owning roles are
the owner seats in `02 §3a` and the RACI rules in `SPEC V2 §4.7`.

| Object | Definition | Authoritative table / row family | Owner role | Accessed by processes (section 8) | Source |
|---|---|---|---|---|---|
| **BO-01** Portfolio, programme and tranche | The in-flight set: portfolio, programme, tranche, cadence and baselines that set what is reviewed | `portfolio`, `programme`, `programme_tranche`, `programme_cadence`, `programme_baseline` | SRO, programme manager | BP-01, BP-04, BP-05, BP-10 | `SPEC V2 §8.3`; `02 §3b` C-01 |
| **BO-02** WBS, baseline, register and dependency | The project's scope/plan tree, approved baseline, risks/issues/assumptions/dependencies/changes and dependencies | `project`, `wbs_node`, `project_baseline`, `programme_baseline`, `project_register_item`, `project_dependency` (`data-entities.json`; `migrations/0044_plan_spine.sql`) | project manager / PM job | BP-05, BP-10 | `SPEC V2 §6.1`, `§8.4`; `capability-model §3.3` |
| **BO-03** Benefit profile, link and transition | The measurable benefit contract, benefits map link and baseline→transition→realisation record | `benefit_profile`, `benefit_link`, `benefit_transition` | BCM; SRO accepts | BP-01, BP-04, BP-10, BP-11 | `SPEC V2 §8.3`; `02 §3b` C-21 |
| **BO-04** Work-package specification and card | The §5.8 delivery item: story, Gherkin scenarios, INVEST DoR, acceptance DoD and its board card | `card`, `work_package_spec` (card spec contract) | implementer/bound job; accountable approver | BP-06, BP-07 | `SPEC V2 §5.8`; `02 §3b` C-04 |
| **BO-05** Run, step and approval | An execution of a card, its steps and the dual-control approval/decision record | `run`, `run_step`, `approval`, `approval_decision` | bound job; approver | BP-06, BP-07, BP-18 | `SPEC V2 §5.4`, `§5.8`; `02 §3b` C-04/C-05 |
| **BO-06** Evidence and proof | The recorded proof that a transition/acceptance happened (invocation/evidence/event) | `proof`, `action_invocation`, `event` | accountable approver; verifier | BP-06, BP-07, BP-12, BP-13, BP-17, BP-18 | `SPEC V2 §5.4`, `§5.8`; `02 §3b` C-04 |
| **BO-07** Architecture artifact | Typed ADM deliverable (catalog, matrix, diagram), its entries, links and published document | `architecture_artifact`, `architecture_artifact_entry`, `architecture_artifact_link`, `artifact_type`, `document` | programme architect; Board approves | BP-02, BP-03 | `SPEC V2 §8.1`; `02 §3a` C-02 |
| **BO-08** Architecture contract, compliance review and waiver | Four contract kinds, one-level compliance review and a waiver with owner + review date | `architecture_contract`, `architecture_compliance_review`, `architecture_waiver` | Architecture Board; programme architect staffs | BP-02, BP-03 | `SPEC V2 §8.1`; `02 §3b` C-19 |
| **BO-09** Model, element, relationship and view | The profile-legal Motivation/Strategy/Business graph and its views/placements | `model`, `model_element`, `model_relationship`, `model_view`, `view_object`, `view_connection`, `model_validation_run` | programme architect; Board approves | BP-02 | `SPEC V2 §8.1`; `01-prior/03 §1.1` |
| **BO-10** Governance body, meeting and decision | The board/forum, typed sitting, agenda items, positions and minutes | `governance_body`, `meeting`, `meeting_type`, `decision` | meeting chair; `governance_body` | BP-03, BP-08 | `SPEC V2 §6.8`; `02 §3b` C-05 |
| **BO-11** Position, authority, delegation and RACI | Seats on the line/change chains, grants/delegations and RACI letters on subjects | `position`, `position_authority`, `position_delegation`, `raci_assignment`, `job_binding` | accountable seat (RACI `A`); position holder | BP-08, BP-09 | `SPEC V2 §4.7`; `02 §3b` C-06 |
| **BO-12** Capability, domain and value-stream catalogue | The canonical capability/domain/value-stream/course-of-action planning record | `capability`, `capability_domain`, `value_stream` (SAFe row), model elements `c-*`/`vs-*`/`st-*`/`coa-*` | programme manager + programme architect | BP-01, BP-02, BP-04 | `02 §3a`, `§3d`; `03 §3.3` |
| **BO-13** Strategy set, claim and brand identity | Approved strategy/brand facts used by marketing and campaigns | `strategy_set`, `strategy_claim`, `strategy_brand_fact`, `strategy_brand_identity` | M4 accountable seat; programme architect (C-18); approver | BP-15, BP-16 | `01-prior/03 §1.4`; `0200` |
| **BO-14** Campaign, lead and sales transition | Pull demand rows: campaign brief, lead, qualification, handover and (deferred) sales transition | `campaign`, `lead`, `lead_qualification`, `lead_handover`, `sales_transition` | M4/M3 accountable seats (M3 deferred) | BP-16 | `01-prior/03 §1.4`; `0208`, `0212` |
| **BO-15** Tool, toolkit, binding and tool call | Tool estate records and the per-call ledger through the broker | `tool`, `toolkit`, `tool_binding`, `tool_call` | toolkit owner per service | BP-13 | `SPEC V2 §11`; `02 §3b` C-08 |
| **BO-16** Procedure, knowledge pack and lesson | The procedure/steps, pinned domain knowledge and reviewable organisational memory | `procedure`, `process_step`, `capability_knowledge`, `knowledge_retrieval`, `lesson` | knowledge owner; T8 job | BP-14 | `SPEC V2 §5.6`, `§7.6`, `§9.1`; `02 §3b` C-16 |
| **BO-17** Document and content asset | A versioned document or content asset and its stored bytes/hash | `document` + object store object under tenant prefix | content production seats (M5A/M5T/M5V/ASSET); W1 web-presence seat | BP-14, BP-16 | `SPEC V2 §10.1`, `§11.10`; `02 §3b` C-12 |
| **BO-18** Data entity catalogue and ownership record | The canonical data entity catalogue, ownership, classification, retention, quality and lineage rows | `data-entities.json`, `data-architecture.md`, `data_asset_ownership` and `data.*` rows | data owner/steward; C2 owner | BP-02, BP-19 | `02 §3a`, `§3b` C-22; `03 §4` |
| **BO-19** Governed programme definition document | Mandate, brief, blueprint, business case, benefits strategy, realization plan and other governed definitions | `governed_asset` (kinds mandate/programme_brief/blueprint/business_case/benefits_strategy/benefits_realization_plan/refined_vision) | SRO; programme manager; BCM | BP-01, BP-11 | `SPEC V2 §8.3`; `01-prior/03 §1.3` |
| **BO-20** Incident and runbook record | Incident card, severity, runbook run, mitigation and postmortem | `card` (card_type `incident`), `governed_asset` (kind `postmortem`), `action_invocation`, `event` | operations/on-call; incident commander | BP-17 | `SPEC V2 §6.5` |
| **BO-21** Metric, eval and benchmark record | Instrument results, baselines, measurements and adoption evidence | `eval_metric`, `eval_run`, `benchmark_run`, `kata_measurement`, `metric_reconciliation`, `metric_threshold`, `benefit_measurement`; `metrics.*`, `evals.*` | quality manager; kata owner | BP-11, BP-12 | `SPEC V2 §0.5`, `§9.4`; `02 §3b` C-07 |

---

## 10. Business interactions, contracts and measures

**Architecture contracts** (`SPEC V2 §8.1`; `programme-architect` skill; `02 §4B`). Four kinds
exist; the **delivery contract** is the Phase-G/design-gate compliance subject, not the SoAW:

| Contract kind | Phase / point | Role in the business architecture | Source |
|---|---|---|---|
| `statement_of_architecture_work` | Phase A | Assignment, scope, responsibilities and acceptance criteria; a live SoAW alone does not open the design gate | `SPEC V2 §8.1`; `programme-architect` skill |
| `delivery_contract` | After Phase F | Delivery commitments and compliance method; the live contract opens the design gate and is the compliance-review subject | `SPEC V2 §8.1`; `02 §4B` |
| `statement_of_intent` (business usage agreement) | At completion | Usage agreement / intent at hand-over; **not wired as a documented chain — owner decided 2026-12-19 to adopt the full contract chain (P-BA-06)** | `03-sources/06-framework-application.md` Table B #5 |
| `request_for_architecture` | Phase H | Change request when the architecture no longer meets its purpose | `SPEC V2 §8.1`; `02 §4B` Phase H |

**Other business contracts/records.** Benefit profile (six mandatory field groups: identification
& purpose; performance/baseline/target/method/value; cost; conditions; uncertainty &
dependencies; responsibility & attribution — `SPEC V2 §8.3`); benefit link (output → capability →
operational outcome → benefit → strategic objective); work-package contract (§5.8 story, Gherkin
`@verify`, INVEST DoR, derived acceptance DoD — `SPEC V2 §5.8`); service commitments/SLAs named in
`service-catalogue §2` (for example: in-flight set recomputes from rows; artefact/contract writes
are gated and every phase advance names its mandatory artefacts; one lifecycle row per transition;
no transition without an action and no completion without evidence; quorum/decision rule recompute
per item; one accountable seat per subject; every metric recomputes from rows; one `tool_call` row
per call and schema-invalid input refused before backend; lane → PR → CI → merge → deploy → verify
with rollback; produced artefact + content hash and QC evidence; versioned gated publish with an
external harness; a knowledge hit carries pack and layer; task-level `projects.execute` with
approvals as task input requests).

**Measures and KPIs.** Grounded measures present today are the benefit-profile measurements, the
coverage/evidence rows, compliance-review coverage (G-07: 100 of 151 live contracts lack a
review, measured 2026-12-16), refusal counts and metering/billing rows (`02 §4B`; `02 §3b` C-19;
`SPEC V2 §8.3`). The owner decided on 2026-12-19 to author the architecture KPI set / indicator
catalogue (frequency, method, target) and the capability heat-map criteria as follow-ups under
C-07/C-19/C-20 (P-BA-05); no KPI target is invented here.

**Escalation and governance.** Decisions follow `AP-01` (rule → laya → generation → human), gates
enforce dual control (`AP-03`), an unmet authority resolves through the position chain
(`SPEC V2 §4.7`), and a deviation becomes a change request or a kata — never a silent fork
(`SPEC V2 §8.3`; `AP-17`). The owner decided on 2026-12-19 to adopt the Board charter, Design
Board, the six compliance categories, the waiver/PDCA cycle and the full contract chain in
C-19/C-02/C-U3 (P-BA-06).

---

## 11. Architecture-capability Phase B deliverables (owner decks)

The owner decks name seven Phase B deliverables for establishing the architecture capability
(`deck 1 slide 4`, `slide 41`; `deck 1 slide 42`). Status here is what this package contains today;
the owner decided the PROPOSED items on 2026-12-19 (see §13).

| Deck deliverable | Status in this package | Where |
|---|---|---|
| Architecture terminology and definitions | Covered as a vocabulary (package glossary + business terms) | `GLOSSARY.md`; §1 and §3–§10 below |
| Architecture process: adapted ADM and RCDA | ADM process represented (BP-02, BP-03); RCDA **DECIDED 2026-12-19** — adopt under C-02/C-19 (follow-up; unit and procedure map to be named) | §8; `03-sources/06-framework-application.md` Table B #1 |
| Stakeholder viewpoints and views | Business-layer Mermaid views + model views supplied as DRAFT; stakeholder-map edges remain GAP | §14; `05-model/BUSINESS-VIEWPOINTS.md`; `docs/architecture/conveyor-strategy/` |
| Architecture framework: adapted TOGAF and RCDA | TOGAF ADM applied (Phase A–H map in `ARCHITECTURE-VISION.md` §8); RCDA **DECIDED 2026-12-19** — adopt under C-02/C-19 | `ARCHITECTURE-VISION.md` §8; `03-sources/06-framework-application.md` |
| RACI accountability matrix | Supplied from existing owner seats/roles; **DECIDED 2026-12-19** — adopt and derive/create new roles and RACI in the conveyor development programme; unknown cells filled by the follow-up | §3 |
| Architecture performance metrics and KPIs | Existing measures named in §10; KPI set **DECIDED 2026-12-19** — author as follow-up under C-07/C-19/C-20 (P-BA-05) | §10; `03-sources/06-framework-application.md` Table B #8 |
| Governance framework incl. governance and escalation processes | Mechanisms exist (decision ladder AP-01, Board, compliance review, waiver, position-chain escalation); Board charter, compliance categories/waiver cycle and contract chain **DECIDED 2026-12-19** — adopt all in C-19/C-02/C-U3 (P-BA-06) | §8; `ARCHITECTURE-VISION.md` §8; `03-sources/06-framework-application.md` Table B #4/#5 |

---

## 12. TOGAF Phase B artefact coverage (atlas of the standard)

The TOGAF artefact reference chart (summary transcribed at `deck 1 slide 58`; `SPEC V2 §8.1`)
names the Phase B catalogue/matrix/diagram set. This is the honest coverage map; "not adopted" means
no invented artefact.

| Group | Artefact | Status here | Where / note |
|---|---|---|---|
| Catalog | Organization/Actor | Covered (decided 2026-12-19) | §3 `BA-nn` |
| Catalog | Role | Covered (decided 2026-12-19) | §3 `BR-nn` |
| Catalog | Business Service/Function | Covered (decided 2026-12-19) | §6 `BS-nn`, §7 `BF-nn` |
| Catalog | Location | **GAP** — no locations named in the business sources; profile has `location` only as a Composite kind | not invented |
| Catalog | Process/Event/Control/Product | Processes and controls covered (§8); **Event** and **Product** kinds are deferred / not adopted | events expressed by `triggering`/`flow`; product catalogue GAP |
| Catalog | Value Stream | Covered | §5 `VS-01…VS-03` |
| Catalog | Business Capabilities | Covered | §4 `C-01…C-22` |
| Catalog | Value Stream Stages | Covered | §5 `ST-01…ST-14` |
| Catalog | Driver/Goal/Objective | Covered in the package | `ARCHITECTURE-VISION.md` §2, §4; `05-model/conveyor-target.archimate.json` |
| Catalog | Contract/Measure | Partial (decided 2026-12-19; KPI set follow-up) | §10 |
| Matrix | Business Interaction | Partial | process↔actor interactions in §8/§14 views; no separate interaction kind |
| Matrix | Actor/Role | Covered (decided 2026-12-19) | §3; model view `view-actor-role-process` |
| Matrix | Value Stream/Capability | Covered | §5 capability × stage matrix |
| Matrix | Strategy/Capability | Covered in the package | `TRACEABILITY.md` (a)–(b); target model |
| Matrix | Capability/Organization | Partial (decided 2026-12-19) | owner roles mapped in §4; department-level mapping GAP |
| Diagram | Business Footprint | Covered as DRAFT model view; **DECIDED 2026-12-19** — `artifact_type` row via DB/migration (P-BA-08), then view bound | `view-business-footprint` in `docs/architecture/conveyor-strategy/`; `BUSINESS-VIEWPOINTS.md` |
| Diagram | Business Service/Information | Partial (decided 2026-12-19) | service→object coupling shown by process access in §8/§9 and `view-business-footprint`; no dedicated service-information view authored |
| Diagram | Functional Decomposition | Covered as DRAFT model view; **DECIDED 2026-12-19** — `artifact_type` row via DB/migration (P-BA-08), then view bound | `view-functional-decomposition`; §7 |
| Diagram | Product Lifecycle | **GAP** — no lifecycle states for products in sources; not invented | — |
| Diagram | Business Model (Canvas) | **DECIDED 2026-12-19** — adopted (Table C flip); author as follow-up | `03-sources/06-framework-application.md` Table C |
| Diagram | Business Capability Map | Covered as DRAFT model view (bound) | `business_capability_map` binding; §4 |
| Diagram | Value Stream Map | Covered as DRAFT view | §5; model view `view-value-stream-process` (viewpoint "Value Stream") |
| Diagram | Goal/Objective/Service | **DECIDED 2026-12-19** — adopt as follow-up (P-BA-05); service metric per goal not yet authored | — |
| Diagram | Business Use Case | **Not adopted** — UML subject (`business_use_case` is a UML key), outside this ArchiMate Phase B | `archimate-modeller` skill |
| Diagram | Organization Decomposition / Organization maps | Partial | §3 actor/role; department structure from `seed/organisation.json` only (as-is measurement `current-state §2.1`) |
| Diagram | Process Flow | Partial — Mermaid process map in §8/§14; no BPMN process flow authored | — |
| Diagram | Event diagrams | **GAP** — `business_event` deferred by the profile | `crates/domain/src/profile/archimate.rs` |

---

## 13. Phase B positions — owner decisions (2026-12-19)

All eight positions were PROPOSED in this draft; the owner decided them on 2026-12-19 (decision
date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2a). Nothing decided in
`00-decisions/01–03` is changed.

| ID | Position | Owner decision (2026-12-19) | Follow-up / affects | Source |
|---|---|---|---|---|
| **P-BA-01** | Adopt the Business layer in the programme architecture | **DECIDED** — adopt the Business layer; extend C-U9 and C-U6 scopes with Business-layer elements | C-U9, C-U6; model split (256 KiB cap) | `03-sources/06-framework-application.md` Table B #10; `02` addendum B; §14 |
| **P-BA-02** | Adopt business-service catalogue `BS-01…BS-22` | **DECIDED** — adopt 21 active; `BS-11` deferred with `C-11`; BS-18…BS-22 included | C-18…C-22; service-catalogue draft | `service-catalogue §2`; `02 §3a`; §6 |
| **P-BA-03** | Adopt actor/role/function/process/object catalogues | **DECIDED** — adopt all five catalogues (BA, BR, BF, BP, BO) as baseline; owner-seat names confirmed | C-06, C-19; §3, §7–§9 | §3–§9 |
| **P-BA-04** | Adopt the RACI matrix and capability × stage matrix | **DECIDED** — adopt both and assign seats now: derive and create new roles and RACI as part of the business architecture of the conveyor development programme (fill R/C/I and C-18…C-22 accountable seats) | C-06, C-20; §3, §5 | `02 §3b`; `SPEC V2 §4.7` |
| **P-BA-05** | KPI/measure set, capability heat-map criteria, Goal/Objective/Service view | **DECIDED** — adopt all three as follow-ups under C-07/C-19/C-20; no invented targets | C-07, C-19, C-20 | Table B #8/#9; §10 |
| **P-BA-06** | Board charter, compliance categories + waiver cycle, contract chain | **DECIDED** — adopt all in C-19/C-02/C-U3 | C-19; `ARCHITECTURE-VISION.md` §8 | Table B #4/#5; `deck 1 slide 11, 13, 14–16` |
| **P-BA-07** | RCDA solution-architecture decision cycle and runway | **DECIDED** — adopt under C-02/C-19; name the unit and procedure map | C-02, C-19 | Table B #1; `deck 1 slide 4, 32–35` |
| **P-BA-08** | Publication route, binding ownership, missing Phase B `artifact_type` rows | **DECIDED** — keep the separate Phase B draft; create the 3 `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) via DB/migration, not a seed file; bind the 4 other views; no live publish/hash until C-U9/C-U6 | C-U9, C-U6; model 256 KiB cap; `artifact_type` standard | `03 §3.1`; `archimate-modeller` skill; `crates/store/src/architecture.rs` |

**Other decisions and directions recorded 2026-12-19.**

- **Value streams (R-05, R-10):** the SAFe `value_stream` row is the value stream inside a project;
  the ArchiMate `value_stream` element is the enterprise/domain value stream related to the
  Business Model Canvas. They are distinct concepts, not a one-to-one duplicate.
- **Capability-based planning (R-06):** architecture decides the enterprise capabilities; the
  architecture capability uses TOGAF capability-based planning (assessment / roadmapping /
  plateaus); process = Strategy (BMC/GTM etc.) + strategic architecture → TOGAF ADM phases A–E →
  project start request → MSP programme with SAFe projects; MSP/SAFe cover TOGAF Phase F/G and are
  multi-disciplinary (customer, product-owner, PM, developer, tester, analyst, architect roles).
- **No seed import (R-12, R-14):** architecture lives in the database (roles, capabilities,
  processes, procedures, SAFe); the per-tenant catalogue seed import is dropped; the trace meta
  column is added (R-17).
- **Carried gaps decided 2026-12-19:** OUT catalogue authored from sources now (GAP-06); both
  `OUT-04 → GO-01` and `OUT-04 → GO-04` edges kept (GAP-08); disconnected families get a
  source-grounded pass (GAP-01…05, 09…11); carried source conflicts (C-10 campaign/lead, W1,
  `ops.host_*`) are resolved under the architecture reshape — the new architecture reshapes parts
  of the implemented programme and surfaces issues for the programme; architecture governance
  becomes part of the governance & compliance capability developed 2026-12-18, alongside risk
  management.

**Remaining carried gaps.** `C-11`/`BS-11` and `ST-14` deferred; benefit baselines mostly
unmeasured (G-06); 100 of 151 live contracts lack a compliance review (G-07); the Business-layer
model is not yet published (no `content_hash`; bindings and views after the DB-created
`artifact_type` rows and the C-U9/C-U6 extension); department-level capability→organisation
mapping, Product Lifecycle, Event/Product kinds and Business Use Case remain GAP/not adopted.

## 14. Phase B model, views and verification

**Source of record.** `docs/architecture/conveyor-strategy/` — `manifest.json`,
`models/business_hld.archimate.json`, one artefact binding (`business_capability_map`), `README.md` (conveyor-tool layout read by `scripts/model-artefacts.py`).

- **Model:** DRAFT ArchiMate 3.2 `phase_code: b`, `plateau: hld`; **162 elements** — 21 active
  capabilities `c-01…c-10`, `c-12…c-22` (Strategy reference slice; `c-11` absent), 3 value streams
  `vs-01…vs-03`, 14 stages `st-01…st-14`, 11 business actors `ba-01…ba-11`, 38 business roles
  `br-01…br-38`, 14 business functions `bf-01…bf-14`, 19 business processes `bp-01…bp-19`,
  21 business services `bs-01…bs-10`, `bs-12…bs-22` (`bs-11` absent), 21 business objects
  `bo-01…bo-21` — and **314 relationships** (`assignment`, `realization`, `serving`, `access`,
  `triggering`, plus the Strategy reference `composition`/`flow`), every one carrying `meta.source`.
- **Model views (5 `archimate_view` objects):** `view-business-capability-map` (Capability Map),
  `view-business-footprint` (Business Footprint), `view-functional-decomposition` (Functional
  Decomposition), `view-actor-role-process` (Business Footprint), `view-value-stream-process`
  (Value Stream). One binding is declared: `business_capability_map` (`entries_from_view: true`);
  the other four views are unbound draft views because the seeded `artifact_type` standard has
  only `business_capability_map` for Phase B (creating the `business_footprint`,
  `functional_decomposition` and `value_stream_stages` rows is part of P-BA-08, owner-decided
  2026-12-19: via DB/migration, not a seed file).
- **Mermaid companion:** `05-model/BUSINESS-VIEWPOINTS.md` — 8 diagrams mirroring the model
  (capability map by 7 domains, service→capability, actor→role, functional decomposition,
  value stream→process, process→object access, role→process, service→consumer).
- **Offline checks:** `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`;
  `bash scripts/ci/tests/architecture_sources.sh`;
  `python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_business_model.py`
  (package-local business-family/C-11/meta.source check);
  `python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`.
- **Not claimed:** no live `models.validate`/`models.publish`/`models.render`, no
  `architecture.artifacts_*` row, no `content_hash`/`model_id`/`view_id`/`graph_hash`/
  `render_sha256`, no database row. The Phase B positions are owner-decided 2026-12-19 (`P-BA-01`,
  `P-BA-08`); the model stays an offline draft until the C-U9/C-U6 extension and the DB-created
  `artifact_type` rows land; profile legality only, not full ArchiMate/TOGAF certification.

**Carried source conflicts (owner direction 2026-12-19).** Campaign/lead service presence,
`W1` acceptance status and `ops.host_*` availability are not resolved as paper edits: the new
architecture will reshape parts of the already-implemented programme and surface issues to be
resolved in the programme; architecture governance becomes part of the governance & compliance
capability developed 2026-12-18, alongside risk management.


---

# ===== FILE: DECISION-REGISTER.md =====

# Decision Register — canonical owner decisions (register IDs `R-01…R-17`)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status: ALL 17 DECISIONS SIGNED BY THE OWNER — decision date and adoption date 2026-12-19.**

**About the ID.** `R-01…R-17` is a **new register ID** assigned by this consolidated file. It is **not an owner numbering**; it replaces nothing in the source documents and is not an `O-*`, `D-*` or SPEC `D#` id. The legacy crosswalk column keeps every original reference (`O-*`, `D-*`, audit item, `P`/`C`/`D` source shorthand, `06 §3` row).

**About the rows.** The 17 rows are the decisions exactly as listed in `00-decisions/06-final-review-readiness.md` §3 ("Owner decisions blocking units"), one row each, in the same order; decision text, recommendation, blocks and source are taken from that table and the cited decision sections. Nothing here is a new decision. Recommendations are the documents' own recommendations, one line each; the owner decided them.

**Date columns.** Signed by the owner in the decision interview on 2026-12-19. `Decision date` = `2026-12-19` and `Adoption date` = `2026-12-19` for every row; the owner's recorded outcome for each row (including deviations from the recommendation) is in §1a.

## 1. The 17 canonical owner decisions

| Register ID | Decision (one sentence) | Recommendation (one line) | Status | Blocks (canonical units) | Legacy crosswalk | Source § |
|---|---|---|---|---|---|---|
| **R-01** | Adopt PF-1 v5 — `AP-01…AP-20` text/IDs in a fresh namespace, its decision row and adoption date — as the one governed `principles_catalog`, superseding v4, with `SPEC_V2 §3` as a checked projection. | Adopt PF-1 v5 `AP-01…AP-20` in the `AP-##` namespace; governed artefact + snapshot + checked SPEC projection. | signed 2026-12-19 | P-U1, P-U2, P-U3 | `06 §3` row 1; P §6; D-1; audit 1; R1 | `01 §1`, `§2a`, `§6`; `03 §8` D-1; `06 §3` row 1 |
| **R-02** | Decide whether `DP-1…DP-13` fold into v5 now or stay a crosswalked domain extension. | Keep `DP-1…DP-13` as a crosswalked subordinate domain extension citing parent AP; do not fold into v5. | signed 2026-12-19 | P-U1, P-U2 | `06 §3` row 2; P §6; D-1; audit 2 | `01 §3`, `§4a`; `03 §8` D-1; `06 §3` row 2 |
| **R-03** | Grant a waiver for live compliance reviews still citing old `P#` IDs. | Delivery-only follow-up: waiver naming owner, reason, cost/risk and review date. | signed 2026-12-19 | P-U3 (compliance scenario) | `06 §3` row 3; P §6; audit 3 | `01 §3`, `§6`; `06 §3` row 3 |
| **R-04** | Adopt the capability catalogue `C-01…C-22` (22 defined, 21 active seeded, `C-11` DEFERRED), the 7 L1 default domains and "one definition, two usages", with adoption date. | Adopt `C-01…C-22`, 7 seeded per-tenant default domains, one `capability` definition/two usages; sign-off of already-decided substance + adoption date. | signed 2026-12-19 | C-U0, C-U1, C-U3, C-U6 | `06 §3` row 4; C O-1…O-4; D-2; audit 4; R2 | `02 §1`, `§3`, `§7`; `03 §8` D-2; `06 §3` row 4 |
| **R-05** | Keep the SAFe `value_stream` row and the ArchiMate `value_stream` element as two linked concepts; stages and `course_of_action` are model-only. | Yes — keep both linked by `trace_link`; stages are `value_stream` elements with `meta.key='st-xx'`; COA model-only (O-10 ratifies). | signed 2026-12-19 | C-U2, C-U1, C-U6 | `06 §3` row 5; C O-5; audit 5; R7 | `02 §3d`, `§7` O-5; `06 §3` row 5 |
| **R-06** | Make the capability catalogue the planning/reporting unit; keep the 17 capability-envelope projects as delivery work packages; add `capabilities.portfolio` and Board `subject_kind='model'`. | Yes — catalogue is the planning/reporting unit; 17 envelope projects (all 75 projects) stay delivery work packages linked by `trace_link`; add the new read and Board model subject. | signed 2026-12-19 | C-U3, C-U1, C-U6 | `06 §3` row 6; C O-6; D-5; audit 6; R8 | `02 §4B`, `§7` O-6; `03 §8` D-5; `06 §3` row 6 |
| **R-07** | Adopt `0226` scope anchors (tenant-composite FKs), strict `campaign.create` (requires a published COA element from C-U9) and conveyor as campaign/lead system of record, recording the "approved strategy set" rule from prior report decision 4. | Yes — `0226` tenant-composite anchors, strict `campaign.create`, conveyor SoR; record the approved-strategy-set rule. | signed 2026-12-19 | C-U4, C-U5, C-U8 | `06 §3` row 7; C O-7; D-5; audit 7; R dec 3–6 | `02 §5`, `§7` O-7; `03 §4.1`, `§8` D-5; `06 §3` row 7 |
| **R-08** | Approve the NEW `strategy-architect` skill and the updated role/skill table entries (rule files owner-applied). | Yes — approve the new skill and owner-applied role/skill rows. | signed 2026-12-19 | C-U7 | `06 §3` row 8; C O-8; audit 8 | `02 §7` O-8; `06 §3` row 8 |
| **R-09** | Record the AP-03 + AP-12 catalogue seed bootstrap: the changed create-only importer writes the 21 active rows as a direct store write, without `capabilities.publish`. | (i) Seed rows as `draft` and publish each tenant via `capabilities.publish`; (ii) owner-approved bootstrap exception tied to the `seed/capability-catalogue.json` file hash only where no second approver exists. | signed 2026-12-19 | C-U1 | `06 §3` row 9; C O-9; D-9; P §6(a); audit 14a | `01 §6(a)`; `02 §7` O-9; `03 §8` D-9; `06 §3` row 9 |
| **R-10** | Ratify O-5 and pick the canonical citation rule for the disclosed AP-11 dual representations: capability row↔element, SAFe `value_stream` row↔element, and `capability.meta.principles` vs influence edges. | Ratify O-5; row authoritative + one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for the graph (documented redundancy). | signed 2026-12-19 | C-U1, C-U6, C-U4 (links) | `06 §3` row 10; C O-10; D-10; P §6(b); audit item 14 | `01 §6(b)`; `02 §7` O-10; `03 §8` D-10; `06 §3` row 10 |
| **R-11** | Decide AP-09 for `C-11`: exclude `C-11` from the active seed until M3 opens, or ratify an exception. | Exclude `C-11` from the active seed until M3 opens (active seed = 21: `C-01…C-10`, `C-12…C-22`; catalogue defines 22 with `C-11` DEFERRED); owner may override. | signed 2026-12-19 | C-U1 | `06 §3` row 11; C O-11; D-11; P §6(c) | `01 §6(c)`; `02 §7` O-11; `03 §8` D-11; `06 §3` row 11 |
| **R-12** | Decide AP-04 instrument/noise band for new procedures `benefits.trace`, `capabilities.portfolio` and the 21-active catalogue seed import. | Frozen fixture set + version pin as the instrument, noise band N/A for deterministic reads/seeds; defer adoption if statistical measurement is required. | signed 2026-12-19 | C-U1, C-U5, C-U6 | `06 §3` row 12; C O-12; D-12; P §6(d) | `01 §6(d)`; `02 §7` O-12; `03 §8` D-12; `06 §3` row 12 |
| **R-13** | Decide whether `0227` deletes the nine legacy domain rows in-migration or hides them. | Delete after remap only when no capability references them (not hide); tenant custom domain codes untouched; prior release re-ensures lazily. | signed 2026-12-19 | C-U1 | `06 §3` row 13; D-3; audit 9 | `02 §7` O-2; `03 §4.2`, `§8` D-3; `06 §3` row 13 |
| **R-14** | Confirm the per-tenant catalogue seed create-only import for every active tenant. | Yes — create-only per-tenant seed of the 21 active rows for every active tenant; 7 domains are platform defaults, tenant-editable. | signed 2026-12-19 | C-U1 | `06 §3` row 14; D-4; C O-3; audit 10 | `02 §7` O-3; `03 §5`, `§8` D-4; `06 §3` row 14 |
| **R-15** | Decide `0228` timing (≥1 release after the seed is live) and keeping `capability.code` tenant-unique. | Yes — drop `business_capability` only after ≥1 release in which no code reads it; keep `capability_tenant_code_key` tenant-unique. | signed 2026-12-19 | DU4 | `06 §3` row 15; D-6; audit 11 | `03 §4.3`, `§8` D-6; `06 §3` row 15 |
| **R-16** | Confirm `scripts/build-programme-seed.py` stays retired and `coverage.json` stays a gitignored build product. | Yes — retired by design; re-point evidence; `coverage.json` checked by `scripts/build-coverage.py --check`. | signed 2026-12-19 | P-U3 | `06 §3` row 16; D-7; audit 12 | `03 §8` D-7, `§9` item 7; `01 §2b` AP-16; `06 §3` row 16 |
| **R-17** | Adopt D-8: no `architecture_artifact_entry` trace end and no trace meta column; AP citations use `capability.meta.principles` + element `meta.pf1_entry_uid`. | Yes now — no entry end or trace meta column; add an end only if a reader names it. | signed 2026-12-19 | P-U2, C-U2, C-U6 | `06 §3` row 17; D-8; P §3 (:141-143); audit 13 | `01 §3`; `03 §3.2`, `§8` D-8; `06 §3` row 17 |

## 1a. Owner outcomes recorded 2026-12-19 (decision interview)

The owner's recorded answer for each register row. “As recommended” rows confirm the recommendation
unchanged; **deviation** / **direction** rows record a different disposition or an architecture
direction given by the owner and govern the follow-up units.

| Register ID | Owner decision (2026-12-19) | Relation to recommendation |
|---|---|---|
| **R-01** | Adopt PF-1 v5 `AP-01…AP-20` in `AP-##`; supersede v4; `SPEC_V2 §3` as checked projection. | As recommended. |
| **R-02** | Fold `DP-1…DP-13` into v5 now. | **Deviation** — recommendation was a crosswalked subordinate extension. |
| **R-03** | No waiver: commitment to refactor based on written reports, which become GitHub issues. | **Deviation** — recommendation was a delivery-only waiver naming owner, reason, cost/risk and review date. |
| **R-04** | Adopt the full catalogue after analysis, with a GitHub issue to adopt fully. | Qualification of the recommendation — adoption proceeds with a dedicated GitHub issue; `C-11` still excluded until M3 (R-11). |
| **R-05** | The SAFe value stream is the value stream inside a project; the ArchiMate value stream is the value stream related to a Business Model Canvas / related to an enterprise (domain). The two are distinct concepts, not a one-to-one duplicate. | **Clarification/deviation** — recommendation was two linked concepts by `trace_link`. |
| **R-06** | The architecture capability uses TOGAF capability-based planning (assessment / roadmapping / plateaus); MSP/SAFe are the framework for TOGAF ADM Phase F and G and are multi-disciplinary (customer, product-owner, PM, developer, tester, analyst, architect roles). The process is Strategy (BMC/GTM etc.) + strategic architecture → TOGAF ADM phases A–E → project start request → MSP programme with SAFe projects. Architecture decides the enterprise capabilities. | **Direction** — recorded as the governing operating model for the capability catalogue and the follow-up units. |
| **R-07** | Adopt all: `0226` anchors, strict `campaign.create`, conveyor as campaign/lead SoR, approved-strategy-set rule. | As recommended. |
| **R-08** | Approve the `strategy-architect` skill and the role/skill table entries (rule files owner-applied). | As recommended. |
| **R-09** | Seed rows as draft and publish each tenant via `capabilities.publish`; hash-bound bootstrap exception (AP-03 + AP-12) only where no second approver exists. | As recommended. Superseded in part by R-14 (no per-tenant seed import). |
| **R-10** | Rows authoritative; capability row ↔ ArchiMate capability element one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for the graph; SAFe and ArchiMate value streams stay separate concepts (R-05). | As recommended with the R-05 clarification. |
| **R-11** | Exclude `C-11` until M3 opens (active seed = 21: `C-01…C-10`, `C-12…C-22`). | As recommended. |
| **R-12** | Seed imports rejected — “the architecture is in the database! same as safe and roles and capabilities and processes and procedures! i do not care for ‘seed import’”. For `benefits.trace` and `capabilities.portfolio` the AP-04 instrument is a frozen fixture set + version pin, noise band N/A (no seed import). | **Deviation** — the seed-import part of the recommendation is rejected; AP-04 instrument recorded for the two procedures. |
| **R-13** | Delete the nine legacy domain rows in `0227` after remap (no hide; tenant custom codes untouched). | As recommended. |
| **R-14** | No seed import — the database is the truth (per-tenant seed import dropped). | **Deviation** — recommendation was create-only per-tenant seed of the 21 active rows. |
| **R-15** | Drop and refactor. Future concern: look at the Bevy game spec for line management (continuous) beside the architecture/portfolio/programme/project change machine (non-continuous); strategic architecture + BMC/operating model/capability analysis as strategic and tactical levels of the continuous organisation (minimal effect now). | **Direction** — drop `business_capability` and refactor; future continuity note recorded. |
| **R-16** | Yes — retired; if retired, archive the script and stop running scripts on retired artifacts. | As recommended, with the archive instruction. |
| **R-17** | Add the trace meta column; `architecture_artifact_entry` trace end still not added. | **Deviation** — recommendation was D-8 (no trace meta column). |

## 2. Non-blocking prior decisions (answered / deferred — not blocking)

These two prior-report decisions (`01-prior/01` §10, report decision numbers 9 and 10) are recorded by `06 §3` as **not blocking**. They are not part of the 17-row sign-off set and have no register unit `blocks`.

| Legacy ID | Decision | Disposition | Blocks | Source |
|---|---|---|---|---|
| Report decision 9 (profile legality) | Keep the profile permissive (same-layer structural rule only) and `constraint`/`meaning`/`value`/junctions/`plateau` deferred; do not invest in the full 30×11 validity matrix. | **answered/deferred — not blocking** (recommended: keep permissive; `06 §3` note). Owner decision 2026-12-19 (Table B #7): **extend the profile with the `plateau` kind** and transition/Implementation & Migration elements; the rest of the permissive stance stands. | none | `01-prior/01 §10` item 9; `06 §3` note; `04 §6`; `03-sources/06-framework-application.md` Table B #7 |
| Report decision 10 (content provenance) | Defer whether `site.plan`, `blog.start`, `produce.brief` accept `campaign_id`; card→campaign metadata is enough for now. | **answered/deferred — not blocking** (recommended: defer; revisit later) | none | `01-prior/01 §10` item 10; `06 §3` note |

## 2a. Business architecture positions (owner-decided 2026-12-19)

These eight positions were PROPOSED in the Phase B draft and were decided by the owner on 2026-12-19. Decision date and adoption date are 2026-12-19. The model stays an offline draft (no live publish/hash) until the follow-up units land (C-U9/C-U6 extension, DB-created `artifact_type` rows).

| ID | Position | Recommendation | Owner decision (2026-12-19) | Status | Source |
|---|---|---|---|---|---|
| P-BA-01 | Adopt the Business layer in the programme architecture | Adopt; keep draft as input until signed | Adopt the Business layer; extend the scopes of C-U9 and C-U6 with Business-layer elements | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §13; `03-sources/06-framework-application.md` Table B #10 |
| P-BA-02 | Adopt business-service catalogue `BS-01…BS-22` (21 active; `BS-11` deferred with C-11); new BS-18…BS-22 | Adopt active 21; keep BS-11 deferred | Adopt BS-01…BS-22, 21 active, `BS-11` deferred with `C-11`; BS-18…BS-22 included | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §6 |
| P-BA-03 | Adopt actor/role/function/process/object catalogues (`BA`, `BR`, `BF`, `BP`, `BO`) | Adopt baseline; confirm owner-seat names | Adopt all five catalogues as baseline; owner-seat names confirmed | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §3, §7–§9 |
| P-BA-04 | Adopt the RACI accountability matrix and capability × value-stream stage matrix | Adopt sourced cells; leave unknown cells GAP | Adopt both matrices and assign the seats now: derive and create new roles and RACI as part of the business architecture of the conveyor development programme (fill R/C/I cells and C-18…C-22 accountable seats) | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §3.3, §5 |
| P-BA-05 | KPI/measure set, capability heat-map criteria, Goal/Objective/Service view | Follow-up; no invented targets | Adopt all three as follow-up under C-07/C-19/C-20; no invented targets | DECIDED 2026-12-19 | Table B #8/#9; §10 |
| P-BA-06 | Board charter, compliance categories/waiver cycle, contract chain | Follow-up under C-19/C-02; do not invent charter text | Adopt all in C-19/C-02/C-U3: Board charter, Design Board, six compliance categories + waiver/PDCA cycle, full contract chain | DECIDED 2026-12-19 | Table B #4/#5 |
| P-BA-07 | RCDA solution-architecture decision cycle and runway | Adopt under C-02/C-19 or declare out of scope | Adopt RCDA under C-02/C-19 (decision cycle + architecture runway); name the unit and procedure map | DECIDED 2026-12-19 | Table B #1 |
| P-BA-08 | Publication route for the Business-layer model, binding ownership, missing Phase B `artifact_type` rows | Keep separate Phase B draft with one binding (`business_capability_map`); extend standard/seed; reconcile at C-U9/C-U6 after sign-off | Keep the separate Phase B draft; create the 3 missing `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) via DB/migration, not a seed file; bind the 4 other views; no live publish/hash until C-U9/C-U6 | DECIDED 2026-12-19 | `BUSINESS-ARCHITECTURE.md` §13–§14; `crates/store/src/architecture.rs` |

## 2b. Framework and carried-gap decisions recorded 2026-12-19

Decision date and adoption date are 2026-12-19 for every row. Detail and sources are in `03-sources/06-framework-application.md` (Table B/C) and `BUSINESS-ARCHITECTURE.md` §13–§14.

| Item | Owner decision (2026-12-19) | Status |
|---|---|---|
| Table B #2 — 9-dimension architecture maturity model | Adopt under Preliminary; deconflict with AS-06 | DECIDED 2026-12-19 |
| Table B #3 — 7-category Architecture Skills Framework | Adopt under Preliminary (assessment, maturity mapping, role development paths) | DECIDED 2026-12-19 |
| Table B #6 — TOGAF artifact taxonomy and metadata standard | Adopt taxonomy + metadata: full chart as required artefact inventory and metadata standard mandatory in C-02/C-U3 | DECIDED 2026-12-19 |
| Table B #7 — Plateau, roadmap, transition scenarios | Extend the profile with the `plateau` kind and transition/Implementation & Migration elements; model plateaus in ArchiMate | DECIDED 2026-12-19 |
| Table C — Business Model Canvas, three-horizon planning, SWOT/Balanced Scorecard, strategic-workshop sequence, Enterprise Continuum + industry templates | All adopted | DECIDED 2026-12-19 |
| GAP-06 — OUT catalogue missing | Author the full OUT catalogue from sources now before C-U9 publishes; four labels confirmed; undefined ids stay explicit GAP | DECIDED 2026-12-19 |
| GAP-08 — `OUT-04` conflict (`GO-01` vs `GO-04`) | Keep both edges: `OUT-04 → GO-01` and `OUT-04 → GO-04` | DECIDED 2026-12-19 |
| GAP-01…05, 09…11 — disconnected element families | Source-grounded follow-up pass (author edges only from stated sources; no invented edges; rest stays GAP) | DECIDED 2026-12-19 |
| Carried source conflicts (C-10 campaign/lead, W1, `ops.host_*`) | The new architecture reshapes parts of the already-implemented programme and surfaces implementation issues to be resolved in the programme; architecture governance becomes part of the governance & compliance capability developed yesterday, alongside risk management | DIRECTION 2026-12-19 |

## 3. Sign-off record

Recorded from the owner's decision interview on 2026-12-19. Authority: the Architecture Board approves the artefact under `SPEC_V2 §8.1`; the owner signs the decision record and adoption date. The session records the owner's answers; Architecture Board approval of the artefact remains under C-19 / `SPEC_V2 §8.1` and no Board approval row is claimed here. The source files in `00-decisions/` (including review records `04`–`06`) are historical snapshots authored before this sign-off and keep their pre-sign-off "owner sign-off pending" wording; they are not rewritten here.

| Register ID | Signed by (owner / Architecture Board) | Decision date | Adoption date |
|---|---|---|---|
| R-01 | Owner | 2026-12-19 | 2026-12-19 |
| R-02 | Owner | 2026-12-19 | 2026-12-19 |
| R-03 | Owner | 2026-12-19 | 2026-12-19 |
| R-04 | Owner | 2026-12-19 | 2026-12-19 |
| R-05 | Owner | 2026-12-19 | 2026-12-19 |
| R-06 | Owner | 2026-12-19 | 2026-12-19 |
| R-07 | Owner | 2026-12-19 | 2026-12-19 |
| R-08 | Owner | 2026-12-19 | 2026-12-19 |
| R-09 | Owner | 2026-12-19 | 2026-12-19 |
| R-10 | Owner | 2026-12-19 | 2026-12-19 |
| R-11 | Owner | 2026-12-19 | 2026-12-19 |
| R-12 | Owner | 2026-12-19 | 2026-12-19 |
| R-13 | Owner | 2026-12-19 | 2026-12-19 |
| R-14 | Owner | 2026-12-19 | 2026-12-19 |
| R-15 | Owner | 2026-12-19 | 2026-12-19 |
| R-16 | Owner | 2026-12-19 | 2026-12-19 |
| R-17 | Owner | 2026-12-19 | 2026-12-19 |

**Notes on the legacy IDs.** `O-1…O-12` are defined in `02 §7`; `D-1…D-12` in `03 §8`; `D-01…D-08` in `01-prior/01` are prior-report drift findings (a different family), and `D1–D87` are `SPEC_V2` decision ids (see `GLOSSARY.md`). Legacy `O-3` is referenced by two 06 §3 rows (R-04 and R-14); `D-1` is referenced by R-01 and R-02; `D-5` by R-06 and R-07 — the register keeps one row per canonical decision and preserves the original citation in the crosswalk column (`04 §7`; `06 §3`). The audit §7 list has 13 items; item 14 (AP-03/AP-11/AP-09/AP-04 owner rows) was added in `04 §8` (`06 §3` cites "audit 14a").


---

# ===== FILE: UNITS.md =====

# Canonical delivery units (14) — scope, aliases, dependencies, waves, migrations, contract gaps

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status:** unit proposals; owner decisions signed 2026-12-19 (see `DECISION-REGISTER.md` §1a/§2a/§2b); the follow-up unit issues approved by the owner are opened on #3100.

**Canonical set.** The canonical unit set is **`00-decisions/06` §1 as amended by `00-decisions/04` §9 MF-4 (which adds `C-U9`)** and listed in `INDEX.md`. `00-decisions/06` was reconciled to this set by the 2026-12-19 enhancement pass (14 units with C-U9, gap table 149 instances, dependencies and waves aligned, migration mapping corrected); the original review text is retained under its REVIEW RECORD banner and the corrections are logged in `00-decisions/04` §10. Where a historical sentence in `06` still conflicts, `00-decisions` (02 §6, 03 §7, 04 §9 MF-1/MF-4) is authoritative.

**Business architecture follow-up (DECIDED 2026-12-19, not a canonical unit).** `BUSINESS-ARCHITECTURE.md` (Phase B, owner-decided) is not a new canonical unit; the owner decided `P-BA-01` (extend C-U9/C-U6 with the Business layer) and `P-BA-08` (separate Phase B draft; 3 `artifact_type` rows via DB/migration; bind the other views; no live publish until C-U9/C-U6), recorded in `DECISION-REGISTER.md` §2a. The follow-up unit issue is opened on #3100; no unit count changes here.

**Migrations (corrected in `00-decisions`, including `06 §6`, and logged in `04 §10`).** `0226` = **C-U4** (`0226_strategy_architecture_join.sql`, absorbs DU1); `0227` = **C-U1** (`0227_capability_domain_vocabulary.sql`, absorbs DU2); `0228` = **DU4** (`0228_drop_business_capability.sql`). Proposed ids were renumbered from proposed `0217`/`0218`/`0219`; `0217`–`0222` are held by memory lane `issue/3044-memory-defects`, main ends `0225_autonomy_ceiling.sql` — re-check `migrations/README.md` and renumber at pickup (`03 §4`; `04 §9 MF-1`).

**How to read.** A skeleton in `00-decisions` is a **unit proposal, not an issue body** (`06 §2`): every story must carry the literal `so that`, Gherkin `@verify` scenarios with routed `Verify:`, INVEST evidence and a per-`@verify` DoD row before `python3 scripts/ci/board.py --contract-body <body>` / `--dor` passes (`06 §2`, `§3`). `CU#` is a prior-report alias with a **different** meaning from `C-U#` (not identity); the "Absorbs / aliases" column is the crosswalk.

**Scope boundary (expected, not a gap).** The 14 units build conveyor's ADM and governance for the enterprise's own architecture records; they do not govern the TOGAF standard's own evolution (The Open Group Architecture Forum, how TOGAF's own artefacts change). The artefacts are there; the framework's governance is missing.

## 1. The 14 canonical units

| Unit | Scope (one line) | Absorbs / aliases (prior CU#, DU1–6, merged units) | Depends on | Wave | Migration | Source § | Remaining contract gaps (`06 §2` codes where known) |
|---|---|---|---|---|---|---|---|
| **P-U1** | Publish PF-1 v5 (`AP-01…AP-20`), snapshot `docs/architecture/principles/catalogue.v5.json`, SPEC §3 projection, re-issue receipt | P-U1; absorbs R CU0(a) — principle half of prior CU0 | owner sign-off (signed 2026-12-19) | 1 | — (live artefact + data PR) | `01 §5` P-U1; `06 §1` | G1, G2, G3, G4, G5, G6, G7, G8, G9, G11, G12 (G10 n/a) |
| **C-U1** | `0227` domain vocabulary 9→7 defaults + create-only seed import of 21 active capabilities `C-01…C-10`, `C-12…C-22` + `capabilities.portfolio` | C-U1; absorbs DU2, DU3 | sign-off (O-1…O-4, O-9, O-11, O-12, D-3, D-4) | 1 | `0227_capability_domain_vocabulary.sql` (DU2) | `02 §6` C-U1; `03 §7` DU2, DU3 | G1, G2, G3, G4, G5, G6, G7, G8, G9, G10, G11, G12 |
| **C-U2** | Trace bridge `trace_link` `END_TYPES` 10→18 (code-only) | C-U2 = R CU1 (prior CU1) | — | 1 | — (code-only) | `02 §6` C-U2 | G1, G2, G3, G4, G6, G8, G9, G10, G11, G12 |
| **C-U3** | Model-backed ADM artefacts + staleness gate + Board `subject_kind='model'` | C-U3 = R CU2 (prior CU2) | — | 1 | — (code-only) | `02 §6` C-U3 | G1, G2, G3, G4, G6, G8, G9, G10, G11, G12 |
| **C-U0** | Capability reconciliation docs, SPEC §8.2/D79, map re-point (`framework_targets.rs`, `seed/output-standard.json`, `safe_work_items.rs`, `check-data-architecture.py`) | C-U0; absorbs R CU0(b) — capability half of prior CU0 | P-U1 | 1b/2 | — (docs/governance) | `02 §6` C-U0; `06 §1` | G1, G2, G3, G4, G5, G6, G7, G8, G9, G11, G12 |
| **P-U2** | `AP-##` namespace/ID migration + `check-principles.py` lint | P-U2 | P-U1, C-U0 | 2 | — (docs/model/code) | `01 §5` P-U2 | G1, G2, G3, G4, G5, G6, G7, G8, G9, G11, G12 |
| **C-U9** | Publish programme Motivation/Strategy model core (`COA-01…COA-07`, `VS-01…VS-03` + `ST-01…ST-14`, 21 active capability elements, Motivation spine, `AP-01…AP-20`; no campaign/benefit bindings) | **NEW** in `04 §9 MF-4`; no prior alias (`06` predates it) | C-U1, C-U2, C-U3, P-U1 | 2 | — (model artefact + live; no new schema) | `02 §6` C-U9; `04 §9 MF-4`; `03 §5`, `§6` Wave 2 | Row `C-U9` in `06 §2`: G1–G6, G7, G8, G9, G11, G12 (G10 n/a — no new action/schema surface) |
| **C-U4** | `0226` join anchors (tenant-composite FKs) + strategy/campaign fields + strict `campaign.create` (needs C-U9) + `campaign.get\|list`; update `campaign_lead.rs` callers | C-U4 = R CU3 (prior CU3); absorbs DU1 | C-U2, C-U1, C-U9 (file-sequenced with C-U1 on `migrate.rs`/data catalogue); O-7 | 2 | `0226_strategy_architecture_join.sql` (DU1) | `02 §6` C-U4; `03 §7` DU1 | G1, G2, G3, G4, G5, G6, G8, G9, G10, G11, G12 |
| **C-U5** | `benefits.trace` read incl. `benefit_link` text-ref resolution | C-U5 = R CU4 (prior CU4); merges R CU8 (prior CU8) | C-U2, C-U4 | 3 | — (code) | `02 §6` C-U5; `03 §3.3` | G1, G2, G3, G4, G5, G6 (partial — CU8 rows), G8, G9, G10, G11, G12 |
| **C-U7** | `strategy-architect` skill + viewpoints + allowlist tests | C-U7 = R CU6 (prior CU6) | C-U2, C-U4, C-U5 | 3 | — (skill/docs) | `02 §6` C-U7 | G1, G2, G3, G4, G5, G6, G8, G9, G11, G12 |
| **C-U8** | Console "Motivation & Strategy" tab + benefit rail + Playwright | R CU5 (prior CU5; "orphan alias" in `06 §1`) | C-U3, C-U4, C-U5 | 3 | — (UI) | **acceptance sources:** `01-prior/01 §8` CU5 row; `01-prior/03 §5` CU5 (`@verify=ARCH-CU5.1…ARCH-CU5.4`, Playwright `apps/web/e2e/motivation-strategy.spec.ts`); `02 §6` closing note "Not re-sketched: CU5…"; `06 §1` row R CU5 | G1, G2, G3, G4, G6, G8, G9, G11, G12 |
| **P-U3** | Derivation/realization refresh (20 entries, B1–B6), phase-gate refusal, evidence truth (retired `build-programme-seed.py`, `coverage.json` build product) | P-U3; absorbs DU5 | P-U2 | 3 | — (code/docs) | `01 §5` P-U3; `03 §7` DU5 | G1, G2, G3, G4, G5, G6, G7, G8, G9, G11, G12 |
| **C-U6** | Bind published model to campaigns/benefits/strategy sets + live authoring + committed mirror + binding-completeness check | C-U6 = R CU7 extended (prior CU7); absorbs DU6 | C-U9, C-U5, C-U7, C-U4, C-U2, C-U3, C-U1, P-U1 | 4 (after C-U7) | — (model bindings + data PR mirror) | `02 §6` C-U6; `03 §7` DU6 | G1, G2, G3, G4, G5, G6, G8, G9, G11, G12 |
| **DU4** | Contract migration `0228` drop `business_capability` (after one release; re-point tests/scripts listed in `03 §7` DU4) | DU4 (same meaning in `03` and canonical; migration renumbered `0219`→`0228`) | C-U0; C-U1/C-U4 shipped in a release | 4 (later release) | `0228_drop_business_capability.sql` | `03 §7` DU4; `03 §4.3` | G1, G2, G3, G4, G5, G6, G7, G8, G9, G11, G12 |

**Unit set (14):** P-U1, P-U2, P-U3, C-U0, C-U1, C-U2, C-U3, C-U4, C-U5, C-U6, C-U7, C-U8, C-U9, DU4. `DU1`, `DU2`, `DU3`, `DU5`, `DU6` are **not** standalone canonical units (merged into C-U4, C-U1, C-U1, P-U3, C-U6); `03 §7` still shows them as skeletons.

## 2. Acceptance sources for C-U8 and C-U9 (explicit)

- **C-U8** has no story or `@verify` text in `00-decisions/02` (`02 §6` closes with "Not re-sketched: CU5 … CU8 remain as specified in the prior report"). Its acceptance sources are: `01-prior/01 §8` CU5 row (story and scope) and `01-prior/03 §5` CU5 (BDD skeleton `@verify=ARCH-CU5.1`, `ARCH-CU5.2`, `ARCH-CU5.3`, `ARCH-CU5.4`; Playwright spec `apps/web/e2e/motivation-strategy.spec.ts`; no new surface, derived counts only, explicit "unlinked" state). It is **not** defined in `02 §6`; `06 §1` keeps it as canonical **C-U8**. Its dependency on C-U4 is recorded in `INDEX.md` and `06 §1` (prior CU5 omitted CU3/C-U4).
- **C-U9** is defined in `00-decisions/02 §6` C-U9 with `@verify=arch-model-core-1` (model validates, publishes with `content_hash`, contains COA-01…07, VS-01…03 + ST-01…14 with `meta.key='st-xx'`, 21 active capability elements `c-01`…`c-10`, `c-12`…`c-22`, Motivation spine, `ap-01`…`ap-20`), `arch-model-core-2` (COA element published, kind `course_of_action`, tenant-attributable; no campaign/benefit bindings), `arch-model-core-3` (unique `meta.key` per model; unbound items reported not invented). Added by `04 §9 MF-4` (Wave 2); also `03 §5` (programme model core, live governance acts + data PR mirror) and `03 §6` Wave 2. It is in `06 §1` (canonical row) and `06 §2` (gap row) after the 2026-12-19 reconciliation.

## 3. Waves, ordering and parallel rules (from `06 §1`, `§5`; `INDEX.md`; `03 §6`)

| Wave | Can run in parallel | Sequential precondition |
|---|---|---|
| 1 | P-U1 · C-U1 · C-U2 · C-U3 | none (owner sign-off signed 2026-12-19 in `DECISION-REGISTER.md`) |
| 2 (`1b/2`) | C-U0 (after P-U1) · P-U2 (after C-U0) · C-U9 (after C-U1, C-U2, C-U3, P-U1) · C-U4 (after C-U2, C-U1, C-U9) | C-U1→C-U4 share `crates/store/src/migrate.rs`, `data-entities.json`, `data-architecture.md` → cannot be parallel PRs; C-U9 is the precondition for C-U4's strict `campaign.create` (`04 §9 MF-4`) |
| 3 | C-U5 (after C-U4) · C-U7 (after C-U5) · C-U8 (after C-U3, C-U4, C-U5) · P-U3 (after P-U2) | C-U5 after C-U4; P-U2 after C-U0 |
| 4 | C-U6 (after C-U7) · DU4 (later release) | C-U6 last of the code chain; DU4 after C-U1/C-U4 shipped and one release |

**Critical paths (`06 §1`, reconciled):** (a) P-U1 → C-U0 → P-U2 → P-U3; (b) C-U2 → C-U9 → C-U4 → C-U5 → C-U7 → C-U6; (c) C-U1 → C-U9 → C-U4.
**Parallel programme tracks (not delivery units; governed programme work):** **PT-1** — benefit baselines `BL-01…BL-05`; **PT-2** — 100 live contracts without a compliance review (`06 §1`; `03 §6`; `01-prior/01 §8`).

## 4. Contract-gap code legend (`06 §2`) and reconciliation notes

**Gap codes** (`06 §2`, 12 classes; `06` counts **149** unit×class instances across the 14 canonical units — 138 across the original 13 before C-U9): **G1** Goal + Plan/audit source · **G2** Programme table values (Tranche/Brief/ADM phase/plateau/Benefits) · **G3** References table + Baseline `main@sha`/date/blob shas · **G4** Current state (measured) table · **G5** story lacks literal `so that` · **G6** no `### P<n>` Gherkin `Feature:`/`Scenario:` with routed `Verify:` per scenario · **G7** no INVEST six rows with own evidence · **G8** no per-scenario DoD table · **G9** no typed Dependencies table (`blocked-by`/`blocks`/`related`, issue #, source) · **G10** no action/schema acceptance (registry, `parity_http_mcp`, `served-spec.lock.json`, `actions.json`, design-pack index) · **G11** no Out of scope / Deployment prerequisite / Open questions / Evidence at completion / labels / rollup sub-issue link / live gate · **G12** `board.py --contract-body`/`--dor` not run; split justification not recorded.

**Corrections applied to `06` on 2026-12-19** (logged in `04 §10`): canonical set 13→14 with `C-U9` (table, deps, waves, critical paths, gap table); `0226`=C-U4, `0227`=C-U1, `0228`=DU4 (was swapped); decks present in `04-originals/`; 16 source files; stale line refs removed. Findings that remain open and are recorded, not fixed here: `06 §4` repeats the unresolved `OUT-04 → GO-01` vs `GO-04` conflict and the AP-05/AP-07/AP-12 uncited note (see `TRACEABILITY.md`); all 17 P/C/D story lines (incl. C-U9) use `so` or omit the clause and must be rewritten with the literal `so that` when split into issue contracts (prior CU1–CU7 stories in `01-prior/03 §5` already carry valid stories). Test targets `trace_link_ends`, `strategy_join`, `campaign_join`, `benefits_trace`, `architecture_destination` exist only as "to create"; `togaf_architecture_phases` exists at `crates/api/tests/togaf_architecture_phases.rs` (`06 §2`).


---

# ===== FILE: TRACEABILITY.md =====

# Traceability matrices — derived from the package documents only

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status:** matrices are derived from the documents; nothing in this file is a new decision or a live re-check.

**How to read.** Source shorthand: `01` = `00-decisions/01-principles-authoritative.md`, `02` = `00-decisions/02-capability-catalogue-decision.md`, `03` = `00-decisions/03-data-architecture-evolution.md`, `04`/`05`/`06` = audit and final reviews, `prior` = `01-prior/02-strategy-motivation-analysis.md` (§3 inventory, §4 chains, §5 gaps), `report-plan` = `01-prior/01-strategy-motivation-report-plan.md`.
**Verified vs claimed.** "Verified" below means **stated with a section citation in a decision or review doc in this package** (line citations in those docs are pinned to `origin/main` `719bff5352` / `d1e3b86951` and are to be refreshed at pickup, NT-1). "Claimed" means stated only in a prior analysis, or labelled `CLAIMED`/`PROPOSED`/`NEW` in the docs; status labels in the source tables are quoted as printed. **No database or repository was re-queried for this file.** Where a family is incomplete or disconnected, an explicit **GAP** row says so; no missing edge was filled by guesswork.

**Scope boundary (expected, not a GAP).** The matrices trace conveyor's ADM and governance for the enterprise's own architecture records; they do not trace the TOGAF standard's own evolution (The Open Group Architecture Forum, how TOGAF's own artefacts change). The artefacts are there; the framework's governance is missing.

## (a) AP-01…AP-20 ↔ capability citations (`02 §3b`)

Inverted from the capability trace table in `02 §3b` (AP column). `02 §3b` cites 17 of 20 AP IDs; **`AP-05`, `AP-07`, `AP-12` are uncited** (also noted at `06 §4`; non-blocking). AP names are in `01 §2a`; no phantom AP IDs exist (`06 §4`).

| AP | Cited by capabilities | AP | Cited by capabilities |
|---|---|---|---|
| AP-01 | C-10, C-17 | AP-11 | C-02, C-08, C-16, C-18, C-19, C-22 |
| AP-02 | C-03, C-04 | AP-12 | **none — uncited** |
| AP-03 | C-04, C-05, C-06, C-10, C-11, C-19 | AP-13 | C-22 |
| AP-04 | C-07, C-13, C-16, C-21 | AP-14 | C-10, C-13, C-14, C-15 |
| AP-05 | **none — uncited** | AP-15 | C-02, C-04, C-15, C-16, C-18, C-21, C-22 |
| AP-06 | C-09 | AP-16 | C-01, C-20, C-21, C-22 |
| AP-07 | **none — uncited** | AP-17 | C-02, C-05, C-09, C-18, C-19, C-20 |
| AP-08 | C-12 | AP-18 | C-01, C-03, C-19, C-20 |
| AP-09 | C-07, C-20 | AP-19 | C-08, C-12, C-17 |
| AP-10 | C-07 | AP-20 | C-02, C-08, C-09, C-12, C-14, C-15, C-17 |

## (b) C-01…C-22 → domain, VS/stage, GO/OUT, AP, consumer (`02 §3b`, `§3` L1→L2 map)

Domain is from the L1→L2 map in `02 §3`; the rest is printed in `02 §3b`. Pipes inside code spans are escaped (`\|`). `C-11` is DEFERRED and not seeded active.

| ID | Domain | VS stage(s) | Motivation (GO / OUT) | AP | Consumer procedure / metric (AP-09) |
|---|---|---|---|---|---|
| C-01 | programme_benefits | VS-01 ST-01 (ST-03) | GO-09, GO-12; OUT-04 → GO-01 | AP-16, AP-18 | `portfolio.in_flight`, `programmes.*`, `tranches.*`, `baselines.*`; tranche review (continue/pause/stop) |
| C-02 | strategy_architecture | VS-01 ST-02 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17, AP-20 | `architecture.phases_advance`, `architecture.repository_search`, `models.validate\|completeness` |
| C-03 | delivery_operations | VS-01 ST-03 | GO-09, GO-04; OUT-04 → GO-01 | AP-02, AP-18 | `projects.*` lifecycle, `pm.route_gate`; project gate/closure records |
| C-04 | delivery_operations | VS-01 ST-04 | GO-03, GO-01 | AP-02, AP-03, AP-15 | `cards.spec_get\|spec_put` (`work_package_spec`), `runs.start` readiness, `card_done` gate |
| C-05 | organisation_governance | VS-01 ST-03 | GO-01, GO-09 | AP-03, AP-17 | `meetings.open\|close_item`, `architecture.board_decide`; decisions per meeting (B7) |
| C-06 | organisation_governance | VS-01 ST-03 | GO-01, GO-09 | AP-03 | `raci.*`, `positions.*`, `authority.*`; one `A` per capability subject (D72) |
| C-07 | measurement_data | VS-02 ST-05–ST-08 | GO-06, GO-05; OUT-10 → GO-06 | AP-04, AP-09, AP-10 | `metrics.*`, `evals.*`, `kata.*`, `coach.*`; B11 measurement-before-adoption |
| C-08 | platform_tools | VS-01 ST-04 | GO-07 | AP-19, AP-20, AP-11 | `tools.call` → `tool_calls.*`, `tools.usage`; B2 zero-call retirement |
| C-09 | delivery_operations | VS-01 ST-04; VS-02 ST-07 | GO-05, GO-03; OUT-05 → GO-05 | AP-06, AP-17, AP-20 | `dev.*`, `ops.*`, release gate; B3 run to live verify |
| C-10 | market_content | VS-03 ST-09–ST-13 | GO-08; OUT-07 → GO-08 | AP-01, AP-03, AP-14 | `campaign.create`, `lead.capture\|intake\|qualify\|handover`, `strategy.*`; B8 BL-02; `campaign.get\|list` (NEW CU3) |
| C-11 | market_content (DEFERRED) | VS-03 ST-13–ST-14 | GO-08; OUT-07 → GO-08 | AP-03 | `sales.advance\|approve`; **DEFERRED, not seeded active** (merqi ruling 26); no consumer until M3 opens (O-11); excluded from the 21 active rows/planning reads |
| C-12 | market_content | VS-03 ST-11 | GO-08; OUT-07 → GO-08 | AP-08, AP-19, AP-20 | `produce.*`, `media.*`, `documents.*`; B10 BL-04 cost per deliverable |
| C-13 | market_content | VS-03 ST-11 | GO-08 | AP-04, AP-14 | `analyse.*`, `produce.qc`; QC evidence for a gate |
| C-14 | market_content | VS-03 ST-10 | GO-08 | AP-14, AP-20 | `webdesign.*`, `webscraper.*`; redesign artefact for the M5C/W1 gate |
| C-15 | market_content | VS-03 ST-12 | GO-08, GO-10 | AP-14, AP-15, AP-20 | `publish.start\|status`, `site.plan\|publish`; B9 page-spec/publish ledger |
| C-16 | measurement_data | VS-02 ST-06; VS-01 ST-04 | GO-06, GO-01 | AP-04, AP-11, AP-15 | `knowledge.query`, `retrieval.query`, `memory.*`; hit carries pack+layer; lesson needs two evidence refs |
| C-17 | platform_tools | VS-01 ST-04 | GO-11, GO-12 | AP-01, AP-19, AP-20 | `projects.execute`, `channels.*`, `capability_agents.*`; B12 wiring report |
| C-18 | strategy_architecture | VS-01 ST-01, ST-02; VS-03 ST-09 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17 | `models.validate\|publish\|traceability\|impact`, `benefits.trace` (NEW CU4); ADM Phase A/B artefacts; `models.gaps` |
| C-19 | strategy_architecture | VS-01 ST-02 | GO-01; OUT-04 → GO-01 | AP-03, AP-11, AP-17, AP-18 | `architecture.reviews_record`, `architecture.waivers_*`, `board_decide`, `phases_advance`; compliance-review coverage (100 of 151 live contracts lack one — G-07) + refusal counts |
| C-20 | strategy_architecture | VS-01 ST-01, ST-02 | GO-09, GO-04 | AP-09, AP-16, AP-17, AP-18 | `capabilities.list\|get`, `capability_domains.list`, `value_streams.*`, `portfolio.in_flight`; capability→project/benefit read (NEW `capabilities.portfolio`) |
| C-21 | programme_benefits | VS-01 ST-01, ST-04 | GO-04, GO-01; **OUT-04 conflict** — chain 1 says OUT-04 → GO-01 and chain 3 says OUT-04 → GO-04; reconcile in CU7 | AP-04, AP-15, AP-16 | `benefits.*` (profile, baseline, measure, transition, realization_plan, report); tranche review; 13 profiles / 31 measurements (2026-12-16) |
| C-22 | measurement_data | VS-01 ST-02; VS-02 ST-08 | GO-02, GO-12, GO-01 | AP-11, AP-13, AP-15, AP-16 | `data.catalog_list\|ownership_list\|classification_list\|retention_list\|quality_rule_measure\|lineage_query`; `scripts/check-data-architecture.py --check` |

**Unresolved in the source:** `C-21` carries the open **`OUT-04 → GO-01` (chain 1) vs `OUT-04 → GO-04` (chain 3)** conflict (`02 §3b` C-21 row; `06 §4`). It is not resolved here.

## (c) VS-01…VS-03 → ST-01…ST-14 → OUT (source: `01-prior/02 §3.10`; printed in `02 §3b`; status CLAIMED)

Marked **source `01-prior/02 §3.10`** — the prior analysis, not a decision doc; `02 §3b` repeats the same flow. Status as printed in `01-prior/02 §3.10`: CLAIMED (no seeded `value_stream` row; no stages; no model). `VS-01` and `VS-02` are realised as one `value_stream` element each (C-U9), stages are `value_stream` elements with `meta.key='st-xx'`, the SAFe row binds to the element by `trace_link`.

| VS | Name | Stages (in flow order) | Realises (OUT) |
|---|---|---|---|
| VS-01 | Concept-to-realized-benefit | ST-01 Strategy → ST-02 Tactical architecture → ST-03 Project execution → ST-04 Work-package completion | OUT-04 |
| VS-02 | Telemetry-to-configuration improvement | ST-05 Detect/escalate → ST-06 Diagnose (coach/kata) → ST-07 Change → ST-08 Measure & adopt | OUT-10 |
| VS-03 | Brief-to-published campaign/site | ST-09 Strategy + brand set → ST-10 Prospecting/reconnaissance → ST-11 Content plan & production → ST-12 Placement & demand → ST-13 Lead qualification & handover → ST-14 Sales (deferred) | OUT-07 |

## (d) COA-01…COA-07 definitions and documented edges (source: `01-prior/02 §3.11`, §4)

The seven courses of action are model-only elements (`coa-01…coa-07`), no table (`02 §3d`; `03 §3.3`); all seven are required published in C-U9 (`02 §6`). Documented chain edges exist for only `COA-01`, `COA-02`, `COA-06`; the other four are listed as GAP in section (g).

| COA | Definition (`01-prior/02 §3.11`) | Status as printed | Documented edges (from `01-prior/02 §4` chains) |
|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | BUILT (PR #2849 merged; receipt pending) | chain 3: `COA-01 -[realization]-> GO-04`; CAP-01 realizes COA-01; chain 4: `COA-01 -[realization]-> GO-08` |
| COA-02 | Pull demand generation (Wave D) | CLAIMED (not delivered) | chain 4: CAP-09…CAP-12 realize COA-02; `COA-02 -[realization]-> GO-08` |
| COA-03 | Content & web publishing (Wave B) | CLAIMED/BUILT partial (receipts pending) | **no edge in any chain — GAP** |
| COA-04 | Organisation & governance spine continuation | CLAIMED/BUILT partial | **no edge in any chain — GAP** |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | CLAIMED | **no edge in any chain — GAP** |
| COA-06 | Run the CMMI-5 measurement loop standing | CLAIMED (C1 closed/pending receipt) | chain 2: CAP-04/06/08 realize COA-06; `COA-06 -[realization]-> GO-06` |
| COA-07 | Governed tool estate and single MCP boundary | BUILT/ongoing | **no edge in any chain — GAP** |

## (e) Element ↔ row bindings and uniqueness rule (`02 §3d`; `03 §3.1–§3.3`; `04 §9 SF-4/SF-6`)

| Concept | Typed row / artefact | Model element | Binding mechanism | Uniqueness rule (test/constraint-enforced) | Source |
|---|---|---|---|---|---|
| capability | `capability` (0187), 21 active rows `C-01…C-10`, `C-12…C-22` (`meta.catalogue_id='business'`) | `capability`, `meta.key='c-01'…'c-10'`, `'c-12'…'c-22'` (`c-11` absent until M3) | `trace_link` kind `traces` (row → element); never copied | exactly one active `traces` trace_link per capability row↔element; unique `model_element.meta.key` per model | `02 §3d`; `03 §3.3`; `04 §9 SF-6` |
| value_stream | SAFe `value_stream` row (0144, portfolio-scoped) | `value_stream` element `vs-01…vs-03` | `trace_link` `traces` (row ↔ element) | all 3 rows bound to `vs-xx` elements, zero unbound reported (C-U6 `arch-model-2`; DU6 `data-mirror-2`) | `02 §3d`; `03 §3.3`; `03 §7` DU6 |
| stage | no row (model-only) | `value_stream` element with `meta.key='st-01'…'st-14'` (no `stage` kind) | `value_stream -[composition]-> stage`, `stage -[flow]-> stage` | unique `meta.key` per model | `02 §3d`; `03 §3.1` |
| principle | `architecture_artifact(type='principles_catalog')` entries `axis_a='AP-01'…'AP-20'` (PF-1 v5) + snapshot `catalogue.v5.json` | `principle` element `ap-01…ap-20` with `meta.pf1_entry_uid`, `meta.pf1_version='v5'` | `meta.key` + `meta.pf1_entry_uid` (no entry-level `trace_link`; D-8) | `(tenant_id, artifact_id, axis_a, axis_b)` unique; `governed_asset(kind='principle')` holds no PF-1 duplicate (guard test) | `01 §3`; `03 §3.2`; `03 §3.4` |
| requirement / principle governed asset | `governed_asset(kind='requirement'\|'principle')` | `requirement` / `principle` element | existing `model_element.meta.governed_asset_id` (no duplicate `trace_link` pair); constraints are `requirement` tagged `meta.type='constraint'` | one `governed_asset_id` per element; no entry-level trace end | `03 §3.1`; `04 §6` |
| stakeholder | `stakeholder_profile` (0044, programme/project-scoped) | `stakeholder` element `SH-01…SH-08` | **only** via `model_element.meta.stakeholder_profile_id` when a row exists; **no** `trace_link` end for `stakeholder_profile` (SF-4); a stakeholder element with no row states that | one profile id per element when present | `03 §3.1`; `04 §9 SF-4` |
| campaign → COA | `campaign` row (0208 + 0226 anchors) | `course_of_action` element `coa-01…coa-07` | `trace_link` kind `realises`, written atomically inside `campaign.create` | campaign requires tenant strategy set + published COA element + programme/project (`arch-join-2/3`) | `03 §3.3`, `§4.4`; `02 §6` C-U4 |
| strategy_set → goal | `strategy_set` row (0200 + 0226 anchors) | `goal` element | `trace_link` kind `derives` | set carries programme or portfolio anchor (at most one) | `03 §3.3`; `02 §6` C-U6 |
| benefit_profile ↔ outcome | `benefit_profile` row | `outcome` element | `trace_link` kind `realises` (`outcome → benefit_profile`) + `benefits.trace` text-ref read | unresolved text refs returned `unlinked[]`, never guessed | `03 §3.3`; `02 §6` C-U5/C-U6 |
| project → capability | `project` row | `capability` element | `trace_link` kind `realises` (`project → capability`) | delivery work packages stay projects; link to one or more C-IDs | `02 §4B`; `03 §3.3` |

## (f) Decision `R-##` → unit(s) blocked (`DECISION-REGISTER.md`; `06 §3`)

| Register ID | Legacy refs | Blocks (canonical units) |
|---|---|---|
| R-01 | P §6; D-1; audit 1 | P-U1, P-U2, P-U3 |
| R-02 | P §6; D-1; audit 2 | P-U1, P-U2 |
| R-03 | P §6; audit 3 | P-U3 (compliance scenario) |
| R-04 | C O-1…O-4; D-2; audit 4 | C-U0, C-U1, C-U3, C-U6 |
| R-05 | C O-5; audit 5 | C-U2, C-U1, C-U6 |
| R-06 | C O-6; D-5; audit 6 | C-U3, C-U1, C-U6 |
| R-07 | C O-7; D-5; audit 7 | C-U4, C-U5, C-U8 |
| R-08 | C O-8; audit 8 | C-U7 |
| R-09 | C O-9; D-9; P §6(a); audit 14a | C-U1 |
| R-10 | C O-10; D-10; P §6(b); audit item 14 | C-U1, C-U6, C-U4 (links) |
| R-11 | C O-11; D-11; P §6(c) | C-U1 |
| R-12 | C O-12; D-12; P §6(d) | C-U1, C-U5, C-U6 |
| R-13 | D-3; audit 9 | C-U1 |
| R-14 | D-4; C O-3; audit 10 | C-U1 |
| R-15 | D-6; audit 11 | DU4 |
| R-16 | D-7; audit 12 | P-U3 |
| R-17 | D-8; P §3; audit 13 | P-U2, C-U2, C-U6 |

`C-U9` (added by `04 §9 MF-4`) is not named in any of the 17 rows; its dependencies are units and `P-U1` (`UNITS.md`). Non-blocking prior decisions 9–10 block nothing.

## (g) GAP rows — disconnected families (from the authoring method review; not filled with guesses)

These are measured observations recorded in the authoring method review of this package (findings-method, trace-chain gaps 1–13); they were **not decisions** before 2026-12-19; the owner's dispositions recorded 2026-12-19 are noted after the table and in `DECISION-REGISTER.md` §2b.

| GAP | Family / item | What is missing | Where it appears |
|---|---|---|---|
| GAP-01 | Stakeholders `SH-01…SH-08` | Zero graph edges in all four chains; the skill pin is `stakeholder -[influence]-> goal`; no `stakeholder_map` edges are planned in C-U9/C-U6 (method gap 4) | `01-prior/02 §3.1`, `§4`; `03 §3.1`; `02 §6` C-U9/C-U6 |
| GAP-02 | Resources `RES-01…RES-14` | Zero `resource -[assignment]-> capability` edges in any chain, though the rule is named (method gap 5) | `01-prior/02 §3.8`, `§4`; `03 §3.1`; `02 §3d` |
| GAP-03 | Constraints `CON-01…CON-08` | Never appear in any chain or in C-U9's acceptance list; no constraint→goal/principle influence edge; modelled as `requirement` tagged `meta.type='constraint'` (method gap 8) | `01-prior/02 §3.7`, `§4`; `03 §3.1`; `02 §6` C-U9 |
| GAP-04 | Goals `GO-02`, `GO-03`, `GO-07`, `GO-09`, `GO-10`, `GO-11`, `GO-12` (7) | Appear in the capability trace table (`02 §3b`) but have no graph edge to drivers/outcomes/COAs in any chain; only `GO-01`, `GO-04`, `GO-05`, `GO-06`, `GO-08` are connected (method gap 7); `GO-05` connects only via `OUT-05`, itself a dangling leaf | `01-prior/02 §3.4`, `§4`; `02 §3b` |
| GAP-05 | Courses of action `COA-03`, `COA-04`, `COA-05`, `COA-07` (4) | Defined but unconnected to capability and goal/outcome in every chain; only `COA-01`, `COA-02`, `COA-06` have realization edges (method gap 9) | `01-prior/02 §3.11`, `§4`; `02 §6` C-U9 |
| GAP-06 | Outcome catalogue `OUT-xx` | Never enumerated; report-plan inventory shows `OUT-02…05`, `OUT-07…10`; `03 §3.1` says only "OUT-xx (including OUT-04, OUT-07, OUT-10)"; C-U9 requires the Motivation spine with no cardinalities (method gap 2). **Owner 2026-12-19: author the full OUT catalogue from sources now before C-U9 publishes; four labels confirmed; undefined ids stay explicit GAP** | `01-prior/01` inventory; `03 §3.1`; `02 §6` C-U9 |
| GAP-07 | `OUT-05` dangling leaf | Realizes `GO-05` but no value stream, COA or capability realizes `OUT-05`; `VS-02` realizes only `OUT-10` (method gap 3) | `01-prior/02 §4` chain 2 |
| GAP-08 | `OUT-04` conflict | Chain 1: `OUT-04 -[realization]-> GO-01`; chain 3: `OUT-04 -[realization]-> GO-04`; the decision called it a conflict to reconcile in CU7 (method gap 1). **Owner 2026-12-19: keep both edges — `OUT-04 → GO-01` and `OUT-04 → GO-04`** | `01-prior/02 §4`; `02 §3b` C-21; `06 §4` |
| GAP-09 | Drivers/assessments partly orphaned | Only `DR-02`, `DR-04`, `DR-05`, `DR-07` and `AS-04`, `AS-08` appear in chains; `DR-01`, `DR-03`, `DR-06`, `DR-08`, `DR-09`, `DR-10` and `AS-01`, `AS-02`, `AS-03`, `AS-05`, `AS-06`, `AS-07` have no influence edge (method gap 6) | `01-prior/02 §3.2–§3.3`, `§4` |
| GAP-10 | Requirements `RQ-04`, `RQ-05`, `RQ-07`, `RQ-08`, `RQ-10`, `RQ-11`, `RQ-12` | No edge in any chain; only `RQ-01`, `RQ-02`, `RQ-03`, `RQ-06`, `RQ-09`, `RQ-13`, `RQ-14` appear (method gap 8) | `01-prior/02 §3.6`, `§4` |
| GAP-11 | Principles in the new namespace | Chains use only four SPEC principles as `PR-03`, `PR-04`, `PR-05`, `PR-07`; the other 16 `AP-01…AP-20` entries (including all `AP-11…AP-20`) have no chain edge; `01` requires all 20 derived (B1–B6) and realized (method gap 10) | `01-prior/02 §4`; `01 §2b`, `§5` P-U3 |
| GAP-12 | Business layer | No Business-layer elements in the **decided** programme model; the Phase B model exists in `docs/architecture/conveyor-strategy/` and `BUSINESS-ARCHITECTURE.md` (see (h)). **Owner 2026-12-19: adopt the Business layer by extending C-U9/C-U6 (`P-BA-01`); separate Phase B draft with 3 DB-created `artifact_type` rows (`P-BA-08`)** | `03 §3.1`; `02 §6` C-U9; `02 §2`; `BUSINESS-ARCHITECTURE.md` §14 |
| GAP-13 | Per-capability realisation and cross-map | Coarse edges group capabilities; the capability↔stage matrix is supplied from `02 §3b` text and **owner-adopted 2026-12-19 (`P-BA-04`)** (`BUSINESS-ARCHITECTURE.md` §5; h.1–h.3); capability↔requirement / capability↔COA edges remain as in the Motivation/Strategy model (method gap 12) | `01-prior/02 §4`; `02 §4B`; `BUSINESS-ARCHITECTURE.md` §5 |
| GAP-14 | Old namespace throughout chains | Chains cite `PR-##`, `CAP-##`, `COA-N1…COA-N6`; translate via `01 §4a` (SPEC `P#`→`AP-##`; prior `PR-##` = the SPEC `P#` series) and `01-prior/02 §3.9` (CAP-##→C-##, not one-to-one for CAP-05/11/12); every chain must be re-keyed to `C-##`/`AP-##` before publication (method gap 13 / I1) | `01-prior/02 §3.5`, `§3.11`, `§4`; `01 §4a` |


**Owner dispositions (2026-12-19).** GAP-06: author the full OUT catalogue from sources now before C-U9 publishes (four labels confirmed; undefined ids stay explicit GAP). GAP-08: keep both edges `OUT-04 → GO-01` and `OUT-04 → GO-04`. GAP-01…05 and 09…11: source-grounded follow-up pass — author edges only from stated sources; no invented edges; the rest stays GAP. GAP-12: the Business layer is adopted (`P-BA-01`; extend C-U9/C-U6). GAP-13: the capability × stage matrix is owner-decided (`P-BA-04`). Source conflicts (C-10 campaign/lead, W1, `ops.host_*`): resolved under the architecture reshape — the new architecture reshapes parts of the implemented programme and surfaces issues for the programme; architecture governance joins the governance & compliance capability developed 2026-12-18, alongside risk management.

## (h) Business architecture trace matrices (owner-decided 2026-12-19; `BUSINESS-ARCHITECTURE.md`; `docs/architecture/conveyor-strategy/`)

Derived only from the Phase B business model (`models/business_hld.archimate.json`: 162 elements, 314 relationships, 5 views). These matrices are adopted by the owner on 2026-12-19 (decision date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2a; `P-BA-01…P-BA-08`); the model stays an offline draft until the follow-up units land. `C-11`/`BS-11` and `ST-14` are deferred and absent.

### (h.1) Business service `BS-nn` ↔ capability `C-nn` (realization; 21 active)

| BS | Business service | Capability |
|---|---|---|
| BS-01 | Portfolio and programme management | C-01 |
| BS-02 | Enterprise architecture design (ADM) | C-02 |
| BS-03 | Project delivery | C-03 |
| BS-04 | Work-package completion | C-04 |
| BS-05 | Decision forums | C-05 |
| BS-06 | Accountability assignment (RACI) | C-06 |
| BS-07 | Measurement and improvement | C-07 |
| BS-08 | Tool governance | C-08 |
| BS-09 | Software delivery and operations | C-09 |
| BS-10 | Marketing | C-10 |
| BS-12 | Content production | C-12 |
| BS-13 | Content analysis | C-13 |
| BS-14 | Website review and redesign | C-14 |
| BS-15 | Web presence | C-15 |
| BS-16 | Knowledge and memory | C-16 |
| BS-17 | Agent integration | C-17 |
| BS-18 | Strategy and motivation modelling | C-18 |
| BS-19 | Architecture governance and compliance | C-19 |
| BS-20 | Capability-based planning | C-20 |
| BS-21 | Benefits realisation management | C-21 |
| BS-22 | Data architecture and ownership | C-22 |

### (h.2) Business function `BF-nn` ↔ capability `C-nn` (realization; 14 functions)

| BF | Function | Capabilities |
|---|---|---|
| BF-01 | Strategy and architecture design | C-02, C-18 |
| BF-02 | Architecture governance and compliance | C-19 |
| BF-03 | Programme, portfolio and capability planning | C-01, C-20 |
| BF-04 | Benefits realisation management | C-21 |
| BF-05 | Project delivery management | C-03 |
| BF-06 | Work-package delivery | C-04 |
| BF-07 | Decision and accountability management | C-05, C-06 |
| BF-08 | Measurement and improvement | C-07 |
| BF-09 | Tool governance | C-08 |
| BF-10 | Software delivery and operations | C-09 |
| BF-11 | Marketing and market content | C-10, C-12, C-13, C-14, C-15 |
| BF-12 | Knowledge and memory | C-16 |
| BF-13 | Agent integration | C-17 |
| BF-14 | Data architecture and ownership | C-22 |

### (h.3) Business process `BP-nn` ↔ value-stream stage `ST-nn` and service `BS-nn` (realization; 19 processes)

| BP | Process | Stages | Services |
|---|---|---|---|
| BP-01 | Strategy, portfolio and tranche definition | ST-01 | BS-01, BS-20, BS-21 |
| BP-02 | Architecture development (ADM) cycle | ST-02 | BS-02, BS-18 |
| BP-03 | Architecture governance, compliance and waiver | ST-02 | BS-19 |
| BP-04 | Capability-based planning and portfolio review | ST-01, ST-02 | BS-20, BS-01 |
| BP-05 | Project chartering, baseline and closure | ST-03 | BS-03 |
| BP-06 | Delivery-item completion | ST-04 | BS-04 |
| BP-07 | Software delivery, release and rollback | ST-04, ST-07 | BS-09 |
| BP-08 | Decision forum sitting | ST-03 | BS-05 |
| BP-09 | Position, authority and RACI assignment | ST-03 | BS-06 |
| BP-10 | Tranche review and continuation decision | ST-01 | BS-01, BS-21 |
| BP-11 | Benefits baseline, transition and realisation | ST-01, ST-04 | BS-21 |
| BP-12 | Measurement, coach and kata improvement loop | ST-05, ST-06, ST-07, ST-08 | BS-07 |
| BP-13 | Tool governance and broker invocation | ST-04 | BS-08 |
| BP-14 | Knowledge query, lesson and memory promotion | ST-04, ST-06 | BS-16 |
| BP-15 | Strategy and brand set authoring and approval | ST-09 | BS-10, BS-18 |
| BP-16 | Campaign, content, publication and lead qualification | ST-09, ST-10, ST-11, ST-12, ST-13 | BS-10, BS-12, BS-13, BS-14, BS-15 |
| BP-17 | Incident, runbook and postmortem response | ST-07 | BS-09 |
| BP-18 | Agent task execution through MCP | ST-04 | BS-17 |
| BP-19 | Data architecture and ownership governance | ST-02, ST-08 | BS-22 |

### (h.4) Business object `BO-nn` ← accessed by process `BP-nn` (access, reversed index)

| BO | Object | Accessed by processes |
|---|---|---|
| BO-01 | Portfolio, programme and tranche | BP-01, BP-04, BP-05, BP-10 |
| BO-02 | WBS, baseline, register and dependency | BP-05, BP-10 |
| BO-03 | Benefit profile, link and transition | BP-01, BP-04, BP-10, BP-11 |
| BO-04 | Work-package specification and card | BP-06, BP-07 |
| BO-05 | Run, step and approval | BP-06, BP-07, BP-18 |
| BO-06 | Evidence and proof | BP-06, BP-07, BP-12, BP-13, BP-17, BP-18 |
| BO-07 | Architecture artifact | BP-02, BP-03 |
| BO-08 | Architecture contract, compliance review and waiver | BP-02, BP-03 |
| BO-09 | Model, element, relationship and view | BP-02 |
| BO-10 | Governance body, meeting and decision | BP-03, BP-08 |
| BO-11 | Position, authority, delegation and RACI | BP-08, BP-09 |
| BO-12 | Capability, domain and value-stream catalogue | BP-01, BP-02, BP-04 |
| BO-13 | Strategy set, claim and brand identity | BP-15, BP-16 |
| BO-14 | Campaign, lead and sales transition | BP-16 |
| BO-15 | Tool, toolkit, binding and tool call | BP-13 |
| BO-16 | Procedure, knowledge pack and lesson | BP-14 |
| BO-17 | Document and content asset | BP-14, BP-16 |
| BO-18 | Data entity catalogue and ownership record | BP-02, BP-19 |
| BO-19 | Governed programme definition document | BP-01, BP-11 |
| BO-20 | Incident and runbook record | BP-17 |
| BO-21 | Metric, eval and benchmark record | BP-11, BP-12 |

### (h.5) Role `BR-nn` → process `BP-nn` and actor `BA-nn` → role `BR-nn` (assignment)

| Role | Processes |
|---|---|
| BR-01 | BP-01, BP-10 |
| BR-02 | BP-11, BP-10, BP-01 |
| BR-03 | BP-01, BP-04, BP-10 |
| BR-04 | BP-02, BP-03, BP-04, BP-15, BP-19 |
| BR-05 | BP-02 |
| BR-06 | BP-12 |
| BR-07 | BP-05 |
| BR-08 | BP-12 |
| BR-09 | BP-12 |
| BR-10 | BP-17, BP-07 |
| BR-11 | BP-06 |
| BR-12 | BP-09, BP-08 |
| BR-13 | BP-09 |
| BR-14 | BP-03, BP-06 |
| BR-15 | BP-08 |
| BR-16 | BP-03, BP-08 |
| BR-17 | BP-03, BP-08 |
| BR-18 | BP-11 |
| BR-19 | BP-19 |
| BR-20 | BP-13 |
| BR-21 | BP-14 |
| BR-22 | BP-18 |
| BR-23 | BP-07 |
| BR-24 | BP-07 |
| BR-25 | BP-02, BP-15 |
| BR-26 | BP-15, BP-16 |
| BR-27 | BP-16 |
| BR-28 | BP-16 |
| BR-29 | BP-16 |
| BR-30 | BP-16 |
| BR-31 | BP-01, BP-10 |
| BR-32 | BP-01, BP-10 |
| BR-33 | BP-05 |
| BR-34 | BP-03 |
| BR-35 | BP-17 |
| BR-36 | BP-02 |
| BR-37 | BP-01, BP-02 |
| BR-38 | BP-01, BP-10 |

Actor→role assignments are in the model (`ba-nn -[assignment]-> br-nn`, 31 edges).


---

# ===== FILE: GLOSSARY.md =====

# Glossary — terms, canonical ID formats and do-not-confuse pairs

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 · **Status:** vocabulary of this package only; no new decision.

**How to read.** Definitions are taken from the docs in this package (`00-decisions/01–06`, `01-prior/02`, `03-sources/`); where a term is **not defined in this package** the row says so and names where it appears. Source shorthand: `01`–`06` = `00-decisions/01`–`06`, `prior` = `01-prior/02-strategy-motivation-analysis.md`, `report-plan` = `01-prior/01-strategy-motivation-report-plan.md`. Nothing here is a live re-check.

## 1. Canonical ID formats

| Family | Format | Canonical home / form | Range / count |
|---|---|---|---|
| Architecture principles | `AP-NN` (optionally `AP-NN@v5`) | `architecture_artifact_entry.axis_a` in PF-1 v5 + model element `meta.key='ap-nn'` (`ap-01…ap-20`) | 20 (`AP-01…AP-20`); `AP-01…AP-10` system invariants, `AP-11…AP-20` architecture principles; `AP-05`/`AP-07`/`AP-12` uncited by `02 §3b` |
| Data principles | `DP-N` / `DP-NN` (`DP-1…DP-13` as printed) | subordinate domain extension crosswalked to AP-11/13/15/16/17; owner decision R-02 (2026-12-19): folded into v5 now | 13 (`DP-1…DP-13`); owner decision R-02 |
| Capabilities | `C-NN` (row); `c-nn` (element key) | `capability.code` + `model_element.meta.key='c-nn'`; one-to-one by `trace_link` kind `traces` | 22 defined (`C-01…C-22`); 21 active seeded (`C-01…C-10`, `C-12…C-22`); `C-11` DEFERRED (no `c-11` element until M3) |
| Value streams | `VS-NN` (element `vs-nn`) | `value_stream` element in `models.*` — enterprise/domain level related to the Business Model Canvas; the SAFe `value_stream` row is a separate project-level concept (R-05/R-10, owner 2026-12-19) | 3 (`VS-01…VS-03`) |
| Value-stream stages | `ST-NN` (element `meta.key='st-nn'`) | each stage is a `value_stream` element with `meta.key='st-xx'`; **not** an ArchiMate kind | 14 (`ST-01…ST-14`) |
| Courses of action | `COA-NN` (element `coa-nn`) | `course_of_action` element; model-only, no table | 7 (`COA-01…COA-07`) |
| Motivation / Strategy inventory | `SH-NN`, `DR-NN`, `AS-NN`, `GO-NN`, `OUT-xx`, `RQ-NN`, `RES-NN`, `CON-NN` | `model_element.meta.key`; constraints are `requirement` tagged `meta.type='constraint'` | SH-01…08 (8), DR-01…10 (10), AS-01…08 (8), GO-01…12 (12), RQ-01…14 (14), RES-01…14 (14), CON-01…08 (8); `OUT-xx` catalogue to be authored from sources (owner 2026-12-19); four labels documented (`OUT-04`, `OUT-05`, `OUT-07`, `OUT-10`), undefined ids stay GAP |
| Migrations | `NNNN_<name>.sql` | `migrations/` + `crates/store/src/migrate.rs` vector + `scripts/check-migration-ledger.py --check` | proposed `0226` = C-U4, `0227` = C-U1, `0228` = DU4; recheck at pickup (`0217`–`0222` memory lane; main ends `0225`) |
| Delivery units | `P-U#`, `C-U#`, `DU#` (`DU4` only) | `UNITS.md` | 14: P-U1…P-U3, C-U0…C-U9, DU4; `CU#` retired |
| Decision register | `R-NN` | `DECISION-REGISTER.md` (new register ID, **not an owner numbering**) | 17 (`R-01…R-17`) |
| Business actors (Phase B draft) | `BA-NN` | Business-layer `business_actor` element `ba-nn` in `docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (decided 2026-12-19; model offline draft) | 11 (`BA-01…BA-11`) |
| Business roles (Phase B draft) | `BR-NN` | Business-layer `business_role` element `br-nn` (decided 2026-12-19; model offline draft) | 38 (`BR-01…BR-38`) |
| Business services (Phase B draft) | `BS-NN` | Business-layer `business_service` element `bs-nn`; draft `service-catalogue` BS-01…BS-17 + new BS-18…BS-22 | 21 active (`BS-01…BS-10`, `BS-12…BS-22`); `BS-11` deferred with C-11 |
| Business functions (Phase B draft) | `BF-NN` | Business-layer `business_function` element `bf-nn` | 14 (`BF-01…BF-14`) |
| Business processes (Phase B draft) | `BP-NN` | Business-layer `business_process` element `bp-nn` | 19 (`BP-01…BP-19`) |
| Business objects (Phase B draft) | `BO-NN` | Business-layer `business_object` element `bo-nn` | 21 (`BO-01…BO-21`) |
| Phase B business positions | `P-BA-NN` | `BUSINESS-ARCHITECTURE.md` §13; owner-decided 2026-12-19 (`DECISION-REGISTER.md` §2a) | 8 (`P-BA-01…P-BA-08`) |
| Register ID / tenant | tenant slug `nonagentic` | tenant row; programme model target for C-U9/C-U6 | tenants in prior inventory: `nonagentic`, `AHTAPol`, `w2v` |

## 2. Terms

| Term | Expansion / definition (one sentence) | Canonical ID form | Where defined / owned | Do-not-confuse-with |
|---|---|---|---|---|
| **laya** | **Not defined in this package.** Appears only as the second rung of the decision ladder `Rule → laya → generation → human` (`AP-01`, `01 §2a`; legacy `PR-02`) and as a named service in RES-05 (`inference-router, laya, strata`, `prior §3.8`). | — (no ID) | not defined; appears `01 §2a`, `01 §2b` AP-01, `prior §3.5`, `§3.8` | an ArchiMate kind or element; no `laya` element exists in the 30-kind profile |
| **AP-##** | Architecture principle / system invariant entry of PF-1 v5: `AP-01…AP-10` system invariants from `SPEC_V2 §3`, `AP-11…AP-20` architecture principles from PF-1 (`AP-11` merges SPEC P1 + PF-1 P1). | `AP-NN`; `AP-NN@v5`; element key `ap-nn` | `01 §2a` (statement), `§2b` (rationale/enforcement), `§3`; governed `principles_catalog` + snapshot `docs/architecture/principles/catalogue.v5.json` | legacy `P#` (SPEC P1–P11, PF-1 P1–P10); prior `PR-##`; `DP-*`; design fixture `P-01…P-06` |
| **ap-NN** | `model_element.meta.key` of a principle element `ap-01…ap-20` carrying `meta.pf1_entry_uid` and `meta.pf1_version='v5'`. | `ap-01`…`ap-20` (lower case) | `01 §3`; `03 §3.2` | the normative citation `AP-##`; the P0 model's old `p1…p10` |
| **DP-1…DP-13** | Data principles — a subordinate domain extension crosswalked to AP-11/13/15/16/17; owner decision R-02 (2026-12-19): folded into v5 now. | `DP-1…DP-13` (as printed in `01 §4a`) | `01 §3`, `§4a`; `03 §8` D-1 | `AP-##`; legacy data principles P1–P6 (`data-architecture.md`) and P7–P13 (review) |
| **C-##** | Business capability ID of the catalogue: `C-01…C-22` defined, 21 active seeded, `C-11` DEFERRED. | `C-NN`; element key `c-nn` | `02 §3a`, `§3d`; `03 §3.3` | prior `CAP-##` (`CAP-01…CAP-14`; CAP-05=C-05+C-06, CAP-11=C-12+C-13, CAP-12=C-14+C-15); units `C-U#`; dropped `business_capability` table |
| **capability (row)** | Authoritative definition of an active catalogue capability: one row in `capability` (0187) with `code='C-NN'`, `portfolio_id`/`domain_id` NOT NULL, `parent_id` nullable, `meta.catalogue_id='business'`; the same table also serves the agent-capability usage. | `capability.code='C-NN'` | `02 §3d`; `03 §3.3`; `02 §2` | capability element; agent capability; `business_capability` (dropped in 0228) |
| **capability (element)** | ArchiMate Strategy `capability` element in `models.*` (`c-01`…`c-22`, 21 active), the representation of the same fact as the row, bound one-to-one by `trace_link` kind `traces`, never copied. | `meta.key='c-nn'`, kind `capability` | `02 §3d`; `03 §3.1`, `§3.3`; uniqueness `04 §9 SF-6` | capability row; `capability_agent`; `business_capability_map` (rendered view only) |
| **agent capability** | AI-agent capability usage of the same `capability` table: 20 codes in `seed/capability.json` without `catalogue_id`, plus `capability_agent`/readiness (`409 capability_not_ready`). | 20 seed codes (lower-case) | `02 §2`, `§3d`; `03 §2` | business catalogue `C-01…C-22`; the `source_note` "18" is corrected to 20 in C-U1 |
| **capability_domain** | L1 capability domain table holding 7 seeded per-tenant default codes (`strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`, `platform_tools`), tenant-editable labels and extension; migration 0227 replaces the 9 legacy codes. | domain code string; `capability.domain_id` NOT NULL | `02 §3`; `03 §3.3`, `§4.2`; `04 §9 MF-5` | the 5 `SPEC_V2 §0.2` programme delivery areas (project groupings, not domains); the legacy 9 codes; `portfolio_id` |
| **value_stream (SAFe row)** | Flat, portfolio-scoped `value_stream` row (0144) with `programme.value_stream_id` and `value_stream_budget`; kept as a linked concept to the ArchiMate element. | `value_stream` row key; `trace_link` `traces` to `vs-nn` | `02 §2`, `§3d`, `§7` O-5 | ArchiMate `value_stream` element; `strategic_theme`; `VS-##` element id |
| **value_stream (ArchiMate element)** | Strategy-layer `value_stream` element `vs-01…vs-03` with stage elements composed by `composition` and sequenced by `flow`; bound to the SAFe row by `trace_link`. | `meta.key='vs-nn'`, kind `value_stream` | `02 §3d`; `03 §3.1`, `§3.3` | SAFe row; a `stage` kind (none exists); `ST-##` are `value_stream` elements with `meta.key='st-nn'` |
| **ST-##** | Value-stream stage identifier `ST-01…ST-14`; each is a `value_stream` element with `meta.key='st-xx'` (a stage is not an ArchiMate kind; BIZBOK maps Value Stream + Stage to `value_stream`). | `ST-NN`; `meta.key='st-nn'`; kind `value_stream` | `prior §3.10`; `02 §3d`; `03 §3.1` | a `stage` element kind; `VS-##`; the `flow` relationship kind |
| **course_of_action** | Strategy-layer `course_of_action` element: `COA-01…COA-07` (`coa-01…coa-07`), model-only (no table), read through `benefits.trace`/`capabilities.portfolio` via `trace_link` and model relationships. | `COA-NN`; `meta.key='coa-nn'` | `prior §3.11`; `02 §3d`; `03 §3.1`, `§3.3` | prior `COA-N1…COA-N6` plan items; a `campaign` row (activity row, not a COA); a `course_of_action` table (does not exist) |
| **GO/OUT/DR/AS/RQ/SH/RES-##** | Prior inventory IDs for Motivation/Strategy elements (stakeholders, drivers, assessments, goals, outcomes, requirements, resources); constraints `CON-01…CON-08` are `requirement` tagged `meta.type='constraint'`; `OUT-xx` has no catalogue table in this package. | two-digit element key in `model_element.meta.key` | `prior §3.1–§3.8`; `03 §3.1` | ArchiMate kinds; `OUT-xx` is not enumerated (see GAP in `TRACEABILITY.md`) |
| **model** | A `models.*` row holding one ArchiMate graph: `language='archimate'`, `language_version='3.2'`, anchored by **at most one** of `project_id \| programme_id \| portfolio_id`; `models.publish` freezes the graph to a `revision` with `content_hash`. | `model.id`; anchors nullable | `03 §2`, `§3.1`; `04 §9 MF-3` | a per-kind Motivation/Strategy table (none); `architecture_artifact` (deliverable layer); `model_element` |
| **model_element / meta.key** | `model_element` row of one of the 30 profile kinds, carrying `name` (human label) and `meta.key` (canonical model-scoped key such as `c-01`, `ap-01`, `vs-01`, `st-01`, `coa-01`); uniqueness of `meta.key` per model is test/constraint-enforced. | `meta.key` per model | `03 §3.1`, `§3.3`; `02 §3d`; `04 §9 SF-6` | typed rows (capability, value_stream, governed_asset); `architecture_artifact_entry`; the P0 snapshot |
| **trace_link** | Polymorphic edge table `(from_type, from_id, to_type, to_id, kind)` binding typed rows, model elements and operational records; append-only in place (UPDATE revoked; `trace_links.delete` allows delete + recreate), FORCE RLS, unique per `(tenant, from, to, kind)`; only `kind` has a CHECK (`0002_domain.sql:303-315`). | `(tenant_id, from, to, kind)` | `03 §2`; `04 §9 SF-8` | `model_relationship` (ArchiMate edges inside a model); `architecture_artifact_link` (artefact↔artefact only); a foreign key |
| **END_TYPES** | Rust whitelist of `trace_link` end types in `crates/store/src/trace_link.rs`; today 10, widened 10→18 by C-U2 (adds `model_element`, `benefit_profile`, `programme`, `capability`, `value_stream`, `nonfunctional_requirement`, `strategy_set`, `campaign`); code-only, no migration. | list of end-type strings | `02 §5`; `03 §4.4`; `02 §6` C-U2 | `end_table` arms; `architecture_artifact_entry` end (explicitly not added, D-8); `stakeholder_profile` end (does not exist, SF-4) |
| **trace_link kinds** | The `kind` values naming an edge's meaning; those named in the decisions are `traces` (capability row↔element, value_stream row↔element), `realises` (campaign→COA, outcome→benefit_profile, project→capability) and `derives` (strategy_set→goal); the CHECK has 5 values, not all enumerated in this package. | lower-case kind string (`traces`, `realises`, `derives`) | `02 §6` C-U2/C-U4/C-U6; `03 §3.3`, `§3.4` | ArchiMate relationship kinds (`realization`, `serving`, `influence`, `flow`, …) |
| **architecture_artifact** | The ADM deliverable layer table (0054): typed artefact with `phase_code`, `plateau`, entries (`architecture_artifact_entry`) and links (`architecture_artifact_link`); C-U3 validates `meta.model_id/view_id/graph_hash` against a published revision (422 `artifact_model_unpublished\|artifact_model_stale\|artifact_view_mismatch`) and reports `model_binding: unbacked` otherwise. | `architecture_artifact` row + `meta.*` | `03 §2`, `§4.4`; `02 §4A` | `architecture_artifact_entry` (PF-1 entries; not a trace end); `architecture_artifact_link`; `models.*`; `governed_asset` |
| **principles_catalog** | `architecture_artifact.artifact_kind='principles_catalog'` — the governed §8.1 form of the principle catalogue; PF-1 v5 `AP-01…AP-20` lives here (project PLATFORM, `phase_code='preliminary'`, `plateau='psa'`), superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`, entries `{uid, statement, rationale, implications}`. | `artifact_kind='principles_catalog'` | `01 §3`; `03 §3.2` | `governed_asset(kind='principle')` (must not duplicate PF-1); the snapshot JSON; `principles.*` actions |
| **governed_asset** | Generic governed row (`governed_asset`, 0002; kinds include `principle`, `requirement`) with revision history; requirements are typed `condition/constraint/assumption/delta`; binds to an element by existing `model_element.meta.governed_asset_id`; does not hold the PF-1 catalogue of record. | `governed_asset` row | `03 §2`, `§3.1`; `01 §3` | `architecture_artifact`; `trace_link` (no duplicate pair); `stakeholder_profile` |
| **capabilities.portfolio** | NEW read action (C-U1) aggregating by `C-ID`: projects, contracts, benefits, evidence, VS stage over existing tables and trace links; replaces the "17 projects" reporting view. | action name only (no new table) | `02 §4B`, `§5`, `§6` C-U1; `03 §3.4` | **`portfolio_id`** (FK column on `capability`, and 0226 anchor on `model`/`strategy_set`); `portfolio.in_flight` (existing read) |
| **portfolio_id** | Tenant portfolio FK column on `capability` (NOT NULL, 0187) and the scope anchor added by 0226 to `model` and `strategy_set` (tenant-composite FK; at most one of `project_id`/`programme_id`/`portfolio_id` on `model`). | column `portfolio_id` | `02 §2`; `03 §3.3`, `§4.1` | the read action `capabilities.portfolio` |
| **BUILT / SEED / CLAIMED / PROPOSED / UNVERIFIED** | Evidence-status labels: BUILT = migration/action/seed row/test/code exists in the tree; SEED = seed row present; CLAIMED = SPEC/plan/decision text or committed snapshot only; PROPOSED/NEW = proposed by a decision, not built. `prior §2` defines BUILT/CLAIMED/ABSENT (only those three); the five-label list is printed in the `02`/`03` headers. | — | `02` header; `03` header; `prior §2` ("Evidence basis") | decision status "owner sign-off pending"; review verdicts |
| **B1–B12** | Benefit labels referenced in the decisions (`B1` Auditable decisions, `B2` Less bespoke tooling, `B3` Self-development, `B4` Public collaboration, `B5` One model, `B6` Predictable delivery appear in `01 §2b` derivation; `B7`–`B12` appear as consumer notes in `02 §3b` and in GO-01…GO-12 names). **Not defined as a catalogue in this package.** | `B1`…`B12` | appears `01 §2b`; `02 §3a`/`§3b`; `prior §3.4`; `seed/programme-definition.json` is the source outside the package | `BL-01…BL-05` (baselines); the subset "B1–B6 derivation benefits" |
| **BL-01…BL-05** | Merqi M1 benefit baselines, all `unmeasured` as of the prior analysis; parallel track PT-1 is to measure them. **Not individually defined in this package.** | `BL-01`…`BL-05` | appears `prior §3.3` AS-04, `§5` G-06; `02 §3b` (`B8 BL-02`, `B10 BL-04`); `03 §6` PT-1 | `B1–B12`; `G-06` |
| **G-01…G-12** | Gap-analysis IDs from `prior §5`: G-01 no first-class Motivation/Strategy rows; G-02 strategy/marketing rows unlinked; G-03 benefit refs are TEXT; G-04 two conflicting principle catalogues; G-05 value streams/COAs not rows; G-06 baselines mostly unmeasured; G-07 compliance incomplete (100 of 151 live contracts lack a review); G-08 marketing/content value stream incomplete; G-09 capability catalogue drift; G-10 no programme Motivation/Strategy model; G-11 subject identity unmodelled; G-12 coverage record not on origin/main (corrected in `04 §3`: `coverage.json` is a gitignored build product, so G-12 is not a gap). | `G-NN` | `prior §5`; correction `04 §3` | issue-template contract-gap codes `G1…G12` (`06 §2`) |
| **G1…G12** | Issue-template contract-gap classes from `06 §2` (G1 Goal+Plan/audit source … G12 `board.py --contract-body`/`--dor` not run); kept as `G1…G12` here to distinguish them from analysis gaps `G-01…G-12`. | `G1`…`G12` | `06 §2`; legend `UNITS.md` §4 | `G-01…G-12` |
| **MF / SF / NT** | Review finding IDs: must-fix `MF-1…MF-5`, should-fix `SF-1…SF-8`, nice-to-have `NT-1` in `05 §2`; the same IDs are reused in `04 §9` with "APPLIED" status (and one corrected value, SF-1 `.gitignore:45-47`); review IDs, not decisions. | `MF-1`…`MF-5`; `SF-1`…`SF-8`; `NT-1` | `05 §2`; `04 §8`, `§9` | decision rows `R-01…R-17`; audit mismatch items `M-1…M-13` (`04 §2`) |
| **O-##** | Owner decisions in `02 §7` (`O-1…O-12`), including formal sign-offs and the four AP-03/AP-11/AP-09/AP-04 rows `O-9…O-12`; legacy IDs, crosswalked to `R-##`. | `O-1`…`O-12` | `02 §7`; `06 §3`; `DECISION-REGISTER.md` | `D-*`; `R-##`; SPEC decision ids |
| **D-##** | Owner decisions / formal sign-offs in `03 §8` (`D-1…D-12`), legacy IDs crosswalked to `R-##`; not the same family as prior-report drift findings `D-01…D-08` (`01-prior/01`) or SPEC `D1–D87` decision ids (e.g. D30, D79). | `D-1`…`D-12` | `03 §8`; `04 §9`; `DECISION-REGISTER.md` | `D-01…D-08`; SPEC `D#`; `O-##` |
| **P / C / D / R** | Source-doc shorthand used in `04`/`05`/`06`: P = `00-decisions/01`, C = `00-decisions/02`, D = `00-decisions/03`, R = prior report `01-prior/01`; **retired** as identifiers — cite file and § instead. | — | `04` header; `06 §1` | `P#` principle ids; `P-U#` units |
| **P-U# / C-U# / DU#** | Canonical delivery unit IDs: `P-U1…P-U3` (principle decision), `C-U0…C-U9` (capability decision; `C-U9` added by `04 §9 MF-4`), `DU4` (data contract migration). | `P-U#`, `C-U#`, `DU4` | `01 §5`; `02 §6`; `03 §7`; `06 §1`; `04 §9 MF-4`; `UNITS.md` | prior `CU0…CU8` (different meanings, not identity); `C-##`; `DU1/2/3/5/6` (merged) |
| **CU# (retired)** | Prior-report unit aliases `CU0–CU8` (`report-plan §8`; Agent B `CU1–CU7` in `01-prior/03 §5`); retired as canonical names; the mapping to `C-U#` is not identity: C-U2=CU1, C-U3=CU2, C-U4=CU3, C-U5=CU4, C-U6=CU7, C-U7=CU6, C-U0 is half of prior CU0; prior CU8 merged into C-U5; prior CU5 kept as C-U8. | `CU0`…`CU8` (retired) | `report-plan §8`; `01-prior/03 §5`; `06 §1`; `UNITS.md` | `C-U#` |
| **PT-1 / PT-2** | Parallel programme tracks, **not delivery units**: PT-1 = measure benefit baselines `BL-01…BL-05`; PT-2 = close the 100 live contracts without compliance review (and 20 projects without a live contract); governed programme work. | `PT-1`, `PT-2` | `report-plan §8`; `06 §1`; `03 §6` | units; waves |
| **ADM phases** | TOGAF ADM phases: Preliminary, A Architecture Vision, B Business Architecture, C Data Architecture, D Technology Architecture, E Opportunities & Solutions, F Migration Planning, G Implementation Governance, H Architecture Change Management, plus continuous Requirements Management; taught in `03-sources/01–02`, mapped to this package (with GAPS) in `ARCHITECTURE-VISION.md` §8. | phase names; `phase_code` values in `architecture_artifact` | `03-sources/01`/`02` decks; `02 §4B`; `ARCHITECTURE-VISION.md` §8 | `architecture_artifact.phase_code` values; `plateau` |
| **plateau** | A TOGAF transition-architecture timeframe state; in this package it appears only as the `architecture_artifact` field (`plateau='psa'` on the principles artefact) and as `plateau-plan.md` (repo doc, not in this package); there is no `plateau` ArchiMate element kind. | `plateau` field value (e.g. `psa`) | `01 §3`; `03 §3.2`; `02 §4B`; `02 §7` risk row | ArchiMate element kind; `phase_code`; the "plateau" deferred concept in `prior` decision 9 |
| **nonagentic** | The tenant slug for conveyor's own enterprise model (tenant `nonagentic`), alongside tenants `AHTAPol` and `w2v`; C-U9 publishes and C-U6 binds the programme model for tenant `nonagentic`. | tenant slug `nonagentic` | `02 §1`, `§4B`, `§5`; `03 §5`; `prior §3.1` SH-06 | the GitHub org `nonagenticai` (`nonagenticai/conveyor`); product applications merqi.nl/raisemytickets.com (not tenants); `commonpractice` (second strategy subject, not a seeded tenant) |
| **merqi ruling 26** | An external ruling cited for the DEFERRED status of `C-11` Sales and the M3 deferral; **not defined in this package**. | — | appears `02 §2`, `§3a` C-11, `§3b`; `prior §3.9` CAP-10 | owner decision R-11 (O-11/D-11), which adopts excluding `C-11` from the active seed until M3 opens |
| **profile (30 kinds / 11 relationships)** | `conveyor-archimate-3.2-v1` in `crates/domain/src/profile/archimate.rs`: 30 element kinds, 11 relationship kinds (`composition`, `aggregation`, `assignment`, `realization`, `serving`, `access`, `influence`, `triggering`, `flow`, `specialization`, `association`); four structural kinds are SameLayer, seven Any; no 30×11×30 matrix enforced; permissive, profile-scoped legality claim only (not ArchiMate certification). | profile name `conveyor-archimate-3.2-v1` | `04 §6`; `05 §3.10`; `03 §3.1`; `prior §1` | the full ArchiMate 3.2 metamodel; `constraint`/`stage`/`restricts`/`serves` (none exists — the kind is `serving`) |
| **tenant-composite FK** | A foreign key `(tenant_id, x) REFERENCES table (tenant_id, id)` requiring `UNIQUE (tenant_id, id)` on the target, so a foreign-tenant anchor id is refused by the constraint even with RLS bypassed; added by `0226` for `model`, `strategy_set`, `campaign` (`strategy_set_tenant_id_key` already existed in `0200`). | `FOREIGN KEY (tenant_id, x)` + `UNIQUE (tenant_id, id)` | `03 §4.1`; `04 §9 MF-3` | single-column FK `REFERENCES programme(id)` (the rejected form); RLS alone |
| **content_hash / graph_hash** | `content_hash`: identity of a published model `revision` produced by `models.publish`, frozen graph hash; the committed mirror `manifest.json` must equal the published revision `content_hash` (C-U6/DU6). `graph_hash`: the published-graph hash named in an artefact binding `meta.model_id/view_id/graph_hash` validated by `architecture.artifacts_create` (C-U3). | hex hash strings | `03 §2`, `§4.4`; `02 §6` C-U3/C-U6/C-U9; `03 §7` DU6 | render hashes (`render_sha256` for SVG/PNG/PDF, out of scope here); a hand-written hash; `content_hash` equality cannot be re-derived offline (Rust canonical hashing) |
| **skeleton vs issue-contract body** | A decision-doc unit skeleton (story + `@verify` bullets) is a **unit proposal, not an issue body**; an issue-contract body carries the contract sections (Goal · Programme · References · Baseline · User story · Parts and acceptance criteria · Dependencies · Definition of ready · Definition of done, plus Plan/audit source, Current state measured, Out of scope, Deployment prerequisite, Open questions, Evidence at completion), a literal `so that` story, `### P<n>` Gherkin with own-line `@verify=<id>` and routed `Verify:` per scenario, INVEST six rows, a per-`@verify` DoD table, and passes `python3 scripts/ci/board.py --contract-body <body>` / `--dor`. | — | `06 §2`, `§3`; `docs/plans/03-DELIVERY.md`; `.github/ISSUE_TEMPLATE/unit.md` | the 14 unit skeletons in `00-decisions`; a draft PR; a verbal status |
| **meta.* binding fields** | Binding fields that do not use `trace_link`: `capability.meta.principles` (`[{id, entry_uid}]`), `capability.meta.catalogue_id='business'`, `model_element.meta.pf1_entry_uid` + `meta.pf1_version='v5'`, `model_element.meta.governed_asset_id`, `model_element.meta.stakeholder_profile_id`; plus `meta.model_id/view_id/graph_hash` on artefacts and `model_element.meta.key`. | `meta.<field>` | `01 §3`; `02 §3d`, `§4A`; `03 §3.1–§3.3`; `04 §9 SF-4` | `trace_link` ends (there is no `architecture_artifact_entry` end and no `stakeholder_profile` end) |

| **business architecture (Phase B)** | TOGAF Phase B business architecture for conveyor: business model/operating model, actors/roles, capabilities, value streams/stages, business services/functions/processes/objects, contracts/measures. Decided by the owner 2026-12-19 in `BUSINESS-ARCHITECTURE.md` and the Phase B model project; the model stays an offline draft until the follow-up units land. | `BA/BR/BS/BF/BP/BO-NN`; `P-BA-NN` | `BUSINESS-ARCHITECTURE.md`; `docs/architecture/conveyor-strategy/` | the decided `00-decisions/` (unchanged); TOGAF certification; a published `architecture_artifact` |
| **business actor** | An organisation, unit or party that can perform behaviour (tenant, governance body, programme office, owner). External systems (agent platform R-E01, website harness R-E02) are not business actors here. | `BA-NN`; `business_actor` element `ba-nn` | `BUSINESS-ARCHITECTURE.md` §3.1; `capability-model §3.5` | `SH-NN` stakeholder inventory; `R-H01…R-H12` resource rows (typed actor but bundled roles) |
| **business role** | A duty/seat/position holder (e.g. SRO, programme architect, implementer, meeting chair); a role is assigned to a process/function/service and held by an actor. | `BR-NN`; `business_role` element `br-nn` | `BUSINESS-ARCHITECTURE.md` §3.2; `SPEC V2 §4.7` | a `position` row; a job key; a `raci_assignment` letter |
| **business process** | A sequence of activities with a trigger, gates/controls, owner role, supporting capability and outcome; realizes a value-stream stage and/or business service. | `BP-NN`; `business_process` element `bp-nn` | `BUSINESS-ARCHITECTURE.md` §8 | a `business_function` (grouping of behaviour by capability/expertise); an action family |
| **business function** | A grouping of behaviour by capability or expertise (articles §2, §6); realizes a capability and groups processes. | `BF-NN`; `business_function` element `bf-nn` | `BUSINESS-ARCHITECTURE.md` §7 | a capability (the ability, not the behaviour); a department |
| **business service** | Externally visible behaviour offered to a consumer; realized by processes/application services and serving an actor/role. | `BS-NN`; `business_service` element `bs-nn` | `BUSINESS-ARCHITECTURE.md` §6; `service-catalogue §1` | an application service `AS-nn`; a technology service `TS-nn` |
| **business object** | Passive business information read or changed by behaviour (e.g. benefit profile, architecture artifact, card, position, tool call); held in existing record tables. | `BO-NN`; `business_object` element `bo-nn` | `BUSINESS-ARCHITECTURE.md` §9 | a `data_object` Application-layer element; a new table (none created) |
| **BIZBOK → ArchiMate mapping** | Definition-based mapping used here: Organization/Business Unit → `business_actor`; Stakeholder → `stakeholder` (general) or `business_role` (operational); Value Stream/Stage → `value_stream`; Business Process realizes a value-stream stage; Business Function realizes a capability (articles §6). | — | `BUSINESS-ARCHITECTURE.md` §1; `03-sources/03-articles-digest.md` §6 | one-to-one name mapping (mapping is explicitly not one-to-one) |
| **operating model** | Concrete way of delivering the value proposition and running the business: conveyor's one `position` graph (line and change chains), three surfaces, outcome chain and gate set. | — | `BUSINESS-ARCHITECTURE.md` §2; `SPEC V2 §0.1`, `§0.3`, `§4.7` | business model (value creation/sustainment framing); BIZBOK canvas |
| **Business Model Canvas (BMC)** | Strategy/operating-model canvas by planning horizon (deck D1 slide 55); adopted by the owner 2026-12-19 (Table C) as a follow-up. | — | `03-sources/06-framework-application.md` Table C | the business model itself; an artefact already existing in the pack |
| **capability-based planning (TOGAF)** | Architecture capability practice: assessment / roadmapping / plateaus; architecture decides the enterprise capabilities; process = Strategy (BMC/GTM etc.) + strategic architecture → TOGAF ADM A–E → project start request → MSP programme with SAFe projects. | — | owner direction 2026-12-19 (R-06); `DECISION-REGISTER.md` §1a | a capability maturity score alone; project planning |
| **plateau** | A stable state for a period aggregating elements/relationships; currently an `architecture_artifact` field, not a kind — owner decided 2026-12-19 (Table B #7) to extend the profile with the `plateau` kind and transition/Implementation & Migration elements. | — | owner decision 2026-12-19; `03-sources/06-framework-application.md` Table B #7 | a `stage` element; a phase gate |
| **continuous vs non-continuous organisation** | Owner direction 2026-12-19 (R-15): line management (continuous) beside the architecture/portfolio/programme/project change machine (non-continuous); strategic architecture + BMC/operating model/capability analysis as strategic/tactical levels of the continuous organisation — future concern. | — | `DECISION-REGISTER.md` §1a (R-15) | the change chain's positions/programmes/projects |
| **trace meta column** | Owner decided 2026-12-19 (R-17) to add the trace meta column (D-8 reversed); no `architecture_artifact_entry` trace end. | `trace_link` meta | `DECISION-REGISTER.md` §1a (R-17) | an `architecture_artifact_entry` trace end; a new table |
| **strategic-workshop sequence** | Facilitated strategy workshop sequence (deck D1 S52–S56); adopted by the owner 2026-12-19 (Table C) as a follow-up. | — | `03-sources/06-framework-application.md` Table C | a TOGAF ADM phase gate |

## 3. Do-not-confuse pairs

- **capability row** (`capability` table, `C-##`) ≠ **capability element** (ArchiMate Strategy `capability`, `meta.key='c-xx'`) ≠ **agent capability** (`seed/capability.json` 20 codes, same table without `catalogue_id`) ≠ **`business_capability`** (retired duplicate table, dropped by `0228`/DU4).
- **SAFe `value_stream` row** (0144, flat, portfolio-scoped) ≠ **ArchiMate `value_stream` element** (`vs-01…vs-03`); **`ST-##` stage** is a `value_stream` element with `meta.key='st-xx'`, not a `stage` kind (no such kind exists).
- **`capabilities.portfolio`** (NEW read action) ≠ **`portfolio_id`** (FK column / 0226 anchor) ≠ `portfolio.in_flight` (existing read).
- **`O-*` / `D-*`** (legacy owner decision ids) ≠ **`R-01…R-17`** (this register; not an owner numbering) ≠ **SPEC `D1–D87`** decision ids (e.g. D30, D79) ≠ **prior `D-01…D-08`** drift findings (`report-plan`).
- **old `CU#`** (prior-report alias CU0–CU8, different meanings) ≠ **`C-U#`** canonical unit (mapping is not identity; see `UNITS.md`).
- **`G-01…G-12`** (analysis gaps, `prior §5`) ≠ **`G1…G12`** (issue-template contract-gap classes, `06 §2`).
- **legacy `P#`** (SPEC P1–P11 or PF-1 P1–P10, two conflicting series) ≠ **`AP-##`** (PF-1 v5 fresh namespace) ≠ **`DP-1…DP-13`** (data-principle extension) ≠ design fixture `P-01…P-06`.
- **`PR-##` / `CAP-##` / `COA-N1…COA-N6`** (prior-analysis namespaces) ≠ **`AP-##` / `C-##` / `COA-01…COA-07`** (canonical; translate chains via `01 §4a` for `PR-##` and `01-prior/02 §3.9` for `CAP-##` — see `TRACEABILITY.md` GAP-14).
- **`serving`** (the relationship kind) ≠ `serves` (not a kind; fixed in `04 §2 M-9`); **`restricts`** is not a kind (use influence/association); **`constraint`** is a `requirement` tagged `meta.type='constraint'`, not a kind; **`outcome`** is Motivation, not Strategy; **`plateau`** is an `architecture_artifact` field today; the owner decided 2026-12-19 (Table B #7) to extend the profile with the `plateau` kind (follow-up unit).
- **`trace_link`** (polymorphic row↔element/record edges) ≠ **`model_relationship`** (ArchiMate graph edges) ≠ **`architecture_artifact_link`** (artefact↔artefact only).
- **`content_hash`** (published model revision identity, mirrored by C-U6/DU6) ≠ **`graph_hash`** (artefact binding to a published graph, validated by C-U3) ≠ render hash (`render_sha256`, not modelled here).
- **`B1–B12`** (benefit labels) ≠ **`BL-01…BL-05`** (merqi baselines, unmeasured) ; the `B1–B6` derivation benefits in `01 §2b` are a subset of `B1–B12`.
- **`nonagentic`** (tenant slug) ≠ **`nonagenticai`** (GitHub org, `nonagenticai/conveyor`).
- **`P` / `C` / `D` / `R`** (old source-doc shorthand) — retired; cite file + § instead.


---

# ===== FILE: CHANGELOG.md =====

# Change log — enhancement passes and owner decision record, 2026-12-19

**Status:** historical change log. Statements about sign-off pending in the earlier pass sections record
the state at those passes (before sign-off). The owner signed every decision on 2026-12-19 — see the
final section "Owner decision record (2026-12-19)".

Baseline of the enhancement pass: branch `issue/3100-archimate-architecture-docs` at `1dac035a6e` (package commit).
Evidence re-checked against `origin/main` `719bff5352`. **Decision substance was unchanged at that pass;
owner sign-off remained pending then (signed 2026-12-19, see the final section).** Every new recommendation
in the earlier pass is labelled `PROPOSED` or `GAP`; nothing there signs a decision.

## Added

| File | What it adds |
|---|---|
| `ARCHITECTURE-VISION.md` | TOGAF Phase-A-style vision: scope, stakeholders, baseline → target, principles, capabilities, data architecture, ADM coverage and gaps, roadmap, benefits, risks, adoption path (13 sections, 4 diagrams). |
| `DECISION-REGISTER.md` | The 17 canonical owner decisions (`R-01…R-17`; signed by the owner 2026-12-19 — see the Owner decision record below) with recommendations, blocked units, legacy `O-*`/`D-*` crosswalk, sign-off record. |
| `UNITS.md` | The 14 canonical delivery units with aliases, dependencies, waves, migrations, source sections, contract-gap codes; explicit C-U8/C-U9 acceptance sources. |
| `TRACEABILITY.md` | Derived matrices AP↔C, C→domain/VS/GO/OUT/AP/consumer, VS→ST→OUT, COA, element↔row bindings, decision→unit; explicit GAP rows for disconnected families. |
| `GLOSSARY.md` | Canonical ID formats, term definitions, do-not-confuse pairs, undefined-in-package flags. |
| `05-model/` | Draft profile-legal target Motivation/Strategy model (`conveyor-target.archimate.json`: 143 elements, 141 relationships, 4 views), `VIEWPOINTS.md` (6 diagrams), `README.md`, `check_model.py`. Input to C-U9, not published. |
| `03-sources/06-framework-application.md` | Sources → architecture: concepts already applied, 10 highest-value gaps as `PROPOSED` follow-ups, considered-not-adopted list. |
| `build_package.py`, `check_package.py`, `MANIFEST.sha256` | Reproducible generation of `ALL-DOCUMENTS.md`, `INDEX.md` manifest, `FILEPATHS.md`; deterministic checks (hashes, links, anchors, Mermaid fences, ID bounds, self-containment). |

## Corrected (factual, against `origin/main` `719bff5352`; full detail in `00-decisions/04` §10)

- **Line references drifted since `d1e3b86951`:** SPEC §8.1 `:1273`→`:1519`; §8.2 `:1360`/`:1380`/`:1387–1389`→`:1606`/`:1626`/`:1633–1636`; D79 `:2455`→`:2718`; SPEC body P# line list and decisions §15 range; P0 model `p1…p10` `:37-94`, relationships `:147-266`; `claims.json` `:1576`→`:1580`; T9 pointer `:47-50`; glossary terms `1466`→`1471`; P0 models list includes `b_hld` (B/HLD).
- **Readiness record `06`:** reconciled to 14 units (C-U9 added per MF-4), gap counts 149/138, dependencies and waves aligned; migrations corrected to `0226`=C-U4, `0227`=C-U1, `0228`=DU4; decks present in `04-originals/`; 16 source files; `togaf_architecture_phases` test exists (`crates/api/tests/togaf_architecture_phases.rs`); stale line refs removed.
- **Data doc `03`:** corrected the false "0223–0225 renumbered from 0217–0219" sentence; §7 notes which DU entries are merged into canonical units.
- **Capability doc `02`:** corrected the `CU#` legend to an explicit prior→canonical crosswalk; wrong script path in `01` fixed.
- **Headers:** all owner-local Downloads input references in `00-decisions/`, `01-prior/`, `02-inputs/` replaced by package-relative paths.
- **Decks:** 15 divider-slide headings fixed in the first transcript; untranscribed image content summarised for the affected slides (compliance categories, ADM steps, RCDA cycle, architecture levels, artifact chart, radar values); coverage claims corrected.
- **Prior/input docs:** PRIOR INPUT banners; illegal/reversed diagram edges fixed (`serves`→`serving`; outcome→goal; capability→COA); old-ID ambiguity documented, not silently renamed.
- **Review records `04`/`05`/`06`:** REVIEW RECORD banners disposing of historical verdicts; `04 §10` is the change log for the decided docs.
- **Markdown:** bare `|` inside inline code spans on table rows escaped so tables render with the intended columns.

## Open (recorded, not decided)

`OUT-xx` catalogue not enumerated; `OUT-04 → GO-01` vs `GO-04` unresolved; disconnected families
(stakeholders, resources, constraints, several goals/COAs/drivers/assessments/RQs, principles in the new
namespace); no Business-layer elements; C-11 deferred; C-U8 has no story in `02 §6`; RCDA, maturity model,
Skills Framework, compliance categories/waiver cycle, contract chain and Board charter remain
`PROPOSED` follow-ups in `03-sources/06-framework-application.md`; owner sign-off on the 17 decisions.

## Checks

`python3 check_package.py` · `python3 05-model/check_model.py` · corpus scripts re-run after every
content change; results are in the issue #3100 comment for this commit.


## Business architecture pass (2026-12-19, Phase B DRAFT/PROPOSED)

Baseline on the branch: `f52a94c9f9`. **The 17 decided positions are unchanged; owner sign-off
remains pending.** New content is PROPOSED and carries `P-BA-01…P-BA-08`.

- **Added `BUSINESS-ARCHITECTURE.md`** — TOGAF Phase B business architecture: method/scope and
  BIZBOK→ArchiMate mapping; business model/operating model; business actors `BA-01…BA-11`, roles
  `BR-01…BR-38` and RACI accountability matrix (target cells marked, R/C/I gaps explicit);
  capability catalogue crosswalk; value streams/stages plus the **capability × stage matrix**
  (closes the earlier gap from `02 §3b` text); business services `BS-01…BS-22` (21 active,
  `BS-11` deferred; new `BS-18…BS-22` for `C-18…C-22`); functions `BF-01…BF-14`; processes
  `BP-01…BP-19`; objects `BO-01…BO-21`; contracts/measures; architecture-capability Phase B
  deliverables; TOGAF Phase B artefact coverage; `P-BA-01…P-BA-08`; verified model/views.
- **Added `docs/architecture/conveyor-strategy/`** — conveyor ArchiMate tool project:
  `manifest.json`, `models/business_hld.archimate.json` (DRAFT Phase B: 162 elements, 314
  relationships, 5 `archimate_view` objects; profile-legal under `conveyor-archimate-3.2-v1`;
  `C-11`/`BS-11` and `ST-14` excluded from active edges), one binding
  (`business_capability_map`) plus four unbound draft views (`view-business-footprint`,
  `view-functional-decomposition`, `view-actor-role-process`, `view-value-stream-process`;
  the seeded `artifact_type` standard lacks `business_footprint`, `functional_decomposition` and `value_stream_stages` — P-BA-08), `README.md`.
  Checked offline by `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`.
- **Added `05-model/BUSINESS-VIEWPOINTS.md`** (8 Mermaid diagrams) and
  **`05-model/check_business_model.py`** (business family/C-11/endpoint/relationship/source
  checks).
- **Updated** `ARCHITECTURE-VISION.md` §6/§8, `TRACEABILITY.md` (h.1–h.5 and GAP-12/13 notes),
  `GLOSSARY.md` (business ID families/terms), `DECISION-REGISTER.md` §2a (PROPOSED positions
  only), `03-sources/06-framework-application.md` (row 10 and Table A), `05-model/README.md`,
  `INDEX.md`, `UNITS.md` (no new canonical unit), `build_package.py` (reading order + outside path).
- **Verification:** `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY` → 0;
  `bash scripts/ci/tests/architecture_sources.sh` → 0; `05-model/check_business_model.py` → 0;
  `05-model/check_model.py` → 0; `build_package.py` then `check_package.py` → 0.

### Open after this pass

Owner sign-off on the 17 decisions and on `P-BA-01…P-BA-08`; KPI set, Board charter, compliance
categories/waiver cycle, contract chain, RCDA process and Business Model Canvas remain
GAP/PROPOSED; RACI R/C/I seats and most target accountable seats for C-18…C-22 are unassigned;
Live `models.*` publish/render/approval is not performed (draft only); source conflicts carried in
`BUSINESS-ARCHITECTURE.md` §14 (campaign/lead presence, W1, `ops.host_*`, OUT-04 edge).

## Owner decision record (2026-12-19)

Owner decision interview, 2026-12-19; **decision date and adoption date 2026-12-19** for every
decision recorded. No new element, model or publication was added in this pass.

- **`DECISION-REGISTER.md`** — §1 statuses → `signed 2026-12-19`; new §1a records the owner outcome
  for `R-01…R-17` (deviations: R-02 fold `DP-1…DP-13` into v5; R-03 no waiver, refactor reports to
  GitHub issues; R-04 adopt full with a GitHub issue; R-05 SAFe vs ArchiMate value stream distinct;
  R-06 TOGAF capability-based planning operating model; R-12/R-14 no seed import — DB is truth;
  R-15 drop and refactor; R-17 add the trace meta column); §2a `P-BA-01…P-BA-08` → owner-decided
  with outcomes; new §2b framework and carried-gap decisions (Table B #2/#3/#6/#7, Table C,
  GAP-06, GAP-08, disconnected families, source conflicts); §3 sign-off record filled
  (`Owner`, `2026-12-19`, `2026-12-19`).
- **`BUSINESS-ARCHITECTURE.md`** — status banner `DECIDED — owner, 2026-12-19`; §3/§3.3 RACI
  adoption and seat assignment (derive and create new roles and RACI in the conveyor development
  programme); §6–§9 catalogues decided; §10/§11/§12 statuses; §13 rewritten as the owner decisions
  on `P-BA-01…P-BA-08` plus directions and remaining gaps; §14 publication route (separate Phase B
  draft; 3 `artifact_type` rows via DB/migration) and source-conflict direction.
- **`03-sources/06-framework-application.md`** — Table A rows updated; Table B owner dispositions
  (all ten adopted; #6 taxonomy + metadata; #7 extend profile with `plateau`; #1 RCDA; #2
  maturity; #3 Skills Framework; #4/#5 governance/compliance/contract chain; #8/#9 KPI/heat map;
  #10 Business layer); Table C dispositions (BMC, three-horizon, SWOT/Balanced Scorecard,
  Enterprise Continuum, industry templates, strategic-workshop sequence adopted).
- **`ARCHITECTURE-VISION.md`** — status owner-signed; §5 trace meta column (R-17); §8 ADM table
  rows for the decided follow-ups; §12 rewritten as the recorded decisions and adoption path.
- **`TRACEABILITY.md`** — GAP-06 (author OUT catalogue now), GAP-08 (both `OUT-04` goal edges),
  GAP-12/13 and disconnected-family dispositions recorded; (h) heading owner-decided.
- **`GLOSSARY.md`**, **`05-model/README.md`**, **`05-model/BUSINESS-VIEWPOINTS.md`**,
  **`INDEX.md`**, **`UNITS.md`**, **`docs/architecture/conveyor-strategy/README.md`** — statuses
  and terms updated (BMC, capability-based planning, plateau, continuous vs non-continuous
  organisation, trace meta column).

### Open after this pass

Follow-up unit issues approved by the owner (Business-layer extension of C-U9/C-U6 with new roles
and RACI; RCDA; maturity + Skills Framework; taxonomy + metadata standard; plateau profile
extension; Table C artefacts; DB-not-seed refactor and drops; governance integration; OUT
catalogue and graph edges; R-03 refactor issues; R-17 trace meta column; R-02 DP fold; R-04 full
adoption issue). Live `models.*` publish/render/approval is not performed (model stays an offline
draft).


---

# ===== FILE: 00-decisions/01-principles-authoritative.md =====

# Conveyor principle catalogue — authoritative decision and catalogue

**Authority:** architecture authority acting on the owner's delegated decision for the recommendation; formal
Architecture Board / owner sign-off of the catalogue text and adoption date remains the owner's (§6).
**Evidence:** re-verified at `origin/main` = `719bff5352` (2026-12-19); line citations were originally measured at `d1e3b86951` and are to be refreshed at issue pickup (NT-1); no live DB queried. Companion inputs (package-relative):
`02-inputs/01-argument-spec-invariants.md`, `02-inputs/02-argument-pf1-architecture-principles.md`,
`01-prior/01-strategy-motivation-report-plan.md` §3/§7/G-04,
`01-prior/02-strategy-motivation-analysis.md` §3.5.

## 1. Decision

**Synthesize one evolved authoritative catalogue: PF-1 v5 — 20 entries in a fresh `AP-01…AP-20` namespace,
carried by the governed `architecture_artifact(type='principles_catalog')` row (the next version superseding
v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`), with SPEC_V2 §3 becoming a checked projection of it.** The
catalogue keeps two groups inside one namespace: **System invariants (AP-01…AP-10)** from SPEC §3 and
**Architecture principles (AP-11…AP-20)** from PF-1, with SPEC P1 and PF-1 P1 merged into AP-11. Neither old
`P#` series survives as an authority: a new `AP-##` makes "P4" stop being two things, and the alias table (§4)
maps every old citation deterministically by source namespace.

- **Why the evolved PF-1 carrier wins.** SPEC §8.1 (`docs/SPEC_V2.md:1519`) defines the architecture-principles
  catalogue as `architecture_artifact(type='principles_catalog')` with entries `{uid, statement, rationale,
  implications}` approved by the Architecture Board. PF-1 is the only artefact of that shape: Board-approved,
  project-scoped, versioned, with `principle_derivation`/`principle_realization` mandatory for Preliminary
  (`crates/actions/tests/architecture_phase_review.rs:17-21`) and CI (`check-p0-notation.py:27,102-116`).
  An authority should be the governed artefact gates and compliance reviews attach to, not a Markdown table.
- **Why SPEC's content wins on coverage.** PF-1 v4 omits nine framework invariants that are real, built controls:
  decision ladder (SPEC P2), card/action/evidence (P3), dual control (P4), measurement before adoption (P5),
  meta-jobs (P6), self-build under gates (P7), fail-closed config (P8), ledgered/budgeted inference (P9), tenant
  configuration over code (P11), and no-speculative-aggregates (P10). Dropping them would demote enforced safety
  and governance to unstated background. v5 folds every one into AP-01…AP-10; nothing is dropped.
- **Why a fresh namespace, not "keep PF-1 P1–P10 and append P11–P20".** Retaining PF-1's P1–P10 would silently
  reinterpret the larger body of existing SPEC-P# citations — every delivery inception (T6/T12/T17/W1/C1), the
  SPEC body/decisions D30/31/34/40/50/77/85, `programme-architecture.md` body and `capability-model.md`
  INV-SVC-1..8 — where P4 = dual control, P2 = decision ladder, P5 = measurement. A fresh `AP-##` makes the
  migration mechanical and auditable, and leaves one unambiguous ID per obligation.
- **Why not SPEC §3 as source with PF-1 as projection.** That keeps two editable texts and two namespaces; under
  our own AP-11 (one record per fact) the catalogue must be one canonical row set. The approved artefact entries
  (plus a committed hash-bound snapshot) are canonical; SPEC §3, the P0 model, derivation and realization are
  checked mirrors, not independently edited definitions.

**Counter-considerations that lost (kept honest).** (a) *SPEC §3 as authoritative (P1–P11 retained)* lost because
SPEC §3 is not the §8.1 governed form (no Board approval, rationale/implications, derivation, realization) and
PF-1's platform content is concrete and schema/test-backed; its coverage/citation argument is honoured by
folding all 11 SPEC invariants into v5 and giving every old P# an explicit mapping. (b) *PF-1 v4 unchanged* lost
because it omits the operating invariants above, its numbering would corrupt SPEC citations, and its evidence
has defects: the realization successor cites `scripts/build-programme-seed.py`, a generator **retired by design**
(`crates/store/src/seed_programme.rs:5-7`, `publish-data.sh:413` — re-point evidence, do not restore); the P0
model/manifest still cite stale row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0`; and benefit derivation has only 7
edges for 10 principles (P2/P3/P6 none). (c) *PF-1 as v4 + P11–P20* lost on citation corruption; (d) *SPEC source + PF-1 projection*
lost on two-text drift. All are resolved by one governed v5 in a fresh namespace.

## 2. The authoritative catalogue (AP-01…AP-20)

**Merge/keep decisions on overlaps.** SPEC P1 + PF-1 P1 are **merged** (AP-11): same "one source of truth"
obligation at enterprise and in-store scope; one entry with both enforcement clauses (ownership matrix + registry
test). **Kept separate:** PF-1 P2 (AP-12, every write through the action envelope — API boundary) vs SPEC P3
(AP-02, work lifecycle card/action/evidence) because only the word "action" overlaps and merging conflates all
writes with work transitions; SPEC P4 (AP-03, independent approval/dual control) vs PF-1 P4 (AP-14, public bit +
renderer safety — PF-1 P4's rationale cites dual control, the statement is publication); SPEC P8 (AP-07,
fail-closed config before first call) vs PF-1 P7 (AP-17, gates that must refuse and be proven to refuse);
SPEC P10 (AP-09, no speculative tables) vs PF-1 P6 (AP-16, computed programme truth); SPEC P1/PF-1 P1 (AP-11)
vs PF-1 P10 (AP-20, estate absorption boundary).

### 2a. Catalogue matrix — ID, group, statement, origin

| ID | Group | Short name | Statement | Origin crosswalk |
|---|---|---|---|---|
| AP-01 | System invariant | Decision ladder | Rule → laya → generation → human: an LLM never selects, routes, classifies or approves. | SPEC P2 |
| AP-02 | System invariant | Card, action and evidence | No work without a card; no transition without an action; no completion without evidence. | SPEC P3 |
| AP-03 | System invariant | Independent approval (dual control) | The executor never approves its own work; dual control applies to every gate, with D77's sole-holder exception recorded on the decision. | SPEC P4 (generalises PF-1 P4 rationale) |
| AP-04 | System invariant | Measurement before adoption | A change to a procedure, prompt, job or code path needs a frozen instrument, a version pin and a noise band before adoption. | SPEC P5 |
| AP-05 | System invariant | Meta-jobs are ordinary jobs | PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives; no role is hard-coded. | SPEC P6 |
| AP-06 | System invariant | Builds itself under its own gates | Development projects change conveyor and dependency repos through the same lane, PR, CI, review, merge and deploy gates. | SPEC P7 |
| AP-07 | System invariant | Fail closed on missing configuration | An unresolved binding, pack, prompt source or tool refuses before the first model call or action, naming what is missing. | SPEC P8 |
| AP-08 | System invariant | Model calls ledgered and budgeted | Every inference call writes an `inference_call` row and is bounded by a per-run and per-tenant budget. | SPEC P9 |
| AP-09 | System invariant | No speculative aggregates | A table or aggregate exists only when a named procedure uses it and a metric reads it; zero-use is retired. | SPEC P10 |
| AP-10 | System invariant | Tenant configuration over code | Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values. | SPEC P11 |
| AP-11 | Architecture principle | One record per fact; one model, store, registry | No concept is stored in two systems; the programme is rows in one Postgres database through one action registry, one table and one set of actions per concept. | SPEC P1 + PF-1 P1 (merged) |
| AP-12 | Architecture principle | Every mutation is an action | Every write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL. | PF-1 P2 |
| AP-13 | Architecture principle | Structural tenant isolation | Every tenant-owned table enables and forces row-level security; every query runs under the tenant scope, and a cross-tenant id resolves to 404. | PF-1 P3 |
| AP-14 | Architecture principle | Publication is a decision | A row is public only when an admin's publish decision makes it public; author writes never publish and author markup is never executable. | PF-1 P4 |
| AP-15 | Architecture principle | Versioned, attributable, reversible outputs | Every text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward. | PF-1 P5 |
| AP-16 | Architecture principle | Programme truth is computed | Project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts, never hand-written. | PF-1 P6 |
| AP-17 | Architecture principle | Gates refuse | A quality gate is a refusal with an actionable reason, exercised by a test that proves the refusal; a gate that never refused in a full cycle is broken. | PF-1 P7 |
| AP-18 | Architecture principle | Typed dependencies, explicit gates | A project dependency is typed and the programme gate enforces its blocking kind; a tranche review is a programme decision on evidence. | PF-1 P8 |
| AP-19 | Architecture principle | Secrets never leave their boundary | A secret is write-only: no action returns its value, and no secret, token or private host enters the public repository or a published output. | PF-1 P9 |
| AP-20 | Architecture principle | One deployable service per concept | A service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired. | PF-1 P10 |

### 2b. Rationale, implications, derivation, enforcement/realization

| ID | Rationale (why) | Implications (models / code / gates / org) | Derivation (evidence) | Enforcement / realization (existing path or NEW) |
|---|---|---|---|---|
| AP-01 | Safety and auditability come from deterministic rule and cheapest-correct laya before generation; a model cannot be accountable or bounded as a decider. | Every path declares rule → laya → generation → human; generation results have no route to a state transition; model choice/routing is deterministic config; outputs are drafts behind a gate. | B1 Auditable decisions (GO-01, D30); **NEW edge** in `principle_derivation` | Decision ladder §7; no path from a generation result to a state transition; D30. Existing. Catalogue citation check NEW. |
| AP-02 | Work is accountable only with an owner, a state machine and a proof; handoffs without rows cannot be audited or resumed. | Card is the only work unit; `card_type.definition` declares acceptance; every transition is a typed action; completion refuses without evidence; runs/approvals are rows. | B1 Auditable decisions + B6 Predictable delivery (GO-01/GO-03); **NEW** | Domain layer; `card_type.definition` acceptance; `run`/`approval` rows. Existing. |
| AP-03 | A gate the author can approve cannot refuse; approver independence is what makes a gate evidence of a decision. | Approver ≠ assignee/executor; `decided_by_kind`; dual control on gates; sole active-human tenant may record `self_approval=allowed` on a governance gate via `sole_holder_waiver`; destructive floor untouched. | B1 Auditable decisions (GO-01); **NEW** (PF-1 P4 rationale shares this) | Dual control; `decided_by_kind`; `crates/actions/tests/approval_policies.rs` (`allowed_self_approval_cannot_be_stored`); D77; `architecture_phase_review.rs`. Existing. |
| AP-04 | Trust comes from instruments, not confidence; an unmeasured change is a preference and a moving baseline makes improvement unfalsifiable. | Eval/benchmark version pin, held-out case, noise band and sign-off for each config subject (procedure, prompt, job, role, code); baselines recorded before transitions; adoption is dated. | B1 + GO-06 CMMI-5 (B11), D85/D86; **NEW** (baselines mostly unmeasured, G-06) | Eval/benchmark version pin; sign-offs; noise band; C1/GO-06. Instruments existing; standing measurement instrument gap (parallel track). |
| AP-05 | Meta-jobs are not privileged; special-casing creates hidden paths outside gates and a second workflow engine. | Every role is a `job_key`; meta-work uses the same catalogue/card/run/approval/evidence; new meta-role is a job definition, not a code path. | B5 One model + B2 Less bespoke tooling (GO-02/GO-07); **NEW** | No hard-coded role logic; every role a `job_key`; seed job catalogue; T3–T7. Existing. |
| AP-06 | A privileged self-development bypass makes the process theatre and lets the system alter its own gates undetected. | D34 guardrails; development projects use standard lanes/gates; they cannot weaken their own gates; merge/deploy gates apply. | B3 Self-development (GO-05); **NEW edge** (B3 absent today) | D34 guardrails; merge/deploy gates; T6 closed; conveyor hooks/CI. Existing. |
| AP-07 | Proceeding on missing config produces an unattributable outcome and silently bypasses policy; failing closed turns misconfiguration into an auditable refusal. | `409 *_not_ready` with `blocking[]` before first model call/action; no defaulting or guessing bindings; required config resolved and checked at the boundary. | B1 Auditable decisions (GO-01); **NEW** | `409 *_not_ready` with `blocking[]`. Existing. |
| AP-08 | An unledgered call is unbounded cost and untraceable output; ledger and budget are the floor for cost control and reproducibility. | `inference_call` per call; per-run/per-tenant budgets; refusal on exhaustion (verify `budget_exceeded` at HEAD — T12 doc 2026-11-21 records it absent); cost derived, not stored. | B1 Auditable decisions + B6 Predictable delivery (GO-01/GO-06); **NEW** | `inference_call`; per-run/per-tenant budgets; §7.5. Existing; verify budget refusal at HEAD. |
| AP-09 | Speculative storage is drift and cost without a reader; a table nobody reads becomes an unvalidated shadow truth. | Design review for new tables; D40; usage measured after one programme cycle; `tools.usage` zero-use report; retire or justify zero-use. | B2 Less bespoke tooling + B6 Predictable delivery (GO-07/GO-12); **NEW** | Design review; D40; `crates/actions/src/toolkits/usage.rs` zero-use report. Existing. |
| AP-10 | Policy differs per tenant and changes without a deploy; a hard-coded threshold cannot be evidenced, versioned or gated. | `*_policy`/`*_config` rows with platform defaults; policy change is itself a gate; hard-coded policy value is a review finding; tenant override versioned. | B1 Auditable decisions (GO-01, D50); **NEW** | `*_policy`/`*_config` rows; policy-change gate; `approval_policies.rs`; review finding. Existing. |
| AP-11 | A second store is a second truth that diverges silently; one registry makes permission, audit and replay uniform; pinned references join systems. | Systems join by pinned reference; new capability = table + actions here, not a new service; no private file/cache as truth; ownership matrix §10.1; registry exact set asserted. | B5 One model (existing edge B5→PF-1 P1); secondary B1 | Ownership matrix §10.1; contract test per seam; `crates/actions/src/lib.rs`; `migrations/*.sql`; registry tests. Existing. |
| AP-12 | RFC 9457 errors, `If-Match`/`_version`, revision history and audit hang off the action envelope; direct SQL escapes all of them. | New write = action with schema, scope and test; read-only probe = `BEGIN READ ONLY`; committed action dump matches registry; no direct SQL from handlers/UI/scripts. | B1 Auditable decisions + B5 One model (GO-01/GO-02); **NEW** | `crates/actions/src/invoke.rs`; `committed_action_dump_matches_the_registry`. Existing. |
| AP-13 | A filtered query is one forgotten predicate from a leak; the transaction-local tenant GUC through `begin_scoped` is the only scope path. | RLS ENABLE+FORCE + `tenant_isolation` policy in the table's own migration; foreign-tenant id → 404 not write; session GUC through pooler forbidden; `tenancy_allowlist` for deliberate globals with reason. | B1 + DR-08 multi-tenant boundary (GO-11); **NEW** (data principle DP-2 supports) | `crates/store/src/scope.rs`; RLS in every migration; `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write`; `scripts/check-data-architecture.py --check`. Existing. |
| AP-14 | Publication is an approval; self-publication bypasses dual control, and executable markup lets content cross into code. | `documents.publish` is the only action moving the public bit; renderer neutralises raw HTML; public surfaces filter on public bit and tenant; preview uses the same renderer. | B1 Auditable decisions (existing edge B1→PF-1 P4) | `crates/actions/src/documents/revisions.rs`; `crates/render/src/markdown.rs`. Existing. |
| AP-15 | An output a reviewer cannot trace to author, version and evidence is not auditable; deletion without history destroys the record. | Work-product aggregates reuse the document model or carry same provenance; deletion is a tombstone; history append-only; restore copies a version forward. | B1 Auditable decisions (existing edge B1→PF-1 P5) | `migrations/0042_document_workflow.sql`; `crates/store/src/document.rs`. Existing. |
| AP-16 | Hand-written status rots first; computed truth with `--check` keeps seed, coverage and published checklist in agreement. | New programme fact gets a generator and `--check`; a document may explain truth but not be its only home; the checklist derives from the standard. | B6 Predictable delivery (GO-12); **NEW** (PF-1 P6 had no edge) | `scripts/build-coverage.py --check`; `crates/store/src/seed_programme.rs`; `scripts/audit-programme-conformance.py`; `scripts/check-output-standard.py`. Existing; `scripts/build-programme-seed.py` retired by design (not restored). |
| AP-17 | A gate that cannot refuse is decoration; publish and dependency gates exist because a publish without evidence happened. | Gate names what is missing and the next step; refusal has a test proving it at the caller boundary; refusal counts tracked per cycle. | B1 Auditable decisions (existing edge B1→PF-1 P7) | `crates/actions/tests/authoring_standard.rs`; `crates/actions/src/programme.rs` (`409 blocked_by`). Existing; refusal-rate instrument NEW. |
| AP-18 | Untyped coupling hides the order the programme needs and lets a blocked dependency be silently ignored. | Inception names dependencies and contract; dependency kind enforced by the gate; deviation is a decision record; tranche review decides on evidence. | B6 Predictable delivery (existing edge B6→PF-1 P8) | `migrations/0044_plan_spine.sql`; `crates/actions/tests/plan_spine.rs`. Existing. |
| AP-19 | The repository and design pack are public, so a leak is permanent; the secret aggregate stores only sealed form. | Credentials referenced, never printed; secret write-only; public output/snapshot scanned before publication; no private host in public docs. | B4 Public collaboration (existing edge B4→PF-1 P9) | `crates/actions/src/documents/secrets.rs`; `scripts/ci/no-private-refs.sh`. Existing. |
| AP-20 | ADR 0005 fixes the absorption sequence; the public repo cannot depend on a private host, and two deployments of one concept drift. | New integration adds an action + client here; retired-service data migrated, not forked; one service = one database = one user; no second deployment of a concept. | B2 Less bespoke tooling (existing edge B2→PF-1 P10) | `docs/decisions/0005-absorption-sequence-and-repo-scope.md`; `crates/actions/src/ops/`. Existing. |

## 3. Where the catalogue lives and how it is governed

- **Canonical source of record:** the approved `architecture_artifact(artifact_kind='principles_catalog')` row
  (PF-1 v5, project PLATFORM `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase `preliminary`, plateau `psa`), its 20
  entries `axis_a: AP-01…AP-20`, `axis_b: short name`, `value: {statement, rationale, implications, evidence,
  category, origin}`; plus the re-authored published page (successor of `01a2757c-9199-7578-9358-31365340f499`).
  A committed hash-bound snapshot (NEW `docs/architecture/principles/catalogue.v5.json`, carrying artefact id,
  version, entry uids and body hashes) is the mirror CI reads. **No hand-maintained second copy.**
- **Projections (checked, not authoritative):** `docs/SPEC_V2.md` §3 is a rendered projection of the 20 entries
  (IDs, short names, enforcement); `docs/architecture/p0/models/preliminary_psa.archimate.json` carries 20
  `principle` elements `ap-01…ap-20`; `principle_derivation.json`/`principle_realization.json` are the binding
  views. A NEW CI check refuses any divergence (snapshot ↔ SPEC §3 ↔ model ↔ derivation ↔ realization).
- **Versioning / re-issue:** approved rows are immutable. Change is only a new version: `architecture.artifacts_create`
  → Board `architecture.artifacts_approve` (approver ≠ requester) → `architecture.artifacts_retire` (or
  `artifacts_supersede`) of v4 with `replaced_by_id`, link derivation to the requirements catalogue, and a
  committed reissue receipt + measurement under `docs/evidence/architecture-links/` asserted by a receipt test
  (the #2340 pattern). Never edit v4 in place; keep the v4 receipt and test as history.
- **Who approves:** the Architecture Board approves the artefact under SPEC §8.1; the owner signs the decision
  record (next D#) and adoption date. Sessions prepare evidence and recommendation only; they never write
  `approved_by`/`owner` rows.
- **Citation syntax:** normative references are `AP-##` (optionally `AP-##@v5`), always resolving to exactly one
  entry uid. Models: element `key` = `ap-01…ap-20`, documentation names `PF-1 v5 AP-##` + entry uid, and the
  element carries `meta.pf1_entry_uid` + `meta.pf1_version='v5'`. Requirements/capabilities/contracts cite
  `AP-##` + entry uid in `capability.meta.principles` (`[{id, entry_uid}]`) and/or element `meta.pf1_entry_uid`,
  with the graph expressed by model edges `principle -[influence]-> goal|outcome` and
  `requirement -[realization]-> principle`. `trace_link` ends at `architecture_artifact` today (`END_TYPES` has
  10 types, no `architecture_artifact_entry`) and has **no `meta` column** (`0002_domain.sql:303-315`);
  **D-8: no `architecture_artifact_entry` trace end and no trace meta column** — do not claim entry-level
  trace_link. `model_element` is added as a trace end in C-U2/CU1 for capability↔element binding. Bare legacy
  `P#` is a lint failure.
- **Conformity checking:** (1) `scripts/ci/check-p0-notation.py` — `PRINCIPLE_KEYS` becomes
  `[f"ap-{i:02d}" for i in range(1, 21)]`; every key drawn in the derivation view and realized in the
  realization view; (2) NEW `scripts/ci/check-principles.py` in `early-gate.sh`/`design-pack.sh` — snapshot ↔
  SPEC §3 ↔ model ↔ views equality; every `AP-##` citation resolves; no bare legacy `P#`; every realization
  evidence path exists at HEAD; every entry has non-empty statement/rationale/implications/derivation.
  **Lint rule (SF-7, exact):** scan set = every tracked text file under `docs/**` (`.md`, `.json` model/
  artefact/manifest files, `.mmd`, `.js`), `.claude/skills/**`, `crates/**` (`.rs` comments/strings),
  `scripts/**`, `seed/**`, plus `docs/SPEC_V2.md`; binary assets (`.png`, `.woff2`, `.tgz`) and gitignored
  build outputs are skipped by extension/`.gitignore`. A `P<n>` token is a **citation** when it matches
  `(?:SPEC|§|PF-1|data|principle|Principle)[^.\n]{0,24}\bP-?\d{1,2}\b` or `\bP-\d{2}\b` (design-fixture form);
  every matching citation must be an `AP-##` or appear in the §4a crosswalk alias table — otherwise the check
  exits non-zero naming `file:line` and the matched text. **Allowlist (non-principle `P#`):** `seed/output-standard.json`
  (`"severity": "P1"…` priority labels), `seed/catalogue.json` (`"label": "P0"…"P3"` labels),
  immutable approved artefact bodies and historical evidence/receipts (`docs/evidence/**`), historical
  design-pack snapshots (`docs/design/data/issues.json`, `docs/architecture/content/**`,
  `docs/architecture/gemba-walk/**`), and the §4a alias table itself; these paths are excluded by name and
  the allowlist is asserted to shrink as old artefacts are superseded (no new allowlist entry without an
  owner note). `docs/design/v2.js` P-01…P-06 is migrated by P-U2, not allowlisted. Ambiguous bare `P<n>`
  not resolvable by source namespace is refused with `file:line` (never silently passed). (3)
  `architecture.phases_advance`/`artifacts_create`/`artifacts_approve` refuse a `principles_catalog` whose keys,
  count or snapshot hash mismatch (Preliminary mandatory set already refused by `architecture_phase_review.rs`);
  (4) Phase-G `architecture_compliance_review` records one level per project against AP entries; deviation only
  by `architecture_waiver` naming owner, reason, cost/risk and review date; (5) `principles.list` returned no
  rows (claims.json:781, 2026-12-18), so `governed_asset(kind='principle')` holds no duplicate — assert a guard/test
  that refuses a duplicate of a PF-1 entry (or generated mirror bound by `meta.pf1_entry_uid` + hash).
- **Motivation layer / capability connection:** principle elements in `models.*`/P0 with pinned edges
  `driver|assessment -[influence]-> goal`, `outcome -[realization]-> goal`, `principle -[influence]-> goal|outcome`,
  `requirement -[realization]-> principle`; derivation entries link benefits B1–B6 (all 20 in v5, not 7/10);
  realization entries link core elements (`application_component|system_software|artifact|business_service`)
  `-[realization]-> principle`. The forthcoming capability catalogue cites `AP-##` per capability in
  `capability.meta.principles` (`[{id, entry_uid}]`) plus element `meta.pf1_entry_uid`, and binds one capability
  row to its model element by `trace_link` (`traces`); per D-8 there is no entry end and no link meta column.
  Data principles become **DP-1…DP-13** (subordinate domain extension, crosswalked to AP-11/13/15/16/17, no bare
  `P#`).

## 4. Migration / change list and crosswalk

### 4a. Old → new crosswalk (alias table)

| Legacy source | Old ID | New ID | Note |
|---|---|---|---|
| SPEC_V2 §3 | P1→AP-11 · P2→AP-01 · P3→AP-02 · P4→AP-03 · P5→AP-04 · P6→AP-05 · P7→AP-06 · P8→AP-07 · P9→AP-08 · P10→AP-09 · P11→AP-10 | | SPEC P1 merged into AP-11 with PF-1 P1 |
| PF-1 v4 | P1→AP-11 (merged) · P2→AP-12 · P3→AP-13 · P4→AP-14 · P5→AP-15 · P6→AP-16 · P7→AP-17 · P8→AP-18 · P9→AP-19 · P10→AP-20 | | PF-1 P1/P4 rationale re-homed to AP-11/AP-03 |
| Data architecture (Phase C + review §3.1) | DP-1…DP-6, DP-7…DP-13 | retain `DP-1…DP-13` | subordinate domain extension; cite parent AP; retire bare P# |
| Design fixture `docs/design/v2.js` | P-01…P-06 | replace with AP fixture or neutral ids | non-normative study fixture; P-01→AP-11, P-02→AP-17/02, P-03→AP-10, P-04→retire (reuse→AP-20), P-05→AP-03, P-06→AP-04 |

### 4b. Committed repo changes (exact files, nature)

- `docs/SPEC_V2.md` — §3 L250-264: replace P1–P11 table with checked projection of AP-01…AP-20 + alias note;
  re-key in-body `P#` at L109, 527, 702, 728, 814, 1049, 1104, 1111, 1721, 2244, 2288, 2521, 2591 (plus L1063,
  2625, 2637, 2642, 2706, 2745, 2885) and decisions §15 L2648–2748 (D30 L2668, D31 L2669, D34 L2672, D40 L2678,
  D50 L2688, D77 L2716, D79 L2718, D85 L2725) to AP-##; add decision row (next D#) recording the synthesis.
- `docs/plans/architecture/programme-architecture.md` — §2 L36-54: delete false "PF-1 = SPEC P1–P11 adopted
  unchanged"; state single PF-1 v5 catalogue AP-01…AP-20; re-key body L126,133,141,143,153,219,239,282
  (P3→AP-02, P2→AP-01, P5→AP-04, P6→AP-05, P1→AP-11, P10→AP-09) and L177 data-principle pointer to DP-*.
- `docs/architecture/p0/models/preliminary_psa.archimate.json` — re-key `p1…p10` → `ap-11…ap-20`; add
  `ap-01…ap-10` elements; add influence edges (all 20 → goal/outcome) and realization edges (all 20); fix title/
  description/row id `01a2024a-…` → v5; update view objects. `docs/architecture/p0/manifest.json` — fix source
  row id; list 20 keys. `docs/architecture/p0/artefacts/principle_derivation.json` + `principle_realization.json`
  — purpose/scope to 20 entries, B1–B6, v5 id; `solution_concept` unchanged.
- `scripts/ci/check-p0-notation.py` — L27 `PRINCIPLE_KEYS` → `ap-01…ap-20`; assert all 20 derived+realized;
  `scripts/ci/tests/check-p0-notation.sh` — update verify scenario fixture if keys named.
- **NEW** `scripts/ci/check-principles.py` + wiring in `scripts/ci/early-gate.sh` and `scripts/ci/design-pack.sh`
  — snapshot↔SPEC↔model↔views equality, citation resolution, legacy-P# ban (scan set `docs/**`, `docs/SPEC_V2.md`,
  `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`; allowlist `seed/output-standard.json` severity
  labels, `seed/catalogue.json` labels, immutable approved artefact bodies/historical evidence; refuses
  ambiguous `P<n>` with `file:line`; see §3), evidence-path existence.
- **NEW** `docs/architecture/principles/catalogue.v5.json` — canonical committed snapshot (artefact id/version,
  entry uids, body hashes, crosswalk).
- `docs/evidence/architecture-links/` — NEW `principles-v5-reissue.md` + `.measure.json` (20 entries AP-01…AP-20,
  v5 supersedes `01a26a20-…`, document page, verifier verdict, snapshot hash); `scripts/ci/tests/architecture_reissue_evidence.sh`
  — keep v4 assertions and add v5 receipt assertions (do not rewrite v4 history).
- `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md` (derivation) and `…01a2024b-6fec-…md`
  (realization) — re-author in place/successor: add missing benefit edges (AP-01,02,03,04,05,06,07,08,09,10,12,13,16)
  and one realization row per AP; re-point the retired `scripts/build-programme-seed.py` evidence to
  `crates/store/src/seed_programme.rs`, `scripts/build-coverage.py --check` and
  `scripts/audit-programme-conformance.py` (retired by design — do not repair or restore); update row references
  to v5.
- `docs/plans/T9-architecture-capability.md` L48 (PF-1 status pointer) and
  `docs/plans/P0-programme-definition.md` §3 item 14 L91-96 (20-entry catalogue wording).
- `docs/plans/inception/{T6,T12,T17,W1,C1}/02-architecture-design.md` — re-key P# per crosswalk (T6 L30,33,36,47,59,77,81;
  T17 L57,68,74,75,84; W1 L131-133,140,145-146; C1 L112-119; T12 L24,42,54).
- `docs/plans/architecture/capability-model.md` L311-321 — INV-SVC-1..8 source refs → AP IDs.
- `docs/design/architecture/data-architecture.md` §2 L42-64 → DP-1…DP-6 with AP parents;
  `docs/plans/architecture/data-architecture-review.md` §3.1 L146-154 → DP-7…DP-13.
- `docs/design/v2.js` L5984-5990 — replace divergent P-01…P-06 fixture with AP-based/neutral fixture.
- `crates/actions/src/toolkits/usage.rs:2` comment P10→AP-09; `docs/decisions/0006-tool-absorption-grouping.md:35`
  P10→AP-09/AP-20; `crates/actions/tests/approval_policies.rs:6` (P4 is at `:6`, under the §5.4 rule; lines 10-11 are `mod support`/use) P4→AP-03;
  `docs/evidence/t9-live/README.md` ART.14 pointer; `docs/evidence/record-w3/facts/requirements-catalog.facts.json`
  L1147-1255 (regenerate, do not hand-edit if a generated facts file).
- `crates/actions/tests/architecture_phase_review.rs` — fixture "PF-1" reference → v5; add a test that
  `phases_advance` refuses a mismatched catalogue snapshot/keys.
- `scripts/check-data-architecture.py` / data check — assert DP refs resolve to AP parents; no bare P#.
- **Do not touch** `seed/output-standard.json` / `seed/catalogue.json` occurrences of "P1" (severity/label, not
  principle citations) — the namespace lint must be context-scoped, not a blind text replace.

### 4c. Live DB / governance changes (not committed; sanctioned actions only)

1. `architecture.artifacts_create` — v5 principles_catalog, project PLATFORM, 20 entries axis_a AP-01…AP-20
   (statement/rationale/implications/evidence/category/origin), document re-authored through the documents
   workflow (the principles page successor; `documents.publish` only mover of the public bit).
2. `architecture.artifacts_approve` — Board approval through the gate (approver ≠ requester; if `403 human_only_gate`,
   use the `conveyor-gate-approval` sanctioned path); record decision row.
3. `architecture.artifacts_retire` (or `artifacts_supersede`) — v4 `01a26a20-…` with `replaced_by_id` v5;
   `architecture_artifact_link` derivation: requirement catalogue `01a227ab-…` re-pointed to v5.
4. Re-author the principles output page (new document version/successor; do not edit the approved body) and
   publish; record new document id in the receipt; re-run `verify-claims` for the page/actions; keep a fresh
   verifier's receipt for the re-issue (as #2340).
5. Optional/only if required by Board: `architecture.board_decide` recording the principle-set adoption.

## 5. Candidate delivery units (BDD-ready skeletons; one issue = one branch = one PR)

**Dependency order:** P-U1 → P-U2 → P-U3. ID `AP-##` in this file is the contract; P-U1 lands the catalogue and
snapshot, P-U2 migrates citations/models/checks, P-U3 refreshes derivation/realization and hardens gates.
**Unit prefixes:** `P-U#` = this principle decision; `C-U#` = capability catalogue decision (prior `CU#` aliases
are crosswalked in `00-decisions/02-capability-catalogue-decision.md` §6 — not identity aliases); `DU#` = data
architecture evolution. Emit each as a full issue
body via `issue-create` (INVEST DoR, `@verify` per scenario, per-scenario DoD); IDs below are proposed, unique.

**P-U1 — Publish the evolved principle catalogue v5 and its checked SPEC projection**
*As the owner/Architecture Board, I want one approved architecture-principles catalogue (PF-1 v5, AP-01…AP-20) with
statement/rationale/implications/derivation for every entry and SPEC §3 as a checked projection, so models,
requirements, capabilities and contracts cite one unambiguous vocabulary.*
- `@verify=principles-v5-1` Given the committed `catalogue.v5.json` snapshot, when the projection check runs, then
  every AP-01…AP-20 id/name/statement/enforcement matches SPEC §3 and the snapshot names artefact id, version and 20 entry uids.
- `@verify=principles-v5-2` Given the v5 re-issue receipt, when the receipt test runs, then v5 is approved and
  project-scoped with entries AP-01…AP-20 superseding `01a26a20-…`, while the v4 receipt assertions still pass.
- `@verify=principles-v5-3` Given any entry, when read from the snapshot, then it has non-empty statement,
  rationale, implications, category, origin, derivation link and realization evidence path existing at HEAD.
- `@verify=principles-v5-4` Given the catalogue decision, when decision §15 is read, then one recorded decision
  names AP-01…AP-20, the v5 artefact and the old→new crosswalk.

**P-U2 — Namespace and ID migration with citation lint**
*As a solution architect, I want every model, requirement, capability, contract and document re-keyed from the two
old P-series to AP-## with a CI lint that refuses ambiguous citations, so "P4" means one thing everywhere.*
- `@verify=principles-ns-1` Given all tracked docs/models/comments in the declared scan set (`docs/**` incl.
  `docs/SPEC_V2.md`, `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`), when `check-principles.py` runs,
  then no bare legacy `P#`/`P-0#` principle citation remains outside the crosswalk alias table and the named
  non-principle allowlist (`seed/output-standard.json` severity labels, `seed/catalogue.json` labels,
  immutable approved artefact bodies/historical evidence); every `AP-##` resolves to one entry; and an ambiguous
  `P<n>` citation is refused with a `file:line` message.
- `@verify=principles-ns-2` Given `preliminary_psa.archimate.json`, when `check-p0-notation.py` runs, then
  `PRINCIPLE_KEYS` is `ap-01…ap-20` and all 20 are drawn in the derivation view and realized in the realization view (exit 0).
- `@verify=principles-ns-3` Given an old ID cited with its source namespace (`SPEC P#` or `PF-1 P#`), when the
  crosswalk is consulted, then it maps to exactly one AP-## (SPEC P1 and PF-1 P1 both → AP-11).
- `@verify=principles-ns-4` Given the P0 manifest and model documentation, when checked, then no stale row id
  `01a2024a-…` remains and the v5 reference is current.

**P-U3 — Derivation/realization refresh and CI/phase-gate enforcement**
*As a programme architect, I want every AP entry derived from a benefit/goal and realized by an existing code path
at HEAD, and Preliminary to refuse a conflicting catalogue, so the catalogue is compliance-checkable evidence.*
- `@verify=principles-der-1` Given the 20 AP entries, when derivation/realization checks run, then every entry has
  ≥1 benefit/goal derivation edge (B1–B6) and ≥1 realization path that exists at HEAD; retired
  `scripts/build-programme-seed.py` references are re-pointed to `crates/store/src/seed_programme.rs`,
  `scripts/build-coverage.py --check` and `scripts/audit-programme-conformance.py` (never restored).
- `@verify=principles-der-2` Given a Preliminary phase advance with a principles_catalog whose keys/count/hash
  mismatch the snapshot (or missing derivation/realization), when `architecture.phases_advance` runs, then it
  refuses naming the defect.
- `@verify=principles-der-3` Given an architecture compliance review/contract citing AP-##, when reviewed, then
  each cited ID resolves and one compliance level (or waiver with owner + review date) is recorded.
- `@verify=principles-der-4` Given the re-authored principles page and successors, when the live receipt is read,
  then the page document id/hash and the successor links name v5 and the reissue measurement is recorded.

## 6. Risks/guardrails and what remains the owner's call

- **Namespace collisions / blind replace:** bare `P#` appears as a non-principle label in seed output-standard and
  catalogue fixtures; the lint scans the declared set (`docs/**`, `docs/SPEC_V2.md`, `.claude/skills/**`,
  `crates/**`, `scripts/**`, `seed/**`) with the named allowlist (`seed/output-standard.json` severity labels,
  `seed/catalogue.json` labels, immutable approved artefact bodies/historical evidence, the crosswalk table),
  refuses ambiguous `P<n>` with `file:line`, and migrates by source namespace, never a global find/replace.
  Also retire `P-01…P-06` fixture and namespace data principles as DP-*.
- **Breaking citations in decisions/contracts:** SPEC body, D30/31/34/40/50/77/85, five inceptions, HLD model,
  INV-SVC, requirements facts, comments. Mechanical alias + review; **approved artefact bodies and contracts are
  immutable** — re-key only in new versions/annotations, never edit approved history; record "re-keyed from old P#".
- **Governance theatre:** an approved row with no consequence. Guardrail: snapshot↔SPEC↔model↔views↔evidence-path
  CI check, phase-advance refusal, every entry carrying derivation and realization.
- **Standards cosplay:** claim only the profile-scoped governed `principles_catalog` per §8.1; no full TOGAF/ArchiMate
  certification claim (§8.6 wording stands).
- **Re-issue integrity of the approved artefact:** v4 is immutable; v5 is a new version + fresh verifier + receipt/
  measure + supersession via sanctioned action; re-author the page through `documents.publish`; keep v4 evidence and test.
- **Retroactive traceability:** old designs were authored against SPEC/PF-1 meanings; do not claim they were authored
  against AP; the crosswalk is the record. Facts snapshots regenerate from source, not hand-edited.
- **PF-1 evidence defects to re-point, not hide:** stale row id `01a2024a-…`; 7/10 derivation edges; derivation
  scope B1 vs B1–B6; realization evidence citing retired `scripts/build-programme-seed.py` (retired by design —
  re-point to `seed_programme.rs`, `build-coverage.py --check`, `audit-programme-conformance.py`; do not
  restore). Per D-8 there is no `architecture_artifact_entry` end or trace meta column (do not claim one); the
  `model_element` trace end is added in C-U2/CU1.
- **Owner/Board formal sign-off still required (substance already decided under delegated authority):** formal
  Board/owner sign-off of the AP-01…AP-20 text/IDs, the decision row and **adoption date**; whether DP-1…DP-13
  are folded into v5 now or kept as a crosswalked domain extension; and any waiver for live compliance reviews
  that still cite old P#s. Cross-doc principle-compliance owner decisions (same rows as C O-9…O-12 / D D-9…D-12):
  (a) **AP-03 + AP-12 seed bootstrap** — the seed import is a **direct store write** (not through the action
  envelope) that writes the tenant-owned business catalogue, so it needs both the AP-03 publish-gate bootstrap
  and the AP-12 action-envelope bootstrap recorded together in owner decision C O-9/D-9. The importer is
  changed: `CapabilityImport` gains `domain`/`owner_role` (portfolio defaults from the seed row),
  `import_capability_tx` becomes **create-only per `(tenant_id, code)` (`ON CONFLICT DO NOTHING`)** instead of
  its current update-on-diff upsert (`crates/store/src/capability.rs:740-808`, which hard-codes default portfolio
  and domain `"operations"`), and domain/portfolio come from the seed row. The active seed is the **21
  capabilities C-01…C-10, C-12…C-22** (C-11 DEFERRED, excluded; the catalogue defines 22). Recommended: seed as
  `draft` and publish through `capabilities.publish` (human gate `capabilities.rs:382-426`), with a recorded
  owner bootstrap exception for both AP-03 and AP-12 only where no second approver exists and tied to the
  `seed/capability-catalogue.json` hash;
  (b) **AP-11 disclosed dual representations** — capability row↔element and SAFe `value_stream` row↔element
  bound one-to-one by `trace_link`, and `capability.meta.principles` redundancy vs influence edges; recommended:
  ratify O-5 with the row authoritative and `meta.principles` the canonical capability citation, influence edges
  the canonical graph expression; (c) **AP-09 C-11 zero-use** — C-11 is DEFERRED and **not seeded active**
  (active seed = 21 capabilities, C-01…C-10, C-12…C-22); the ID/definition stay in the catalogue table as
  DEFERRED and are excluded from active rows/planning reads until M3 opens (owner decision O-11; owner may
  override); (d) **AP-04 instruments** — new deterministic procedures `benefits.trace`, `capabilities.portfolio` and
  the seed import; recommended: frozen fixture set + version pin as the instrument, statistical noise band N/A
  for deterministic reads/seeds (or defer adoption until an instrument exists).

## 7. Verification log (line citations originally measured at `origin/main` `d1e3b86951`; re-verified at `719bff5352` 2026-12-19 where noted, read-only)

1. `docs/SPEC_V2.md:250-264` carries §3 "Principles — hard invariants" P1–P11 (verbs/mechanisms); `:1519` §8.1
   requires `architecture_artifact(type='principles_catalog')` entries `{uid, statement, rationale, implications}`
   approved by the Architecture Board.
2. `docs/plans/architecture/programme-architecture.md:4` is `status: draft`; `:38-54` claims PF-1 = SPEC P1–P11
   "adopted here unchanged" while the table and body (`:126,133,141,143,153,219,239,282`) use SPEC meanings — the drift.
3. `docs/architecture/p0/models/preliminary_psa.archimate.json:37-94` has `p1…p10` with PF-1 titles (P1 one model,
   P4 publication is a decision, …), relationships `d4–d13` influence (`:147-206`) and `r1–r10` realization (`:207-266`); description and
   `docs/architecture/p0/manifest.json` cite stale row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0`.
4. `scripts/ci/check-p0-notation.py:27` `PRINCIPLE_KEYS = [f"p{i}" for i in range(1, 11)]`; `:102-116` require
   every key drawn in derivation and realized in realization; wired via `scripts/ci/tests/check-p0-notation.sh` at
   `scripts/ci/design-pack.sh:84`.
5. `docs/evidence/architecture-links/2026-12-12-reissue.md`/`.measure.json`: v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`
   approved, project-scoped PLATFORM, 10 entries P1–P10, supersedes v3 `01a2618d-…`; page `01a2757c-9199-7578-9358-31365340f499`
   PROVEN (`claims.json:1580` at `origin/main`; `:1576` at `d1e3b86951`); `scripts/ci/tests/architecture_reissue_evidence.sh` asserts the receipt.
6. `docs/evidence/t9-live/pf1-20261210T200252Z.json:337-474` has per-entry statement/rationale/implications/evidence;
   `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md` has only 7 benefit edges
   (B5→P1; B1→P4/P5/P7; B4→P9; B6→P8; B2→P10; P2/P3/P6 none); realization successor lists `scripts/build-programme-seed.py`,
   which is **retired by design** (`crates/store/src/seed_programme.rs:5-7`, `publish-data.sh:413`) — re-point the evidence, do not restore; `crates/actions/tests/architecture_phase_review.rs:17-21` makes
   `principles_catalog` + derivation + realization mandatory for Preliminary; `crates/actions/src/architecture.rs`
   has `artifacts_create/approve/supersede/retire/link`, `phases_advance`, `board_decide`.
7. `crates/actions/tests/approval_policies.rs:6` cites P4 under the §5.4 rule (confirmed at `719bff5352`: line 6 is `` `self_approval` is the requester's exclusion under §5.4/P4``; lines 10-11 are `mod support;`/`use`); it tests `allowed_self_approval_cannot_be_stored`;
   `crates/actions/src/toolkits/usage.rs:2` cites SPEC §3 P10; `crates/store/src/trace_link.rs` `END_TYPES` has 10
   types (no `model_element`/`architecture_artifact_entry`); `docs/design/v2.js:5984-5990` has divergent P-01…P-06;
   `docs/design/architecture/data-architecture.md:42-64` has separate data principles P1–P6 (review `:146-154` P7–P13);
   no principle rows in `seed/`; `principles.list` returned no rows (`claims.json:781`, 2026-12-18).
8. `docs/plans/inception/{T6,T17,W1,C1,T12}` and `docs/plans/architecture/capability-model.md:311-321` cite SPEC-P#
   meanings; `docs/plans/T9-architecture-capability.md:47-50` (phrase at `:50`) records PF-1 "proposed for P0 acceptance";
   `docs/plans/P0-programme-definition.md:91-96` §3 item 14 requires the principles catalogue with statement/rationale/implications.

---

## Enhancement addendum (2026-12-19, post-review)

**Status: NEW — added after the sign-off review; not part of the decided text above.** Method notes grounded in the TOGAF ADM source decks (`03-sources/01-deck-togaf-adm-non-agentic.md`, `03-sources/02-deck-adm-applied-architecture-capability.md`). Every new item is labelled **PROPOSED** or **GAP** and is not decided; the decisions are AP-01…AP-20 and §1–§6 only.

### A. AP-01…AP-20 → TOGAF Preliminary / Phase G compliance and waiver cycle

- **Source grounding.** The Preliminary Phase list includes Architecture Board, Architecture compliance, Architecture contracts, Architecture governance, Architecture maturity analysis and development planning, and Architecture Skills Framework (`03-sources/01` slide 2; same list in `03-sources/02` slide 2). The governance framework supports architecture compliance and is the foundation of Implementation Governance in ADM Phase G (`03-sources/01` slide 18; Phase G = Implementation Governance, slide 7). The deck's compliance review uses **six categories** — Irrelevant, Consistent, Compliant, Conformant, Fully conformant, Non-conformant (`03-sources/01` slide 13) — and says to define "a formal review process, waiver approval and ongoing waiver management" (slide 13). The waiver cycle is a Plan–Do–Check–Act governance process: deviation decisions reject the change, mitigate the deviation, or accept it for a defined period through a waiver; waivers have an approval and reassessment process; asset owners accept the risks of deviations; a review calendar is maintained (example: six risk reviews a year) (`03-sources/01` slide 51; same in `03-sources/02` slide 51). The deck does not include detailed principle definitions (`03-sources/01` slide 39); AP-01…AP-20 come from SPEC §3 + PF-1 as decided in §1–§2.
- **What the decision already fixes.** Phase-G `architecture_compliance_review` records one level per project against AP entries, and a deviation goes only through `architecture_waiver` naming owner, reason, cost/risk and review date (§3 bullet 4); AP-01…AP-20 are the principles catalogue; Preliminary refuses a missing/conflicting catalogue (`architecture_phase_review.rs:17-21`).
- **GAP:** the compliance-review "one level" has no fixed vocabulary mapped to the six TOGAF categories (slide 13); no approval/reassessment cycle, review calendar or asset-owner risk-acceptance record is specified for `architecture_waiver` (slide 51).
- **PROPOSED (not decided):** adopt the six categories (slide 13) as the enumerated `architecture_compliance_review` level vocabulary against AP-01…AP-20; map `architecture_waiver` to the slide-51 lifecycle (reject / mitigate / time-boxed waiver with approval, asset-owner acceptance and scheduled reassessment); add a Preliminary governance dossier covering the compliance procedure, waiver management and the architecture contract chain (`03-sources/01` slides 2, 15–16).
- **PROPOSED (not decided):** define a small KPI set for governance — indicator, measurement frequency, method and target — covering principle compliance and waiver controls (`03-sources/01` slide 49).

### B. PF-1 v5 derivation/realization obligation (method note)

- **Decided obligation (not new):** every AP-01…AP-20 entry must carry at least one derivation edge (`principle -[influence]-> goal|outcome`; benefits B1–B6) and at least one realization path (`application_component|system_software|artifact|business_service -[realization]-> principle`) existing at HEAD (§2b; §3 "Motivation layer / capability connection"; P-U3 `@verify=principles-der-1`). For the two P0 views the rules admit only driver/assessment/principle `-[influence]-> goal|outcome` and outcome `-[realization]-> goal` in the derivation view, and core `-[realization]-> principle` in the realization view (`check-p0-notation.py:89-116`); Preliminary requires `principles_catalog` + `principle_derivation` + `principle_realization` (`architecture_phase_review.rs:17-21`).
- **GAP (as at 2026-12-19):** the committed P0 model still carries `p1…p10` with 7 derivation edges for 10 principles (`preliminary_psa.archimate.json:37-94,147-266`; §7 items 3 and 6), so the 20-entry v5 model, its 20-element views, `PRINCIPLE_KEYS = ap-01…ap-20` and the 20-entry receipts are not yet authored. Do not claim the obligation is met until `check-p0-notation.py` and `check-principles.py` pass on all 20 entries (P-U1/P-U2/P-U3).
- **PROPOSED (not decided):** extend the offline checker (extend `model-artefacts.py --check` / `check-p0-notation.py`; no Rust compile) to assert for every AP-01…AP-20: an entry exists, ≥1 derivation edge, ≥1 realization edge, and every realization evidence path exists at HEAD — reporting "profile/ID/reference legality verified offline; rendering, hashing, DB and phase-gate behaviour not verified".


---

# ===== FILE: 00-decisions/02-capability-catalogue-decision.md =====

# Conveyor capability catalogue — authoritative decision

**Authority:** architecture authority acting on the owner's delegated decision for the recommendation; formal Board/owner sign-off of the catalogue, domain structure and adoption stays the owner's (§7). **Evidence:** re-verified at `origin/main` = `719bff5352` (2026-12-19); line citations were originally measured at `d1e3b86951` and are to be refreshed at issue pickup (NT-1); no live DB queried. **Inputs (package-relative):** `00-decisions/01-principles-authoritative.md` (PF-1 v5, AP-01…AP-20), `01-prior/01-strategy-motivation-report-plan.md`, `01-prior/02-strategy-motivation-analysis.md`, `01-prior/03-app-capability-analysis.md`. **Labels:** BUILT / SEED / CLAIMED / PROPOSED / UNVERIFIED.

## 1. Decision summary

Adopt **one evolved authoritative business capability catalogue — 22 capabilities `C-01…C-22` defined in 7 L1 capability domains, of which 21 are active seeded (`C-01…C-10`, `C-12…C-22`) and `C-11` is DEFERRED (not seeded active until M3 opens)** — materialised as tenant-scoped rows in the existing `capability` aggregate (0187), imported per tenant from NEW `seed/capability-catalogue.json` by `store::seed::seed_catalogue` through a **changed, create-only importer** (`ON CONFLICT DO NOTHING` per `(tenant_id, code)`; `CapabilityImport` extended with `domain`/`owner_role`, portfolio default from the seed row; not a migration; **direct store write, not through the action envelope**, so the AP-03 + AP-12 bootstrap owner decision is O-9), and bound one-to-one to `models.*` ArchiMate `capability` elements by `trace_link`. The 7 L1 domains are **seeded per-tenant platform defaults** that tenants may relabel and extend (not a frozen code set; owner decision O-2). The static draft `capability-model.md` (C-01…C-17, five §0.2 project-grouping domains) becomes a **checked projection**; the 5 §0.2 items stay programme delivery areas, not capability domains. Keep C-03…C-17 and their definitions; re-scope C-01 (drop benefit rows) and C-02 (drop compliance/waivers, add model-backed ADM); add five architecture-practice capabilities: **C-18 Strategy and motivation modelling, C-19 Architecture governance and compliance, C-20 Capability-based planning, C-21 Benefits realisation management, C-22 Data architecture and ownership**. The 17 capability-envelope projects remain delivery work packages; the capability catalogue becomes the planning and reporting unit.

- **Keep:** the C-01…C-17 anchor IDs; **15 kept IDs C-03…C-17, definitions unchanged except C-09** (which adds the operations clause: operate incidents/runbooks/postmortems; delivery links restored: C-07 includes C2 and C-12 includes BLOG-PROGRAMME); `capability` aggregate (0020+0187+0188+0189), `capability_agent`/readiness; `architecture.*`, `models.*`, `benefits.*`, `programmes.*`/`tranches.*`, `projects.*`, `cards.*`; the SAFe `value_stream` row as a linked concept.
- **Change:** C-01 and C-02 re-scoped; 7 L1 default domain codes replace the 9-code `capability_domain` vocabulary (seeded per-tenant defaults, tenant-editable labels and extension) and the 5 §0.2 items become programme delivery areas; SPEC §8.2/D79 "two capabilities, two tables" → "one definition (`capability`), two usages".
- **Add:** C-18…C-22; 3 `value_stream` elements + 14 stage elements; 7 `course_of_action` elements (model-only, no table); **21 active capability model elements bound to rows** (C-11 deferred, excluded until M3; 22 defined in the catalogue); 7 seeded default domain codes; `strategy-architect` skill.
- **Retire:** `capability-model.md` as authority (projection only); `business_capabilities.*` remnants; the "17 projects = capabilities" view; any second capability/value-stream/COA table (none created).
- **Facilitation split:** authoring/validating Motivation+Strategy = **C-18**; ADM design + artefact repository + models = **C-02**; Board/compliance/waivers = **C-19**; capability catalogue/value streams/COA = **C-20**; benefits = **C-21**; data architecture = **C-22**; contracts; delivery/change = **C-03, C-04, C-09** (+ contracts C-02/C-19).

## 2. As-is capability catalogue (verified at `origin/main`)

| Element | What exists | State |
|---|---|---|
| C-01…C-17 catalogue | `docs/plans/architecture/capability-model.md` §2 L69–85 (17 one-line definitions, owner seat, "delivered by", maturity target); §3 resources R-A/R-T/R-D/R-H/R-E; §4 matrix; §5 17 business services / 44 application services; `service-catalogue.md` | **CLAIMED** — `status: draft`, "a model document, not a `models.*` row" (L17); no DB row |
| 5 capability domains | `docs/SPEC_V2.md` §0.2 L67–78; `programme-architecture.md` §4 L83–98: Organisational management, Software delivery, Marketing and sales, Content/web/media, Measurement and improvement | **CLAIMED** — groupings of projects, not capabilities |
| 17 capability-envelope projects | `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md` §2–§18: M1–M7, M5A–M5C, M5T, M5V, W1, C1, C2, A1, BLOG-PROGRAMME, ASSET; `seed/programme.json` 75 project rows (T0–T20 spine included) | **SEED** rows (BUILT); T9/T19F closed, T20/T3/T5 active, M2/M6 paused, M7 draft, M3 active though deferred (merqi ruling 26) |
| `capability` aggregate | `migrations/0020_capability.sql`, `0187_capability_merge.sql`, `0188_capability_domain_patterns.sql`, `0189_capability_autonomy.sql`; `capabilities.create\|update\|retire\|design\|publish\|list\|get\|bind_knowledge`, `capability_agents.*`, `capability_domains.list\|update`; `crates/store/src/capability.rs`, `capability_domain.rs` | **BUILT** — `business_capability` merged into `capability` (ids preserved; `portfolio_id` and `domain_id` NOT NULL; `parent_id` nullable); `business_capabilities.*` retired (`capability_merged.rs` asserts absent) |
| `capability` seed rows | `seed/capability.json`: **20** agent/role capability codes (analysis, architecture, development, kanban_coach, kata, operations, project_management, workflow_engineering, …); `source_note` says "18" | **SEED** (20 rows) — tenant agent-capability vocabulary, not the C-01…C-17 business catalogue |
| `capability_domain` rows | `0188` seeds 9 per tenant lazily: content, website, marketing, sales_crm, fulfilment, conversation, research, money, operations (`capability_domain.rs` `DOMAIN_CODES`) | **BUILT** — a third vocabulary, matching neither §0.2 nor C-01…C-17; C-U1 replaces the default set with 7 seeded per-tenant default codes (tenant-editable labels and extension) |
| `capability_agent` + readiness | 0020; `process_runs.start` refuses `409 capability_not_ready`; `capabilities.get` `blocking[]`; `capability_agents.usage` | **BUILT** — the "AI capability" usage of the same aggregate |
| SAFe `value_stream` rows | `migrations/0144_safe_levels.sql:16`; `value_streams.create\|get\|list\|update`; `programme.value_stream_id`; `value_stream_budget`; `epic.value_stream_id` | **BUILT** — flat, portfolio-scoped, no stages; collides with ArchiMate `value_stream` |
| `strategic_theme` rows | `migrations/0147_safe_portfolio_governance.sql:14`; `strategic_themes.*` | **BUILT** — portfolio tag, no links to goals/capabilities |
| `course_of_action` | only `model_element.kind='course_of_action'` (`crates/domain/src/profile/archimate.rs`); no table, no action, 0 rows | **ABSENT as rows** — 7 live COAs (COA-01…07) exist only in the strategy analysis |
| Value streams/stages | VS-01…VS-03 + ST-01…ST-14 only in `archimate-analysis-strategy-motivation.md` §3.10 | **CLAIMED** — no row, no model, no stages |
| Motivation/Strategy models | `models.*` (`0009_s08_models.sql`), profile 30 kinds/11 relationships, `models.validate\|publish\|render\|traceability\|impact`; `docs/architecture/p0/models/*.archimate.json` = P0 Preliminary/A/E models (`preliminary_psa`, `a_psa`, `e_hld`) plus `b_hld` (B/HLD, 16 capability elements; 6 P0 capabilities in `business_capability_map.json`, plus goal-audit and principles) | **BUILT mechanism / CLAIMED content** — no programme Motivation+Strategy model |
| Architecture repository | `migrations/0054_architecture.sql`; 44 `architecture.*` actions; `architecture_phase_review.rs:17-21` (Preliminary requires `principles_catalog`, `principle_derivation`, `principle_realization`) | **BUILT** |
| `benefit_link` refs | `0044_plan_spine.sql:314–340`: `capability_ref`, `operational_outcome`, `strategic_objective` are TEXT; `benefit_profile.capabilities` JSONB | **BUILT (text, not relational)** |
| Trace bridge | `trace_link.rs` `END_TYPES` = 10 types, no `model_element`; `models.traceability` counts `model_element` links that cannot be written | **BUILT read / ABSENT write** |
| P0 capability map | `docs/architecture/p0/artefacts/business_capability_map.json` + `b_hld.archimate.json`: 6 P0-scoped capabilities (programme definition, architecture governance, benefits management, tranche governance, reuse analysis, stakeholder engagement) | **CLAIMED snapshot** — not the enterprise catalogue |

**Gap to the two target purposes.** (a) *ArchiMate strategy/motivation/core architecture design:* no C-ID names strategy/motivation modelling, architecture governance, capability-based planning, benefits realisation or data ownership; C-02 bundles design + governance; the programme has no Motivation+Strategy model (G-10); `trace_link` cannot reach a model element; two principle catalogues (now resolved by PF-1 v5). (b) *TOGAF capability-based development:* no planning/reporting procedure reads the capability catalogue (only run readiness reads `capability` — AP-09 fail); the 17 projects are the de-facto planning unit; value streams/stages and courses of action are not rows; C-01/C-02/C-07 conflate portfolio, benefits, architecture and improvement.

## 3. The decided capability catalogue

**Levels.** L0 = the conveyor enterprise capability envelope (context, not a row). **L1 = 7 capability domains** (`capability_domain`, tenant-scoped) seeded as **per-tenant platform defaults** — `strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`, `platform_tools` — which tenants may relabel and extend with their own codes (no CHECK freezes the code set; the trigger ensures defaults only; owner decision O-2/O-3). **L2 = 22 capabilities** C-01…C-22 defined in the catalogue, of which **21 are active seeded rows** (`C-01…C-10`, `C-12…C-22`; **C-11 is DEFERRED and not seeded active until M3 opens** — its ID/definition stay in the catalogue as DEFERRED, excluded from the 21 active rows and planning reads; owner decision O-11), each one authoritative row in `capability` (`code='C-01'…'C-22'`, `label`, `description`, `portfolio_id`, `domain_id`, `status`, `meta`), with its Strategy-layer `capability` element in `models.*` (key `c-01`…`c-10`, `c-12`…`c-22`) bound one-to-one by `trace_link` — never copied. One-to-one is enforced by test/constraint semantics: **exactly one active `traces` trace_link per capability row↔element, and unique `model_element.meta.key` per model** (C-U6/DU6 checks). `parent_id` is reserved for future L3 decomposition and is **not used now** (AP-09: no speculative structure). A `business_capability_map` artefact is a rendered view, not a store.

**L1 → L2 map.** `strategy_architecture`: C-18, C-02, C-19, C-20. `programme_benefits`: C-01, C-21. `organisation_governance`: C-05, C-06. `delivery_operations`: C-03, C-04, C-09. `market_content`: C-10…C-15. `measurement_data`: C-07, C-16, C-22. `platform_tools`: C-08, C-17. (The 21 active seeded rows are all of the above except C-11, which is DEFERRED and not seeded active; the catalogue still defines 22.)

### 3a. Identity, definition, owner, maturity, delivery

| ID | Capability — the ability to … | Owner role | As-is → to-be (maturity 0–5) | Built by (projects / units) |
|---|---|---|---|---|
| **C-01** | **Portfolio and programme management** — hold the portfolio, programme, tranche, WBS and baseline rows that set what is in flight and how it is reviewed | SRO, BCM, programme manager | BUILT (`programmes.*`, `tranches.*`, `wbs.*`, `baselines.*`) → 4 managed | T1, T10, T11 |
| **C-02** | **Enterprise architecture design (ADM)** — run the tailored TOGAF ADM (Preliminary, A–H) over the profile-legal `models.*` graph and `architecture_artifact` repository, producing model-backed artefacts, plateaus and architecture contracts | programme architect; Board chair | BUILT (`architecture.*`, `models.*`) → 4 managed | T9, T19F, T20; CU2, CU7 |
| **C-03** | **Project delivery** — charter, plan, baseline, gate and close a project of any project type | project manager; PM job | BUILT (`projects.*`, `pm.*`) → 4 | T3, T6, T10 |
| **C-04** | **Work-package completion** — carry a §5.8 work package (story, Gherkin, INVEST, DoD) through card, run, approval and evidence | bound job; implementer seat | BUILT (`cards.*`, `runs.*`, `proofs.*`) → 5 measured | T0, T1, T18 |
| **C-05** | **Decision forums** — convene a typed meeting resolving agenda items into approvals with quorum, rule and minutes; Board sittings | meeting chair; `governance_body` | BUILT (`meetings.*`, `board_*`) → 4 | T19, T19F |
| **C-06** | **Accountability assignment (RACI)** — name one accountable and ≥1 responsible seat per subject with authority solver and delegation | accountable seat (RACI `A`); position holder | BUILT (`positions.*`, `authority.*`, `raci.*`) → 4 | T20 |
| **C-07** | **Measurement and improvement** — baseline process performance, analyse measured deviation, version a configuration change and record the adoption decision (CMMI-5 loop) | quality manager; kata owner | instruments BUILT; loop CLAIMED (C1 active; baselines unmeasured) → 5 | T5, T11, S17–S21, C1, C2 |
| **C-08** | **Tool governance** — own the tool estate (toolkit versions, bindings, credential profiles, effect classes, `tool_call` ledger) through one broker | toolkit owner per service | BUILT (`tools.*`, `tool_calls.*`) → 4 | T13, T14, T15 |
| **C-09** | **Software delivery** — run a development project lane → PR → CI → review → merge → deploy → live verify with rollback; operate incidents/runbooks/postmortems | development job; release gate | BUILT (`dev.*`, `ops.*`) → 4 | T6, T13, T16, T7 |
| **C-10** | **Marketing** — turn a tenant brief into pull-based campaign and content work whose leads are typed cards | M4 accountable seat | PARTIAL (`campaign.create`, `lead.*`, `strategy.*`) → 3 | M4, M6, BLOG-PROGRAMME; CU3 |
| **C-11** | **Sales** — turn a qualified lead into a governed typed sales card and run the sales procedure | M3 accountable seat | **DEFERRED** (merqi ruling 26; `sales.advance\|approve` exist) — defined in the catalogue, **not seeded active** and excluded from the 21 active rows/planning reads until M3 opens (O-11) → 3 | M3, M6 |
| **C-12** | **Content production** — produce text, documents, stills, audio and website content and the asset/editing studio | M5A/M5T/M5V/ASSET seat | PARTIAL (`produce.*`, `media.*`) → 4 | M5A, M5T, M5V, ASSET, BLOG-PROGRAMME |
| **C-13** | **Content analysis** — analyse content for QC, performance and research as evidence for a gate | M5B seat | BUILT (`analyse.*`) → 4 | M5B |
| **C-14** | **Website review and redesign** — review a site/application and produce a redesign without owning the runtime | M5C seat | BUILT (`webdesign.*`, `webscraper.*`) → 3 | M5C, W1 |
| **C-15** | **Web presence** — author a page spec, review it and publish versioned content into the shared website harness | W1 seat | PARTIAL (`publish.*`, `site_publish`) → 3 | W1 |
| **C-16** | **Knowledge and memory** — pin knowledge packs, query domain knowledge, promote lessons into reviewed memory | knowledge owner; T8 job | BUILT (`knowledge.query`, `retrieval.query`, `memory.*`) → 4 | T8, T16, S15 |
| **C-17** | **Agent integration** — serve the agent platform as an MCP consumer and bind agent capabilities through channels without absorbing its runtime | A1/channel owner | BUILT (`projects.execute`, `channels.*`, `capability_agents.*`) → 4 | A1, S06b–S06d |
| **C-18** | **Strategy and motivation modelling** *(NEW)* — author, validate and publish the Motivation + Strategy layers (stakeholder, driver, assessment, goal, outcome, principle, requirement; resource, capability, value_stream, course_of_action) in one profile-legal `models.*` graph, and trace each element to the operational record it governs | programme architect (lead); `strategy-architect`; Board approves | PARTIAL (`models.*`, `strategy.*` BUILT; programme model ABSENT) → 4 managed | T9, M8; C-U1, C-U9, C-U4, C-U6, C-U7 |
| **C-19** | **Architecture governance and compliance** *(NEW)* — decide and enforce architecture: Board sittings, phase gates, Phase-G compliance reviews, waivers with owner + review date, principle conformance to AP-01…AP-20 | Architecture Board; programme architect staffs; independent approver (AP-03) | BUILT mechanism (`architecture.reviews_*`, `waivers_*`, `board_decide`, `phases_advance`) → 4 managed | T9, T19F, T20; CU2 |
| **C-20** | **Capability-based planning** *(NEW)* — hold the capability catalogue, value streams and courses of action as the planning unit and trace COA → architecture contract → work package → delivery unit → evidence → benefit | programme manager + programme architect; SRO/BCM; Board | PARTIAL (`capabilities.*`, `value_streams.*`, `portfolio.in_flight` BUILT; COA elements and capability→project/benefit read ABSENT) → 4 | T1, T9, T10; C-U1, C-U9, C-U6 |
| **C-21** | **Benefits realisation management** *(NEW)* — define benefit profiles and the benefits map, measure baselines and targets, plan transitions and record whether operational improvement was realised | BCM owns; SRO accepts realisation | BUILT mechanism (`benefits.*`); 13 profiles / 31 measurements / 13 transitions (2026-12-16), baselines mostly unmeasured (G-06) → 4 | T10, T11, M1; CU8 |
| **C-22** | **Data architecture and ownership** *(NEW)* — hold the canonical data entity catalogue, ownership matrix, classification, retention, lineage, master-data identity and quality rules as one governed Phase-C model | data owner/steward (`data_asset_ownership`); C2 owner; programme architect | BUILT (`data.*`, `0210`, `0211`, `data-entities.json` 296 entities, `check-data-architecture.py`) → 4 | C2, T9 (Phase C), T11 |

### 3b. Trace links: value stream/stage, Motivation spine, principles, consumer (AP-09)

VS-01 Concept-to-realized-benefit = ST-01 Strategy → ST-02 Tactical architecture → ST-03 Project execution → ST-04 Work-package completion (→ OUT-04). VS-02 Telemetry-to-configuration improvement = ST-05 Detect → ST-06 Diagnose (coach/kata) → ST-07 Change → ST-08 Measure & adopt (→ OUT-10). VS-03 Brief-to-published campaign/site = ST-09 Strategy+brand → ST-10 Prospecting → ST-11 Content plan & production → ST-12 Placement & demand → ST-13 Lead qualification & handover → ST-14 Sales (deferred) (→ OUT-07). Outcome IDs are those in `archimate-analysis-strategy-motivation.md`; none invented.

| ID | VS stage(s) | Motivation (GO / OUT) | AP-xx | Consumer procedure / metric (AP-09) |
|---|---|---|---|---|
| C-01 | VS-01 ST-01 (ST-03) | GO-09, GO-12; OUT-04 → GO-01 | AP-16, AP-18 | `portfolio.in_flight`, `programmes.*`, `tranches.*`, `baselines.*`; tranche review (continue/pause/stop) |
| C-02 | VS-01 ST-02 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17, AP-20 | `architecture.phases_advance`, `architecture.repository_search`, `models.validate\|completeness` |
| C-03 | VS-01 ST-03 | GO-09, GO-04; OUT-04 → GO-01 | AP-02, AP-18 | `projects.*` lifecycle, `pm.route_gate`; project gate/closure records |
| C-04 | VS-01 ST-04 | GO-03, GO-01 | AP-02, AP-03, AP-15 | `cards.spec_get\|spec_put` (`work_package_spec`), `runs.start` readiness, `card_done` gate |
| C-05 | VS-01 ST-03 | GO-01, GO-09 | AP-03, AP-17 | `meetings.open\|close_item`, `architecture.board_decide`; decisions per meeting (B7) |
| C-06 | VS-01 ST-03 | GO-01, GO-09 | AP-03 | `raci.*`, `positions.*`, `authority.*`; one `A` per capability subject (D72) |
| C-07 | VS-02 ST-05–ST-08 | GO-06, GO-05; OUT-10 → GO-06 | AP-04, AP-09, AP-10 | `metrics.*`, `evals.*`, `kata.*`, `coach.*`; B11 measurement-before-adoption |
| C-08 | VS-01 ST-04 | GO-07 | AP-19, AP-20, AP-11 | `tools.call` → `tool_calls.*`, `tools.usage`; B2 zero-call retirement |
| C-09 | VS-01 ST-04; VS-02 ST-07 | GO-05, GO-03; OUT-05 → GO-05 | AP-06, AP-17, AP-20 | `dev.*`, `ops.*`, release gate; B3 run to live verify |
| C-10 | VS-03 ST-09–ST-13 | GO-08; OUT-07 → GO-08 | AP-01, AP-03, AP-14 | `campaign.create`, `lead.capture\|intake\|qualify\|handover`, `strategy.*`; B8 BL-02; `campaign.get\|list` (NEW CU3) |
| C-11 | VS-03 ST-13–ST-14 | GO-08; OUT-07 → GO-08 | AP-03 | `sales.advance\|approve`; **DEFERRED, not seeded active** (merqi ruling 26); no consumer until M3 opens (owner decision O-11); excluded from the 21 active rows/planning reads |
| C-12 | VS-03 ST-11 | GO-08; OUT-07 → GO-08 | AP-08, AP-19, AP-20 | `produce.*`, `media.*`, `documents.*`; B10 BL-04 cost per deliverable |
| C-13 | VS-03 ST-11 | GO-08 | AP-04, AP-14 | `analyse.*`, `produce.qc`; QC evidence for a gate |
| C-14 | VS-03 ST-10 | GO-08 | AP-14, AP-20 | `webdesign.*`, `webscraper.*`; redesign artefact for the M5C/W1 gate |
| C-15 | VS-03 ST-12 | GO-08, GO-10 | AP-14, AP-15, AP-20 | `publish.start\|status`, `site.plan\|publish`; B9 page-spec/publish ledger |
| C-16 | VS-02 ST-06; VS-01 ST-04 | GO-06, GO-01 | AP-04, AP-11, AP-15 | `knowledge.query`, `retrieval.query`, `memory.*`; hit carries pack+layer; lesson needs two evidence refs |
| C-17 | VS-01 ST-04 | GO-11, GO-12 | AP-01, AP-19, AP-20 | `projects.execute`, `channels.*`, `capability_agents.*`; B12 wiring report |
| C-18 | VS-01 ST-01, ST-02; VS-03 ST-09 | GO-09, GO-01; OUT-04 → GO-01 | AP-11, AP-15, AP-17 | `models.validate\|publish\|traceability\|impact`, `benefits.trace` (NEW CU4); ADM Phase A/B artefacts; `models.gaps` |
| C-19 | VS-01 ST-02 | GO-01; OUT-04 → GO-01 | AP-03, AP-11, AP-17, AP-18 | `architecture.reviews_record`, `architecture.waivers_*`, `board_decide`, `phases_advance`; compliance-review coverage (100 of 151 live contracts lack one — G-07) + refusal counts |
| C-20 | VS-01 ST-01, ST-02 | GO-09, GO-04 | AP-09, AP-16, AP-17, AP-18 | `capabilities.list\|get`, `capability_domains.list`, `value_streams.*`, `portfolio.in_flight`; capability→project/benefit read (NEW `capabilities.portfolio`) |
| C-21 | VS-01 ST-01, ST-04 | GO-04, GO-01; **OUT-04 conflict** — analysis chain 1 says OUT-04 → GO-01 and chain 3 says OUT-04 → GO-04; reconcile in CU7 | AP-04, AP-15, AP-16 | `benefits.*` (profile, baseline, measure, transition, realization_plan, report); tranche review; 13 profiles / 31 measurements (2026-12-16) |
| C-22 | VS-01 ST-02; VS-02 ST-08 | GO-02, GO-12, GO-01 | AP-11, AP-13, AP-15, AP-16 | `data.catalog_list\|ownership_list\|classification_list\|retention_list\|quality_rule_measure\|lineage_query`; `scripts/check-data-architecture.py --check` |

### 3c. Architecture-practice capabilities — new, re-scoped, or inside C-01…C-17?

- **C-18 Strategy and motivation modelling — NEW.** No C-ID named it; it was implicit in C-02's "typed artefacts" and C-01's strategy prose. Owns the Motivation (7 kinds) + Strategy (4 kinds) graph, legality, publish, and the `trace_link` bindings.
- **C-02 Enterprise architecture design — RE-SCOPED** from "Architecture management (ADM)": keeps ADM Preliminary/A–H, plateaus, the `architecture_artifact` repository and `models.*`; loses compliance/waivers to C-19 and gains model-backed artefacts.
- **C-19 Architecture governance and compliance — NEW**, split from C-02: Board, phase gates, Phase-G compliance reviews, waivers, principle-conformance verdicts.
- **C-20 Capability-based planning — NEW**: capability catalogue, value streams, courses of action, tranches as capability increments (portfolio/programme execution stays C-01).
- **C-21 Benefits realisation management — NEW**, split from C-01 (benefit rows) and distinct from C-07 (process/config improvement): MSP baseline → target → realisation.
- **C-03, C-04, C-09 (+ contracts in C-02/C-19) — existing delivery/change capabilities.** No new delivery capability is created.
- **C-22 Data architecture and ownership — NEW**: one Phase-C model (catalogue, ownership, classification, retention, lineage, master data, quality); the C2 actions already serve it but no C-ID named it.
- Tool governance, knowledge, agent integration, content, marketing/sales = existing C-08, C-16, C-17, C-10…C-15.

### 3d. Three capability notions — one record per fact (AP-11)

- **`capability` row (0187) = authoritative definition.** One row per **active** catalogue capability — **21 rows C-01…C-10, C-12…C-22** seeded (the catalogue defines 22; C-11 DEFERRED, excluded from active rows until M3) — in the existing aggregate (`portfolio_id` and `domain_id` NOT NULL, `parent_id` nullable; `status` per owner decision O-9; `meta={catalogue_id, owner_role, value_streams, goals, principles, projects, consumer}`); the same row also serves the AI-agent usage (`action_patterns`, `capability_agent`, `capability_knowledge`, readiness on `process_runs.start`).
- **`capability` model element (ArchiMate Strategy) = the representation of the same fact** in the Motivation/Strategy graph: key `c-01`…`c-10`, `c-12`…`c-22` (21 active; `c-11` only when M3 opens), bound one-to-one to the row by `trace_link` (`traces`; ends `capability` row ↔ `model_element`), never copied. Uniqueness semantics (test/constraint, C-U6/DU6): **one active `traces` trace_link per capability row↔element**, and **unique `model_element.meta.key` per model**. The element carries the legal Strategy edges (`resource -[assignment]-> capability`, `capability -[realization]-> course_of_action`, `capability -[serving]-> value_stream`); the row carries identity, ownership, status, portfolio/domain. `business_capability_map` is a rendered model view — no third store.
- **Business vs AI capability (§8.2/D79).** `SPEC_V2.md` §8.2 L1626/L1633–1636 and D79 L2718 still say `business_capability` is a separate table; `0187_capability_merge.sql` merged it (ids preserved; business identity columns `portfolio_id` and `domain_id` NOT NULL, `parent_id` nullable). Decision: **one definition (`capability`), two usages** — business catalogue (domain/portfolio/owner) and run capability (`capability_agent`, `action_patterns`, readiness). Mark catalogue rows `meta.catalogue_id='business'` (with `catalogue_version`); no second table. §8.2/D79 amended in C-U0.
- **`seed/capability.json` 20 codes** (analysis, architecture, development, …) are the tenant's agent-capability vocabulary — a usage, not C-01…C-22; they stay in `capability` mapped to the new default domains; the `source_note` "18" vs 20 rows is corrected in C-U1.
- **`value_stream` collision / course of action.** Keep the SAFe `value_stream` row (portfolio grouping) and the ArchiMate `value_stream` element (Strategy, with stages) as two linked concepts (`trace_link`, disclosed AP-11 binding pair — owner decision O-10); stages exist only in the model and are **not an ArchiMate kind**: each `ST-xx` is a `value_stream` element carrying `meta.key='st-xx'` by the §8.6 `meta.key` convention (a stage is not an ArchiMate 3.2 concept; §8.6 wording stands), composed by `composition` and sequenced by `flow`; `course_of_action` is model-only (no table), read by a named procedure via `trace_link`/`benefits.trace` (AP-09).
- **Domain migration 9 → 7 (defaults, tenant-editable).** Map the nine 0188 codes: content, website, marketing, sales_crm → `market_content`; **operations → `organisation_governance`**; fulfilment → `delivery_operations`; conversation → `platform_tools`; research, money → `measurement_data`. The 7 codes are **seeded per-tenant defaults** (migration seeds defaults for every tenant and remaps existing rows; trigger ensures defaults only; **no CHECK freezes the code set**; labels are tenant-editable via `capability_domains.update`; tenants may add their own codes). Existing tenant custom domain codes are left untouched; legacy 9 rows are deleted only when no capability references them. The 5 §0.2 items remain programme delivery areas (project groupings), not capability domains.

## 4. Facilitation map

### A. ArchiMate strategy / motivation / core architecture design

| Activity | Facilitating capability | Procedure / role / skill | BUILT vs NEW |
|---|---|---|---|
| Author the Motivation + Strategy + Business model (elements, relationships, views) | **C-18** (lead), C-02 | `models.create` → `model_elements.create` / `model_relationships.create` / `model_views.*`; `archimate-modeller`; NEW `strategy-architect` | actions BUILT; skill NEW (C-U7); model core NEW (C-U9), bindings NEW (C-U6) |
| Validate legality, dangling ends, bindings | **C-18**, C-02 | `models.validate`, `models.gaps`, `models.completeness`; `crates/domain/src/validate.rs` (30 kinds / 11 relationships) | BUILT |
| Derive principles AP-01…AP-20 and bind derivation/realization | **C-18**, **C-19** | PF-1 v5 `principles_catalog` artefact; `principle_derivation` / `principle_realization` views; `check-p0-notation.py`, NEW `check-principles.py` | mechanisms BUILT; v5 catalogue + check NEW (principle decision P-U1–P-U3) |
| Define capability catalogue, value streams/stages, courses of action | **C-20** (lead), C-18, C-21 | `capabilities.*`, `capability_domains.*`, `value_streams.*`; model elements; `strategy-architect` / `programme-architect` | rows/actions BUILT; catalogue rows + VS/stage/COA elements NEW (C-U1, C-U2, C-U9) |
| Model-backed ADM artefacts + plateaus | **C-02** (lead), C-18 | `architecture.artifacts_create\|update\|get` with `meta.model_id/view_id/graph_hash`; `architecture.phases_advance`; `programme-architect`, `solution-architect`, `archimate-modeller` | create/repo BUILT; hash validation + staleness gate NEW (CU2) |
| Board approval and publication | **C-19** | `architecture.board_decide`, `architecture.artifacts_approve`, `models.publish`, `documents.publish`; Architecture Board / owner | gates BUILT; Board `subject_kind='model'` NEW (CU2) |
| Traceability, impact and benefit queries | **C-18**, **C-20**, **C-21** | `trace_links.*` (extended ends), `models.traceability\|impact`, `benefits.trace`, `models.gaps` | model reads BUILT; `model_element` + operational ends NEW (CU1), `benefits.trace` NEW (CU4) |
| Console / MCP views | **C-02**, C-20 | `apps/web` Architecture destination + "Motivation & Strategy" tab + L2 benefit rail; MCP parity | destination BUILT; tab NEW (CU5) |

**A headline:** C-18 authors and validates the graph; C-02 designs and renders the ADM artefacts/contracts from it; C-19 approves and enforces; C-20 owns the capability/value-stream/COA vocabulary. Every activity has a capability, a role and a procedure; BUILT mechanisms are the gates, the NEW units are the bindings and reads.

### B. TOGAF capability-based development

**ADM cycle.**

| Phase | Facilitating capability | Artefacts / actions | Gate |
|---|---|---|---|
| Preliminary | **C-19**, C-02, C-18, C-06, C-22 | `adm_profile` (`profile_tailor`), `artifact_type`, `governance_body`, `principles_catalog` AP-01…20, maturity/skills assessments | `architecture.phases_advance(preliminary)` requires principles_catalog + derivation + realization (BUILT, `architecture_phase_review.rs:17-21`) |
| A Architecture Vision | **C-18**, C-20, C-21 | `stakeholder_map`, `driver_goal_objective`, `requirements_catalog`, `solution_concept`, `statement_of_architecture_work` | phase A advance (BUILT); model-backed binding (NEW CU2) |
| B Business Architecture | **C-20**, C-18, C-02 | `business_capability_map` (22 defined / 21 active C-IDs + VS/stages + capability↔stage matrix), capability/value_stream/COA elements | phase B advance requires `business_capability_map` (BUILT) |
| C Data Architecture | **C-22**, C-02 | `data_entity_catalog`, `data_entity_business_function`, `application_data`, conceptual/logical/data_dissemination diagrams from `data-entities.json` | `check-data-architecture.py --check`; phase C advance (BUILT) |
| D Technology Architecture | **C-02**, C-08 | `technology_standards`; tool/technology service rows | phase D advance (BUILT) |
| E Opportunities & Solutions | **C-20**, C-21, C-02 | `gap_analysis`, `candidate_solutions`, `project_context_diagram`, `benefits_diagram`, `solution_concept` | phase E advance (BUILT) |
| F Migration Planning | **C-20**, C-01, C-02 | `implementation_migration_plan`, `business_capability_map`; `delivery_contract` (after F); `plateau-plan.md` | phase F advance + delivery_contract (BUILT) |
| G Implementation Governance | **C-19**, C-03, C-09 | `architecture_compliance_review` per delivery project (`architecture.reviews_record`), `architecture_waiver`, design gate `pm.route_gate` | one compliance level; waiver owner+date (BUILT) |
| H Architecture Change Management | **C-19**, C-07, C-04 | `project_register_item(kind='change')` or kata; `request_for_architecture`; end-of-tranche review | phase H advance records exactly one outcome (BUILT) |
| Requirements management (continuous) | **C-18**, C-19 | `governed_asset(kind='requirement')` + `requirements.*` + `trace_link` (condition/constraint/assumption/delta) | Requirements Catalog types (BUILT) |

**Capability-based planning chain.**

| Step | Capability | Artefact / action | Gate |
|---|---|---|---|
| 1 Strategy: driver/assessment → goal → outcome | **C-18** | Motivation elements (DR/AS/GO/OUT) in `models.*`; `strategy_set` (M8) | `models.validate`; `benefits.trace` (NEW CU4) |
| 2 Capability catalogue | **C-20**, C-18 | 21 active `capability` rows (C-01…C-10, C-12…C-22; C-11 deferred, 22 defined) + capability elements (`trace_link`); `business_capability_map` | `capabilities.list\|get`, domain list; catalogue→project read (NEW) |
| 3 Value streams and stages | **C-20**, C-18 | 3 `value_stream` elements + 14 stage elements (`composition`, `flow`); SAFe `value_stream` row linked | `models.validate`; `models.gaps` |
| 4 Course of action | **C-20**, C-18 | `course_of_action` elements COA-01…COA-07; `trace_link` from `strategy_set` / `campaign` / `programme` | CU3 validates a published COA element; `benefits.trace` |
| 5 Work package and architecture contract | **C-02**, C-03, C-19 | `wbs_node`, `architecture_contract` (SoAW → delivery_contract), model-backed `architecture_artifact` | `architecture.phases_advance`; `pm.route_gate` (BUILT, +CU2 staleness) |
| 6 Delivery unit | **C-04**, C-09, C-03 | `card` + `work_package_spec` (D69), `development_projects.*`, `run`, evidence; `trace_link` project → capability | DoR/DoD gates (`runs.start`, `card_done`) (BUILT) |
| 7 Evidence | **C-04**, C-07 | `proofs.*`, `proof`, `action_invocation`, `event`; `benefits.measure` evidence refs | proof policy + `card_done` (BUILT) |
| 8 Benefit / outcome realisation | **C-21** | `benefit_profile`, `benefit_link` (resolved to capability/outcome rows — CU8), `benefit_transition`, `benefits.report`, `benefits.trace` | BCM/SRO acceptance; baseline before transition (mechanism BUILT; baselines unmeasured G-06) |
| 9 Tranche/portfolio review | **C-01**, C-20, C-21, C-19 | `programme_tranche`, tranche review, `portfolio.in_flight`, capability roll-up read | continue/pause/stop on evidence (BUILT; `coverage.json` is a gitignored build product at `.gitignore:45-47`, built and checked by `scripts/build-coverage.py --check` and run by `scripts/ci/build-design-pack.sh` — not a missing file/G-12 gap) |

**B headline:** the ADM cycle is C-19 (Preliminary, G, H, governance) + C-02 (A–F artefact/repository) + C-18/C-20/C-21/C-22 per domain; the planning chain is C-18 → C-20 → C-02/C-19 → C-03/C-04/C-09 → C-21; every gate/artefact reuses existing families (`architecture.*`, `programmes.*`, `benefits.*`, `tranches.*`, `projects.*`, `cards.*`, `development_projects.*`).

**Capability as the planning and reporting unit.** The catalogue replaces the "17 capability-envelope projects" as the unit of planning/reporting: all 75 `seed/programme.json` project rows (including the 17) stay delivery work packages, each linked by `trace_link` (`project` ↔ `capability` row/element) to one or more C-IDs; the end-of-tranche review and portfolio in-flight read aggregate by C-ID (projects, contracts, benefits, evidence, VS stage) through one NEW read `capabilities.portfolio` (PROPOSED) over existing tables — no new table. `benefit_link.capability_ref` (TEXT) is resolved to C-IDs in CU8.

## 5. As-is → to-be evolution

**Target in one sentence:** 21 active capability rows (22 defined; C-11 deferred) + 21 bound model elements + 3 value streams/14 stages + 7 COA elements + AP-01…AP-20 as one published Motivation/Strategy model for tenant `nonagentic`, with model-backed ADM artefacts and the capability catalogue as the planning/reporting unit. **Programme delivery evolves through the same change:** each unit maps to a C-ID, each tranche to a VS stage, each benefit to an outcome; the conveyor authors its own strategy/architecture/capability model as live rows (dogfooding CU7); `seed/programme.json` and the dossier remain the delivery record.

| Change | Kind | Owner decision? | Unit |
|---|---|---|---|
| SPEC_V2 §8.2 L1626, L1633–1636 + D79 L2718: "two capabilities, two tables" → one `capability` definition, two usages; re-point `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability` implementation → `capability`, `crates/actions/tests/safe_work_items.rs:639-643` (business_capability comment/`obj_description` assertion) and `scripts/check-data-architecture.py:112` (`business_capability` delivery-context regex) | spec doc + tests/script | O-4 (sign-off) | C-U0 |
| `capability-model.md`: mark checked projection; add C-18…C-22, 7 domains, VS/GO/AP/consumer columns; delete `business_capabilities.*` L199; regenerate `capability-resource-map.mmd`, `capability-envelope.mmd` | plan doc | O-1 | C-U0/C-U1 |
| `programme-architecture.md` §4 L83–98 → 7 default domains × 22 capabilities (21 active seeded; C-11 deferred); §2 principles → PF-1 v5 AP-01…AP-20; T9/future-state/state-by-tranche/plateau-plan references | plan doc | O-1, O-2 | C-U0 |
| `capability_domain` vocabulary: 0188 9 codes → 7 **seeded per-tenant default** codes (migration `0227`/DU2 + `DOMAIN_CODES` + trigger; map existing rows, `operations`→`organisation_governance`; tenant-editable labels/extension; no CHECK freezing codes); `capability_domains.*` unchanged | migration + code | O-2 | C-U1 |
| NEW `seed/capability-catalogue.json`: 22 rows defined, **21 active C-01…C-10, C-12…C-22** (C-11 DEFERRED, not seeded active) (domain, owner, parent, VS/GO/AP/projects/consumer, `meta.catalogue_id`), imported per tenant by `store::seed::seed_catalogue` via a **changed create-only importer** (`CapabilityImport` extended with `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from seed row; **direct store write, not via the action envelope**; not a migration; not `capabilities.create\|publish`; `capabilities.publish` gate at `capabilities.rs:382-426` — **AP-03 + AP-12 bootstrap owner decision O-9, tied to the seed-file hash**); fix `seed/capability.json` note 18→20 | seed | O-1, O-3, O-9 | C-U1/DU3 |
| `trace_link` ends += `model_element`, `benefit_profile`, `programme`, `capability`, `value_stream`, `nonfunctional_requirement`, `strategy_set`, `campaign`; capability row ↔ capability element, value_stream row ↔ element; `meta.governed_asset_id` kept for principle/requirement | action/code | — | C-U2 |
| `architecture.artifacts_*` model-binding validation (`422 artifact_model_unpublished\|artifact_model_stale`, `artifact_view_mismatch`); `phases_advance` refuses stale; `board_decide` `subject_kind='model'` | action/code | O-6 | C-U3 |
| NEW `migrations/0226_strategy_architecture_join.sql` (DU1; **renumbered from proposed `0217`; next free after main `0225` and memory-lane `0217`–`0222`; re-check `migrations/README.md` at pickup**): composite tenant FKs (`(tenant_id, x)`) + `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio` + composite `model_project_fk`; `model` + `programme_id`/`portfolio_id` + at-most-one CHECK; `strategy_set` + programme/portfolio; `campaign` + programme/project/strategy_set; strict `campaign.create` (requires C-U9 published COA element) + atomic `trace_link`; NEW `campaign.get\|list` | migration + action | O-7 | C-U4 |
| NEW read `benefits.trace`; resolve `benefit_link` text refs (`capability_ref`, `strategic_objective`, `operational_outcome`) to capability/model rows | action/code | — | C-U5, CU8 |
| Programme Motivation/Strategy **model core** (tenant `nonagentic`; C-U9, Wave 2): COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements (C-11 excluded until M3), Motivation spine, AP-01…AP-20 elements; published with content_hash; **no campaign/benefit bindings yet** | model artefact + live | — | C-U9 |
| Programme model **binding + mirror** (tenant `nonagentic`; C-U6, Phase 3): bind the published model to campaigns/benefits/strategy sets, live authoring, committed mirror hash-bound to the published revision, binding-completeness check (21 bound elements; one active `traces` trace_link per capability row↔element; unique `meta.key` per model); model-backed Phase A/B artefacts; Board approval; `phases_advance(b)` | model artefact + live | — | C-U6 (CU7) |
| NEW `strategy-architect` skill + allowlist; extend `archimate-modeller` viewpoints; update `programme-architect` / `benefits-manager` / `business-analyst` | skill / governance | O-8 | C-U7 |
| NEW read `capabilities.portfolio` (C-ID → projects, contracts, benefits, evidence, VS stage); replaces the "17 projects" reporting view | action/code | O-6 | C-U1 |
| `apps/web` Architecture destination "Motivation & Strategy" tab + L2 benefit rail (derived counts; explicit unlinked) | surface | — | CU5 (prior) |
| `services/*`, `service-catalogue.md`: C-IDs stay; add C-18…C-22 service rows where actions exist | plan doc | O-1 | C-U0 |

## 6. Candidate delivery units (skeletons; one issue = one branch = one PR; mapped to CU0–CU8)

**Unit prefixes:** `C-U#` = this capability decision; `P-U#` = principle decision; `DU#` = data architecture evolution. `C-U9` is the Wave-2 model-core unit added by the final review (MF-4; `04-consistency-audit.md` §9).

**Legacy alias crosswalk (correction applied 2026-12-19).** `CU#` is **not** an identity alias for `C-U#`: the prior report's `CU0–CU8` were renumbered, re-scoped, split or merged into the canonical namespace (also see `04-consistency-audit.md` §10). Map, never equate:

| Prior-report alias (`01-prior/01` §8; Agent B `01-prior/03` §5) | Canonical unit |
|---|---|
| CU0 (principle namespace + spec drift) | split: principle half → P-U1; capability half → **C-U0** |
| CU1 (trace bridge) | C-U2 |
| CU2 (model-backed ADM) | C-U3 |
| CU3 (strategy/campaign join `0217`→`0226`) | C-U4 |
| CU4 (`benefits.trace`) | C-U5 |
| CU5 (console "Motivation & Strategy" tab + benefit rail) | C-U8 |
| CU6 (`strategy-architect` skill) | C-U7 |
| CU7 (conveyor's own Motivation & Strategy model) | C-U6 (extended) |
| CU8 (resolve `benefit_link` text refs) | merged into C-U5 |
| — | **C-U1** (new; absorbs DU2 + DU3) |
| — | **C-U9** (new, MF-4; programme Motivation/Strategy model core) |

**Bare legacy aliases remaining (not rewritten in this pass):** prior-report short names remain in prose and tables — §3a Built-by column (`CU2, CU7`, `CU3`, `CU2`, `CU8`), §3b (C-10 "NEW CU3", C-18 "NEW CU4", C-21 "reconcile in CU7"), §4A (`CU1`, `CU2`, `CU4`, `CU5`), §4B ("NEW CU2", "NEW CU4", "CU3 validates", "+CU2", `CU8`, `CU5`), §5 (`CU8`, `CU7`, "CU5 (prior)"), §6 headings (`= CU0 revised` … `= CU7 extended`, and the "Not re-sketched: CU5 … CU8" note), §7 risk rows (`CU8`, `CU2`/`CU3`) and §8; and in `03-data-architecture-evolution.md` §6/§7 slash pairs (`C-U2/CU1`, `C-U3/CU2`, `C-U4/CU3`, `C-U5/CU4`, `C-U6/CU7`, `C-U7/CU6`) and the CU5 console row. Resolve each through the crosswalk above; the canonical `C-U#` / `P-U#` / `DU4` id is authoritative.

**C-U0 (= CU0 revised) — Capability definition and catalogue reconciliation (docs/governance; no schema).**
*As the owner, I want one capability definition (0187 aggregate), one authoritative catalogue (22 defined, 21 active) and checked projections, so every model, gate and report cites one vocabulary.*
- `@verify=cap-recon-1` Given SPEC §8.2/D79, when read, then the business-vs-AI capability text says one definition (`capability`) and two usages; no `business_capability` table claim remains.
- `@verify=cap-recon-2` Given `capability-model.md`, when checked, then it is marked a projection of the live catalogue, carries C-01…C-22 (22 defined; 21 active seeded, C-11 DEFERRED) and no `business_capabilities.*` reference.
- `@verify=cap-recon-3` Given the decision record, when read, then C-01…C-22, the two re-scopes, five new capabilities, 7 default domains (tenant-editable) and the corrected 9→7 mapping (`operations`→`organisation_governance`) are recorded.
- `@verify=cap-recon-4` Given `programme-architecture.md` §4 and SPEC §0.2, then the 7 L1 capability domains are named as seeded platform defaults and the 5 §0.2 items are programme delivery areas.
- Re-point list (SF-3): `crates/actions/tests/framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability`, `crates/actions/tests/safe_work_items.rs:639-643` (table-comment/`obj_description('business_capability'::regclass…)` assertion), `scripts/check-data-architecture.py:112` (delivery-context regex).
- Depends: O-1, O-2, O-4. There is no schema change.

**C-U1 (new; extends CU0/CU7) — Materialise the capability catalogue as rows and the 7-domain default vocabulary.**
*As a programme manager, I want the active catalogue (C-01…C-10, C-12…C-22; C-11 deferred) as tenant-scoped `capability` rows under 7 seeded default domains with owner, VS, GO, AP and project links, so the catalogue is the planning and reporting unit.*
- `@verify=cap-cat-1` Given migration `0227` applied (7 default domains seeded per tenant; existing rows remapped) and the DU3 seed import run from `seed/capability-catalogue.json` via the **changed create-only importer** (`CapabilityImport` extended with `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from seed row; DU3 `@verify=data-cap-seed-1`), when checked, then `capability_domains.list` returns the 7 default codes (migration) and `capabilities.list` returns the **21 active rows C-01…C-10, C-12…C-22** with `meta.catalogue_id`, domain and owner (seed import, not migration), while the catalogue defines 22 and C-11 is DEFERRED (not seeded active).
- `@verify=cap-cat-2` Given existing capability rows in the old 9 domains, when the migration runs, then each maps to its new domain (`operations`→`organisation_governance`; content/website/marketing/sales_crm→`market_content`; fulfilment→`delivery_operations`; conversation→`platform_tools`; research/money→`measurement_data`), no row is lost, `domain_id` stays NOT NULL, tenant custom domain codes are left untouched, and legacy 9 rows are deleted only when no capability references them.
- `@verify=cap-cat-3` Given C-11, when listed, then it is DEFERRED and **not seeded active** (owner decision O-11; merqi ruling 26) — present in the catalogue as DEFERRED, excluded from the 21 active rows/planning reads, and no fictitious read is claimed.
- `@verify=cap-cat-4` Given an active catalogue row, when `capabilities.get` runs, then it returns code, domain, owner, VS stage, GO, AP and project links.
- `@verify=cap-cat-5` Given a tenant relabels or adds a domain code, when the migration/trigger/store runs, then the defaults are seeded only, the new/renamed row survives and the code set is not frozen by a CHECK (labels editable; `capability_domains.update`).
- Depends: C-U0; migration ledger **`0227` (DU2)** — `0226` is the join migration (DU1/C-U4), not available to C-U1; catalogue rows arrive from DU3 seed import, not from migration `0227`. Also owns `capabilities.portfolio` (NEW read), the store fallback default (`"organisation_governance"`, or the tenant's first domain if that code is absent) and the provisioning starter domain mapping (`content`/`website`/`marketing`/`sales_crm`→`market_content`, `fulfilment`→`delivery_operations`, `conversation`→`platform_tools`, `research`/`money`→`measurement_data`, `operations` starter capability `operations_governance`→`organisation_governance`).

**C-U2 (= CU1) — Trace bridge: model elements link to operational records.**
*As a portfolio architect, I want a model element to carry a validated trace link to the record it governs, so the motivation-to-benefit chain is one graph.*
- `@verify=arch-trace-1` Given a published outcome element and a benefit_profile, when `trace_links.create` records `model_element → benefit_profile` kind `realises`, then `models.traceability` counts one edge.
- `@verify=arch-trace-2` Given a foreign-tenant or unknown end type, when `trace_links.create` names it, then it refuses and writes no row.
- `@verify=arch-trace-3` Given a capability row and its model capability element, when linked, then `trace_links.list` returns the edge in both directions.
- `@verify=arch-trace-4` Given existing `governed_asset → card` links, when read after the change, then they are unchanged.
- Depends: none (first).

**C-U3 (= CU2) — Model-backed ADM artefacts and phase-gate staleness.**
*As a programme architect, I want an approved ADM artefact to name the published model revision it renders and a phase advance to refuse a stale binding.*
- `@verify=arch-bind-1` Given a published model view with `graph_hash`, when `architecture.artifacts_create` names `meta.model_id/view_id/graph_hash`, then it is accepted and `artifacts_get` reports the binding.
- `@verify=arch-bind-2` Given a draft or stale model, when `artifacts_create` names it, then it refuses 422 `artifact_model_unpublished|artifact_model_stale` and writes no row.
- `@verify=arch-bind-3` Given an approved mandatory artefact whose bound model was superseded, when `architecture.phases_advance` runs, then it refuses naming the artefact.
- `@verify=arch-bind-4` Given an artefact with no `meta.model_id`, when read, then `model_binding: unbacked` is reported, not guessed.
- Depends: none (parallel with C-U2).

**C-U9 (new; MF-4, Wave 2) — Publish the programme Motivation/Strategy model core.**
*As the owner, I want the programme model core — COA-01…07, VS-01…03 with ST-01…14, the 21 active capability elements, the Motivation spine and AP-01…AP-20 elements — published before any strict campaign gate opens, so `campaign.create` can validate a published COA element without a C-U4↔C-U6 deadlock.*
- `@verify=arch-model-core-1` Given the authored programme model (`programme_id`-anchored), when `models.validate` and `models.publish` run, then there are no error findings, a `content_hash` is returned, and the published model contains COA-01…COA-07 (`course_of_action`), VS-01…VS-03 + ST-01…ST-14 (`value_stream`, stages `meta.key='st-xx'`), 21 active capability elements (`c-01`…`c-10`, `c-12`…`c-22`; `c-11` absent until M3), the Motivation spine (DR/AS/GO/OUT/SH/RQ) and AP-01…AP-20 (`principle`, `ap-01`…`ap-20`).
- `@verify=arch-model-core-2` Given the published model, when a COA element is read, then it is kind `course_of_action`, published in the model's current revision, and tenant-attributable — the precondition C-U4's strict `campaign.create` validates; no campaign or benefit trace bindings are written in this unit (C-U6 owns them).
- `@verify=arch-model-core-3` Given the model core without campaign/benefit bindings, when `models.validate`/`models.traceability` run, then each active capability element exists with a unique `meta.key` per model (no duplicate keys) and unbound items are reported, not invented.
- Depends: C-U2 (trace ends), C-U3 (model-backed artefacts/Board model), C-U1 (catalogue rows), P-U1 (PF-1 v5). **Precondition for C-U4's strict `campaign.create` gate.** No new schema.

**C-U4 (= CU3) — Strategy, campaign and programme join (`0226` + gated campaign creation).**
*As a GTM lead, I want a campaign created only from a tenant strategy set and a published course-of-action element, carrying its programme/project.*
- `@verify=arch-join-1` Given a tenant programme/portfolio, when `strategy.set_create` supplies `programme_id`/`portfolio_id`, then `set_get` returns both; the `0226` composite tenant FKs refuse a foreign-tenant programme/portfolio/project/strategy_set id (constraint violation, no row).
- `@verify=arch-join-2` Given an approved strategy set, published COA element (from C-U9), programme and project, when `campaign.create` names them, then the row carries them and a `trace_link` campaign → COA exists.
- `@verify=arch-join-3` Given a foreign strategy set or a non-COA / unpublished element, when `campaign.create` names it, then it refuses (404/422) and writes nothing; foreign-tenant anchor ids are also refused by the composite FK.
- `@verify=arch-join-4` Given a campaign with two leads (one qualified, one handed over), when `campaign.get` runs, then it returns the joins and derived counts 2/1/1.
- `@verify=arch-join-5` Given the existing campaign tests, when the suite runs, then every `campaign.create` caller in `crates/actions/tests/campaign_lead.rs` (inventory and update all call sites) creates a fixture strategy set + published COA element + programme/project, and the suite is green.
- Depends: C-U2, **C-U9** (published COA element — resolves the MF-4 ordering deadlock), C-U1 (catalogue rows/shared migrate ledger), O-7.

**C-U5 (= CU4) — Motivation-to-benefit trace read (`benefits.trace`).**
*As a programme manager, I want one read to return the outcome→goal→driver→principle→capability→value-stream→campaign path for a benefit profile.*
- `@verify=arch-benefit-trace-1` Given a linked outcome→benefit, goal, driver, principle, capability, value stream and campaign→COA, when `benefits.trace` runs, then it returns the path with ids and kinds.
- `@verify=arch-benefit-trace-2` Given a benefit_profile with no linked outcome, when `benefits.trace` runs, then outcome is null and `unlinked` is stated.
- `@verify=arch-benefit-trace-3` Given a foreign benefit id, when `benefits.trace` runs, then it refuses not-found.
- `@verify=arch-benefit-trace-4` Given a campaign with leads, when `benefits.trace` runs, then counts equal the lead rows and nothing is stored.
- Depends: C-U2, C-U4.

**C-U6 (= CU7 extended; Phase 3) — Bind the published programme model to campaigns/benefits/strategy sets; live authoring, committed mirror and binding-completeness check.**
*As the owner, I want the published programme model (C-U9) bound to campaigns, benefits and strategy sets with live authoring, a committed mirror hash-bound to the published revision and a binding-completeness check, so every active catalogue row and element is bound or reported unbound.*
- `@verify=arch-model-1` Given the published programme model core (C-U9), when `models.validate` runs and live authoring (`models.create`/`model_elements.*`/`model_relationships.*`/`model_views.*`) is exercised, then there are no error findings and a `content_hash` is returned; the committed mirror `manifest.json` `content_hash` equals the published revision `content_hash`.
- `@verify=arch-model-2` Given the published model, when `trace_links` binds all **21 active** capability elements to rows (C-01…C-10, C-12…C-22; C-11 excluded until M3 — catalogue defines 22, 21 active seeded) and all 3 SAFe `value_stream` rows to `vs-xx` elements, and campaigns/benefits/strategy sets are bound (`campaign → coa` `realises`, `outcome → benefit_profile` `realises`, `strategy_set → goal` `derives`), then `models.traceability` counts every binding and reports zero unbound active catalogue rows; **uniqueness semantics enforced by test/constraint**: exactly one active `traces` trace_link per capability row↔element, and unique `model_element.meta.key` per model (duplicate key or duplicate active binding fails named).
- `@verify=arch-model-3` Given model-backed Phase A (`driver_goal_objective`, `stakeholder_map`, `requirements_catalog`) and Phase B (`business_capability_map`) artefacts at the published hash, when the Board approves and `phases_advance` runs, then Phase A and B advance.
- `@verify=arch-model-4` Given the published model and benefits B1–B12, when `benefits.trace` runs, then every linked profile returns its outcome→goal→driver path and every unlinked profile is listed `unlinked`.
- Depends: **C-U9** (published model core), C-U2, C-U3, C-U4, C-U5, C-U7.

**C-U7 (= CU6) — strategy-architect skill and viewpoint pack.**
*As an agent operating the conveyor, I want a skill binding my allowlist, viewpoints and decision rights for Motivation/Strategy authoring and capability links.*
- `@verify=arch-skill-1` Given `.claude/skills/strategy-architect/SKILL.md`, when the allowlist test reads it, then it lists `models.*`, `model_elements.create`, `model_relationships.create`, `architecture.artifacts_*`, `strategy.*`, `campaign.create`, `trace_links.*`, `benefits.trace`, `capabilities.*`, `value_streams.*` and no approve/decide action.
- `@verify=arch-skill-2` Given a temporary allowlist containing `architecture.board_decide` or `strategy.claim.approve`, when the test runs, then it fails naming the action.
- `@verify=arch-skill-3` Given the archimate-modeller viewpoint table, when read for `stakeholder_map`, `driver_goal_objective`, `business_capability_map`, `value_stream_map`, `benefits_diagram`, then every edge kind is among the 11 profile kinds.
- Depends: C-U2, C-U4, C-U5.

**Not re-sketched:** CU5 (console tab + benefit rail) and CU8 (`benefit_link` text-ref resolution) remain as specified in the prior report; CU5 follows C-U3+C-U5, CU8 follows C-U2+C-U4.

## 7. Risks/guardrails and owner decisions

### Owner decisions and formal sign-offs still required (recommended answer in the right column)

| # | Decision | Recommendation |
|---|---|---|
| **O-1** | Adopt the evolved catalogue C-01…C-22 (C-01/C-02 re-scoped; C-18…C-22 new) and retire `capability-model.md` as authority | Yes — 22 defined / **21 active seeded** (C-01…C-10, C-12…C-22; C-11 DEFERRED), 7 default domains |
| **O-2** | Domain structure: replace the 9-code `capability_domain` vocabulary (0188) with **7 seeded per-tenant default codes** (tenants may relabel and extend; no CHECK freezes the code set; trigger ensures defaults only; migration seeds defaults and remaps existing rows: `operations`→`organisation_governance`, `content`/`website`/`marketing`/`sales_crm`→`market_content`, `fulfilment`→`delivery_operations`, `conversation`→`platform_tools`, `research`/`money`→`measurement_data`; legacy 9 deleted only when unreferenced); keep the 5 §0.2 items as programme delivery areas only (AP-10) | Yes — one default vocabulary, tenant-editable |
| **O-3** | Tenant vs platform scope: catalogue rows are tenant-scoped (RLS); the 7 domains are platform defaults seeded per tenant and may be relabelled/extended; tenant `nonagentic` seeded 21 active rows create-only from `seed/capability-catalogue.json`; other tenants instantiate their own; no global un-tenant catalogue table | Yes |
| **O-4** *(formal sign-off; substance already decided — C §3d)* | Business vs AI capability: record Board/owner sign-off and adoption date for the already-decided "one definition (`capability`), two usages", `meta.catalogue_id` marking, no new table, §8.2/D79 amendment | Sign-off of decided substance + adoption date |
| **O-5** | Keep SAFe `value_stream` row and ArchiMate `value_stream` element as two linked concepts (disclosed AP-11 binding pair); stages model-only (not an ArchiMate kind; `meta.key='st-xx'` convention); `course_of_action` model-only, no table | Yes — this is the choice; **O-10 is the decision that ratifies it** |
| **O-6** | Capability catalogue becomes the planning/reporting unit; 17 capability-envelope projects remain delivery work packages linked by `trace_link`; add `capabilities.portfolio`; add Board `subject_kind='model'` | Yes |
| **O-7** | `0226` scope anchors (`model`, `strategy_set`, `campaign`) with **tenant-composite FKs** (`(tenant_id, x)` + `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio`, composite `model_project_fk`), strict `campaign.create` (requires a C-U9 published COA element), conveyor as SoR for campaigns/leads (prior report decisions 3–6) | Yes |
| **O-8** | Approve NEW `strategy-architect` skill and updated role/skill table entries (rule files owner-applied) | Yes |
| **O-9** (AP-03 + AP-12) | Catalogue seed bootstrap: the **changed** create-only importer (`CapabilityImport` gains `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from the seed row) imports the **21 active** rows C-01…C-10, C-12…C-22 (C-11 excluded until M3; catalogue defines 22) as a **direct store write, not through the action envelope**, without `capabilities.publish` (human gate `capabilities.rs:382-426`). This needs both the AP-03 bootstrap and the AP-12 action-envelope bootstrap in one owner record. Choose (i) seed rows as `draft` and publish each tenant through `capabilities.publish`, or (ii) record an owner-approved bootstrap exception (AP-03 + AP-12) for the create-only seed import | Recommended: (i) seed as `draft` and publish through `capabilities.publish`; use (ii) only with catalogue-level owner/Board approval tied to the `seed/capability-catalogue.json` **file hash** where no second approver exists. Record before C-U1 ships |
| **O-10** (AP-11) | **Ratifies O-5** and picks the canonical citation rule for the disclosed dual representations: capability row↔ArchiMate `capability` element and SAFe `value_stream` row↔`value_stream` element (one-to-one `trace_link`: one active `traces` edge per capability row↔element; unique `model_element.meta.key` per model), plus `capability.meta.principles` duplicating `principle -[influence]-> goal/outcome` edges | Recommended: ratify O-5; row authoritative + one-to-one `trace_link`; `capability.meta.principles` canonical for row citations, influence edges canonical for graph (documented redundancy) |
| **O-11** (AP-09) | C-11 is **DEFERRED and not seeded active** until M3 opens; the catalogue still defines 22 (C-11's ID/definition stay in the catalogue table as DEFERRED, not counted in the 21 active rows/planning reads); AP-09 retires zero-use rows | Recommended (default adopted): exclude C-11 from the active seed until M3 opens — active seed = 21 capabilities (C-01…C-10, C-12…C-22); owner may override to a ratified AP-09 exception with review at M3 opening |
| **O-12** (AP-04) | New procedures `benefits.trace`, `capabilities.portfolio` and the 21-active catalogue seed import: state the frozen instrument/noise band or why AP-04 does not apply | Recommended: deterministic reads/seeds use a frozen fixture set + version pin as the instrument and record noise band N/A; if owner reads AP-04 to require statistical measurement, defer adoption until an instrument exists |

### Risks and guardrails

| Risk | How it could happen | Guardrail |
|---|---|---|
| Catalogue bloat / executive wallpaper | Aspirational capabilities added; nothing reads them | 22 defined / **21 active seeded** (C-11 DEFERRED and excluded from active rows/planning reads until M3); every active capability names a real consumer procedure/metric (AP-09); zero-use report retires (AP-09); no L3 decomposition yet |
| Capability vs process/value-stream conflation | Stages/procedures modelled as capabilities | Capability = enduring ability; stages on `value_stream` elements, procedures in `procedure`; only the 11 profile relationship kinds |
| Capability vs AI-capability confusion | Two code vocabularies in one `capability` table (`seed/capability.json` 20 vs C-01…C-22) | `meta.catalogue_id` marks the business catalogue; one definition two usages; domain migration documented; naming rule in skill |
| Duplication with SAFe rows (`value_stream`, `strategic_theme`, `epic.value_stream_id`) | Two stores of the stream | Explicit `trace_link`; keep both concepts; never auto-merge; naming rule |
| Breaking project/benefit FKs or churn | Renumbering C-IDs or rewriting `benefit_link` text | Keep C-01…C-17 IDs/names; additive migration; resolve text refs by `trace_link` (CU8), no FK rewrite; 0187 ids preserved |
| Governance theatre (AP-17) | "Board approved" with no consequence | CU2 stale-hash refusal, phase-advance refusal, CU3 campaign refusal; refusal-count instrument; waiver owner+date; Board decision names revision hash |
| Standards cosplay / profile expansion | Adding `constraint`/`plateau`/meaning/value to fit a diagram | Profile-scoped claim, §8.6 wording stands; 30 kinds / 11 relationships; constraints = requirements tagged *constraint* |
| Unmeasured benefits (G-06) / `coverage.json` mistaken for a gap (G-12) | Reporting linkage as realised benefit; a build product treated as a missing committed file | Parallel track PT-1 baselines; `benefits.trace` states `unlinked`; `coverage.json` is a gitignored build product (`.gitignore:45-47`) built and checked by `scripts/build-coverage.py --check` (run by `scripts/ci/build-design-pack.sh`), not restored; linkage is not benefit |

## 8. Verification log (line citations originally measured at `origin/main` `d1e3b86951`; re-verified at `719bff5352` 2026-12-19 where noted, read-only)

1. `docs/plans/architecture/capability-model.md` is `status: draft`; L17 "a model document, not a `models.*` row"; C-01…C-17 at L69–85 (C-17 = Agent integration); L199 still lists `business_capabilities.*` (retired; `crates/actions/tests/capability_merged.rs` asserts the namespace absent).
2. `docs/SPEC_V2.md` §0.2 L67–78 (5 domain table); §8.2 heading L1606, L1626, L1633–1636 "Two capabilities, two tables… `capability` is the AI-agent aggregate… `business_capability`"; D79 L2718 repeats it — contradicting `migrations/0187_capability_merge.sql` (business_capability merged into `capability`, ids preserved, `portfolio_id` and `domain_id` NOT NULL, `parent_id` nullable).
3. `migrations/0188_capability_domain_patterns.sql` creates `capability_domain` with the 9 codes content, website, marketing, sales_crm, fulfilment, conversation, research, money, operations; `crates/store/src/capability_domain.rs` `DOMAIN_CODES`; `capability.domain_id` NOT NULL; `0189` adds `capability_autonomy`; `0020_capability.sql` creates `capability`, `capability_agent`, `capability_knowledge`, `capability_relation`.
4. `crates/actions/src/capability/capabilities.rs` registers `capabilities.create|update|retire|design|publish|list|get|bind_knowledge`; `capability_domains.list|update`; `capability_agents.*`; `readiness.rs` makes `process_runs.start` refuse `409 capability_not_ready`; `seed/capability.json` has 20 rows (source_note says "18"); `seed/catalogue.json` notes "The 17 kind='capability' rows moved to seed/capability.json".
5. `migrations/0144_safe_levels.sql:16` creates flat portfolio-scoped `value_stream` + `programme.value_stream_id`; `0147_safe_portfolio_governance.sql:14` `strategic_theme`; actions `value_streams.*`, `strategic_themes.*`; no `course_of_action` table; `crates/domain/src/profile/archimate.rs` = 30 kinds (Strategy 4/4 incl. `capability`, `course_of_action`, `value_stream`, `resource`; Motivation 7/10) / 11 relationships.
6. `migrations/0054_architecture.sql` + `crates/actions/src/architecture.rs` (44 `architecture.*` actions incl. `phases_advance`, `board_decide`, `reviews_record`, `waivers_*`); `crates/actions/tests/architecture_phase_review.rs:17-21` makes `principles_catalog`, `principle_derivation`, `principle_realization` mandatory for Preliminary, and its typed profile blueprint requires `business_capability_map` at B/F.
7. `seed/programme.json` has 75 project rows (T9/T19F closed; T20/T3/T5 active; M2/M6 paused; M7 draft; M3 active); `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md` §2–§18 defines the 17 capability-envelope projects (M1–M7, M5A–M5C, M5T, M5V, W1, C1, C2, A1, BLOG-PROGRAMME, ASSET); `docs/architecture/p0/artefacts/business_capability_map.json` shows the P0 six-capability map (snapshot).
8. `migrations/0210_data_governance.sql` + `0211_data_quality.sql` (`data_asset_ownership`, `data_classification`, `data_retention_policy`, `data_quality_rule`, `data_quality_threshold`, `data_incident`) and `data.*` actions (`data.catalog_list`, `data.ownership_set|list`, `data.classification_set|list`, `data.retention_set|list`, `data.quality_rule_measure`, `data.lineage_query`, `data.master_list`) are BUILT; `docs/design/architecture/data-entities.json` has 296 entities; latest migration on `origin/main` at `d1e3b86951` was `0216_process_step_wait_kind.sql`; **at `719bff5352` it is `0225_autonomy_ceiling.sql` (216 `.sql` files, vector ends 225; `0223`–`0225` on main; memory lane `issue/3044-memory-defects` holds `0217`–`0222`)** — proposed migrations renumbered `0226`/`0227`/`0228` from `0217`/`0218`/`0219` (re-check `migrations/README.md` at pickup).
9. Re-verified at `719bff5352`: `import_capability_tx` (`crates/store/src/capability.rs:740-808`) currently upserts (UPDATE on diff `:790-808`), hard-codes default portfolio (`:753`) and domain `"operations"` (`:758-760`), and `CapabilityImport` (`:290-301`) carries only code/label/description/status/meta — hence the C-U1/DU3 importer change (MF-2). `.gitignore` ignore block is lines 45–47 (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`). `crates/actions/tests/safe_work_items.rs:639-643` asserts the `business_capability` table comment and `obj_description('business_capability'::regclass…)`; `scripts/check-data-architecture.py:112` matches `^business_capability$` in the delivery context (both in the DU4/C-U0 re-point list).

---

## Enhancement addendum (2026-12-19, post-review)

**Status: NEW — added after the sign-off review; not part of the decided text above.** Method notes grounded in the TOGAF ADM / architecture-capability source decks (`03-sources/01-deck-togaf-adm-non-agentic.md`; `03-sources/02-deck-adm-applied-architecture-capability.md`) and the method audit. Every new item is labelled **PROPOSED** or **GAP** and is not decided.

### A. Viewpoints an owner / Architecture Board needs

- **Source grounding.** The artifact inventory has three kinds — **catalogs** (lists of related items, e.g. principles, applications, technology standards), **matrices** (relationships between items, usually two axes, e.g. stakeholder maps, application-to-function mappings), **diagrams** (views of structure or behaviour, e.g. solution concepts, data models, application interactions) — with templates per maturity stage and a common metadata standard (`03-sources/01` slide 45; `03-sources/02` slide 45). Common artifact metadata includes status, version, author, date, reviewer and review date, related change initiative/project, purpose, stakeholders and scope, publication document or architecture contract; diagram-specific metadata names the repository building block and viewpoint (`03-sources/01` slide 47; `03-sources/02` slide 47). Phase B lists "stakeholder viewpoints and views" as a deliverable (`03-sources/01` slides 4, 42; `03-sources/02` slide 42). The Architecture Board supports the roadmap, assesses proposed changes against it and applies architecture principles when the roadmap is incomplete; it defines commissioning authority and decision limits and hands approved changes to the Design Board (`03-sources/01` slide 11).
- **GAP:** only two profile-legal ArchiMate views exist in the repository (P0 `preliminary_psa.archimate.json` `view-principle-derivation` and `view-principle-realization`, Motivation viewpoint); none is authored as an `archimate_view` for the programme model. C-U9 (§6) lists elements only, C-U6 lists Phase A/B artefacts only and C-U7 extends the viewpoint table only; the mermaid diagrams in the prior analysis are not viewpoints. No artifact metadata/viewpoint register for the programme model is produced.
- **PROPOSED (not decided) — minimum viewpoint set, with `meta.viewpoint` and `meta.metamodel="ArchiMate 3.2"` on each:**

| Viewpoint | Audience | Content (pinned legal edges) | Diagram key / artefact |
|---|---|---|---|
| **Motivation** | Owner | driver/assessment/stakeholder `-[influence]->` goal; outcome `-[realization]->` goal; principle `-[influence]->` goal/outcome | `driver_goal_objective` |
| **Capability Map** | Owner / Board | C-01…C-22 (22 defined, 21 active; C-11 deferred) with 7 domain, owner, as-is/to-be maturity, AP citations | `business_capability_map` |
| **Value Stream** | Board | VS-01…VS-03 + ST-01…ST-14 (stages are `value_stream` elements `meta.key='st-xx'`, `composition`/`flow`); COA-01…COA-07 realised by capabilities | `value_stream_map` |
| **Benefits / Outcome** | Owner / Board | capability / value stream → outcome → goal; `benefit_profile` bindings; `benefits.trace` unlinked reporting | `benefits_diagram` |
| **Implementation & Migration** | Board | plateaus, waves and units (P-U#/C-U#/DU4) mapped to capabilities/outcomes; `project_context_diagram` for delivery | `implementation_migration_plan` (artefact), `project_context_diagram` |

  plus two **matrices** (slides 45, 47): a compliance overlay (per capability: AP conformance, open waivers, compliance level) and a traceability matrix (C-ID × VS stage × GO/OUT × AP × consumer, currently text in §3b). **PROPOSED:** add the view set and metadata to C-U9/C-U6 acceptance and validate each against the 30-kind/11-relationship profile.

### B. ADM Phase B gaps

- **Source grounding.** Phase B (Business Architecture) deliverables are: architecture terminology and definitions (separate terminology register); architecture process — adapted ADM and RCDA; stakeholder viewpoints and views; architecture framework (TOGAF and RCDA); RACI accountability matrix; architecture performance metrics and KPIs; governance framework and escalation (`03-sources/01` slides 4, 42; `03-sources/02` slide 42).
- **GAP — capability↔stage matrix:** §4B's Phase B row names a "capability↔stage matrix", but no matrix content exists in the package; §3b gives VS stages per C-ID in text only. **PROPOSED:** publish a typed capability×stage matrix artefact (two-axis matrix, slides 45, 47) after sign-off.
- **GAP — Business-layer elements:** no Business-layer elements exist in the programme model — `03-data-architecture-evolution.md` §3.1 lists Motivation 7 kinds + Strategy 4 kinds only, and C-U9 lists the Motivation spine + Strategy elements; `business_service`, `business_process`, `business_function`, `business_actor`/role are absent (the draft `capability-model.md` has 17 business services / 44 application services as a starting inventory). **PROPOSED:** if Phase B is claimed in full, author the Business-layer minimum and bind services to capabilities; otherwise state that Phase B is scoped to the capability map + value streams.
- **GAP — other Phase B deliverables:** no terminology register (the pack's glossary is a repo schema glossary, not this pack's vocabulary), no adapted ADM/RCDA process design, no stakeholder viewpoints/views (§A above), no KPI set; RACI (C-06) and governance (C-19) exist. **PROPOSED:** close after owner sign-off as a Phase B package; not decided here.


---

# ===== FILE: 00-decisions/03-data-architecture-evolution.md =====

# Conveyor data architecture — as-is → to-be evolution (AP-01…AP-20 · C-01…C-22 · Motivation/Strategy)

**Authority:** architecture authority acting on the owner's delegated decision; formal adoption of the principle catalogue, capability catalogue and domain vocabulary stays the owner's (§8). **Evidence:** re-verified at `origin/main` = `719bff5352` (2026-12-19); line citations were originally measured at `d1e3b86951` (2026-12-18) and are to be refreshed at issue pickup (NT-1); no live DB queried; no code or migration written. **Inputs (package-relative):** `00-decisions/01-principles-authoritative.md` (PF-1 v5, AP-01…AP-20), `00-decisions/02-capability-catalogue-decision.md` (C-01…C-22, 7 domains), `01-prior/01-strategy-motivation-report-plan.md` (hybrid `models.*` + `trace_link`, CU0–CU8). **Labels:** BUILT / SEED / CLAIMED / PROPOSED / UNVERIFIED.

## 1. Decision summary

**The target data architecture is one Postgres record DB with one Motivation/Strategy graph in `models.*`, existing typed rows authoritative and bound by `trace_link`, `architecture_artifact` as the ADM deliverable layer, and the 296-table catalogue (`data-entities.json`) + governance rows (`data-governance.json`) regenerated after every schema change.** No new table is added: the three decisions are materialised by widening existing rows/columns, one vocabulary data move, seeded catalogue rows, live governance actions and committed hash-bound mirrors. The evolution is two expand-only migrations (**`0226`** join anchors; **`0227`** capability-domain 9→7), one later contract migration (**`0228`**, drop `business_capability`), code-only trace-end and Board-subject changes, seeded contents (PF-1 v5 artefact, the 22-defined / 21-active catalogue C-01…C-22, the programme model) and data-catalogue/governance/document projections. **Migration ids renumbered from proposed `0217`–`0219`: next free ids after main `0225` and memory-lane `0217`–`0222`; re-check `migrations/README.md` at pickup (MF-1).**

- **Schema:** `0226` adds nullable scope anchors to `model` (`programme_id`, `portfolio_id`), `strategy_set` (`programme_id`, `portfolio_id`) and `campaign` (`programme_id`, `project_id`, `strategy_set_id`) with **tenant-composite FKs** (`(tenant_id, x)` → `(tenant_id, id)`), adds `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio` (expand-only), and makes `model_project_fk` composite; at-most-one CHECKs and partial indexes. `0227` replaces the nine `capability_domain` codes with **seven seeded per-tenant default codes** (tenant-editable labels and extension; no CHECK freezing the code set), remaps every `capability.domain_id` (9→7; `operations`→`organisation_governance`), deletes the legacy nine rows only when no capability references them and replaces the default-domain trigger function so it ensures the seven defaults only.
- **Code-only (no migration):** `trace_link::END_TYPES` 10→18 (adds `model_element, benefit_profile, programme, capability, value_stream, nonfunctional_requirement, strategy_set, campaign`; the table has **no** from/to CHECK — widening is Rust-only), `board_decide` `subject_kind='model'`, model-backed artefact validation, `campaign.get|list`, `benefits.trace`, `capabilities.portfolio`, benefit text-ref resolution.
- **Contents:** PF-1 v5 as `architecture_artifact(artifact_kind='principles_catalog')` + 20 entries AP-01…AP-20 + snapshot `docs/architecture/principles/catalogue.v5.json`; 7 default `capability_domain` rows per tenant; **21 active `capability` rows** C-01…C-10, C-12…C-22 (the seed file defines 22; C-11 DEFERRED, not seeded active) from NEW `seed/capability-catalogue.json` via a **changed create-only importer** (`CapabilityImport` extended with `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from the seed row; idempotent per-tenant seed import, not migration, not through the action envelope, not approval-gated `capabilities.publish`; **AP-03 + AP-12 bootstrap owner decision D-9 tied to the seed-file hash**); one published programme Motivation/Strategy model core (21 active capability + 3 value_stream + 14 stage + 7 course_of_action + 20 principle + motivation elements; C-U9) bound by `trace_link` (C-U6); `data-entities.json`, `data-architecture.md` §10/ERD regenerated by `--write` with authored column metadata.
- **Does NOT change:** no new per-kind Motivation/Strategy tables (drivers, goals, outcomes, resources, stages, COAs stay `model_element` rows); no second capability or value-stream store (one `capability` table, two usages; stages model-only; COA model-only); no FK rewrite of `benefit_link` text columns; no new tables at all; no new `trace_link` meta column or `architecture_artifact_entry` end; `seed/programme.json` stays frozen; `coverage.json` stays a gitignored build product; retired `scripts/build-programme-seed.py` is **not** resurrected.
- **Procedure + metric per change (AP-09):** every new column/row is named in §3.4 with the existing or new procedure that reads it (`campaign.get|list`, `benefits.trace`, `capabilities.portfolio`, `models.traceability`, `architecture.phases_advance`, `scripts/ci/check-principles.py`); nothing is stored for a reader that does not exist.

## 2. As-is data architecture (verified at `origin/main`)

| Entity (table; migration) | Verified state | Owner / class / retention | Gap blocking the three decisions |
|---|---|---|---|
| `model`, `model_element`, `model_relationship`, `model_view`, `view_object`, `view_connection`, `model_validation_run` (`0009`) | 7 tables, FORCE RLS; `model` has `project_id` only (`0009:41-59`); `model_element.kind` free text validated by profile 30 kinds/11 rels; `models.publish` freezes graph to `revision` with `content_hash`; `models.traceability` already counts `model_element` trace ends (`store/src/model.rs:1353-1364`) | architecture / conveyor-architecture-data-owner / internal / tenant-lifetime | no `programme_id`/`portfolio_id` anchor; `trace_link` cannot write a `model_element` end; no programme Motivation+Strategy model |
| `architecture_artifact`, `_entry`, `_link` (`0054`) | `artifact_kind` includes `principles_catalog` (`0054:26,153`); entries `axis_a/axis_b/value` unique; `artifacts_create` requires `project_id` + `artifact_type_id` (`actions/architecture.rs:468-481`); `_link` is artefact↔artefact only (`0054:222-237`); `architecture_artifact` has no model binding check | architecture / conveyor-architecture-data-owner / internal / tenant-lifetime | PF-1 v5 entries/snapshot absent; `meta.model_id/graph_hash` unvalidated; Board cannot decide `subject_kind='model'` (`store/architecture.rs:2390-2401,2627-2643`) |
| `capability`, `capability_agent`, `capability_knowledge`, `capability_relation`, `capability_autonomy` (`0020`, `0187`, `0188`, `0189`) | `capability` (`0020:16-31`) + `portfolio_id` and `domain_id` NOT NULL; `parent_id` nullable (`0187:31-44`, `0188:66-68`); `code` unique per tenant; `meta` free jsonb; `capabilities.publish` requires human gate (`capabilities.rs:382-426`); `seed/capability.json` has 20 agent codes (note says "18") | inference / conveyor-inference-data-owner / confidential / tenant-lifetime | no business catalogue rows (22 defined / 21 active target); no `meta.catalogue_id`; `business_capability` still in schema (`data-architecture.md:328`) and mapped by `framework_targets.rs:32` + `seed/output-standard.json` concept `business_capability` (re-point to `capability`), asserted by `crates/actions/tests/safe_work_items.rs:639-643` and matched by `scripts/check-data-architecture.py:112` (re-point list SF-3) |
| `capability_domain` (`0188`) | 9 codes `content, website, marketing, sales_crm, fulfilment, conversation, research, money, operations` (`0188:42-56`); `DOMAIN_CODES` 9 (`capability_domain.rs:21-31`); trigger `ensure_capability_default_domain` inserts 9 and picks `operations` (`0188:74-102`); store fallbacks also `operations` (`capability.rs:503-504,758-760`); provisioning starters use 9 codes (`provisioning.rs:54-140`) | inference / conveyor-inference-data-owner / internal / tenant-lifetime | 9-code third vocabulary ≠ 7 L1 default domains; trigger and store default hardcode it (C-U1 makes the 7 seeded per-tenant defaults tenant-editable and remaps `operations`→`organisation_governance`) |
| `value_stream` (`0144`), `value_stream_budget`, `strategic_theme` (`0147`) | portfolio-scoped `key/name/meta`, flat, no stages (`0144:16-34`); `programme.value_stream_id`; `strategic_themes.*` portfolio tag, no links | delivery / conveyor-delivery-data-owner / internal, confidential / tenant-lifetime | ArchiMate VS-01…VS-03 + 14 stages not rows/model; SAFe row unlinked to model element |
| `stakeholder_profile` (`0044`) | programme/project-scoped text analysis + `benefits`/`disbenefits` jsonb (`0044:377-401`) | delivery / conveyor-delivery-data-owner / internal / tenant-lifetime | no model element binding (SH-01…SH-08) |
| `governed_asset` (`0002`, final kind CHECK `0136:16-26`), `revision` | kinds include `principle`, `requirement`; lifecycle + history; `principles.*`/`requirements.*` actions; `principles.list` returned no PF-1 rows (claims.json:781, 2026-12-18) | architecture / conveyor-architecture-data-owner / confidential / tenant-lifetime | no PF-1 v5 mirror/guard; `principle` elements only in P0 snapshot (`p1…p10`) |
| `benefit_profile`, `benefit_link`, `benefit_measurement`, `benefit_transition`, `benefit_dependency`, `governed_asset_benefit_binding` (`0044`, `0089`, `0136`) | `benefit_link` (`0044:314-335`): `output_ref`, `capability_ref`, `operational_outcome`, `strategic_objective` are **TEXT NOT NULL** with five-level CHECK; `benefit_profile.capabilities` jsonb; no link to a model element or capability row | benefits / conveyor-benefits-data-owner / internal (profile confidential) / tenant-lifetime | benefit map documentary only; no `benefits.trace`; no outcome-element binding |
| `strategy_set`, `strategy_claim`, `strategy_brand_fact`, `strategy_brand_identity` (`0200`) | `subject` free text, `document_id` FK, no programme/portfolio/capability/goal anchor (`0200:14-38`); `UNIQUE (tenant_id, id)` exists (`0200:37`); per-claim and brand-identity approvals only | knowledge / conveyor-knowledge-data-owner / internal / tenant-lifetime | unlinked from spine; no set-level scope anchor |
| `campaign`, `lead`, `sales_transition` (`0208`), `lead_qualification`, `lead_handover` (`0212`) | `campaign` has `name, brief, accountable_seat, status, lead_card_id` only (`0208:13-30`), no programme/project/strategy_set; no `campaign.get\|list` action | work / conveyor-work-data-owner / internal / tenant-lifetime | cannot tie campaign realisation to COA/strategy set/programme |
| `trace_link` (`0002:303-315`) | polymorphic `(from_type,from_id,to_type,to_id,kind)`, only `kind` has a CHECK; unique edge per `(tenant, from, to, kind)`; **append-only in place (UPDATE revoked; `trace_links.delete` action allows delete+recreate)**, FORCE RLS; `END_TYPES` 10 (`trace_link.rs:40-51`), `end_table` 10 arms (`:168-182`); `models.traceability` reads `model_element` ends that cannot be written | architecture / conveyor-architecture-data-owner / internal / permanent | no `model_element` or operational ends; table has no CHECK to alter — widening is code-only |
| Data catalogue + governance (`data-entities.json` v2, `data-governance.json`, `master-data.json`, `0210`, `0211`) | catalogue: 296 entities, 13 contexts, 1471 glossary terms (at `origin/main`; 1466 at `d1e3b86951`), 13 allowlist tables (`data-architecture.md:276`); `data-governance.json`: 16 ownership, 5 classification, 12 retention rows mirrored by `0210`; `master-data.json`: 19 entities incl. `capability`, 11 matrix rows, 3 crosswalk; 3 data-quality tables (`0211`); `check-data-architecture.py --check` refuses any undescribed column (`:1329-1403`), wired `design-pack.sh:194-195`, `ci-public.yml:1055-1058` | architecture / context owners / mixed / mixed | new columns start with empty authored fields; `business_capability` row stale after `0228`; `build-programme-seed.py` retired by design (`seed_programme.rs:5-7`, `publish-data.sh:413`); `coverage.json` is a gitignored build product (`.gitignore:45-47`, `scripts/build-coverage.py --check`, `scripts/ci/build-design-pack.sh`) |

**Target entity/relationship model (Mermaid).** Solid = existing table or new column; `trace_link` is the one polymorphic join (no FK); stages are `value_stream` elements (BIZBOK mapping), COA model-only.

```mermaid
erDiagram
  tenant ||--o{ portfolio : scopes
  portfolio ||--o{ programme : holds
  programme ||--o{ project : delivers
  portfolio ||--o{ value_stream : "SAFe row (0144)"
  programme ||--o{ benefit_profile : measures
  benefit_profile ||--o{ benefit_link : "text refs resolved by benefits.trace"
  portfolio ||--o{ model : "portfolio_id (new, 0226)"
  programme ||--o{ model : "programme_id (new, 0226)"
  project ||--o{ model : "project_id"
  model ||--o{ model_element : contains
  model_element ||--o{ model_element : "parent_element_id"
  model ||--o{ model_relationship : "11 profile kinds"
  model ||--o{ model_view : renders
  model_element }o--o{ trace_link : "model_element end (new code)"
  capability }o--o{ trace_link : "row <-> element meta.key=c-xx"
  value_stream }o--o{ trace_link : "SAFe row <-> vs-xx element"
  benefit_profile }o--o{ trace_link : "outcome element -> profile"
  strategy_set }o--o{ trace_link : "derives -> goal element"
  campaign }o--o{ trace_link : "realises -> coa-xx element"
  project }o--o{ trace_link : "realises -> capability"
  architecture_artifact ||--o{ architecture_artifact_entry : "AP-01..AP-20 entries"
  architecture_artifact ||--o{ architecture_artifact_link : "derivation / realization"
  model_element ||--o{ architecture_artifact : "meta.model_id/view_id/graph_hash"
  capability_domain ||--o{ capability : "7 L1 default domains (0227)"
  capability ||--o{ capability_agent : "one definition, two usages"
  portfolio ||--o{ strategy_set : "portfolio_id (new, 0226)"
  programme ||--o{ strategy_set : "programme_id (new, 0226)"
  strategy_set ||--o{ campaign : "strategy_set_id (new, 0226)"
  programme ||--o{ campaign : "programme_id (new, 0226)"
  project ||--o{ campaign : "project_id (new, 0226)"
```

## 3. Target data architecture (conceptual + logical)

### 3.1 The Motivation/Strategy graph in `models.*` (one model, no per-kind tables)
- **One `model` row per scope**: `language='archimate'`, `language_version='3.2'`, anchored by **at most one** of `project_id | programme_id | portfolio_id` (CHECK `num_nonnulls(...) <= 1`, matching expand-only nullable anchors); the conveyor programme model is `programme_id`-anchored, title "conveyor programme Motivation & Strategy".
- **Elements (existing 30-kind profile; canonical key in `model_element.meta.key`, human label in `name`)**: Motivation 7 kinds — `stakeholder` SH-01…08, `driver` DR-01…10, `assessment` AS-01…08, `goal` GO-01…12, `outcome` OUT-xx (including OUT-04, OUT-07, OUT-10), `requirement` RQ-01…14 (constraints = `requirement` tagged `meta.type='constraint'`), `principle` `ap-01…ap-20`; Strategy 4 kinds — `resource` RES-01…14, `capability` `c-01…c-10`, `c-12…c-22` (21 active; `c-11` only when M3 opens — catalogue defines 22), `course_of_action` `coa-01…coa-07`, `value_stream` `vs-01…vs-03` **and** stages `st-01…st-14` (profile has no `stage` kind — a stage is **not an ArchiMate kind**: each `ST-xx` is a `value_stream` element with `meta.key='st-xx'` by the §8.6 `meta.key` convention; BIZBOK maps Value Stream + Stage to `value_stream`, composed by `composition` and sequenced by `flow`). COPIES of capability/value_stream/principle/requirement/stakeholder are never stored as rows; the element is the graph representation and the typed row is authoritative.
- **Relationships (only the 11 profile kinds)**: `driver|assessment|principle -[influence]-> goal`; `outcome -[realization]-> goal`; `requirement -[realization]-> principle`; `resource -[assignment]-> capability`; `capability -[realization]-> course_of_action`; `capability -[serving]-> value_stream`; `value_stream -[composition]-> stage`; `stage -[flow]-> stage`; `value_stream -[realization]-> outcome`; `course_of_action -[realization]-> goal|outcome`; application/technology elements `-[realization]-> capability|principle`. No `restricts`; no `constraint` kind; Outcome stays Motivation.
- **Bindings**: `governed_asset(kind='principle'|'requirement')` ↔ element by **existing** `model_element.meta.governed_asset_id` (no duplicate `trace_link` pair); `stakeholder_profile` binds **only** by `model_element.meta.stakeholder_profile_id` when a row exists (there is no `trace_link` end for `stakeholder_profile`; the `nonfunctional_requirement` end is for NFR rows, not stakeholders — see §3.3), and a stakeholder element with no row states that.

### 3.2 PF-1 v5 principles — canonical artefact, model projection, binding
- **Canonical carrier (BUILT shape)**: `architecture_artifact(artifact_kind='principles_catalog', phase_code='preliminary', plateau='psa', project_id=PLATFORM)` v5 approved by the Architecture Board, superseding v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` with `replaced_by_id`; 20 `architecture_artifact_entry` rows `axis_a='AP-01'…'AP-20'`, `axis_b=<short name>`, `value={statement, rationale, implications, evidence, category, origin}`, plus `architecture_artifact_link` derivation/realization rows and a published document page; committed snapshot `docs/architecture/principles/catalogue.v5.json` (artefact id, version, entry uids, body hashes, crosswalk).
- **Projection**: 20 `principle` elements `ap-01…ap-20` in the model (and P0 `preliminary_psa.archimate.json` re-keyed) carry `meta.key='ap-NN'`, `meta.pf1_entry_uid`, `meta.pf1_version='v5'`, `documentation='PF-1 v5 AP-NN'`; `governed_asset(kind='principle')` holds **no** PF-1 duplicate (guard test); capability/requirement citations use `meta.principles: [{id:'AP-11', entry_uid:…}]` or model-element edges — **no entry-level `trace_link` end is added** (the table has no meta column and no reader needs a ninth end; PROPOSED decision D-8).
- **Why not in `governed_asset`**: `architecture_artifact` is the §8.1 governed form gates attach to; `governed_asset` is reserved for project-scoped requirements/principles, not the catalogue of record (AP-11 one record per fact).

### 3.3 Capability catalogue, value streams, COA, anchors, benefits
- **`capability_domain`** (per tenant, 7 L1 **seeded default codes**; tenants may relabel and extend, no CHECK freezes the code set): `strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`, `platform_tools` (labels "Strategy & architecture", "Programme & benefits", "Organisation & governance", "Delivery & operations", "Market & content", "Measurement & data", "Platform & tools"). The migration seeds these defaults for every tenant and remaps the nine legacy codes; tenant custom codes are left untouched; labels are editable via `capability_domains.update`; the trigger ensures defaults only.
- **`capability`** (per tenant): the catalogue defines 22 rows `code='C-01'…'C-22'`, of which **21 are seeded active** (`C-01…C-10`, `C-12…C-22`; **C-11 DEFERRED, not seeded active until M3 opens** — its ID/definition stay in the catalogue table as DEFERRED and are excluded from active rows/planning reads; AP-09 owner decision D-11), `label`, `description`, `portfolio_id` (from the seed row; tenant default portfolio), `parent_id NULL` (no speculative L3), `domain_id` resolved by the L1 code from the seed row, `status` per **AP-03 + AP-12 bootstrap owner decision D-9** (recommended: `draft`, then publish via `capabilities.publish`; or owner-approved seed exception tied to the seed-file hash), `meta={catalogue_id:'business', catalogue_version:'v1', owner_role, value_streams:[…], goals:[…], principles:[{id,entry_uid}], projects:[…], consumer, maturity:{as_is,to_be}}`. The 20 agent-capability rows (`seed/capability.json`) stay in the same table without `catalogue_id` — **one definition, two usages**. Binding to `model_element` `kind='capability'`, `meta.key='c-01'…'c-10'`, `'c-12'…'c-22'` (21 active), via `trace_link` kind `traces` (row → element), written through `trace_links.create`; **one-to-one uniqueness semantics enforced by test/constraint: exactly one active `traces` trace_link per capability row↔element, and unique `model_element.meta.key` per model**; a row or element without its partner is reported unbound, never auto-created.
- **Value streams**: `value_stream` elements `vs-01…vs-03` with 14 `value_stream` stage elements `st-01…st-14` composed/flowed; the SAFe `value_stream` row (portfolio-scoped) is bound to its element by `trace_link` `traces`; stages exist only in the model (no stage table). `strategic_theme` and `value_stream_budget` unchanged.
- **COA**: `course_of_action` elements `coa-01…coa-07`, model-only (no table); read by `benefits.trace` and `capabilities.portfolio` through `trace_link` (campaign → coa element `realises`) and model relationships (`capability -[realization]-> course_of_action`, `course_of_action -[realization]-> goal`). The COA/VS/stage/capability/Motivation/principle model core is published by **C-U9** (Wave 2) before strict `campaign.create` (C-U4) opens; C-U6 owns the campaign/benefit/strategy-set bindings, live authoring, committed mirror and binding-completeness check.
- **Scope anchors (PROPOSED)**: `model` (`programme_id`, `portfolio_id`), `strategy_set` (`programme_id`, `portfolio_id`, at most one), `campaign` (`programme_id`, `project_id`, `strategy_set_id`) — **all FKs tenant-composite** (`(tenant_id, x)` referencing `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio`/`strategy_set`), plus composite `model_project_fk`. Links: `strategy_set → goal element` `derives`; `campaign → course_of_action element` `realises` (written atomically inside `campaign.create`, which refuses a missing/foreign/unpublished COA → `404`/`422`); `project → capability` `realises` (delivery work packages stay projects).
- **Benefit link resolution (no FK rewrite, no new column)**: `benefit_link` text columns stay authoritative-until-resolved; `benefits.trace` resolves `capability_ref` to `capability.code` (`C-##`) and `strategic_objective`/`operational_outcome` to model element `meta.key`/`name` (`GO-##`, `OUT-##`), and reads the `model_element(outcome) -[realises]-> benefit_profile` trace edge; an unresolved ref is returned `unlinked[]`, never guessed. Seed `seed/programme-definition.json` stays frozen (resolution happens at read time, CU8).
- **Ownership/lifecycle/retention**: table owners unchanged (`conveyor-architecture-data-owner` for `model*`/`architecture_artifact*`/`governed_asset`/`trace_link`; `conveyor-inference-data-owner` for `capability`/`capability_domain`; `conveyor-delivery-data-owner` for `value_stream`/stakeholder; `conveyor-knowledge-data-owner` for `strategy_set`; `conveyor-work-data-owner` for `campaign`; `conveyor-benefits-data-owner` for `benefit_*`). Business accountability is carried in `capability.meta.owner_role` (C-01 SRO/BCM/PM; C-18 programme architect; C-19 Board; C-20 PM/architect; C-21 BCM; C-22 data owner/steward). Retention/classification inherited from the table (new columns `internal`, `tenant-lifetime`).

### 3.4 Canonical identifiers and AP-09 reader table

| Identifier | Canonical home | Key / FK | Named reader & metric (AP-09) |
|---|---|---|---|
| `C-01…C-22` (22 defined / 21 active seeded) | `capability.code` + `model_element.meta.key='c-01'…` (c-11 only at M3) | `capability(id)`, unique `(tenant_id, code)`; unique `model_element.meta.key` per model; **one active `traces` trace_link per capability row↔element** (constraint/test) | `capabilities.list\|get`; `capabilities.portfolio` (per C-ID: projects, contracts, benefits, evidence, VS stage); tranche review roll-up |
| `AP-01…AP-20` | `architecture_artifact_entry.axis_a` (PF-1 v5) + `model_element.meta.key='ap-01'…` | `(tenant_id, artifact_id, axis_a, axis_b)` unique; `architecture_artifact_link` | `architecture.artifacts_entries`, `phases_advance(preliminary)`, `scripts/ci/check-principles.py`; compliance review per AP |
| `VS-01…03`, `ST-01…14`, `COA-01…07` | `model_element` `value_stream` / `course_of_action`, `meta.key` | model-scoped; composition/flow/realization edges | `models.validate\|traceability\|gaps`; `benefits.trace`; `capabilities.portfolio`; `campaign.create` validates COA element |
| `GO-xx`, `OUT-xx`, `DR-xx`, `AS-xx`, `RQ-xx`, `SH-xx` | `model_element` `meta.key` | model-scoped; typed rows bound via trace/meta | `benefits.trace`; `models.completeness`; tranche review |
| `model.programme_id/portfolio_id` | `model` (0226) | **tenant-composite** FK `(tenant_id, programme_id)`/`(tenant_id, portfolio_id)` → `programme`/`portfolio` `(tenant_id, id)`; composite `model_project_fk`; CHECK ≤1 with `project_id` | `models.create\|get\|list`; `campaign.create` COA validation; `architecture.phases_advance` model binding |
| `strategy_set.programme_id/portfolio_id` | `strategy_set` (0226) | **tenant-composite** FKs; CHECK ≤1; `strategy_set_tenant_id_key UNIQUE (tenant_id,id)` (`0200:37`) is the target; `UNIQUE (tenant_id,id)` added on `programme`/`project`/`portfolio` | `strategy.set_create\|set_get`; `benefits.trace` |
| `campaign.programme_id/project_id/strategy_set_id` | `campaign` (0226) | **tenant-composite** FKs; partial indexes (`programme`, `project`, `strategy_set`) | `campaign.create\|get\|list` (derived lead counts captured/qualified/handed-over); `capabilities.portfolio`; `benefits.trace` |
| `trace_link` new ends | `trace_link` code whitelist (`END_TYPES` 18) | `(tenant_id, from, to, kind)` unique; resolved in tenant | `trace_links.list\|view`, `models.traceability\|impact`, `benefits.trace` |
| `capability_domain` 7 default codes | `capability_domain.code` | unique `(tenant_id, code)`; tenant-editable labels and extension (default seed set only; no CHECK freezing code set); `capability.domain_id` NOT NULL | `capability_domains.list\|update`; `capabilities.list` domain filter |
| `data-entities.json` + `data-governance.json` | committed catalogue / governance rows | `--write` derived; authored metadata | `data.catalog_list\|get`, `data.glossary_list\|get`, `data.ownership_list`, `check-data-architecture.py --check`, `check-data-governance.py --check` |

## 4. Database structure changes (schema, proposed migrations)

**Ledger:** latest at `origin/main` `719bff5352` is `migrations/0225_autonomy_ceiling.sql`; ledger vector ends `(225, "autonomy ceiling")` (`migrate.rs:905-917`; `0223`–`0225` are main's own migrations — `0223_conversation_surface.sql`, `0224_project_request_intake.sql`, `0225_autonomy_ceiling.sql`; the proposed `0217`–`0219` became **`0226`–`0228`**); 216 `.sql` files (was `0216` / 213 at `d1e3b86951`). The memory lane `origin/issue/3044-memory-defects` holds `0217_active_memory.sql`…`0222_read_model_indexes.sql`, so `0217`–`0222` are taken. **Proposed ids renumbered to `0226`, `0227`, `0228` (from proposed `0217`, `0218`, `0219`): next free ids after main `0225` and memory-lane `0217`–`0222`; re-check `migrations/README.md` at pickup** — run `ls migrations | tail`, update `crates/store/src/migrate.rs` vector + `scripts/check-migration-ledger.py --check` (README:43-55). **Split justified:** `0226` (join anchors; independent; prerequisite for CU3/CU4) and `0227` (capability domain vocabulary + data remap; different stream/rollback) are separate expand migrations; `0228` is a contract migration for a later release.

### 4.1 `0226_strategy_architecture_join.sql` — expand-only, no new tables, no RLS change
```sql
-- Tenant-composite unique keys so every new FK carries tenant_id (FK checks bypass RLS).
-- strategy_set already has strategy_set_tenant_id_key UNIQUE (tenant_id, id) (0200:37).
-- Name collision check at 719bff5352: programme_tenant_id_key, project_tenant_id_key,
-- portfolio_tenant_id_key do not exist yet.
ALTER TABLE programme ADD CONSTRAINT programme_tenant_id_key UNIQUE (tenant_id, id);
ALTER TABLE project   ADD CONSTRAINT project_tenant_id_key   UNIQUE (tenant_id, id);
ALTER TABLE portfolio ADD CONSTRAINT portfolio_tenant_id_key UNIQUE (tenant_id, id);

ALTER TABLE model ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid;
ALTER TABLE model DROP CONSTRAINT model_project_fk;
ALTER TABLE model ADD CONSTRAINT model_project_fk
  FOREIGN KEY (tenant_id, project_id) REFERENCES project (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_portfolio_fk
  FOREIGN KEY (tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id);
ALTER TABLE model ADD CONSTRAINT model_scope_anchor_check
  CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1);
CREATE INDEX model_programme_idx ON model (tenant_id, programme_id) WHERE programme_id IS NOT NULL;
CREATE INDEX model_portfolio_idx ON model (tenant_id, portfolio_id) WHERE portfolio_id IS NOT NULL;

ALTER TABLE strategy_set ADD COLUMN programme_id uuid, ADD COLUMN portfolio_id uuid;
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_portfolio_fk
  FOREIGN KEY (tenant_id, portfolio_id) REFERENCES portfolio (tenant_id, id);
ALTER TABLE strategy_set ADD CONSTRAINT strategy_set_scope_anchor_check
  CHECK (num_nonnulls(programme_id, portfolio_id) <= 1);
CREATE INDEX strategy_set_programme_idx ON strategy_set (tenant_id, programme_id) WHERE programme_id IS NOT NULL;

ALTER TABLE campaign ADD COLUMN programme_id uuid, ADD COLUMN project_id uuid, ADD COLUMN strategy_set_id uuid;
ALTER TABLE campaign ADD CONSTRAINT campaign_programme_fk
  FOREIGN KEY (tenant_id, programme_id) REFERENCES programme (tenant_id, id);
ALTER TABLE campaign ADD CONSTRAINT campaign_project_fk
  FOREIGN KEY (tenant_id, project_id) REFERENCES project (tenant_id, id);
ALTER TABLE campaign ADD CONSTRAINT campaign_strategy_set_fk
  FOREIGN KEY (tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id);
CREATE INDEX campaign_programme_idx ON campaign (tenant_id, programme_id) WHERE programme_id IS NOT NULL;
CREATE INDEX campaign_project_idx ON campaign (tenant_id, project_id) WHERE project_id IS NOT NULL;
CREATE INDEX campaign_strategy_set_idx ON campaign (tenant_id, strategy_set_id) WHERE strategy_set_id IS NOT NULL;
```
All columns nullable, no defaults, no backfill; existing rows stay unanchored; the three tables are already `ENABLE + FORCE ROW LEVEL SECURITY` with `tenant_isolation` (`0009:207-243`, `0200:45-49`, `0208:33-37`) so no policy statement is added; `scripts/grants-runtime.sql` schema-wide grants cover columns (no grant in migration). Prior release reads/writes unchanged. **MF-3:** every new FK is tenant-composite (`(tenant_id, x)` → `(tenant_id, id)`) so a cross-tenant anchor id is refused by the constraint, not only by action validation; `programme_tenant_id_key`/`project_tenant_id_key`/`portfolio_tenant_id_key` names were verified free at `719bff5352` (the existing unique keys are `programme_tenant_name_key`, `project_tenant_key_key`, `portfolio_tenant_key_key`/`portfolio_tenant_name_key`), and `strategy_set_tenant_id_key` is reused (`0200:37`). `model_project_fk` is dropped and re-added composite against `project (tenant_id, id)` (the migration asserts no existing cross-tenant `model.project_id` row). `model_scope_anchor_check`, `strategy_set_scope_anchor_check` and the campaign partial indexes are kept; `campaign_project_idx` is added because `campaign.project_id` now has an FK (audit §5 AP-09 note).

### 4.2 `0227_capability_domain_vocabulary.sql` — default-vocabulary data move + trigger function (no CHECK exists on `capability_domain.code`, only regex `0188:20`)
- `CREATE OR REPLACE FUNCTION ensure_capability_default_domain()` ensures the seven **default** codes (`ON CONFLICT DO NOTHING` — tenant relabels/extra codes survive) and selects `organisation_governance` (trigger attachment unchanged); it **ensures defaults only** and never replaces or freezes the tenant's code rows; failure rolls the transaction back.
- Data move in the 0187/0188 pattern (`0187:20-22`): `ALTER TABLE capability NO FORCE ROW LEVEL SECURITY; ALTER TABLE capability_domain NO FORCE ROW LEVEL SECURITY;` then
  1. `INSERT INTO capability_domain (tenant_id, code, label) SELECT t.id, d.code, d.label FROM tenant t CROSS JOIN (VALUES …7…) AS d(code,label) ON CONFLICT (tenant_id, code) DO NOTHING;`
  2. `UPDATE capability c SET domain_id = nd.id FROM capability_domain old JOIN capability_domain nd ON nd.tenant_id = old.tenant_id AND nd.code = CASE old.code WHEN 'content' THEN 'market_content' WHEN 'website' THEN 'market_content' WHEN 'marketing' THEN 'market_content' WHEN 'sales_crm' THEN 'market_content' WHEN 'fulfilment' THEN 'delivery_operations' WHEN 'operations' THEN 'organisation_governance' WHEN 'conversation' THEN 'platform_tools' WHEN 'research' THEN 'measurement_data' WHEN 'money' THEN 'measurement_data' END WHERE c.tenant_id = old.tenant_id AND c.domain_id = old.id AND nd.code IS NOT NULL;`
  3. `DELETE FROM capability_domain d WHERE d.code IN ('content','website','marketing','sales_crm','fulfilment','conversation','research','money','operations') AND NOT EXISTS (SELECT 1 FROM capability c WHERE c.domain_id = d.id);` (legacy 9 rows are deleted only when no capability references them; tenant-added custom codes are never in this list and are left untouched)
  4. `ALTER TABLE capability FORCE ROW LEVEL SECURITY; ALTER TABLE capability_domain FORCE ROW LEVEL SECURITY;`
- **Code in the same PR:** `capability_domain.rs:21-31` `DOMAIN_CODES` becomes the 7-code **default seed set** (`strategy_architecture`, `programme_benefits`, `organisation_governance`, `delivery_operations`, `market_content`, `measurement_data`, `platform_tools`); `capability.rs:503-504,758-760` default fallback `"operations"` → `"organisation_governance"` (or the tenant's first domain by code if `organisation_governance` is absent); `provisioning.rs` `STARTER_CAPABILITIES[].domain` mapped to the 7 codes (`content`/`website`/`marketing`/`sales_crm`→`market_content`; `fulfilment`→`delivery_operations`; `conversation`→`platform_tools`; `research`/`money`→`measurement_data`; the `operations_governance` starter's `operations` domain→`organisation_governance`, its code unchanged); no CHECK freezes the code set; labels tenant-editable via `capability_domains.update`; comments/tests. Rollback: the prior release's `ensure_capability_domains_tx` lazily re-inserts its nine codes, so it stays runnable.

### 4.3 `0228_drop_business_capability.sql` — contract, later release only (non-additive)
`DROP TABLE business_capability;` after one release in which no code reads it (retired in code at `0187:5-8`; actions asserted absent `capability_merged.rs:168-175`). Requires the **full re-point list**: `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability` implementation → `capability`, **`crates/actions/tests/safe_work_items.rs:639-643`** (asserts the `business_capability` table comment and `obj_description('business_capability'::regclass…)`), and **`scripts/check-data-architecture.py:112`** (`^business_capability$` delivery-context regex) — in C-U0/DU4 — and `data-entities.json --write` (entry disappears, table count 295). `backward_compatible=false` → deploy rollback plan names `restore_path` (README:25-37). **Not** changed: `capability_tenant_code_key UNIQUE (tenant_id, code)` stays tenant-unique (portfolio-scoped codes rejected now — AP-09, no reader needs them).

### 4.4 Code-only changes (no migration)
- **`trace_link` end types** (`store/src/trace_link.rs:40-51,168-182` + error strings + tests): add `"model_element" => "model_element"`, `"benefit_profile" => "benefit_profile"`, `"programme" => "programme"`, `"capability" => "capability"`, `"value_stream" => "value_stream"`, `"nonfunctional_requirement" => "nonfunctional_requirement"`, `"strategy_set" => "strategy_set"`, `"campaign" => "campaign"`. `END_TYPES` 10→18. **No migration and no CHECK change** — `trace_link` (`0002:303-315`) constrains only `kind`; `from_type`/`to_type` are free text validated by Rust. Update `lineage.rs` if its end map is enumerated; keep `models.traceability` counts as-is.
- **Board subject `model`** (`store/src/architecture.rs:2390-2401,2627-2643`): add `"model" => Some("model")` and the validation arm; no schema CHECK exists; decision evidence names the published `revision.content_hash`.
- **Model-backed artefacts** (`actions/architecture.rs:408-575`, `phases_advance:2207-2254`): validate `meta.model_id/view_id/graph_hash` against the published `revision`; refuse `422 artifact_model_unpublished|artifact_model_stale|artifact_view_mismatch`; unbacked artefacts report `model_binding: unbacked`; phase advance refuses a stale bound mandatory artefact (CU2).
- **Strategy/campaign**: `strategy.set_create|set_get` fields `programme_id`, `portfolio_id`; `campaign.create` inputs `programme_id`, `project_id`, `strategy_set_id`, `course_of_action_element_id` with tenant/kind/published validation and atomic `trace_link campaign→model_element` (`realises`); NEW `campaign.get|list` with derived lead counts; strict refusal when anchors/COA missing (pre-prod forward-only).
- **Reads**: `benefits.trace` (outcome→goal→driver→principle→capability→VS→campaign path; `unlinked` stated); `capabilities.portfolio` (C-ID → projects, contracts, benefits, evidence, VS stage over existing tables + trace links); benefit text-ref resolver (CU8).
- **Seed import**: `store::seed` reads embedded `seed/capability-catalogue.json` in `seed_catalogue` (called by `migrate --seed`, `apps/server/src/main.rs:988-989`) via a **changed importer**: extend `CapabilityImport` (`crates/store/src/capability.rs:290-301`, today only code/label/description/status/meta) with `domain` and `owner_role` (portfolio default from the seed row); change `import_capability_tx` (`:740-808`, today an upsert: `ON CONFLICT DO NOTHING` insert `:767` then UPDATE on diff `:790-808`, hard-coding default portfolio `:753` and domain `"operations"` `:758-760`) to **write create-only per `(tenant_id, code)` (`ON CONFLICT DO NOTHING`)** so tenant edits survive re-seed and existing capability rows are not overwritten, with domain/portfolio taken from the seed row; idempotent. It imports the **21 active** catalogue rows (C-01…C-10, C-12…C-22; C-11 excluded until M3; file defines 22). This is a **direct store write (not via the action envelope)**, so `capabilities.publish` is **not** used for seed (human gate at `capabilities.rs:382-426`) and both the AP-03 publish-gate bootstrap and the **AP-12** action-envelope bootstrap sit together in owner decision D-9 (tied to the seed-file hash); row status follows D-9 (recommended: `draft`, published via `capabilities.publish`; or a recorded owner-approved exception to seed active).

## 5. Contents changes (rows, seeds, scripts, governance acts)

| Content | Kind | What must exist / action |
|---|---|---|
| PF-1 v5 `architecture_artifact` + 20 entries + links + page | **live governance acts** (not migration) | `architecture.artifacts_create` (PLATFORM project, `artifact_type_id` of `principles_catalog`, entries AP-01…AP-20) → Board `architecture.artifacts_approve` → `artifacts_supersede`/`retire` v4 `01a26a20-…` with `replaced_by_id` → `architecture_artifact_link` derivation/realization → re-authored page through `documents.publish` |
| `docs/architecture/principles/catalogue.v5.json` + `docs/evidence/architecture-links/principles-v5-reissue.md/.measure.json` | **data PR** (new snapshot + receipt) | artefact id/version, 20 entry uids, body hashes, crosswalk; receipt asserted by receipt test (principle P-U1/P-U3) |
| 7 default `capability_domain` rows per tenant | **migration data** (`0227`) + lazy ensure (7 default codes) for new tenants | defaults inserted for every `tenant` row (`ON CONFLICT DO NOTHING`; tenant custom codes preserved); existing tenant capabilities remapped (`operations`→`organisation_governance`); legacy nine deleted only when unreferenced; labels tenant-editable |
| `seed/capability-catalogue.json` → 21 active `capability` rows per tenant (file defines 22; C-11 DEFERRED) | **seed file + data PR** (import path), not migration | NEW file: `code,label,description,domain,owner_role,value_streams,goals,principles,projects,consumer,status` for C-01…C-10, C-12…C-22 (C-11 catalogue-only DEFERRED); imported by `seed_catalogue` through the **changed create-only importer** (`CapabilityImport` + `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`) for `nonagentic` and every active tenant; direct store write (AP-12 bootstrap with AP-03 in D-9, seed-file hash); `meta.catalogue_id='business'`; status per D-9; fix `seed/capability.json` `source_note` 18→20 |
| Programme Motivation/Strategy model core (tenant `nonagentic`; C-U9) | **live governance acts** (models actions) + **data PR** mirror | `models.create` (programme anchor) → `model_elements.create` (21 active C — C-11 excluded until M3, 3 VS, 14 ST, 7 COA, 20 AP, DR/AS/GO/OUT/RQ/SH) + `model_relationships.create` + `model_views.*` → `models.validate` → `models.publish` (content_hash); no campaign/benefit bindings yet |
| Programme model binding + mirror (tenant `nonagentic`; C-U6) | **live governance acts** + **data PR** mirror | `trace_links.create` bindings (21 active capability, 3 VS, project→capability, outcome→benefit_profile, strategy_set→goal, campaign→COA; one active `traces` per capability row↔element; unique `meta.key` per model) → model-backed Phase A/B artefacts (`driver_goal_objective`, `business_capability_map`, `stakeholder_map`, `requirements_catalog`) Board-approved → `architecture.phases_advance(b)` → committed mirror hash-bound to the published revision (DU6) |
| Committed model snapshot | **data PR** (new) | `docs/architecture/programme/models/programme_strategy.archimate.json` + `manifest.json` carrying `model_id`, revision `seq`, `content_hash`; check enforces mirror hash = published revision (DU6) |
| `docs/design/architecture/data-entities.json` + `data-architecture.md` §10 + ERD + `architecture.js` | **data PR** (regenerated) | after `0226`/`0227`/`0228`: `python3 scripts/check-data-architecture.py --write`; author `definition`, `glossary_term` (existing terms `programme_id`, `portfolio_id`, `project_id`, `strategy_set_id`), `owner`, `classification` (`internal`), `retention_class` (`tenant-lifetime`) on every new column; commit generated blocks; `--check` green |
| `data-governance.json` | **no change required** | context/domain ownership rows already cover `architecture`, `knowledge`, `work`, `inference`, `delivery`; new columns carry no personal data; `check-data-governance.py --check` stays green (new tables: none) |
| `master-data.json` | **no change** | `capability` entity (natural key `tenant_id, code`, SoR conveyor) unchanged; models are not master data |
| `capability-model.md`, `programme-architecture.md`, SPEC §3/§8.2/D79 | **data/docs PRs** (from C-U0/C-U2 decisions) | projection wording; C-18…C-22 + 7 domains; delete `business_capabilities.*` (`capability-model.md:199`); §8.2/D79 one definition two usages |
| `coverage.json` / `build-programme-seed.py` | **decision, no data change** | `coverage.json` is a gitignored build product (`.gitignore:45-47`, `scripts/build-coverage.py:1-39`; `scripts/ci/build-design-pack.sh` runs/checks it via `--check`); `build-programme-seed.py` is retired by design (`seed_programme.rs:5-7`, `publish-data.sh:413`) — re-point stale evidence paths to `crates/store/src/seed_programme.rs`, `scripts/build-coverage.py --check`, `scripts/audit-programme-conformance.py` (DU5) |

## 6. As-is → to-be evolution and sequencing

| Phase / units | Schema change | Content change | Doc/spec change | Acceptance check |
|---|---|---|---|---|
| **0 — Authority & reconciliation** (principle P-U1; capability C-U0/CU0; DU5; owner decisions) | none | PF-1 v5 artefact + snapshot + receipt (live); capability-model projection data | SPEC §3 projection; §8.2/D79 one definition two usages; `programme-architecture.md` §2/§4; `capability-model.md` projection; evidence-path re-point (retired `build-programme-seed.py`) | `check-principles.py`; receipt test; `check-p0-notation.py`; `build-coverage.py --check`; owner decision row |
| **1 — Graph bridge & join schema** (C-U2/CU1 trace ends; DU1 `0226`; DU2 `0227`; C-U3/CU2 model binding) | `0226` composite tenant anchors; `0227` 7 default domains + remap; code-only END_TYPES 18; board `model` | 7 default domains per tenant; legacy 9 deleted when unreferenced; `principles_catalog` v5 keys | `data-architecture.md` §10 + ERD; `capability-model.md` domain table | `check-migration-ledger.py --check`; preflight; `trace_link` end tests; capabilities tests; `check-data-architecture.py --check`; composite-FK foreign-tenant tests |
| **2 — Catalogue, model core, strategy join** (C-U1/DU3 seed; **C-U9 model core**; C-U4/CU3 campaigns; C-U5/CU4 `benefits.trace`; CU8 resolution; C-U7/CU6 skill) | none new | 21 active C rows (22 defined); published model core (COA/VS/ST/21 C/Motivation/AP) before strict campaign; anchors set on strategy sets/campaigns; trace links; `benefits.trace` reads resolved or `unlinked` | `capability-model.md` C-01…C-22 (21 active); skill allowlist | `capabilities.list\|get` 21 active rows + 7 default domains; campaign/benefit-trace tests (incl. `campaign_lead.rs` fixtures); skill allowlist test |
| **3 — Conveyor's own model bindings & mirror** (C-U6/CU7; DU6; CU5 console) | none | bindings of the published model to campaigns/benefits/strategy sets; 21+3+14+7+20 elements; model-backed Phase A/B artefacts; committed snapshot | architecture page; `data-architecture-review.md`/`data-maturity-roadmap.md` counts (296 tables) | `models.validate` 0 errors; `models.traceability` all 21 active bound; one active `traces` per row↔element; unique `meta.key` per model; `phases_advance(a,b)`; snapshot hash equals revision; Playwright spec |
| **4 — Contract** (DU4; after one release) | `0228` DROP `business_capability` | catalogue entry removed (295 tables) | SPEC §8.2/D79 already amended; `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability`, `safe_work_items.rs:639-643`, `check-data-architecture.py:112` re-point | migration apply; `check-data-architecture --check`; `framework_targets` test + output-standard concept check; rollback plan `backward_compatible=false` |
| **Parallel track** (PT-1 baselines BL-01…05; PT-2 100 contracts' compliance reviews) | none | measured baselines/compliance evidence only | — | benefit realisation claims require PT-1; linkage ≠ realisation |

**Supersession rules (never delete approved rows):** PF-1 v4 is superseded via `artifacts_supersede`/`retire` with `replaced_by_id` (v4 receipt/test kept); existing `architecture_artifact` rows without `meta.model_id` stay valid and report `model_binding: unbacked`; `capability-model.md` becomes a checked projection (draft doc); SPEC §3 becomes a checked projection; legacy `capability_domain` nine rows are vocabulary data (not approved artefacts) removed in `0227` only when unreferenced (tenant custom codes untouched); `business_capability` dropped only in `0228`; `seed/programme.json` and `seed/programme-definition.json` stay frozen; old `P#` citations are re-keyed only in new versions/documents (crosswalk is the record).

## 7. Candidate delivery units (BDD-ready skeletons; one issue = one branch = one PR)

**Unit prefixes:** `DU#` = this data architecture evolution; `C-U#` = capability catalogue decision (prior `CU#` aliases are crosswalked in `00-decisions/02-capability-catalogue-decision.md` §6 — they are not identity aliases); `P-U#` = principle decision.

**Merging rule:** where a unit is the data half of an existing decision unit, land it in that unit's issue/PR where practical; otherwise its own issue. All are PROPOSED; no issues created.

**Canonical mapping note (2026-12-19, post-review):** `06-final-review-readiness.md` §1 as amended (canonical set of 14 units; `04-consistency-audit.md` §9 MF-4; `INDEX.md`; `UNITS.md`) merges **DU1 → C-U4**, **DU2 + DU3 → C-U1**, **DU5 → P-U3** and **DU6 → C-U6**; only **DU4** (`0228`) remains a standalone canonical unit. The DU1–DU6 skeletons below are kept as the historical data-side acceptance detail for those units; the canonical unit ids govern issue splitting.

**DU1 — Strategy/architecture join anchors and catalogue registration (`0226`, renumbered from proposed `0217`; data half of C-U4/CU3).**
*As a programme manager, I want the model, strategy set and campaign rows to carry tenant-checked scope anchors and to be catalogued in the data architecture, so strategy realisation rolls up to the programme without an uncatalogued column.*
- `@verify=data-join-1` Given `0226` applied, when `model`, `strategy_set`, `campaign` are inspected, then the anchors exist nullable with **tenant-composite FKs** (`(tenant_id, x)` → `programme`/`project`/`portfolio`/`strategy_set` `(tenant_id, id)`), `programme_tenant_id_key`/`project_tenant_id_key`/`portfolio_tenant_id_key` `UNIQUE (tenant_id, id)` exist on `programme`/`project`/`portfolio`, `model_project_fk` is composite, partial indexes and at-most-one CHECKs exist, and `migrate.rs` ledger + `check-migration-ledger.py --check` are green.
- `@verify=data-join-2` Given existing rows, when the migration runs, then every row survives with NULL anchors and prior-release reads/writes still work (expand-only).
- `@verify=data-join-3` Given `data-entities.json`, when `check-data-architecture.py --check` runs, then every new column carries definition, glossary term, owner, classification and retention class and the generated §10/ERD are current.
- `@verify=data-join-4` Given a model with `project_id` and `programme_id` both set, when written, then the at-most-one CHECK refuses it (constraint violation, no row).
- `@verify=data-join-5` Given a foreign-tenant `programme_id`/`portfolio_id`/`project_id`/`strategy_set_id` on `model`, `strategy_set` or `campaign`, when written, then the composite FK refuses it (constraint violation, no row) even with RLS bypassed.
- DoD: `python3 scripts/check-migration-ledger.py --check` (exit 0); `python3 scripts/check-data-architecture.py --check` (exit 0); migration fixture test in `crates/store/tests` (incl. `foreign-tenant` constraint cases); preflight green. Depends: none (C-U2/CU1 for the trace write path). Merge into C-U4/CU3 if chosen.

**DU2 — Capability domain default vocabulary 9→7 (`0227`, renumbered from proposed `0218`; code, tests; extends capability C-U1).**
*As a programme architect, I want the seven L1 capability domains seeded as tenant-editable per-tenant defaults with every existing capability remapped, so the catalogue and capability agents speak one domain language without freezing conveyor's domains into tenants.*
- `@verify=data-cap-domain-1` Given a tenant with capabilities in the old nine domains, when `0227` runs, then `capability_domains.list` returns the seven default codes, every `capability.domain_id` is NOT NULL on a mapped domain, and no capability is lost (count before = after).
- `@verify=data-cap-domain-2` Given the corrected mapping (content/website/marketing/sales_crm→market_content; **operations→organisation_governance**; fulfilment→delivery_operations; conversation→platform_tools; research/money→measurement_data), when a row is read, then its capability sits in the mapped domain.
- `@verify=data-cap-domain-3` Given a capability inserted without `domain_id`, when the trigger fires, then the seven defaults are ensured (only where absent; tenant labels/custom codes preserved) and `organisation_governance` (or the tenant's first domain if absent) is chosen.
- `@verify=data-cap-domain-4` Given a prior-release lazy ensure or rollback, when it runs against the new schema, then it does not error (nine codes re-ensured idempotently).
- `@verify=data-cap-domain-5` Given a tenant with custom domain codes or a renamed default, when `0227` runs and the trigger fires, then the custom/renamed rows survive, legacy nine rows are deleted only when no capability references them, and no CHECK freezes the code set.
- DoD: migration fixture test with FORCE lifted/restored; `cargo test` names in preflight; preflight green. Depends: capability C-U0 (domain decision O-2).

**DU3 — Business capability catalogue seed and import (22 defined / 21 active; extends capability C-U1).**
*As a programme manager, I want the 21 active catalogue capabilities (C-01…C-10, C-12…C-22; C-11 DEFERRED) as tenant-scoped `capability` rows under the seven default domains with owner, VS, GO, AP and project links in `meta`, so the catalogue is the planning and reporting unit.*
- `@verify=data-cap-seed-1` Given `seed/capability-catalogue.json` (22 defined; C-11 DEFERRED) and an empty capability table for a tenant, when the seed import runs through the **changed importer** (`CapabilityImport` extended with `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from seed row; **direct store write, not via the action envelope**), then **21 active rows** C-01…C-10, C-12…C-22 exist with `meta.catalogue_id='business'`, domain and owner, and status per AP-03 + AP-12 bootstrap decision D-9 (`draft` if option (i) until published; `active` only under a recorded owner exception tied to the seed-file hash); a second run creates/updates nothing; C-11 is not seeded active.
- `@verify=data-cap-seed-2` Given a tenant that edited an existing C row, when the seed re-runs, then the existing row is **not overwritten** (create-only by `(tenant_id, code)` — the importer change replaces the current update-on-diff `import_capability_tx` at `crates/store/src/capability.rs:740-808`), and a row's domain/portfolio are not reset to `"operations"`/default.
- `@verify=data-cap-seed-3` Given C-11, when the catalogue is read, then it is present as DEFERRED (catalogue defines 22) but no active capability row exists and no fictitious consumer is claimed.
- `@verify=data-cap-seed-4` Given `seed/capability.json`, when read, then its `source_note` names 20 rows; the 20 agent-capability rows remain without `catalogue_id`.
- DoD: `seed` fixture test (create-only + domain-from-seed assertions); `capabilities.list|get` tests; preflight green. Depends: DU2.

**DU4 — Contract retirement of `business_capability` (`0228`, renumbered from proposed `0219`; extends capability C-U0/C-U1).**
*As a data owner, I want the retired duplicate table dropped after one release with the framework map and its tests/scripts re-pointed, so the record holds one capability definition.*
- `@verify=data-contract-1` Given the previous release no longer reads `business_capability`, when `0228` runs, then the table is absent and `check-data-architecture.py --write` removes its catalogue entry.
- `@verify=data-contract-2` Given the re-point list — `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability`, **`crates/actions/tests/safe_work_items.rs:639-643`** (table-comment/`obj_description('business_capability'::regclass…)` assertion) and **`scripts/check-data-architecture.py:112`** (`^business_capability$` regex) — when the SAFe concept map and checks are read, then the business capability concept implementation resolves to `capability`, not `business_capability`, and no test/script still requires the dropped table.
- `@verify=data-contract-3` Given the deploy plan, when it names `0228`, then it records `backward_compatible=false` with `restore_path`.
- DoD: migration apply on fixture; `check-data-architecture.py --check` (295 tables); `framework_targets` test + output-standard concept check + `safe_work_items` test + `check-data-architecture.py` run; preflight green. Depends: DU3 live in a release; C-U0 SPEC re-point.

**DU5 — Data-architecture evidence truth: retired programme-seed generator, coverage build product, snapshot checks.**
*As a programme architect, I want every evidence path in the data architecture to name a real generator or authority, so AP-16 computed truth is not claimed from a missing script.*
- `@verify=data-evidence-1` Given the repo, when `scripts/build-programme-seed.py` references in active evidence/principle-realization text are checked, then none remain; the evidence names `crates/store/src/seed_programme.rs`, `scripts/build-coverage.py --check`, `scripts/audit-programme-conformance.py` (all exist).
- `@verify=data-evidence-2` Given `.gitignore`, when the data review/SPEC §0.2 wording is read, then `docs/design/data/coverage.json` is stated as a gitignored build output verified by `build-coverage.py --check`, not a missing committed file.
- `@verify=data-evidence-3` Given `docs/design/architecture/data-architecture.md` and `data-architecture-review.md`, when read, then table counts match the generated physical catalogue (296 tables / 13 contexts) and no stale count remains.
- `@verify=data-evidence-4` Given a new snapshot file path cited as evidence, when the check runs, then every cited path exists at HEAD and any missing path fails named.
- DoD: `python3 scripts/build-coverage.py --check` (exit 0); `python3 -I scripts/check-data-architecture.py --check` (exit 0); `bash scripts/ci/tests/data_architecture_review.sh` (exit 0); preflight green. Depends: none.

**DU6 — Committed model mirror and binding-completeness check (extends C-U3/CU2, C-U6/CU7; built on the C-U9 model core).**
*As the owner, I want the committed programme model snapshot to hash-match the published model and every active catalogue row/element binding to be counted or reported unbound, with uniqueness enforced, so the model cannot silently drift from the record.*
- `@verify=data-mirror-1` Given a published model revision (C-U9 core), when the snapshot check runs, then the committed `manifest.json` `content_hash` equals the published revision `content_hash` and a mismatch fails named.
- `@verify=data-mirror-2` Given the published model, when `models.traceability`/the binding check runs, then all **21 active** capability rows (C-01…C-10, C-12…C-22; catalogue defines 22, C-11 DEFERRED not seeded) have **exactly one active `traces` `trace_link`** to their `c-xx` element and all 3 SAFe `value_stream` rows bind to `vs-xx`; zero unbound active rows is reported.
- `@verify=data-mirror-3` Given a missing binding, when the read runs, then it lists `unbound[]` with the C-ID/key and invents nothing.
- `@verify=data-mirror-4` Given model elements, when counted, then 21 active capability (C-11 excluded until M3), 3 value_stream, 14 stage, 7 course_of_action and 20 principle keys exist, and **`model_element.meta.key` is unique per model** (constraint/test); duplicate canonical keys fail named.
- `@verify=data-mirror-5` Given two active `traces` trace_links for one capability row/element pair, when the binding check runs, then it fails named (uniqueness semantics: one active `traces` edge per capability row↔element, enforceable by constraint/test).
- DoD: mirror check test + uniqueness test (one active `traces` per capability row↔element; unique `meta.key` per model) + `models.validate` 0 errors in the live receipt; preflight green. Depends: C-U2/CU1, **C-U9** (model core), C-U6/CU7, DU3.

## 8. Risks/guardrails and owner decisions

| Risk | How it bites | Guardrail |
|---|---|---|
| FORCE RLS backfill/remap under FORCE | Owner-run migration sees zero rows (0187:16-19, 0188:13-15), so remap would be a silent no-op | `0227` lifts FORCE on `capability`/`capability_domain` inside the transaction and restores it; migration fixture runs as non-superuser table owner; count assertion per tenant |
| 9→7 collapse & rollback | Multi-to-one mapping loses a domain link, re-domains `operations` wrongly, or breaks prior release | Corrected map (`operations`→`organisation_governance`); assert zero rows left on legacy ids; delete legacy rows only when unreferenced; tenant custom domain codes preserved; tenant-editable defaults (no CHECK freezing codes); prior release lazily re-ensures its nine codes; store default fallback changed in the same PR (two sites) |
| Expand/contract window | `0228` non-additive; `capability_tenant_code_key` kept tenant-unique | `0226`/`0227` nullable/additive; `0228` only after one release; rollback plan `backward_compatible=false`; `framework_targets.rs:32`, `seed/output-standard.json` concept `business_capability`, `safe_work_items.rs:639-643` and `check-data-architecture.py:112` re-pointed before drop |
| Polymorphic `trace_link` fidelity | No FK; wrong tenant or unknown type leaks or writes | Tenant resolution in same tx; 8 new ends get per-end tests (foreign → 404, unknown → 422); duplicate edge 409; bounded `view` unchanged, `list` covers new ends |
| Migration-ledger conflict | `0226`/`0227`/`0228` collide with concurrent merges (proposed `0217`–`0219` were already taken by the memory lane and main `0223`–`0225`) | Allocate ids at pickup; re-check `migrations/README.md`; renumber filename + `migrate.rs` vector; `check-migration-ledger.py --check`; never edit applied files |
| Seed vs live tenant drift | Re-seed overwrites tenant edits or duplicates C rows; current `import_capability_tx` updates on diff and hard-codes domain `"operations"` | Change importer: `CapabilityImport` gains `domain`/`owner_role`; create-only `ON CONFLICT DO NOTHING` by `(tenant_id, code)` so tenant edits survive; domain/portfolio from seed row; idempotent; tenant changes via `capabilities.update`; catalogue revision = new seed version; no global un-tenant table; direct store write recorded under AP-12 bootstrap with AP-03 in D-9 |
| Catalogue generator drift | New columns start with empty authored metadata; `--write` doesn't invent definitions | Each migration PR runs `--write` then authors definition/glossary/owner/classification/retention; `--check` red otherwise; never hand-edit generated blocks/ERD |
| Ownership confusion | `capability` is in `inference` context (inference owner) while carrying business catalogue | Keep table context/owner (AP-09); business owner in `meta.owner_role`; C-22 owns the data-architecture procedure; no second table |
| Governance theatre / unmeasured benefit | Board-approved model with no consequence; linkage ≠ realisation | Model-backed artefact validation + stale-hash phase refusal; campaign strict COA validation; `benefits.trace` outputs `unlinked`; PT-1 baselines required before any realisation claim |
| Entry-level principle trace | No `architecture_artifact_entry`/trace meta column exists | Cite AP via `capability.meta.principles` + element `meta.pf1_entry_uid`; `check-principles.py` resolves; do not claim entry-level `trace_link` |
| `principles.list` duplicate | A `governed_asset(kind='principle')` mirror could duplicate PF-1 | Guard/test refuses a PF-1 duplicate; if mirrored, bind by `meta.pf1_entry_uid` + hash |

**Owner decisions and formal sign-offs still required (recommendation in brackets):** **(D-1)** formal Board/owner sign-off + adoption date for the already-decided PF-1 v5 AP-01…AP-20 text/IDs (substance decided/delegated in P §1); whether DP-1…DP-13 fold in now or stay a crosswalked extension [crosswalked extension; adoption by Board]. **(D-2)** formal Board/owner sign-off + adoption date for the already-decided C-01…C-22, 7 L1 domains and one definition two usages (substance decided in C §3); `capability` keeps its existing context/owner [sign-off — O-1…O-4]. **(D-3)** `0227` deletes the nine legacy domain rows in-migration only when no capability references them vs hides them; tenant custom domain codes are left untouched [delete after remap when unreferenced; prior release re-ensures lazily]. **(D-4)** per-tenant catalogue seed create-only import (21 active rows) for every active tenant; other tenants instantiate their own; the 7 domains are platform defaults, tenant-editable [yes — O-3]. **(D-5)** `0226` anchors (tenant-composite FKs) + strict `campaign.create` (requires tenant strategy set, **published COA element from C-U9**, programme/project) + Board `subject_kind='model'` [yes — report decisions 3–6, O-6/O-7]. **(D-6)** `0228` timing (≥1 release after DU3) and keeping tenant-unique capability code [yes; drop `business_capability` only when prior release cannot run]. **(D-7)** `scripts/build-programme-seed.py` is retired — evidence re-pointed, not restored; `coverage.json` stays a build product [yes]. **(D-8)** no `architecture_artifact_entry` trace end / no trace meta column; AP citation via `meta.principles` + element meta [yes now; add end only if a reader names it]. **(D-9)** (AP-03 + AP-12) catalogue seed bootstrap: the **changed** importer (`CapabilityImport` extended with `domain`/`owner_role`; `ON CONFLICT DO NOTHING` per `(tenant_id, code)`; domain/portfolio from seed row) imports the **21 active** rows C-01…C-10, C-12…C-22 (C-11 DEFERRED; file defines 22) as a **direct store write, not through the action envelope**, without `capabilities.publish` (human gate `capabilities.rs:382-426`). Both the AP-03 publish-gate bootstrap and the AP-12 action-envelope bootstrap are recorded together; choose (i) seed rows as `draft` and publish each tenant through `capabilities.publish`, or (ii) record an owner-approved bootstrap exception (AP-03 + AP-12) tied to the `seed/capability-catalogue.json` **file hash** [recommended: (i) draft + publish; (ii) only with catalogue-level owner/Board approval tied to the seed-file hash where no second approver exists — decide before C-U1 ships]. **(D-10)** (AP-11) disclosed dual representations: capability row↔element, SAFe `value_stream` row↔element (one active `traces` trace_link per capability row↔element; unique `model_element.meta.key` per model), and `capability.meta.principles` redundancy vs influence edges [ratify O-5: row authoritative + one-to-one `trace_link`; `meta.principles` canonical for row citations, influence edges canonical for graph]. **(D-11)** (AP-09) C-11 is DEFERRED and **not seeded active**; the 21 active seed = C-01…C-10, C-12…C-22; the catalogue defines 22 with C-11's ID/definition staying as DEFERRED, excluded from active rows/planning reads until M3 [recommended default adopted: exclude C-11 from the active seed until M3 opens; owner may override to an owner-ratified exception with review at M3]. **(D-12)** (AP-04) instrument/noise band for new procedures `benefits.trace`, `capabilities.portfolio`, 21-active seed import [recommended: deterministic reads/seeds use a frozen fixture set + version pin as the instrument, noise band N/A; defer adoption if statistical measurement is required].

## 9. Verification log (line citations originally measured at `origin/main` `d1e3b86951`; re-verified at `719bff5352` 2026-12-19 where noted, read-only)

1. **Migrations/ledger:** at `d1e3b86951` latest was `migrations/0216_process_step_wait_kind.sql` (213 `.sql` files; `crates/store/src/migrate.rs:902-905` ended `(216, "process step wait kind")`); **at `719bff5352` latest is `migrations/0225_autonomy_ceiling.sql` (216 `.sql` files; vector ends `(225, "autonomy ceiling")`, `migrate.rs:905-917`; `0223`–`0225` on main; memory lane `issue/3044-memory-defects` holds `0217_active_memory.sql`…`0222_read_model_indexes.sql`)** — proposed migrations renumbered `0226_strategy_architecture_join.sql` / `0227_capability_domain_vocabulary.sql` / `0228_drop_business_capability.sql` from proposed `0217`/`0218`/`0219`; `migrations/README.md:43-55` requires the vector + `scripts/check-migration-ledger.py` (at `scripts/`, not `scripts/ci/`) and expand/contract; `0187_capability_merge.sql:20-22` shows the `NO FORCE` backfill pattern. Verified at `719bff5352`: `0200:37` `strategy_set_tenant_id_key UNIQUE (tenant_id, id)`; `0002:18-53` `programme`/`project` have no `UNIQUE (tenant_id, id)` and `0123:14-30` `portfolio` has none; names `programme_tenant_id_key`/`project_tenant_id_key`/`portfolio_tenant_id_key` are unused; `0009:56` `model_project_fk` is single-column today.
2. **`trace_link` has no end-type CHECK:** `migrations/0002_domain.sql:303-315` constrains only `kind`; `crates/store/src/trace_link.rs:40-51` `END_TYPES` has 10 types, `:168-182` `end_table` 10 arms, no `model_element`; `crates/store/src/model.rs:1353-1364` `trace_counts_tx` queries `from_type/to_type='model_element'`; `crates/actions/src/governance/trace.rs:126-163` `trace_links.create` validates via `END_TYPES` only.
3. **Anchors absent:** `migrations/0009_s08_models.sql:41-59` `model` has only `project_id`; `migrations/0200_strategy_capability.sql:14-38` `strategy_set` has `subject` text only and `UNIQUE (tenant_id, id)`; `migrations/0208_campaign_lead_sales.sql:13-30` `campaign` has no programme/project/strategy_set; `strategy.rs:53-74` `StrategySetCreateIn` and `campaign.rs:27-49` `CampaignCreateIn` carry none.
4. **Capability vocabulary:** `migrations/0188_capability_domain_patterns.sql:17-26,42-56,74-102` creates `capability_domain` with nine codes and the `ensure_capability_default_domain` trigger; `crates/store/src/capability_domain.rs:21-31` `DOMAIN_CODES` nine; `crates/store/src/capability.rs:503-504,758-760` default `"operations"`; `crates/store/src/provisioning.rs:54-140` starters use the nine codes (incl. starter capability `operations_governance` in domain `operations`); `seed/capability.json` has 20 rows with `source_note` saying "18"; `crates/actions/src/capability/capabilities.rs:382-426` `capabilities.publish` requires a human gate. Verified at `719bff5352`: `import_capability_tx` (`crates/store/src/capability.rs:740-808`) upserts (UPDATE on diff `:790-808`), hard-codes default portfolio `:753` and domain `"operations"` `:758-760`; `CapabilityImport` (`:290-301`) has no domain/owner field.
5. **Retained/retired bits:** `docs/design/architecture/data-architecture.md:328` still lists `business_capability` (created `0145_safe_work_items.sql`); `crates/actions/tests/framework_targets.rs:32` requires it and `seed/output-standard.json` maps concept `business_capability` to table `business_capability`; **`crates/actions/tests/safe_work_items.rs:639-643` asserts the `business_capability` table comment/`obj_description` and `scripts/check-data-architecture.py:112` matches `^business_capability$` in the delivery context** (all re-pointed to `capability` in the C-U0/DU4 list); `crates/actions/tests/capability_merged.rs:168-175` asserts `business_capabilities.*` actions absent; `0144_safe_levels.sql:16-34` flat `value_stream`, `0147:14-32` `strategic_theme`, `0044:314-335` `benefit_link` TEXT columns, `0044:377-401` `stakeholder_profile`; `0044`/`0136:16-26` final `governed_asset` kind CHECK (`principle`, `requirement` present).
6. **Data catalogue/governance present:** `docs/design/architecture/data-entities.json` has 296 entities, 13 `tenancy_allowlist` entries, 1466 glossary terms at `d1e3b86951` (1471 at `719bff5352`; schema `data-entities/v2`); `data-architecture.md:276,278-576` generated catalogue says "296 tables in 13 bounded contexts; 3652 columns; 28 core entities" at `d1e3b86951` (3667 columns at `719bff5352`); `data-governance.json` has 16 ownership, 5 classification, 12 retention rows; `master-data.json` has 19 entities (incl. `capability`) and 11 matrix rows; `scripts/check-data-architecture.py:1329-1403` requires authored metadata per table/column; wired in `scripts/ci/design-pack.sh:194-195,210-212` and `.github/workflows/ci-public.yml:1055-1058`; `0210`/`0211` create the governance and quality tables.
7. **Retired generators / build products:** `scripts/build-programme-seed.py` is retired by design (`crates/store/src/seed_programme.rs:5-7`, `docs/design/scripts/publish-data.sh:413`) — not a missing generator to repair; `docs/design/data/coverage.json` is a gitignored build product: **`.gitignore:45-47`** (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`; corrected from the off-by-one 46–48) and `scripts/build-coverage.py` builds and checks it (run/checked in `scripts/ci/build-design-pack.sh:47-50`); `docs/design/architecture/data/` does not exist — the JSON files live directly under `docs/design/architecture/`.
8. **Actions/gates:** `crates/actions/src/architecture.rs:408-447` `ArtifactCreateIn` (requires `project_id` + `artifact_type_id` at `:468-481`), `:2207-2254` `phases_advance`; `crates/store/src/architecture.rs:2390-2401,2627-2643` board subject kinds exclude `model`; `crates/actions/src/spine/mod.rs:1392-1411` `BenefitLinkIn` text refs; `docs/SPEC_V2.md:1519` (principles_catalog entries), `:1633-1636`/D79 `:2718` ("two capabilities, two tables"); `docs/plans/architecture/capability-model.md:17,69-85,199`; `programme-architecture.md:36-54,83-98`; `docs/architecture/p0/models/preliminary_psa.archimate.json` has `p1…p10`; `docs/architecture/principles/` absent (new snapshot path).

---

## Enhancement addendum (2026-12-19, post-review)

**Status: NEW — added after the sign-off review; not part of the decided text above.** Method notes grounded in the TOGAF ADM source decks (`03-sources/01-deck-togaf-adm-non-agentic.md`; `03-sources/02-deck-adm-applied-architecture-capability.md`) and the method audit. Every new item is labelled **PROPOSED** or **GAP** and is not decided.

### A. ADM Phase C / Phase F positioning

- **Source grounding.** Phase C is Data Architecture (with application architecture) — "define the artifacts, data and applications used by the architecture practice", aligned with ADM and RCDA; Phase D is Technology Architecture — "document the technology used to support architecture work" (`03-sources/01` slide 5; `03-sources/02` slide 5). Phase F is Migration Planning — "plan the organizational transformation; report progress; define the project plan, milestones, stakeholder agreements and requirements"; Phase G is Implementation Governance and Phase H Architecture Change Management (`03-sources/01` slide 7).
- **Phase C (Data Architecture) — covered.** This decision is the Phase C content: as-is catalogue/counts (§2), target graph/identifiers/readers (§3), expansion and contract migrations `0226`/`0227`/`0228` (§4), contents and governance acts (§5). **GAP:** only an ER `erDiagram` (§2) exists — no conceptual, logical or data-dissemination view is produced or planned; the catalogue is JSON (`data-entities.json`, 296 entities / 13 contexts / 1471 glossary terms), not an authored architecture artefact.
- **Phase F (Migration Planning) — partial.** The decision supplies the transition sequence: expand-only `0226`/`0227`, contract `0228` after one release; phases 0–4 and unit waves (§6); the canonical units (§7 note above; P-U#/C-U#/DU4). **GAP:** the `implementation_migration_plan` artefact and an updated `plateau-plan.md`/transition plateaus are not produced; migration ledger and waves are the only Phase F record.
- **PROPOSED (not decided) — data views** (catalogs / matrices / diagrams, slide 45; common + artifact metadata incl. reviewer, review date, purpose, stakeholders, scope, slide 47):
  - *Conceptual data view*: business terms/entities from the 1471-term glossary, with definitions and owners (slide 42 "architecture terminology and definitions"; slide 45 diagrams include data models).
  - *Logical data view*: `data-entities.json` entities/columns grouped by the 13 bounded contexts, with ownership, classification and retention (`data-governance.json`; `data.*` readers).
  - *Data dissemination / ownership matrix*: entity × owner × classification × retention × consumer (AP-09 reader), as a two-axis matrix (slides 45, 47).
  - *Migration / transition view*: current schema → target for `0226`/`0227` (expand) and `0228` (contract after one release), linked to the Phase F `implementation_migration_plan` and plateau.
- **PROPOSED (not decided):** register each data view as a typed artefact in the architecture repository with the slide-47 metadata; align the Phase C/D tooling statement — "modeling tools, a shared repository, presentation tools and document editors" (slide 5) — with existing `data.*`/`models.*` readers and `scripts/check-data-architecture.py --check` rather than a new tool. **GAP:** no data-view artefact is registered today.


---

# ===== FILE: 00-decisions/04-consistency-audit.md =====

# ArchiMate decision documents — consistency audit

> **REVIEW RECORD — historical, not a decision.** This document is the consistency audit and the two fixer logs (§8 audit fixes, §9 final-review fixes) written on 2026-12-19; it records how the decisions were checked and corrected, not a decision of its own. **Verdict as written:** "CONSISTENT WITH FIXES" (§1) — 13 mismatches and 6 factual corrections applied in §8, and the final-review items MF-1…MF-5, SF-1…SF-8, NT-1…NT-2 applied in §9. **Disposition:** all findings were applied or explicitly superseded; the post-review corrections to the decided docs (repo-fact line-ref refreshes, 06 unit-count/migration mapping, 03 §4 ledger statement, 02 §6 alias crosswalk, package-relative headers, addenda) are recorded in **§10 (Corrections applied 2026-12-19)** below. **Current status:** the decisions are complete and **owner sign-off is pending** — see the top-level `DECISION-REGISTER.md` for the decision rows and `UNITS.md` for the canonical unit set. §1–§9 are kept as the historical review trail; where a past-tense verdict conflicts with the current status, this banner and §9–§10 govern.

**Auditor:** fresh, read-only. **Date:** 2026-12-19. **Evidence base:** re-verified at `origin/main` `719bff5352` (2026-12-19); line citations in §1–§8 were originally measured at `d1e3b86951` and are to be refreshed at issue pickup (NT-1). **Historical note (fixer, 2026-12-19):** migration ids `0217`/`0218`/`0219` cited in this audit are the *originally proposed* ids; the applied decisions now use **`0226`/`0227`/`0228`** (renumbered because main ends `0225` and the memory lane `issue/3044-memory-defects` holds `0217`–`0222` — MF-1, §9).
**Documents audited:** `archimate-principle-catalogue-authoritative.md` (P), `archimate-capability-catalogue-decision.md` (C), `archimate-data-architecture-evolution.md` (D), vs prior report `archimate-conveyor-strategy-architecture-report-plan.md` (R).

## 1. Verdict

**CONSISTENT WITH FIXES** — the three decisions agree on the substance (AP-01…20, C-01…22, the same 7 domain codes, VS-01…03/ST-01…14, COA-01…07, `0217`/`0218`/`0219`, 30 kinds/11 relations). Fixes needed before issue creation:
- **One contradiction on the capability seed path** (C "materialised via `capabilities.create|publish`" vs D "seed_catalogue import, not migration, not approval-gated publish") and **one on AP trace** (P "trace_link to entry / link meta" vs D D-8 "no entry end, no meta column").
- **C still carries the prior report's wrong G-12** ("restore `coverage.json`") and "repair `build-programme-seed.py`"; D has the verified truth (both are build/retired by design) — P must align too.
- **U1/U2/U3 collide** between P and C; C U1's migration slot ("`0217` if U4 does not take it") contradicts the fixed `0217`/`0218` split.
- Six factual/citation errors found (parent_id nullability, `architecture.*` count, allowlist count, `check-p0-notation.py` line, `serves` vs `serving`, `claims.json:782`).
- No AP-01…AP-20 violation intrinsic to the design; AP-03/AP-11/AP-09 items below need an explicit owner decision or fix.

## 2. Mismatches (file:line)

| ID | Where | What | Proposed fix |
|---|---|---|---|
| M-1 | P:233/246/258 vs C:203/211/219, D:176 | **Unit-ID collision**: `U1/U2/U3` mean PF-1 publish/namespace/derivation in P, but catalogue rows/trace ends/model-binding in C; D:176 "U2/CU1" is ambiguous | Prefix units (`P-U1..3`, `C-U0..7` or use CU# only); qualify D:176 |
| M-2 | C:209 vs C:185/227, D:135-142 | C U1 says domain migration takes "next free id; `0217` if U4 does not take it"; U4 does take `0217`, D fixes domain migration as `0218` (DU2) | Make C U1 reference `0218` (DU2); keep `0217` for U4/DU1 |
| M-3 | C:182,205 vs D:11,153,162 | Seed import: C says rows "materialised via `capabilities.create\|publish`" and U1 test "given the migration and `seed/capability-catalogue.json`, when applied"; D says `store::seed::seed_catalogue` create-only import, **not migration, not `capabilities.publish`** (gate at `capabilities.rs:382-426`) | Adopt D's mechanism (one path); update C U1 verify; see AP-03 finding |
| M-4 | P:135-137,154-156 vs D:78,251 (D-8) | P says record AP entry uid in link `meta` or "pending CU1 end-type extension", and capability cites AP via `trace_link (derives\|satisfies) + entry uid`; D-8 says no entry end **and no trace meta column**; `trace_link` has no `meta` column (`0002_domain.sql:303-315`) | Adopt D-8: `capability.meta.principles` + element `meta.pf1_entry_uid`; remove link-meta/entry-end wording from P |
| M-5 | P:46,107,193,263,288 vs D:169,221,251 (D-7) | P treats missing `scripts/build-programme-seed.py` as an evidence **defect to repair/replace**; D says **retired by design**, re-point evidence, do not restore. Verified `seed_programme.rs:5-7` ("`build-programme-seed.py` is retired"), `publish-data.sh:413` | P aligns to D-7: re-point to `seed_programme.rs`, `build-coverage.py --check`, `audit-programme-conformance.py`; no repair |
| M-6 | C:166,286 vs D:12,169,222,251 | C still repeats prior report's G-12: "`coverage.json` absent" and "restore `coverage.json` in U0"; D says gitignored build product verified by `build-coverage.py --check` (confirmed `.gitignore:45-47`, `scripts/build-coverage.py`, `build-design-pack.sh:46-50`) | Drop G-12 restore from C; state build-product wording as D |
| M-7 | C:22,115; D:21 vs D:83; `0187:31-44` | Both C and D:21 say `portfolio_id`/`parent_id`/`domain_id` NOT NULL; D:83 correctly says `parent_id NULL`. Verified: only `portfolio_id` (0187:42) and `domain_id` (0188) are NOT NULL; **`parent_id` is nullable** | Correct C:22,115 and D:21 to "`portfolio_id` and `domain_id` NOT NULL; `parent_id` nullable" |
| M-8 | D:71 vs D:115,133 | D §3.1 says model "anchored by **exactly one** of project_id/programme_id/portfolio_id (CHECK `num_nonnulls(...) <= 1`)"; §4.1 says all columns nullable, existing rows stay unanchored, CHECK `<= 1` permits zero | State "at most one" everywhere (matches the CHECK and expand-only rule) |
| M-9 | C:114 vs `archimate.rs:172`, D:73 | Relationship written `capability -[serves]-> value_stream`; profile kind is `serving` (not `serves`); D uses `serving` | Change to `-[serving]->` in C (a literal `serves` would fail `models.validate`) |
| M-10 | C:9 vs C:7,54,56,59; `capability-model.md:78,75,81` | "12 unchanged definitions (C-03…C-17)" is wrong twice: C-03…C-17 is **15** IDs, and C-09's definition changed (adds "operate incidents/runbooks/postmortems"), while C-07/C-12 "Built by" drop C2/BLOG-PROGRAMME | Say "15 kept IDs; definitions unchanged except C-09 (evidence the ops addition)" or restore C-09 wording; note moved delivery links |
| M-11 | C:269 (O-4), D:251 (D-2); P:12-16; D:251 (D-1) | Prior-report decisions 1–2 are decided, yet C O-4 still lists "ratify one definition two usages; amend §8.2/D79" as a required owner decision while C:115 calls it decided; D-1 lists PF-1 v5 adoption while P declares it decided (delegated) | Relabel O-4 / D-1 / D-2 as **formal sign-off of already-decided substance** (or remove from "still required"); keep only the genuinely new choices |
| M-12 | D:145, C:178 vs `seed/output-standard.json` concepts[6], `framework_targets.rs:32` | Re-point cites only `framework_targets.rs:32`; that line is just `REQUIRED_CONCEPTS`; the concept→`{table: business_capability}` mapping lives in `seed/output-standard.json` | Add `seed/output-standard.json` concept `business_capability` implementation → `capability` to the re-point list (and `framework_targets.rs` test text) |
| M-13 | C:205 vs D:162, DU3:206 | C U1 verify expects catalogue rows from "the migration and `seed/capability-catalogue.json`"; D assigns catalogue rows to seed import (DU3), migration `0218` only to domains | Remove seed from U1 test; point cap-cat-1/4 at DU3's seed test |

## 3. Prior-report corrections (newer docs vs R — which is right)

| Item | R | Newer docs | Verified at `origin/main` |
|---|---|---|---|
| `docs/design/data/coverage.json` (G-12) | absent = gap D-04; "restore to origin/main or fix SPEC §0.2 pointer" (R:67,230) | D:12,169,222: gitignored build product, CI runs `--check` | **D right.** `.gitignore:45-47` (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`; corrected from the earlier off-by-one 46–48, see §9) ignores `/docs/design/data/*` except `actions.json`/`issues.json`; `scripts/build-coverage.py` builds+checks it; `build-design-pack.sh:46-50` runs it. Not a gap |
| `scripts/ci/check-migration-ledger.py` vs `scripts/` | R:40,206,307 names `scripts/check-migration-ledger.py` (never `scripts/ci/`) | D:255 same, adding "(at `scripts/`, not `scripts/ci/`)" | **Both right; task premise wrong.** Only `scripts/check-migration-ledger.py` exists |
| `build-programme-seed.py` missing | R never mentions it | P:46 calls it a defect to repair; D:169 says retired by design | **D right.** `seed_programme.rs:5-7` "`build-programme-seed.py` is retired"; `publish-data.sh:413` |
| Owner decisions 1–2 (R §10) now decided | R listed as open | P:12-18, C:115, D:12 state decided | Substance decided, but C O-4 / D D-1,D-2 still list them under "owner decisions still required" (M-11); only formal Board/owner sign-off + adoption date should remain |

## 4. Evidence spot-checks against `d1e3b86951`

| Claim (doc) | Source verified | Verdict |
|---|---|---|
| Latest migration 0216; 213 `.sql` | `migrations/0216_process_step_wait_kind.sql`; 214 tree entries incl. README (at `d1e3b86951`; **at `719bff5352`: latest `0225_autonomy_ceiling.sql`, 216 `.sql`, vector ends 225**) | CONFIRMED at `d1e3b86951` |
| `migrate.rs` vector ends `(216,"process step wait kind")` | `crates/store/src/migrate.rs:905` | CONFIRMED (doc range 902-905) |
| `trace_link` has no from/to CHECK; kind 5 values | `0002_domain.sql:303-315` | CONFIRMED |
| Profile 30 kinds / 11 relationships; `constraint` deferred | `crates/domain/src/profile/archimate.rs` (30 ElementKind, 11 RelationshipKind; Motivation 7/10, no `constraint`) | CONFIRMED |
| `PRINCIPLE_KEYS = p1..p10` in `scripts/ci/check-p0-notation.py:30` | Content yes; it is **line 27** | WRONG line (27 not 30) |
| `scripts/ci/check-principles.py` does not exist | `git ls-tree` | CONFIRMED |
| `DOMAIN_CODES` 9 | `crates/store/src/capability_domain.rs:21-31` | CONFIRMED |
| `seed/capability.json` 20 rows; note says "18" | 20 codes; source_note "The 18 capability codes…" | CONFIRMED |
| `business_capability` exists; `framework_targets.rs:32` refs it | `0145_safe_work_items.sql:15`; `framework_targets.rs:32`; output-standard maps table `business_capability` | CONFIRMED (but re-point also needs output-standard — M-12) |
| `.gitignore` ignores `/docs/design/data/*` except actions/issues | lines **45-47** (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`; re-verified at `719bff5352`) | CONFIRMED; the earlier "46-48" was the off-by-one (corrected in §9) |
| `seed_programme.rs` says `build-programme-seed.py` retired | `seed_programme.rs:5-7`; `publish-data.sh:413` | CONFIRMED |
| `capabilities.*` actions exist (create/update/retire/design/publish/list/get/bind_knowledge); `capability_domains.list\|update` | `crates/actions/src/capability/capabilities.rs`, `domains.rs` | CONFIRMED |
| `architecture_phase_review.rs:17-21` Preliminary = `principles_catalog`, `principle_derivation`, `principle_realization`; `business_capability_map` at B/F | `architecture_phase_review.rs:17-21,34,41` | CONFIRMED |
| `programme-architecture.md` draft, §2 "PF-1 = SPEC P1–P11 adopted unchanged" | `:4`, `:36-54` | CONFIRMED |
| `capability` `portfolio_id`/`parent_id`/`domain_id` NOT NULL (C:22, D:21) | 0187:42 sets only `portfolio_id`; 0188 sets `domain_id`; `parent_id` nullable | **WRONG** (parent_id nullable) |
| `architecture.*` actions count "42" (C:31,295) | 44 distinct registered `architecture.*` named actions | **WRONG** (44) |
| `tenancy_allowlist` "14" entries (D:30,260) | `data-entities.json` `tenancy_allowlist` length **13** | **WRONG** (13) |
| `principles.list` returned no rows (`claims.json:782`) | `:781` (principles.get reason) says "principles.list returned no rows"; `:782` is the 200 read-proof | WRONG citation (:781, not :782) |
| `approval_policies.rs:6` cites §5.4/P4 | line 6 "…`self_approval` is the requester's exclusion under §5.4/P4"; lines 10-11 are `mod support`/use (re-verified at `719bff5352`) | CONFIRMED — P4 is at **line 6** (corrected in §9) |
| `data-entities.json`: 296 entities, 13 contexts, 1466 glossary; 296 tables/3652 cols; `data-architecture.md:276,328` | parsed JSON; doc lines | CONFIRMED |
| `seed/programme.json` 75 projects; T9/T19F closed; T20/T3/T5 active; M2/M6 paused; M7 draft; M3 active | parsed seed | CONFIRMED |
| P0 model `p1…p10`; stale row `01a2024a-b65e…` in model + manifest; v4 id/`01a2757c` page PROVEN `claims.json:1580` at `origin/main` (`:1576` at `d1e3b86951`) | model, manifest, reissue evidence, claims:1580 (verdict PROVEN) | CONFIRMED |
| Successor derivation has 7 edges (B5→P1; B1→P4/P5/P7; B4→P9; B6→P8; B2→P10); realization cites `build-programme-seed.py` | `successors/01a2024b-189b-…md`, `…6fec-…md` | CONFIRMED |
| `docs/design/architecture/data/` and `docs/architecture/principles/` absent | git cat-file | CONFIRMED |
| `seed/catalogue.json` notes 17 capability rows moved | line 2106 `capabilities_note` | CONFIRMED |
| `0044:314,377`; `0144:16`; `0147:14`; `0200:14-38/37`; `0208:13-30`; `0009:41-59`; `0054:26,153,222`; `capability-model.md:17,69-85,199,313` | read | CONFIRMED |
| `trace_link.rs` `END_TYPES` 10, `end_table` 10 arms; `store/model.rs:1353-1364` counts model_element | read | CONFIRMED |

**Spot-check tally:** ~24 confirmed, 5 wrong (4 factual/count + 2 line/citation offsets counted in the 5).

## 5. Principle-compliance findings (AP-01…AP-20)

- **AP-03 / AP-12 (seed bypasses publish gate):** D:11,153,162 imports C-01…C-22 as `status='active'` via `seed::seed_catalogue` and explicitly avoids `capabilities.publish` (whose human gate is `capabilities.rs:382-426`); C:182 says `capabilities.create|publish`. Either seed as `draft` and publish through the action, or record an owner-approved bootstrap exception. Fix M-3 together with this.
- **AP-11 (two representations, disclosed):** `capability` row ↔ `capability` element and SAFe `value_stream` row ↔ `value_stream` element (C §3d:113-117, O-5) put each concept in two tables bound by `trace_link`. Mitigation is claimed (authoritative row, one-to-one binding); owner must ratify O-5 or record an AP-11 exception. Also `capability.meta.principles` duplicates AP citations that `principle -[influence]-> goal/outcome` edges express — pick one canonical citation or document the redundancy.
- **AP-09 (reader for every row/column):** D §3.4 names readers for new columns/rows and adds no tables — good. Two caveats: (a) C-11 is seeded with `meta.consumer='not yet read'` (C:87, D:83); AP-09 says zero-use is retired, so the owner must ratify keeping C-11 or exclude it until M3 opens; (b) D:98 lists `campaign.create`/`phases_advance` as readers of `model.programme_id/portfolio_id` — confirm a real reader (e.g. `models.list` filter by programme/portfolio) or drop the claim; `campaign.project_id` has an FK but no partial index (D:126-131 indexes only programme/strategy_set).
- **AP-13 (RLS):** existing `model`/`strategy_set`/`campaign` are FORCE-RLS (`0009:207-243`, `0200:45-49`, `0208:33-37`); 0218 (now `0227`) lifts/restores FORCE in-transaction. Residual: 0217 (now `0226`) FKs were single-column `REFERENCES programme(id)` etc (D:112-129), not tenant-composite; **fixed in §9 (MF-3)** — `0226` now uses tenant-composite FKs with `UNIQUE (tenant_id, id)` on `programme`/`project`/`portfolio` and composite `model_project_fk`; ensure the new/changed actions (`campaign.create`, `trace_links.create`) test foreign-tenant ends (U2/U4 tests say they do).
- **AP-16 (computed truth):** D fixes the evidence paths (`build-coverage.py --check`, `seed_programme.rs`); P still lists the missing `build-programme-seed.py` as a realization path (M-5).
- **AP-04 (measurement before adoption):** no frozen instrument/noise band is proposed for new procedures (`benefits.trace`, `capabilities.portfolio`, seed import); if AP-04 is read to cover procedure changes, state the instrument or the reason it does not apply.
- **AP-01, AP-02, AP-05, AP-06, AP-07, AP-08, AP-10, AP-14, AP-15, AP-17, AP-18, AP-19, AP-20:** no violation found — Board approval (AP-03), skill allowlist forbids approve/decide (U7 `arch-skill-2`), strict `campaign.create` refusal, phase-advance refusal, `documents.publish`, versioned/receipted rows, no new service. AP-10 note: the 7 domain codes stay hard-coded in migration/`DOMAIN_CODES`/trigger (existing vocabulary pattern, labels tenant-editable).

## 6. ArchiMate-legality findings

- **Elements:** every proposed kind is in the 30-kind profile — Strategy: `resource`, `capability`, `course_of_action`, `value_stream`; Motivation: `stakeholder`, `driver`, `assessment`, `goal`, `outcome`, `requirement`, `principle`; plus `application_component`/`system_software`/`artifact`/`business_service` for realization. `outcome` is `Layer::Motivation` (`archimate.rs:113-116`) ✔. No `constraint` kind (constraints = `requirement` tagged `meta.type='constraint'`) ✔.
- **Relationships:** all proposed kinds are in the 11-kind profile — `composition`, `flow`, `assignment`, `realization`, `serving`, `influence`. No `restricts` ✔. Directions legal: `capability -[realization]-> course_of_action`; `outcome -[realization]-> goal`; `value_stream -[realization]-> outcome`; `requirement -[realization]-> principle`; `resource -[assignment]-> capability`; `course_of_action -[realization]-> goal|outcome`; `driver|assessment|principle -[influence]-> goal|outcome`; application/technology `-[realization]-> capability|principle` ✔.
- **Same-layer rule (`archimate.rs:152-157`):** `composition` is SameLayer; stages are modelled as `value_stream` elements (no `stage` kind), so `value_stream -[composition]-> stage` and `stage -[flow]-> stage` are profile-legal; note a stage is not an ArchiMate 3.2 concept — keep the `meta.key='st-xx'` convention and do not claim a `stage` kind (§8.6 wording stands).
- **P0 view rules (`check-p0-notation.py:89-100,106-116`):** derivation-view connections must be driver/assessment `influence→goal`, outcome `realization→goal`, or principle `influence→goal|outcome`; realization-view connections must be core element (`application_component|system_software|artifact|business_service`) `-[realization]-> principle`. The v5 plan (all 20 principles influence→goal/outcome; core realization→principle) satisfies both provided no other edge is put in those two views.
- **One defect:** C:114 writes `capability -[serves]-> value_stream` — must be `serving` (M-9).

## 7. What remains genuinely open for the owner (deduped)

1. Formal owner/Board approval of PF-1 v5 AP-01…AP-20 text/IDs, the decision row and adoption date (P:290-292; D:251 D-1).
2. Whether DP-1…DP-13 fold into v5 now or stay a crosswalked domain extension (P:290-292; D:251 D-1).
3. Waiver for live compliance reviews still citing old `P#`s (P:290-292).
4. Formal sign-off of the decided capability catalogue C-01…C-22, the 7 L1 domains and "one definition, two usages" (C O-1…O-4:266-269; D:251 D-2) — substance decided, listed as still open (M-11).
5. Keep SAFe `value_stream` row and ArchiMate `value_stream` element as two linked concepts; stages and course-of-action model-only (C O-5:270).
6. Capability catalogue as planning/reporting unit; the 17 envelope projects stay delivery work packages; new `capabilities.portfolio`; Board `subject_kind='model'` (C O-6:271; D:251 D-5).
7. `0217` (now `0226`) anchors + strict `campaign.create` (strategy set, published COA, programme/project) + conveyor as campaign/lead system of record (C O-7:272; D:251 D-5; R decisions 3–6).
8. NEW `strategy-architect` skill and updated role/skill table entries (C O-8:273).
9. `0218` (now `0227`): delete the nine legacy domain rows in-migration vs hide them (D:251 D-3).
10. Per-tenant catalogue seed create-only import for every active tenant (C O-3:268; D:251 D-4).
11. `0219` (now `0228`) timing (≥1 release after DU3) and keeping `capability.code` tenant-unique (D:251 D-6).
12. `build-programme-seed.py` stays retired and `coverage.json` stays a build product (D:251 D-7) — data doc's recommendation, formally still listed as a decision.
13. No `architecture_artifact_entry` trace end / no trace meta column; AP citation via `meta.principles` + element meta (D:251 D-8).

## 8. Fixes applied (by fixer agent, 2026-12-19)

Files edited: `archimate-principle-catalogue-authoritative.md` (P), `archimate-capability-catalogue-decision.md` (C), `archimate-data-architecture-evolution.md` (D), and this audit file (append only). No other files modified; no separate fixes file created.

| Fix | Files | Applied change |
|---|---|---|
| M-1 | P, C, D | Prefixed principle units `P-U1…P-U3`; capability units `C-U0…C-U7` (keeping `= CU#` aliases); added unit-prefix legends in P §5, C §6, D §7; qualified D §6 phase refs (`C-U2/CU1`, `C-U3/CU2`, `C-U4/CU3`, `C-U5/CU4`, `C-U6/CU7`, `C-U7/CU6`). D:176 `U2/CU1` was qualified as `C-U2/CU1`, not `P-U2/CU1`: the trace-bridge unit is the capability doc's U2 (= CU1); `P-U2` is the principle namespace migration. |
| M-2 | C | C-U1 dependency now names migration `0218` (now `0227`; DU2) and says `0217` (now `0226`) is the join migration (DU1/C-U4); §5 domain row also cites `0218`/DU2. |
| M-3 | C, D | Single seed truth: C-01…C-22 imported per tenant by `store::seed::seed_catalogue` from NEW `seed/capability-catalogue.json`, create-only/idempotent, not a migration, not via `capabilities.create\|publish`; AP-03 bootstrap recorded as open owner decision C O-9 / D D-9 (recommended: seed as `draft` + publish through `capabilities.publish`; exception only with catalogue-level approval); C cap-cat-1 and D DU3/D-9 statuses aligned; D §4.4 gate cited as `capabilities.rs:382-426`. |
| M-4 | P | Removed link-`meta`/entry-uid-end/`pending CU1` wording; AP citation now `capability.meta.principles` + element `meta.pf1_entry_uid` + `principle -[influence]-> goal\|outcome` edges; explicitly no `architecture_artifact_entry` end and no trace meta column (`0002_domain.sql:303-315`) per D-8; `model_element` end only for C-U2/CU1 binding. |
| M-5 | P, D | Aligned P to D-7: `build-programme-seed.py` **retired by design** (`seed_programme.rs:5-7`, `publish-data.sh:413`), not missing/repairable; evidence re-pointed to `seed_programme.rs`, `scripts/build-coverage.py --check`, `scripts/audit-programme-conformance.py`; removed repair/replace wording from P (AP-16, change list, P-U3 verify, risks, verification log). D wording clarified to “retired by design”. |
| M-6 | C, D | C: replaced “coverage.json absent G-12”/“restore coverage.json in U0” with gitignored build product (`.gitignore:45-47`; corrected in §9 from the earlier wrong 46–48; `scripts/build-coverage.py --check`; run by `scripts/ci/build-design-pack.sh`). D: same line citation fixed. P had no occurrence. |
| M-7 | C, D | Corrected to `portfolio_id` and `domain_id` NOT NULL; `parent_id` nullable (C §2 aggregate, C §3d, C verification log, D §2 capability row). |
| M-8 | D | D §3.1 changed “exactly one” to “at most one” (matches CHECK `<= 1`, expand-only). |
| M-9 | C | `capability -[serves]-> value_stream` → `capability -[serving]-> value_stream`. |
| M-10 | C | Replaced “12 unchanged definitions (C-03…C-17)” with **15 kept IDs C-03…C-17, definitions unchanged except C-09** (ops clause); restored C-07 delivery `C2` and C-12 delivery `BLOG-PROGRAMME` from `capability-model.md`. |
| M-11 | P, C, D | Relabelled already-decided substance as formal Board/owner sign-off + adoption date: C O-4, D D-1/D-2, P §6 owner call; headings updated to “owner decisions and formal sign-offs”; genuinely open decisions kept. |
| M-12 | C, D | Added `seed/output-standard.json` concept `business_capability` implementation → `capability` alongside `framework_targets.rs:32` in D §4.3, §6 phase 4, risk row, DU4 verify/DoD, verification log, and C §5 SPEC row. |
| M-13 | C | C-U1 `cap-cat-1` no longer claims catalogue rows arrive from migration; points to DU3 seed import/test (`@verify=data-cap-seed-1`), with `0218` (now `0227`) only creating/remapping domains. |
| §4 factual corrections | P, C, D | `PRINCIPLE_KEYS` line 27 (P ×3); `.gitignore` **45-47** (D ×3, C; corrected in §9 from the wrong 46-48); `architecture.*` actions 44 (C ×2); `tenancy_allowlist` 13 (D ×2); `claims.json:781` (P ×2, D); `approval_policies.rs:6` (P ×2; corrected in §9 from 6,10-11); `capabilities.rs:382-426` (D). |
| M-6 correction | C, D | The original M-6 fix propagated `.gitignore:46-48`, an off-by-one; corrected to **45-47** (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`) in §9 (SF-1). |
| SF-2 correction | P | `approval_policies.rs` P4 is at **line 6**, not 10-11 (lines 10-11 are `mod support`/use); corrected in §9. |
| Principle-compliance owner rows (item 14) | P, C, D | Added four open owner-decision rows with recommendations: (a) AP-03 seed bootstrap (C O-9 / D D-9); (b) AP-11 disclosed dual representations + `meta.principles` redundancy (C O-10 / D D-10); (c) AP-09 C-11 `not yet read` (C O-11 / D D-11); (d) AP-04 instruments for `benefits.trace`, `capabilities.portfolio`, seed import (C O-12 / D D-12). Also reflected as risk/decision notes and in P §6 cross-doc list. |
| §6 stage convention (item 15) | C, D | C §3d now states a stage is **not an ArchiMate kind** — each `ST-xx` is a `value_stream` element with `meta.key='st-xx'` per §8.6 convention; C O-5 repeats it; D §3.1 also states it explicitly. §8.6 wording preserved. |

Unresolved: none. The only interpretive choice was the D:176 unit qualification noted under M-1 (qualified `C-U2/CU1` for semantic accuracy rather than the literal `P-U2/CU1` example).

## 9. Final-review fixes applied (fixer agent, 2026-12-19)

**Evidence re-verified at `origin/main` `719bff5352` (2026-12-19)**; facts checked with `git show 719bff5352:<path>` / `git grep` / `gh api`. **Files edited:** `archimate-principle-catalogue-authoritative.md` (P), `archimate-capability-catalogue-decision.md` (C), `archimate-data-architecture-evolution.md` (D), and this audit (append-only §9 plus corrections to §3/§4/§8). The two review files (`archimate-final-review-adversarial.md`, `archimate-final-review-readiness.md`) and all other files were not modified. **Migrations renumbered:** `0217`→**`0226`** (`0226_strategy_architecture_join.sql`), `0218`→**`0227`** (`0227_capability_domain_vocabulary.sql`), `0219`→**`0228`** (`0228_drop_business_capability.sql`); main now ends `0225_autonomy_ceiling.sql` with 216 `.sql` files, vector ends 225; the memory lane `issue/3044-memory-defects` holds `0217_active_memory.sql`…`0222_read_model_indexes.sql` (verified via `gh api .../contents/migrations?ref=issue/3044-memory-defects`).

| ID | Status | Files / sections changed |
|---|---|---|
| **MF-1** migration ids / baseline | **APPLIED** | P header, §7 heading; C header, §5 rows (domain, seed, join), C-U1, C-U2 (unchanged), C-U4 heading, §7 O-7, §8 item 8 + new item 9; D header, §1, §2 table, §3.4, §4 ledger/§4.1–4.3, §5, §6 phases 1/2/4, §7 DU1–DU4, §8 risks/decisions, §9 item 1; audit header historical note and §2/§4/§5/§8 annotations. Note added: “renumbered from proposed 0217–0219; next free ids after main 0225 and memory-lane 0217–0222; re-check `migrations/README.md` at pickup”. Migration count/vector updated to 0225/216/225. |
| **MF-2** seed importer & AP-12 | **APPLIED** | C §1, §5 seed row, C-U1, O-9 (renamed AP-03 + AP-12), §8 item 9; D §1, §3.3, §4.4 seed import, §5 content row, DU3 (`data-cap-seed-1/2/3`), §8 risks, D-9, §9 item 4; P §6(a) owner decision. Specified: `CapabilityImport` (today `crates/store/src/capability.rs:290-301`) extended with `domain`/`owner_role`; `import_capability_tx` (`:740-808`) changed from its update-on-diff upsert (hard-coded default portfolio `:753`, domain `"operations"` `:758-760`) to create-only `ON CONFLICT DO NOTHING` per `(tenant_id, code)`, domain/portfolio from seed row; recorded as a direct store write (not via the action envelope) so AP-12 bootstrap sits with AP-03 in O-9/D-9, tied to the seed-file hash. |
| **MF-3** composite tenant FKs | **APPLIED** | D §4.1 SQL (`0226`) now adds `programme_tenant_id_key`/`project_tenant_id_key`/`portfolio_tenant_id_key` `UNIQUE (tenant_id, id)` (verified unused at `719bff5352`; `strategy_set_tenant_id_key` exists `0200:37`), all new FKs tenant-composite, `model_project_fk` dropped/re-added composite; `campaign_project_idx` added; scope checks/indexes kept. D §1, §3.3, §3.4, §6, DU1 (`data-join-1`, new `data-join-5` foreign-tenant case); C §5 join row, C-U4 (`arch-join-1/3/5`), O-7, §8 item 9; audit §5 AP-13 annotated. |
| **MF-4** C-U4/C-U6 ordering deadlock | **APPLIED** | C §6: new **C-U9** (Wave 2) publishes the programme Motivation/Strategy model core (COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements, Motivation spine, AP-01…20; no campaign/benefit bindings; depends C-U2, C-U3, C-U1, P-U1) and is a precondition for C-U4; C-U4 depends on C-U9 and inventories/updates every `campaign.create` caller in `crates/actions/tests/campaign_lead.rs` (new `arch-join-5`); C-U6 re-scoped to bind the published model to campaigns/benefits/strategy sets + live authoring + committed mirror + binding-completeness check (Phase 3); C §5 adds the C-U9 row and C-U6 binding row; `capabilities.portfolio` assigned to C-U1 alone (residual review item); D §1, §3.1, §5, §6 Wave 2 adds C-U9, DU6 depends C-U9, §8 decisions. |
| **MF-5** domain vocabulary + `operations` mapping | **APPLIED** | Mapping corrected (`operations`→`organisation_governance`) in C §3d, §5, C-U1 (`cap-cat-2`), O-2; D §1, §3.3, §4.2 SQL + code list, DU2, D-3, risks; 7 codes are **seeded per-tenant defaults** tenants may relabel/extend (trigger ensures defaults only; migration seeds defaults for every tenant and remaps existing rows; no CHECK freezing code set; labels tenant-editable; tenant custom codes untouched; legacy 9 deleted only when unreferenced); `DOMAIN_CODES` is the default seed set; store fallback default chosen: `organisation_governance` (or tenant's first domain if absent); provisioning starters mapped (`operations_governance` starter capability's `operations` domain→`organisation_governance`); C §3/O-2/O-3 updated. |
| **SF-1** `.gitignore` lines | **APPLIED** | C §4 step 9 and §7 risk row → `.gitignore:45-47`; D §2, §5, §9 item 7 → `45-47`; audit §3, §4, §8 corrected to `45-47` with the earlier 46–48 explicitly logged as the inverted off-by-one (verified at `719bff5352`: 45 `/docs/design/data/*`, 46 `!actions.json`, 47 `!issues.json`). |
| **SF-2** `approval_policies.rs` P4 line | **APPLIED** | P §4b change list and §7 verification log item 7 → `crates/actions/tests/approval_policies.rs:6` (P4 under §5.4; lines 10-11 are `mod support`/use); audit §4 spot-check row corrected and §8 log updated (verified at `719bff5352`). |
| **SF-3** DU4 re-point list | **APPLIED** | C-U0 re-point bullet and C §5 SPEC row; D §2 `capability` row, §4.3, §6 phase 4, DU4 (`data-contract-2`), §8 risks/decisions; audit §9. Added `crates/actions/tests/safe_work_items.rs:639-643` and `scripts/check-data-architecture.py:112` alongside `framework_targets.rs:32` and `seed/output-standard.json`. |
| **SF-4** `stakeholder_profile` binding | **APPLIED** | D §3.1 binding sentence: binds only via `model_element.meta.stakeholder_profile_id`; no `trace_link` end for `stakeholder_profile` (the `nonfunctional_requirement` end is for NFR rows). |
| **SF-5** C-11 / 22-vs-21 counts | **APPLIED** | C §1, §3 Levels/L2 map/§3a C-11/§3b C-11/§3d, §4 step 2, §5 target and rows, C-U0, C-U1, C-U6, O-1/O-11, risks, §8; D §1, §2, §3.1, §3.3, §3.4, §5, §6, DU3, DU6, D-11, risks; P §6(a)/(c). Explicit distinction everywhere: catalogue defines **22**; active seed = **21** (C-01…C-10, C-12…C-22); C-11 DEFERRED, not seeded active, excluded from planning reads until M3; DU6/C-U6 expect **21 bound elements**; O-11 adopts the recommended exclusion as default (owner may override). |
| **SF-6** one-to-one uniqueness semantics | **APPLIED** | C §3, §3d, C-U6 (`arch-model-2`), C-U9 (`arch-model-core-3`); D §3.3, §3.4, DU6 (`data-mirror-2/4/5`), D-10/risks. Stated as test/constraint-enforced: exactly one active `traces` trace_link per capability row↔element, and unique `model_element.meta.key` per model. |
| **SF-7** `check-principles.py` lint rule | **APPLIED** | P §3 conformity checking (exact scan set: `docs/**` incl. `docs/SPEC_V2.md`, `.claude/skills/**`, `crates/**`, `scripts/**`, `seed/**`; named allowlist `seed/output-standard.json` severity labels, `seed/catalogue.json` labels, immutable approved artefact bodies/historical evidence, historical design-pack snapshots, §4a crosswalk table; `docs/design/v2.js` migrated not allowlisted; ambiguous `P<n>` refused with `file:line`); P §4b new-file bullet; P-U2 `principles-ns-1`; P §6 risk row. |
| **SF-8** `trace_link` append-only wording | **APPLIED** | D §2 `trace_link` row: “append-only in place (UPDATE revoked; `trace_links.delete` action allows delete+recreate)” (verified `scripts/grants-runtime.sql:48-50`, `crates/actions/src/governance/trace.rs:173`). |
| **NT-1** baseline / line drift (minimal) | **APPLIED (minimal)** | Header evidence statements of P/C/D/audit plus verification-log headings updated: re-verified at `origin/main` `719bff5352` (2026-12-19), line citations originally measured at `d1e3b86951`, to be refreshed at issue pickup. Trivially verified refs refreshed: latest migration `0225`/216 `.sql`/vector 225, `data-entities.json` glossary 1471 (was 1466), `data-architecture.md` 3667 columns (was 3652), `claims.json:781` confirmed, `approval_policies.rs:6`, `.gitignore:45-47`, `seed_programme.rs` notes unchanged; remaining line cites left at pinned sha with the pickup note. |
| **NT-2** O-5/O-10 circular text | **APPLIED** | C §7 O-5 now states the choice only (“this is the choice; O-10 is the decision that ratifies it”); O-10 reads “Ratifies O-5 and picks the canonical citation rule…”. |

**Verification after edits:** grep on the three decision docs confirms no current migration-id references to `0217_strategy_architecture_join`, `0218_capability_domain_vocabulary`, `0219_drop_business_capability`; the only `0217`/`0218`/`0219` strings in P/C/D are the historical renumbering notes (`renumbered from proposed 0217–0219`, memory-lane `0217–0222`, and main's renumbered `0223`–`0225`). Audit §1–§8 retain historical ids with the header annotation; §9 records the renumbering. `.gitignore` cites in P/C/D/audit are 45–47; `approval_policies.rs` P4 cite is line 6.

**Interpretive note (MF-4 × SF-5):** the adversarial review's MF-4 wording said “22 capability elements” for the C-U9 model core; SF-5 requires C-11 excluded from active seeding/reads and DU6's “21 bound elements”. To keep counts consistent everywhere, C-U9 publishes **21 active capability elements** (C-01…C-10, C-12…C-22); C-11 remains defined in the catalogue as DEFERRED with no model element until M3 opens. No item was left not-applied.

## 10. Corrections applied 2026-12-19 (post-review change log for the decided docs)

**Scope:** post-review corrections applied after §9, re-verified against `origin/main` `719bff5352`. Decision substance is unchanged (§1–§6 of the decisions are untouched except the factual corrections listed); this section is the change log.

| # | Files | Correction applied |
|---|---|---|
| 1 | 01, 02, 03, 04, 06 | **Repo-fact line-ref refreshes** at `origin/main` `719bff5352` (drift from `d1e3b86951`): SPEC §8.1 `:1273`→`:1519` (01 §1, §7); SPEC §8.2 business-capability row `:1380`→`:1626`, note `:1387–1389`→`:1633–1636`, D79 `:2455`→`:2718`, §8.2 heading `:1360`→`:1606` (02 §3d, §5, §8; 03 §9); SPEC body P# re-key list and decisions §15 range `L2405–2463`→`L2648–2748` with D-row lines (01 §4b, §7); P0 model `p1…p10` `:39-63`→`:37-94`, `d4–d13`/`r1–r10`→`:147-206`/`:207-266` (01 §7); `claims.json` principles PROVEN `:1576`→`:1580` at origin (`:1576` at d1e3) (01 §7, 04 §4); T9 PF-1 pointer `:48`→`:47-50` (phrase `:50`) (01 §7); `docs/architecture/p0/models/*.archimate.json` = Preliminary/A/B/E incl. `b_hld` (02 §2); glossary terms `1466`→`1471` (03 §2; 03 §9 already noted both); `togaf_architecture_phases` test exists at `crates/api/tests/togaf_architecture_phases.rs` / `conveyor-api` (06 §2 notes, §6). |
| 2 | 06 | **Unit set and migration mapping:** canonical set 13→**14** — **C-U9** added (MF-4; 02 §6; `INDEX.md`): §1 canonical table row + C-U4 deps add C-U9 + C-U6 deps add C-U9, waves aligned (C-U5 wave 3, C-U9 wave 2, C-U6 wave 4 after C-U7, DU4 wave 4), critical paths add C-U9; §2 gap table adds C-U9 (count 149 across 14; 138 across the original 13); §5 chain B adds C-U9; §6 migration mapping corrected to **`0226` = C-U4** (join anchors), **`0227` = C-U1** (capability domain vocabulary 9→7), **`0228` = DU4** (drop `business_capability`), replacing the swapped `0226`(C-U1)/`0227`(C-U4) line; §3 owner rows updated to `0226`/`0227`/`0228`, row 9 cites audit §8 item 14 (was "audit 14a"), row 11 C-11 "DEFERRED, not seeded active" (was "not yet read"); §6 "original `.pptx` decks absent" corrected — both decks are **present in `04-originals/`**; "14 owner-local `archimate-*.md` files" corrected to **16** source files and package layout; stale line refs in §1/§3 removed/superseded (no guessed replacements). |
| 3 | 03 | **§4 ledger statement corrected:** `0223`–`0225` are main's own migrations (`0223_conversation_surface.sql`, `0224_project_request_intake.sql`, `0225_autonomy_ceiling.sql`), not renumbered `0217`–`0219`; the proposed `0217`–`0218`–`0219` became `0226`–`0227`–`0228`. **§7 note added** above the DU table: DU1→C-U4, DU2+DU3→C-U1, DU5→P-U3, DU6→C-U6 per 06 §1 as amended (14-unit set, `INDEX.md`, `UNITS.md`); only DU4 remains standalone. |
| 4 | 02 | **§6 legend corrected:** `CU#` is **not** an identity alias for `C-U#`; explicit prior-report → canonical crosswalk table added (C-U2=CU1, C-U3=CU2, C-U4=CU3, C-U5=CU4, C-U6=CU7, C-U7=CU6, C-U8=CU5 prior, C-U1 new, C-U9 new, C-U0=capability half of CU0) plus the list of sections where bare legacy aliases remain (§3a, §3b, §4A, §4B, §5, §6 headings/note, §7, §8; and 03 §6/§7 slash pairs). |
| 5 | 01 | **`scripts/ci/check-data-architecture.py` → `scripts/check-data-architecture.py`** (§4b). Unit prefix legends in 01 §5 and 03 §7 now point to the 02 §6 crosswalk instead of equating `C-U#`/`CU#`. |
| 6 | 01, 02, 03, 06 | **Headers are package-relative:** owner-local `archimate-*.md` input references replaced by `00-decisions/…`, `01-prior/…`, `02-inputs/…`, `03-sources/…` paths (01, 02, 03 inputs; 06 evidence); no owner-local path reference remains in `00-decisions/`. |
| 7 | 01, 02, 03 | **Enhancement addenda** appended at end of each doc — "Enhancement addendum (2026-12-19, post-review)", clearly marked NEW and not part of the decided text; every new item labelled PROPOSED or GAP: 01 TOGAF Preliminary/Phase G compliance, six compliance categories and waiver cycle (deck slides 2, 7, 13, 18, 49, 51), PF-1 v5 derivation/realization obligation; 02 owner/Board viewpoints and ADM Phase B gaps; 03 data views and ADM Phase C/F positioning. |
| 8 | 04, 05, 06 | **Review-record banners** added at top, marking them historical review records (not decisions), stating verdict as written, disposition (applied/superseded per §8/§9/§10), and current status (decisions complete; owner sign-off pending; `DECISION-REGISTER.md`; `UNITS.md`). Historical verdict text is retained. |


---

# ===== FILE: 00-decisions/05-final-review-adversarial.md =====

# ArchiMate decisions — independent adversarial sign-off review

> **REVIEW RECORD — historical, not a decision.** This is the independent adversarial review written on 2026-12-19; it is kept as the review trail, not as a decision. **Verdict as written:** **SIGN-OFF WITH CONDITIONS** — "5 must-fix items block issue-splitting" (MF-1…MF-5), plus SF-1…SF-8 and NT-1…NT-2. **Disposition:** all five must-fix items (MF-1…MF-5) and all should-fix/nice-to-have items were **applied** in `04-consistency-audit.md` §9 (migrations renumbered 0226/0227/0228; create-only importer + AP-12 bootstrap; composite tenant FKs; C-U9 model core added so strict `campaign.create` no longer deadlocks against C-U6; tenant-editable 7-domain defaults with `operations`→`organisation_governance`), and pre-fix facts in this text (e.g. `0217`–`0219`, wrong 9→7 mapping) are superseded by the decisions as corrected. **Current status:** the decisions are complete and **owner sign-off is pending** — see the top-level `DECISION-REGISTER.md` for the decision rows and `UNITS.md` for the canonical unit set. Splitting now waits only on owner sign-off and the unit contract bodies.

**Reviewer:** fresh, read-only (repo read via `git -C … show origin/main:…`; no other file written). **Date:** 2026-12-19.
**Evidence base:** docs pinned `d1e3b86951`; `origin/main` is now **`719bff5352`** (#3045 conversation surface, +292 lines SPEC, migrations 0223–0225, 169 files). All line cites below checked against the pinned sha unless marked origin/main.

## 1. Verdict

**SIGN-OFF WITH CONDITIONS.** The three decisions are coherent, evidence-heavy and mostly right on the merits: one evolved Board-governed PF-1 v5 in a fresh `AP-##` namespace, one `capability` definition/two usages with a 22-row catalogue, and an expand-only data evolution that adds no tables. The audit's 13 mismatches and 6 factual corrections were genuinely applied across P/C/D, and my 27 spot-checks confirm nearly all repo claims. But **5 must-fix items block issue-splitting**: (1) the proposed migration ids `0217/0218/0219` are already taken — `0217–0222` exist on `origin/issue/3044-memory-defects` and `0223–0225` are on main; (2) the "create-only seed import via `seed_catalogue`" does not match the existing importer, which **updates** existing rows and hard-codes the `operations` domain (and the seed write bypasses AP-12 as well as AP-03); (3) strict `campaign.create` needs a published COA element that is only created by C-U6, which itself depends on C-U4 (ordering deadlock); (4) `0217` uses single-column FKs although `strategy_set UNIQUE (tenant_id, id)` exists and D:99 claims it is reused; (5) the 9→7 remap sends `operations_governance` to `delivery_operations` and hard-codes conveyor's own org domains in a shared tenant trigger, against O-3 and AP-10. None is architectural; all are fixable in the documents before the split.

## 2. Must-fix / should-fix / nice-to-have

| ID | Where | Issue | Proposed change |
|---|---|---|---|
| **MF-1** | D:9,107; C:181,185,229,211; audit:19-21 | `0217/0218/0219` are **not** free: `origin/main` ends `0225_autonomy_ceiling.sql` (216 `.sql`); `migrate.rs` says 0217–0222 are the memory lane (#3044/#3045); `origin/issue/3044-memory-defects` carries `0217_active_memory.sql`…`0222_read_model_indexes.sql` | Renumber now (next free **0226/0227/0228**), or use symbolic names; update D §4–§7, C §5–§6, audit; re-pin evidence base to `719bff5352` |
| **MF-2** | C:7,182,207,211; D:11,153,162,208-209,246 | "`seed_catalogue` create-only so tenant edits survive" is false against current code: `import_capability_tx` upserts (UPDATE on diff, `crates/store/src/capability.rs:790-808`), hard-codes default portfolio and domain `"operations"` (`:753-762`), and `CapabilityImport` has no domain/owner fields. Seed write is also a direct store write (AP-12) not named in O-9/D-9 | Specify the importer change (create-only `ON CONFLICT DO NOTHING`, domain+portfolio from seed, extend `CapabilityImport`) or align DU3 `data-cap-seed-2`; record AP-12 with AP-03 in O-9/D-9 |
| **MF-3** | D:99 vs D:129; D:112-131 | D:99 says `strategy_set UNIQUE (tenant_id,id)` is "reused by campaign FK", but 0217 emits single-column `REFERENCES strategy_set (id)` (and same for programme/project/portfolio). FK checks bypass RLS, so cross-tenant safety rests only on action validation | Use `FOREIGN KEY (tenant_id, strategy_set_id) REFERENCES strategy_set (tenant_id, id)` (`0200:37` confirmed); add `UNIQUE (tenant_id,id)` + composite FKs for programme/project where added, or state why not |
| **MF-4** | C:232-235 (C-U4), C:251 (C-U6 depends C-U4), D:177-178 | Strict `campaign.create` (phase 2) requires a published COA element; the COA-01…07 elements are authored in the programme model (C-U6, phase 3), which depends on C-U4. Until C-U6 lands, no campaign can be created in any tenant (breaks `crates/actions/tests/campaign_lead.rs`) | Publish the model/COA elements before (or in the same unit as) strict `campaign.create`; enumerate and update existing campaign tests |
| **MF-5** | C:118,40; D:82,135-142; `provisioning.rs:131-140`; P:77 (AP-10) | 9→7 mapping sends starter capability `operations_governance` ("Operations, approvals, authority, capabilities, tenant workspace", domain `operations`) to `delivery_operations` — wrong domain. 7 codes are re-hard-coded in migration, `DOMAIN_CODES`, trigger, store fallback, starters, while `capability_domain` is tenant-scoped and O-3 says tenants own their catalogue: violates AP-10 | Map `operations`→`organisation_governance` (or split); make domain labels/codes tenant-editable rows seeded with 7 defaults (trigger ensures defaults only), or keep 9 for AI-agent usage and model L1 domains in the business catalogue |
| **SF-1** | C:166,292; D:30,169,263; audit:55 | `.gitignore:46-48` is **wrong**; block is `45-47` (`45 /docs/design/data/*`, `46 !actions.json`, `47 !issues.json`). The audit's "off-by-one" inverted the docs' original right cite and the fixer propagated it | Change all to `.gitignore:45-47` |
| **SF-2** | P:213,343 | `approval_policies.rs:6,10-11` — P4 is at line **6** ("under §5.4/P4"); 10-11 is `mod support; use …` | Cite `approval_policies.rs:6` (and `:665` test if needed) |
| **SF-3** | D:145,179,217,219 | DU4 lists only `framework_targets.rs:32` + `output-standard.json` before `DROP TABLE business_capability`, but `crates/actions/tests/safe_work_items.rs:639-643` asserts the table's comment (`SELECT obj_description('business_capability'::regclass…)`) and `scripts/check-data-architecture.py:112` regex requires a `business_capability` table | Add both to DU4/C-U0 re-point list and DoD |
| **SF-4** | D:74 | Sentence says `stakeholder_profile ↔ stakeholder element via trace_link`, then correctly says `nonfunctional_requirement` end is not for stakeholders and it binds via `model_element.meta.stakeholder_profile_id`; trace_link has no `stakeholder_profile` end | Drop "via `trace_link`"; state meta binding only |
| **SF-5** | C:7,40; D:11,208; D:253 D-11 | "22 rows" everywhere vs AP-09 and recommended O-11 (exclude C-11 until M3); DU6 `data-mirror-2` expects 22 bound elements | Decide before split: either 21 seeded + C-11 projection-only, or ratify the exception; align counts and DU6 |
| **SF-6** | D:83,209; D:232 | "One-to-one binding" is test-only: `trace_link` UNIQUE is per `(tenant,from,to,kind)` — two capabilities can share one element, one capability can bind two; `model_element.meta.key` has no uniqueness per model | Add uniqueness test/constraint semantics (one active `traces` per capability row, unique `meta.key` per model) in DU6/C-U6 |
| **SF-7** | P:144-148,219,260-261 | P-U2 lint rule "context-scoped, not blind text replace" is unspecified — non-principle `P1` in `seed/output-standard.json`/`catalogue.json`, approved immutable artefact bodies, requirements facts | Write the exact allow/deny rule in `check-principles.py` and list the files it scans before the split |
| **SF-8** | D:29; `scripts/grants-runtime.sql:48-50` | `trace_link` called "append-only" — UPDATE is revoked but DELETE is kept and `trace_links.delete` exists | Say "append-only in place (no UPDATE); delete + recreate via action" |
| **NT-1** | C:115,297; D:25,30,262; P:24,153,347 | Line/count drift at `origin/main`: SPEC §8.1 `:1509/:1519`, §8.2 `:1606/:1626-1633`, D79 `:2718`; `claims.json` principles page `:1580`; data-architecture `:276` now 3667 cols (was 3652); glossary 1471 (was 1466) | Refresh at issue pickup; note pinned sha in each issue |
| **NT-2** | C:272 | O-5 recommendation says "ratify (owner decision O-10)" while O-10 says "ratify O-5" — circular wording | Cross-reference only |

## 3. Substantive challenges

1. **AP namespace synthesis (P:12-40): sound, one caveat.** A fresh `AP-##` is right — keeping PF-1's `P1–P10` would silently reinterpret most existing SPEC `P#` citations (P:31-35), and PF-1 is the only §8.1 governed artefact (`SPEC:1519`). Caveat: folding SPEC "hard invariants" (decision ladder, dual control, model-call budgets, tenant-config) into a Board-approved *architecture* `principles_catalog` makes the Board approver of the product's operating-model safety rules (the PF-1 advocate's own objection, `argument-spec.md` §2.1-2). Acceptable only if the text keeps the two groups visibly distinct (it does, AP-01…10 vs 11…20) and the Board sign-off explicitly covers both. Also: changing `PRINCIPLE_KEYS` to 20 forces 20 derivation/realization objects in P0; `check-p0-notation.py:94-98` only admits driver/assessment→goal, outcome→goal, principle→goal|outcome — workable but must be modelled, not asserted.
2. **Merge SPEC P1 + PF-1 P1 → AP-11 (P:78): right call.** Both state "one record per fact"; the merged statement keeps "pinned reference" join and one-registry; no loss.
3. **7 domains / 9→7 remap (C:40,118): I would decide differently** (MF-5). The 0188 vocabulary is also the AI-agent/starter capability domain (`capability_domain.rs:21-31`; `provisioning.rs:54-140`) — `content`, `website`, `operations`, `conversation`. Replacing it with `strategy_architecture`, `programme_benefits`, … makes the table speak *conveyor's* enterprise-architecture domains to every tenant and silently re-domains live starter capabilities (`operations_governance`→`delivery_operations`). Options: make `capability_domain` tenant-extensible with the 7 as seeded defaults, or tag catalogue domains in `meta` instead of a new fixed vocabulary.
4. **C-01/C-02 re-scope, C-18…C-22 splits (C:7,49-69,100-109): right.** Dropping benefit rows from C-01 → C-21 and compliance/waivers from C-02 → C-19 removes conflations; IDs C-01…C-17 kept.
5. **C-11 deferred but seeded (C:87,278): conflict with AP-09 and "22 rows".** Seeding a `draft` row with `consumer='not yet read'` is defensible only if excluded from the active catalogue/planning read; recommended answer O-11 (exclude until M3) should become the decision, not an option (SF-5).
6. **0217/0218/0219 split (D:107-145): pattern right, ids wrong.** Expand `0217`/`0218` + contract `0219` after one release matches 0187's own cadence; 0218's in-tx `NO FORCE`/restore matches `0187:20-22`. Rollback leaves both 7-code and re-ensured 9-code rows — acceptable, stated. Contract risk is the unmentioned tests/scripts (SF-3). For 0217, prefer composite tenant FKs (MF-3).
7. **No new tables (D:7,12): right** (AP-09; `trace_link` is one polymorphic join). Cost: "one-to-one" and cross-tenant integrity are action/test-enforced only (SF-6/MF-3) — acceptable if DU6 tests are mandatory, not aspirational.
8. **Seed import vs publish gate (C:276, D:253): the right question, answer incomplete.** `capabilities.publish` does require a human gate (`capabilities.rs:382-426`, confirmed). Recommended (i) draft + publish is clean but human approval of 22 rows × every active tenant is heavy; if (ii) exception is chosen it must be tied to the seed-file hash and also cover AP-12 (seed writes SQL outside the action envelope). The existing importer is update-on-diff, so "create-only" is a code change, not a seed-file change (MF-2).
9. **Strict `campaign.create` (D:151, C:229-235): right intent, ordering broken** (MF-4). Pre-prod forward-only justifies the break; existing callers/tests must be updated with it.
10. **Category claim / standards cosplay:** the docs keep §8.6 wording and profile 30/11 honestly; no `constraint`/`restricts`/`stage` kind invented (C:117, D:72-73; confirmed `archimate.rs` 30 kinds/11 rels, `serving` at :172). Good.

## 4. Fix-application verification (audit §2, §3, §8)

| Item | Applied? | Note |
|---|---|---|
| M-1 unit prefixes (`P-U`, `C-U`/`CU`, `DU`; D:176 `C-U2/CU1`) | YES | P:240-242, C:7,195; D:175-178 |
| M-2 C-U1 cites `0218` (DU2), 0217 join | YES | C:211,181 (but ids now collide, MF-1) |
| M-3 single seed truth | PARTIAL | Wording consistent in C:7,182,207, D:11,153,162; **mechanism claim wrong vs current importer** (MF-2) |
| M-4 no entry end / no trace meta column | YES | P:134-143,155-161,303-304, D:78,250 |
| M-5 `build-programme-seed.py` retired | YES | P:46-47,108,275,301-302,340 |
| M-6 `coverage.json` build product | PARTIAL | Wording fixed (C:166,292, D:30,169,263) but `.gitignore:46-48` cite wrong (SF-1) |
| M-7 `parent_id` nullable | YES | C:22,113,115,297; D:21,83 |
| M-8 "at most one" | YES | D:71 |
| M-9 `serving` | YES | C:114 |
| M-10 15 kept IDs, C-09 ops clause, C-07/C-12 links | YES | C:9,54,56,59; confirmed vs `capability-model.md:75,77,80` |
| M-11 already-decided → formal sign-off | YES | C:271, D:253, P:305 |
| M-12 `output-standard.json` concept | YES | C:178; D:21,145,179,217,243,261 |
| M-13 cap-cat-1 no migration rows | YES | C:207,211 |
| §4 fixes: PRINCIPLE_KEYS 27; actions 44; allowlist 13; claims:781; capabilities.rs:382-426 | YES | P:24,144; C:31,301; D:30,262; P:153,347; D:153 |
| §4 fixes: `.gitignore`; `approval_policies` | **NO** | Wrong values applied (SF-1, SF-2) |
| §6 stage convention (`ST-xx` = value_stream element) | YES | C:117, D:72 |
| Owner rows O-9…O-12 / D-9…D-12 (AP-03/11/09/04) | YES | C:276-279, D:253, P:308-319 |

## 5. Evidence spot-checks (origin/main unless noted)

| Claim | Verified at | Verdict |
|---|---|---|
| Latest migration 0216, 213 `.sql`; `migrate.rs:902-905` ends 216 | true at `d1e3b86951`; **at 719bff5352: 0225, 216 files, vector → 225** | WRONG now (stale — MF-1) |
| `0187` portfolio_id NOT NULL (:42), `domain_id` NOT NULL, `parent_id` nullable; NO FORCE :20-22 | `0187:20-22,42-44`; `0188:44-66` | CONFIRMED |
| `trace_link` no end-type CHECK; 5 kinds; END_TYPES 10; `end_table` 10 | `0002:303-315`; `trace_link.rs:40-51,53,168-182` | CONFIRMED |
| `capability_domain` 9 codes; check regex only | `0188:17-26,42-56,74-102`; `capability_domain.rs:21-31` | CONFIRMED |
| `seed/capability.json` 20 rows, source_note "18" | parsed: 20; note text present | CONFIRMED |
| `capability-model.md` L17 draft doc; C-01…C-17 L69-85; L199 `business_capabilities.*`; C-09 lacks ops clause; C-07/C-12 links | `:17,69-85,77,54,59,199` | CONFIRMED |
| `output-standard.json` concept[6] business_capability → table `business_capability`; `framework_targets.rs:32` | parsed; test file | CONFIRMED |
| `PRINCIPLE_KEYS` at `check-p0-notation.py:27`; view rules :89-116 | read | CONFIRMED |
| `architecture_phase_review.rs:17-21` Preliminary P set; `business_capability_map` at B/F (:34,:41) | read | CONFIRMED |
| 44 `architecture.*` actions; `capabilities.*` 8; `capability_domains.list\|update`; `trace_links.create\|delete\|list\|view` | counted | CONFIRMED |
| FORCE RLS on model / strategy_set / campaign | `0009:205-243`; `0200:45-49`; `0208:33-37` | CONFIRMED |
| `capabilities.publish` human gate | `capabilities.rs:380-426` | CONFIRMED |
| `seed_programme.rs:5-7` retired note; `publish-data.sh:413` | read | CONFIRMED |
| `.gitignore` 46-48 | actual **45-47** | WRONG (SF-1) |
| `approval_policies.rs:6,10-11` P4 | P4 at **:6**; 10-11 `mod support`/use | WRONG (SF-2) |
| `data-entities` 296 entities / 13 contexts / 13 allowlist / 1466 glossary; data-arch 3652 cols | d1e3 CONFIRMED; at origin: 296/13/13/1471, 3667 cols | CONFIRMED (drifted) |
| P0 model `p1…p10`, stale `01a2024a…` in model+manifest; v4 `01a26a20…` approved; page `01a2757c-9199…` PROVEN; 7 derivation edges | model/manifest/reissue/`claims.json:1576` (d1e3; 1580 at origin); successor `189b-74a4:11-17` | CONFIRMED |
| `seed/programme.json` 75 projects; statuses T9/T19F closed, T20/T3/T5 active, M2/M6 paused, M7 draft, M3 active | parsed | CONFIRMED |
| `claims.json:781` "principles.list returned no rows"; `0200:37` UNIQUE(tenant,id); `0208:13-30`; `0144:16`; `0147:14`; `0044:314-335`; `0054:26,153,222-237`; `0145:15` | read | CONFIRMED |
| `import_capability_tx` create-only | updates on diff `capability.rs:790-808`, domain `operations` :753-762 | **WRONG** (MF-2) |
| `data-governance` 16 ownership / 5 / 12; `master-data` 19 / 11 / 3; 0210/0211 tables | parsed/read | CONFIRMED |
| Profile 30 kinds / 11 rels; `serving`; Layer/Motivation 7/Strategy 4 | `archimate.rs` | CONFIRMED |

## 6. Top risks

1. **Migration-id collision** with an in-flight lane (0217–0222 on `issue/3044-memory-defects`; main at 0225) — issue bodies and SQL hard-code ids. *Mitigation present:* D:107 "renumber at pickup". *Missing:* renumber before split (MF-1).
2. **Seed importer semantics / AP-12:** "create-only, tenant edits survive" is not what `import_capability_tx` does today; re-seed would overwrite edits and put C-rows in `operations`. *Missing:* importer code change + AP-12 bootstrap row (MF-2).
3. **Domain vocabulary conflation & hard-coding (AP-10/O-3):** tenant-scoped `capability_domain` replaced by conveyor's 7 fixed codes; wrong `operations_governance` mapping; shared with AI-agent readiness. *Missing:* tenancy/editability decision (MF-5).
4. **Sequencing / breaking `campaign.create`:** strict COA gate before COA exists (C-U4 before C-U6, C-U6 depends on C-U4); existing `campaign_lead.rs` callers break. *Missing:* resequence + test/caller inventory (MF-4).
5. **Polymorphic trace integrity & contract drop:** single-column FKs on 0217; "one-to-one" and unique `meta.key` unenforced; `0219` DROP breaks `safe_work_items.rs:639-643` and `check-data-architecture.py:112` beyond the listed two re-points; governance-theatre residual (committed snapshot checked, live approval only receipt-text-asserted). *Partial mitigation:* action validation, DU6 checks; *missing:* composite FKs, test enumeration (MF-3, SF-3, SF-6).

## 7. Owner sign-off checklist (decide before issue splitting)

- **PF-1 v5:** AP-01…AP-20 text/IDs + Board sign-off + adoption date; DP-1…13 fold-in vs crosswalked extension; waiver for live compliance reviews citing old `P#` (P:305-307; D:253 D-1).
- **Capability:** O-1 (C-01…C-22, C-01/C-02 re-scope, C-18…C-22), O-2 (7 domains — or revised tenancy per MF-5), O-3 (tenant scope/seed), O-4 (one definition, two usages sign-off), O-5/O-10 (dual representation + canonical citation), O-6 (planning unit, `capabilities.portfolio`, Board `subject_kind='model'`), O-7 (`0217` anchors, strict `campaign.create`, conveyor SoR), O-8 (`strategy-architect` skill).
- **Cross-document (same row in P/C/D):** O-9/D-9 (AP-03 + AP-12 seed bootstrap), O-10/D-10 (AP-11 dual representation), O-11/D-11 (AP-09 C-11), O-12/D-12 (AP-04 instruments).
- **Data:** D-2 (capability sign-off), D-3 (delete 9 legacy domain rows in-migration), D-4 (per-tenant create-only seed), D-5 (anchors/strict create/Board model), D-6 (0219 timing, tenant-unique code), D-7 (retired generator/build product), D-8 (no entry trace end / no trace meta), plus **renumbered migration ids** (MF-1) and the **C-U4/C-U6 ordering** correction (MF-4).


---

# ===== FILE: 00-decisions/06-final-review-readiness.md =====

# ArchiMate decision pack — delivery-readiness review

> **REVIEW RECORD — historical, not a decision.** This document is the delivery-readiness review written on 2026-12-19 **before** the audit's final fixes; it is kept as the review trail, not as a decision. **Verdict as written:** "not yet split-ready" (unit skeletons not issue-contract bodies; 2 migrations mis-numbered; 17 owner rows unsigned). **Disposition:** all must-fix/should-fix items were applied in `04-consistency-audit.md` §8 (M-1…M-13 + §4 corrections) and §9 (MF-1…MF-5, SF-1…SF-8, NT-1…NT-2); the post-review corrections to this record (canonical set amended to **14 units** with C-U9 per MF-4, migrations **0226/0227/0228**, `04-originals/` decks present, 16 source files, stale line refs) are logged in `04-consistency-audit.md` §10. **Current status:** the decisions are complete and **owner sign-off is pending** — see the top-level `DECISION-REGISTER.md` for the decision rows and `UNITS.md` for the canonical unit set. Since the review, splitting waits only on owner sign-off and the unit contract bodies.

**Reviewer:** fresh, read-only, 2026-12-19. **Evidence:** the package markdown files (`00-decisions/`, `01-prior/`, `02-inputs/`, `03-sources/`; read) against `origin/main` `719bff5352` (one commit ahead of the docs' `d1e3b86951`; verified by `git show origin/main:<path>`). **Verdict:** the three decisions agree on the design after audit §8; **not yet split-ready**: the unit skeletons are not issue-contract bodies, 2 migrations are mis-numbered against current `main`, and 17 owner rows are still unsigned. Splitting is safe only after the checklist in §3.

## 1. Unit inventory, dedupe, canonical set

All 26 proposed units across P §5, C §6, D §7, R §8 (line ranges quoted in the original review were measured at the pre-package filenames and are superseded; resolve by section). P=principle doc, C=capability doc, D=data-arch doc, R=prior report. Migration ids `0217`–`0219` in the tables below are the originally proposed ids; the applied decisions use **`0226`–`0228`** (see §6 and `04-consistency-audit.md` §9–§10).

| Proposal | One line | Source | Proposed deps | Overlap / verdict |
|---|---|---|---|---|
| P-U1 | Publish PF-1 v5 (AP-01…20), snapshot, SPEC §3 projection, re-issue receipt | P §5 | — → P-U2 | KEEP; absorbs R CU0 principle half; live Board act needed |
| P-U2 | Namespace/ID migration to AP-## + `check-principles.py` lint | P §5 | P-U1 | KEEP; shares docs with C-U0 and data docs with P-U3/DU5 |
| P-U3 | Derivation/realization refresh (20 entries, B1–B6) + phase-gate refusal + evidence paths | P §5 | P-U2 | KEEP + **merge DU5** (same retired-script/evidence work) |
| C-U0 | Capability definition & catalogue reconciliation docs; §8.2/D79; re-point framework map | C §6 | O-1,O-2,O-4 | KEEP; absorbs R CU0 capability half; shares SPEC/architecture docs with P-U1 |
| C-U1 | Materialise C-01…C-22 rows under 7 domains (migration + seed) | C §6 | C-U0, DU2, DU3 | **MERGE DU2 + DU3 into C-U1** (3-way duplicate; C-U1 not otherwise independent) |
| C-U2 | Trace bridge: `trace_link` END_TYPES 10→18 (code only) | C §6 | none | = R CU1. KEEP; owns D §4.4 trace-end code; no DU owns it |
| C-U3 | Model-backed ADM artefacts + phase staleness + Board `subject_kind='model'` | C §6 | none | = R CU2. KEEP; scenario set omits board/model + view-mismatch rows |
| C-U4 | Join anchors + strategy/campaign fields + strict `campaign.create` + `campaign.get\|list` | C §6 | C-U2, O-7 | = R CU3. KEEP + **merge DU1** (its migration/data-catalogue half) |
| C-U5 | `benefits.trace` read + `benefit_link` text-ref resolution | C §6 | C-U2, C-U4 | = R CU4. KEEP + **merge R CU8** (read-time resolution per D §3.3; R CU8 says "backfill" — resolve) |
| C-U6 | Conveyor's own Motivation/Strategy model (live) + Phase A/B artefacts | C §6 | C-U2,C-U3,C-U4,C-U5,C-U7 | = R CU7 extended. KEEP + **merge DU6** (committed mirror + binding check) |
| C-U7 | `strategy-architect` skill + viewpoint table + allowlist tests | C §6 | C-U2,C-U4,C-U5 | = R CU6. KEEP; role/skill table rows owner-applied (O-8) |
| DU1 | Migration 0217 join anchors + data-catalogue registration | D §7 | none | **MERGE into C-U4**; its title "CU3/CU4" mis-aliases (should C-U4/CU3) |
| DU2 | Domain vocabulary 9→7 (migration 0218) + code/tests | D §7 | C-U0 | **MERGE into C-U1** |
| DU3 | `seed/capability-catalogue.json` + `seed_catalogue` create-only import | D §7 | DU2 | **MERGE into C-U1**; also owns C-U1 cap-cat-1/3/4 acceptance |
| DU4 | Contract migration 0219 drop `business_capability` | D §7 | DU3 live + release; C-U0 | KEEP (Phase 4, late); needs renumber |
| DU5 | Data-architecture evidence truth (retired generator, coverage, counts) | D §7 | none | **MERGE into P-U3** (overlaps `principles-der-1` + P-U2's data-doc edits) |
| DU6 | Committed model mirror + binding-completeness check | D §7 | C-U2/CU1, C-U6/CU7, DU3 | **MERGE into C-U6** (its verify overlaps `arch-model-2/4`) |
| R CU0 | Principle namespace + spec-drift reconciliation | R §8 | owner decisions 1–2 | **SPLIT**: principle half → P-U1, capability half → C-U0 |
| R CU1 | Trace bridge | R §8 | none | ≡ C-U2 |
| R CU2 | Model-backed ADM artefacts | R §8 | none | ≡ C-U3 |
| R CU3 | Strategy/campaign join 0217 | R §8 | CU1, dec. 3–6 | ≡ C-U4 (≡ DU1) |
| R CU4 | `benefits.trace` | R §8 | CU1, CU3 | ≡ C-U5 |
| R CU8 | Resolve `benefit_link` text refs | R §8 | CU1, CU3 | **MERGE into C-U5**; skeleton only (no scenarios) |
| R CU6 | Strategy-architect skill | R §8 | CU1, CU3, CU4 | ≡ C-U7 |
| R CU5 | Console "Motivation & Strategy" tab + benefit rail | R §8 | CU2, CU4 | KEEP as **C-U8** (orphan alias); **missing blocking dep C-U4** (counts need a linked campaign) |
| R CU7 | Conveyor's own Motivation & Strategy model | R §8 | CU1–CU6 | ≡ C-U6 (extended) |
| PT-1 / PT-2 | Baselines BL-01…05; 100 compliance reviews | R §7/§8 | — | NOT delivery units (governed programme work); keep out of the rollup split |

**Recommended canonical set — 14 issue-sized units** (absorbs the 26 proposals; 13 collapses, 1 new: **C-U9**, added by `04-consistency-audit.md` §9 MF-4 and defined in C §6 and the `INDEX.md` canonical unit table; this review as originally written listed 13; C-U4/C-U6 dependencies and C-U6 wave follow C §6 and `INDEX.md`):

| Canonical | Absorbs | One-line scope | Depends (issue) | Wave |
|---|---|---|---|---|
| P-U1 | P-U1, R CU0(a) | PF-1 v5 catalogue/snapshot/SPEC §3/receipt | — (sign-off precondition) | 1 |
| C-U0 | C-U0, R CU0(b) | Capability reconciliation docs + map re-point | P-U1 (shared docs) | 1b/2 |
| P-U2 | P-U2 | AP-## migration + citation lint | P-U1, C-U0 | 2 |
| P-U3 | P-U3, DU5 | Derivation/realization, gates, evidence truth | P-U2 | 3 |
| C-U1 | C-U1, DU2, DU3 | 9→7 domain migration + C-01…C-22 seed import | sign-off (O-1…O-4,O-9,O-11,O-12,D-3) | 1 |
| C-U2 | C-U2, R CU1 | `trace_link` ends 10→18 + tests | — | 1 |
| C-U3 | C-U3, R CU2 | Model-backed artefacts, staleness, Board model | — | 1 |
| **C-U9** | **new (MF-4)** | **Publish programme Motivation/Strategy model core (COA-01…07, VS-01…03 + ST-01…14, 21 active capability elements, Motivation spine, AP-01…20; no campaign/benefit bindings)** | **C-U1, C-U2, C-U3, P-U1** | **2** |
| C-U4 | C-U4, DU1, R CU3 | Join migration + strict campaign + `campaign.get\|list` | C-U2, C-U1, C-U9 (shared `migrate.rs`/data catalogue) | 2 |
| C-U5 | C-U5, R CU4, R CU8 | `benefits.trace` incl. text-ref resolution | C-U2, C-U4 | 3 |
| C-U7 | C-U7, R CU6 | Strategy-architect skill + viewpoints | C-U2, C-U4, C-U5 | 3 |
| C-U6 | C-U6, R CU7, DU6 | Programme model live + mirror/binding check | C-U9,C-U2,C-U3,C-U4,C-U5,C-U7,C-U1,P-U1 | 4 (after C-U7) |
| C-U8 | R CU5 | Console tab + benefit rail + Playwright | C-U3, C-U4, C-U5 | 3 |
| DU4 | DU4 | Drop `business_capability` after one release | C-U0, C-U1 live in a release | 4 |

**Dependency table (parallel vs sequential).**

| Wave | Can run in parallel | Sequential precondition |
|---|---|---|
| 1 | P-U1 · C-U1 · C-U2 · C-U3 | none (after owner sign-off in §3) |
| 1b/2 | C-U0 (after P-U1) · P-U2 (after C-U0) · C-U9 (after C-U1+C-U2+C-U3+P-U1) · C-U4 (after C-U2+C-U1+C-U9; file-sequenced with C-U1) | C-U1→C-U4 share `crates/store/src/migrate.rs`, `data-entities.json`, `data-architecture.md` → cannot be parallel PRs |
| 3 | C-U5 (after C-U4) · C-U7 (after C-U5) · C-U8 (after C-U3, C-U4, C-U5) · P-U3 (after P-U2) | C-U5 follows C-U4; C-U7/C-U8 follow C-U5 |
| 4 | C-U6 (after C-U9+C-U5+C-U7) · DU4 | C-U6 is last of the code chain; live authoring; DU4 after C-U1/C-U4 shipped and one release |

Critical paths: **(a)** P-U1 → C-U0 → P-U2 → P-U3; **(b)** C-U2 → C-U9 → C-U4 → C-U5 → C-U7 → C-U6; **(c)** C-U1 → C-U9 → C-U4.

## 2. Template compliance (contract: `origin/main:docs/plans/03-DELIVERY.md` L90-188, `.github/ISSUE_TEMPLATE/unit.md`, `scripts/ci/issue_contract.py` L61-130)

Required sections (`CONTRACT_SECTIONS`): Goal · Programme · References · Baseline · User story · Parts and acceptance criteria · Dependencies · Definition of ready · Definition of done (+ Plan/audit source, Current state measured, Out of scope, Deployment prerequisite, Open questions, Evidence at completion). Story regex requires literal `so that` (`issue_contract.py:112`); scenarios need own-line `@verify=<id>` + `Scenario:` + `Verify:` per `### P<n>` part; `Verify:` must route to an executable artifact since 2026-12-15; `live:`/`produced:` needs `acceptance-blocked-by #N` since 2026-12-16; INVEST with own evidence; DoD table one row per `@verify`, evidence filled.

**Gap codes (12 classes, 149 unit×class instances across 14 canonical units; 138 across the original 13 before C-U9):** G1 Goal+Plan/audit source · G2 Programme table values (Tranche/Brief/ADM phase/plateau/Benefits) · G3 References table + Baseline `main@sha`/date/blob shas · G4 Current state (measured) table · G5 story lacks literal `so that` · G6 no `### P<n>` Gherkin `Feature:`/`Scenario:` with `Verify:` per scenario · G7 no INVEST six rows with own evidence · G8 no per-scenario DoD table · G9 no typed Dependencies table (`blocked-by`/`blocks`/`related`, issue #, source) · G10 no action/schema acceptance (registry, `parity_http_mcp`, `served-spec.lock.json`, `actions.json`, design-pack index) · G11 no Out of scope / Deployment prerequisite / Open questions / Evidence at completion, labels, rollup sub-issue link, live gate · G12 `board.py --contract-body`/`--dor` not run; split justification (repo rule: ≤5 splits / package issues, `issue-create` §4).

| Canonical | Source of skeleton | Missing gap codes |
|---|---|---|
| P-U1 | P §5 story + 4 `@verify` bullets | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 (partial G10 n/a) |
| C-U0 | C §6 story + 4 bullets + "Depends: O-1,O-2,O-4" | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| P-U2 | P §5 story + 4 bullets | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| C-U1 | C §6 + DU2 + DU3 stories + 12 bullets + DoD lines | G1,G2,G3,G4,G5,G6,G7,G8,G9,G10,G11,G12 |
| C-U2 | C-U2 4 bullets + prior CU1 (Gherkin, INVEST, DoD prose, deps) | G1,G2,G3,G4,G6,G8,G9,G10,G11,G12 |
| C-U3 | C-U3 4 bullets + prior CU2 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G6,G8,G9,G10,G11,G12 |
| C-U9 | C §6 C-U9 story + 3 `@verify` bullets (new, MF-4; no prior skeleton) | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| C-U4 | C-U4 4 bullets + DU1 4 bullets/DoD + prior CU3 | G1,G2,G3,G4,G5,G6,G8,G9,G10,G11,G12 |
| C-U5 | C-U5 4 bullets + prior CU4; R CU8 skeleton has no scenarios | G1,G2,G3,G4,G5,G6(partial: CU8 rows),G8,G9,G10,G11,G12 |
| C-U7 | C-U7 3 bullets + prior CU6 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G5,G6,G8,G9,G11,G12 |
| C-U6 | C-U6 4 bullets + DU6 4 bullets/DoD + prior CU7 | G1,G2,G3,G4,G5,G6,G8,G9,G11,G12 |
| C-U8 | prior CU5 (Gherkin, INVEST, DoD prose) | G1,G2,G3,G4,G6,G8,G9,G11,G12 |
| P-U3 | P-U3 4 bullets + DU5 4 bullets/DoD | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |
| DU4 | DU4 3 bullets + DoD line | G1,G2,G3,G4,G5,G6,G7,G8,G9,G11,G12 |

Notes for the splitter: every decision-doc skeleton is a **unit proposal, not an issue body**; all P/C/D story lines (incl. C-U9) use `so` or omit the clause (C-U3…C-U7 and C-U9 omit it), so every story must be rewritten with `so that` or taken from the prior report/analysis (which already has valid `so that` stories for CU1–CU7). `cargo test -p conveyor-api --test togaf_architecture_phases` (prior CU2.4) exists (`crates/api/tests/togaf_architecture_phases.rs`; package `conveyor-api` at `crates/api/Cargo.toml:2`); `trace_link_ends`, `strategy_join`, `campaign_join`, `benefits_trace`, `architecture_destination` targets exist only as "to create" — mark them and verify the crate (`crates/actions/tests` vs `crates/store/tests`).

## 3. Owner decisions blocking units

Deduped from P §6, C §7, D §8, audit §7, R §10 (line numbers quoted in the original review are superseded; resolve by section).

| Decision | Blocks | Blocks issue creation / delivery |
|---|---|---|
| 1. PF-1 v5 AP-01…AP-20 text/IDs, decision row, adoption date (P §6; D-1; audit 1) | P-U1 (live artefact/Board), P-U2, P-U3 | creation (shapes catalogue snapshot/SPEC) + delivery (Board receipt) |
| 2. DP-1…DP-13 fold into v5 now vs crosswalked domain extension (P §6; D-1; audit 2) | P-U1, P-U2 | creation |
| 3. Waiver for live compliance reviews still citing old `P#` (P §6; audit 3) | P-U3 (compliance scenario) | delivery only (waiver later) |
| 4. C-01…C-22, 7 domains, one-definition-two-usages, adoption date (C O-1…O-4; D-2; audit 4) | C-U0, C-U1, C-U3/C-U6 | creation |
| 5. O-5 SAFe `value_stream` row ↔ element pair; stages/COA model-only (C §7; audit 5) | C-U2, C-U1, C-U6 | creation |
| 6. O-6/D-5 catalogue as planning unit, 17 projects stay, `capabilities.portfolio`, Board `subject_kind='model'` (audit 6) | C-U3, C-U1, C-U6 | creation |
| 7. O-7/D-5 `0226` anchors, strict `campaign.create`, conveyor SoR (audit 7; R dec. 3–6; incl. R dec. 4 "approved strategy set" definition) | C-U4, C-U5, C-U8 | creation |
| 8. O-8 `strategy-architect` skill + role/skill table rows (audit 8) | C-U7 | creation (skill); delivery (owner-applied role rows) |
| 9. O-9/D-9 AP-03 + AP-12 seed bootstrap: draft+publish vs owner exception (P §6a; audit §8 item 14) | C-U1 | creation |
| 10. O-10/D-10 AP-11 dual representations + canonical `meta.principles` rule (P §6b) | C-U1, C-U6, C-U4 (links) | creation |
| 11. O-11/D-11 AP-09 C-11 DEFERRED, not seeded active until M3 (P §6c) | C-U1 | creation |
| 12. O-12/D-12 AP-04 instrument/noise band for `benefits.trace`, `capabilities.portfolio`, seed (P §6d) | C-U1, C-U5, C-U6 | creation; if deferred → delivery |
| 13. D-3 `0227` delete legacy 9 rows vs hide (D §8; audit 9) | C-U1 | creation |
| 14. D-4 per-tenant seed for every active tenant (C O-3; D-4; audit 10) | C-U1 | creation (confirm); delivery (live tenants) |
| 15. D-6 `0228` timing ≥1 release + tenant-unique code (D §8; audit 11) | DU4 | delivery (create as blocked) |
| 16. D-7 retired `build-programme-seed.py` / `coverage.json` build product (D §8; audit 12) | P-U3 | confirm before creation (docs already recommend) |
| 17. D-8 no entry trace end / no trace meta column (D §8; audit 13) | P-U2, C-U2, C-U6 | creation |
| R dec. 9 (profile stays permissive), dec. 10 (content provenance deferred) | none | not blocking — record as answered/deferred |

**Minimal sign-off checklist (in order; sign, then split):**
1. Adopt PF-1 v5 (AP-01…AP-20 text/IDs, adoption date) and decide DP-1…DP-13 fold vs crosswalked (rows 1–2).
2. Adopt C-01…C-22, the 7 L1 domains, and "one definition, two usages" + adoption date (row 4).
3. Confirm O-5 (value_stream pair; stages/COA model-only) and D-8 (no entry end/meta) (rows 5, 17).
4. Confirm O-6/D-5 (planning unit, Board model subject, `capabilities.portfolio`), O-7 (anchors, strict campaign, SoR; record the "approved strategy set" rule from R dec. 4) — unlocks C-U3/C-U4/C-U5/C-U8 (rows 6–7).
5. Confirm O-8 (skill + owner-applied role rows) — unlocks C-U7 (row 8).
6. Confirm O-9…O-12/D-9…D-12 (AP-03/AP-11/AP-09/AP-04) and D-3, D-4, D-6, D-7 — unlocks C-U1, DU4, P-U3 (rows 9–15).
7. Note D-7 confirmed and the old-P# waiver (row 3) as a delivery-only follow-up; record R dec. 9–10 as answered/deferred. Then split.

## 4. Traceability (spot-checked across P, C, D, audit, R, Agent A/B; `origin/main`)

| Family | Defined in | Cited in | Verdict |
|---|---|---|---|
| AP-01…AP-20 | P §2a/§2b (all 20) | C §3b cites 17/20 (AP-05, AP-07, AP-12 uncited — no phantom IDs); D cites 7; audit §5 all classes; R pre-namespace (P1–P11/PF-1 P1–P10) | Consistent; 3 APs have no capability row citation (non-blocking) |
| C-01…C-22 | C §3a/§3b (all 22); 7 domains | D cites C-01/C-11/C-18…22; P cites C-01/C-11/C-22; R says C-01…C-17 | Consistent; R superseded |
| 7 domain codes | C §3 L42; D §3.3 L82 | identical in both; 9→7 map covers all 9 old codes | Consistent |
| VS-01…03, ST-01…14, COA-01…07 | Agent A §3.10–3.11 | C §3b (all 14 ST, 3 VS), D §3.1/§3.4, R | Consistent; C-21 leaves OUT-04→GO-01 vs GO-04 conflict open |
| G-01…G-12 | Agent A §5 | R cites 11 (omits G-08); P G-04/G-06; C G-06/G-07/G-10/G-12; D none | Consistent after G-12 correction; R still carries wrong G-12 "restore coverage.json" |
| CU0…CU8 | R §8 | C maps CU0→C-U0, CU1→C-U2, CU2→C-U3, CU3→C-U4, CU4→C-U5, CU6→C-U7, CU7→C-U6; CU5/CU8 un-mapped; C-U1 new | Fully mapped only after §1 merges; C tables still mix bare `CU#` aliases (§3a/§4/§5/§7) |
| PT-1/PT-2 | R §7/§8 | C §7, D §6 | Consistent; not delivery units |

**Residual divergences to resolve at split time:** (1) R (prior) still says 17 capabilities, one migration `0217`, "restore `coverage.json`" (§7; line ref in the original review is superseded) — mark R superseded except CU5/CU8 detail; (2) R CU8 says "backfill/resolve procedure", D §3.3 says read-time resolution, no backfill — adopt D, merge into C-U5; (3) C-U6 vs C-U8 dependencies: R CU5 omits CU3 (=C-U4) though its counts need a linked campaign; (4) C §5 assigns `capabilities.portfolio` to "C-U1/C-U6" — assign to exactly one (recommend C-U1); (5) D §4.4 code-only changes (trace ends, Board model, artefact validation, campaign/strategy, reads) have no DU owner — owned by C-U2/C-U3/C-U4/C-U5; (6) D DU1 title says "DU3/CU4" — should be C-U4/CU3; (7) C-U3 scenarios omit Board `subject_kind='model'` and prior CU2.3 view-mismatch; (8) baseline/ids: docs cite `d1e3b86951`, `origin/main` is `719bff5352`; `migrate.rs:906-919` shows `0223`–`0225` landed and notes "memory lane takes 0217-0222" — **0217/0218/0219 are stale; next free is 0226**.

## 5. First wave and sequential chains (after sign-off)

| Session | Issue | Reads |
|---|---|---|
| S1 | P-U1 | P §1-§4, §6, audit §8; SPEC §3/§8.1; `architecture_phase_review.rs`; `architecture_reissue_evidence.sh`; `conveyor-gate-approval` |
| S2 | C-U2 | C §3d/§6, D §4.4; `crates/store/src/trace_link.rs`, `model.rs:1353`; Agent B CU1 |
| S3 | C-U3 | C §6, D §4.4; `crates/actions/src/architecture.rs`, `store/src/architecture.rs`; Agent B CU2 |
| S4 | C-U1 | C §3/§5/§7, D §4.2/§5; `capability_domain.rs`, `capability.rs`, `provisioning.rs`, `seed/`; C O-9/O-11/O-12 |

Then: **chain A (docs)** C-U0 → P-U2 → P-U3 (one session each; shared files force sequence); **chain B (code)** C-U9 → C-U4 → C-U5 → C-U7 → C-U6; **C-U8** after C-U5; **DU4** last. Every session reads `docs/plans/03-DELIVERY.md` § Issue content contract, `.github/ISSUE_TEMPLATE/unit.md`, `.claude/skills/issue-create/SKILL.md`, `.claude/skills/bdd-delivery/SKILL.md`, SPEC §5.8, and re-verifies its refs at `origin/main`.

## 6. Gaps to close before splitting

| Gap | Measured fact | Fix before split |
|---|---|---|
| Baseline stale | docs measured at `d1e3b86951`; `origin/main` = `719bff5352` (#3045) | re-baseline; record `main@<sha>`, date, blob shas |
| Migration ids | `0217`–`0222` noted taken by memory lane (`migrate.rs:908-909`); `0223`–`0225` exist (main's own migrations) | applied mapping: **`0226` = C-U4** (strategy/architecture join anchors) / **`0227` = C-U1** (capability domain vocabulary 9→7) / **`0228` = DU4** (drop `business_capability`, later release); re-check `migrations/README.md:43-55` at pickup |
| Shared files | C-U1 and C-U4 both touch `migrate.rs`, `data-entities.json`, `data-architecture.md`; P-U1/C-U0 share SPEC/architecture docs | sequence as §1 (blocked-by), or one session |
| Exact paths | P cites ellipsised successors; full names at `origin/main`: `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-74a4-ab47-d84fcb283a8d.md` and `01a2024b-6fec-76e7-9b7d-4c8f89fcead8.md` | use full paths |
| Test/script names | `scripts/ci/check-principles.py`, `catalogue.v5.json`, `seed/capability-catalogue.json`, `apps/web/e2e/motivation-strategy.spec.ts`, test targets `trace_link_ends` / `strategy_join` / `campaign_join` / `benefits_trace` / `architecture_destination` do not exist (to create); `togaf_architecture_phases` (prior CU2.4) exists at `crates/api/tests/togaf_architecture_phases.rs`; existing: `scripts/check-migration-ledger.py --check`, `scripts/check-data-architecture.py --check\|--write`, `scripts/check-data-governance.py --check`, `scripts/build-coverage.py --check`, `scripts/ci/tests/data_architecture_review.sh`, `scripts/ci/tests/architecture_reissue_evidence.sh`, `scripts/programme-record.py` | mark `to create`; correct package/target; live acts as `live:` + `acceptance-blocked-by #N` |
| Source refs | original `.pptx` decks **present** in `04-originals/` (`TOGAF-ADM-Non-Agentic-English-Reviewed.pptx`, `ADM-Applied-on-Architecture-Capability.pptx`); transcripts `03-sources/01-deck-togaf-adm-non-agentic.md` and `03-sources/02-deck-adm-applied-architecture-capability.md` (59/59 slides each); Horizzon URL unreadable (JS shell); 7 readable URLs in `03-sources/03-articles-digest.md` | already packaged under `04-originals/` and `03-sources/`; list the 8 URLs with status; do not claim the unreadable one |
| Artifact layout | 16 source markdown files (`archimate-*.md` working copies), no index at review time | package now laid out as `INDEX.md` + `00-decisions/`, `01-prior/`, `02-inputs/`, `03-sources/`, `04-originals/`; `INDEX.md` lists each file with role/status/sha256/bytes, baseline `origin/main` sha, the 8 URLs + status, the exact repo paths each decision governs (P §4b, C §5, D §4.4/§5, audit §8), the 5 convention paths (§5), and the canonical unit → source-section map |

**Top 3 to close before splitting:** (1) owner sign-off rows 1–17 (§3) with adoption dates — no issue can carry a frozen contract without them; (2) re-baseline to `719bff5352` and renumber migrations (`0217`–`0219` → `0226`–`0228`) plus sequence C-U1/C-U4/C-U9; (3) rewrite the 14 canonical units into contract bodies (Goal, Programme table with live Tranche/Brief/ADM phase/Benefits, References+blob shas, measured Current state, `so that` story, `### P<n>` Gherkin with routed `Verify:`, INVEST, per-`@verify` DoD table) — pass `python3 scripts/ci/board.py --contract-body <body>` before creating any issue.


---

# ===== FILE: 01-prior/01-strategy-motivation-report-plan.md =====

# Conveyor as an architecture-capable application — ArchiMate 3.2 Motivation, Strategy and Business Architecture: report and plan

> **PRIOR INPUT — historical working document, not a decision.** This is a prior input; where it differs from `00-decisions/*`, the decisions win (read `00-decisions/` in order; the package landing page is `INDEX.md`). Original text is retained below.
>
> **Still authoritative as input:** §2 evidence-label definitions (BUILT / CLAIMED / ABSENT / PROPOSED / UNVERIFIED); §4 corrected Motivation & Strategy inventory summary (element definitions rest on `01-prior/02-strategy-motivation-analysis.md` §3); §6 hybrid `models.*` design, five pillars and to-be diagram (with the pinned edge directions below); §8 prior unit stories as input only.
>
> **Superseded where different:**
> - **Unit names** — prior `CU0…CU8` are not the canonical units; the canonical 14-unit set (`P-U1…P-U3`, `C-U0…C-U9`, `DU4`) is in top-level `UNITS.md` (and `00-decisions/06-final-review-readiness.md` §1).
> - **Migrations** — prior `0217–0219` → decided `0226` (`0226_strategy_architecture_join.sql`, C-U4), `0227` (`0227_capability_domain_vocabulary.sql`, C-U1) and `0228` (`0228_drop_business_capability.sql`, DU4) in `00-decisions/03-data-architecture-evolution.md` §4; this file's `0217` reads `0226`.
> - **Capabilities** — prior 17 capabilities (`C-01…C-17`) → **22 defined / 21 active** (`C-01…C-22`; `C-11` DEFERRED) in `00-decisions/02-capability-catalogue-decision.md` §3; prior `CAP-01…CAP-14` is a coarse pre-decision family, not renamed mechanically.
> - **Principles** — the two old P-series (`SPEC P1–P11`, `PF-1 P1–P10`) → PF-1 v5 **AP-01…AP-20** in `00-decisions/01-principles-authoritative.md` §2; old `P#` → `AP-##` crosswalk is §4a.
> - **`coverage.json`** — "restore `coverage.json` to `origin/main`" is wrong: `coverage.json` is a gitignored build product; `scripts/build-programme-seed.py` is retired (D-7, `00-decisions/03-data-architecture-evolution.md` §8).
> - **Owner decisions** — §10 prior decisions 1–10 are superseded by the canonical 17 decisions in `00-decisions/06-final-review-readiness.md` §3.
> - **Legacy ids** — `COA-N1…COA-N6` (§7) are prior analysis proposals, not the canonical `COA-01…COA-07` (`01-prior/02-strategy-motivation-analysis.md` §3.11; `00-decisions/02-capability-catalogue-decision.md` §3b).
>
> **Edge legality (`00-decisions/03-data-architecture-evolution.md` §3.1; profile `crates/domain/src/profile/archimate.rs`):** the relationship kind is `serving` (there is no `serves`); `capability -[realization]-> course_of_action`; `outcome -[realization]-> goal`.

**Status:** report + proposals only (no code, no issues, no branches). **Evidence base:** `origin/main` `d1e3b86951` (2026-12-18 20:29 UTC), read 2026-12-19. **Synthesis:** Agent A (strategy/motivation analysis) + Agent B (product capability design) + five source files, all packaged under `01-prior/` and `03-sources/` (§12).

---

## 1. Executive summary

- **Verdict on the Gemini draft.** Directionally right about the two layers, wrong on notation and substance: it uses the profile-deferred `constraint` kind, a non-existent `restricts` relationship, reverses Capability→Course of Action and Outcome→Goal, draws Outcome in the Strategy layer, collapses the repo's 17-capability catalogue into 5 "domains", and lists closed T0–T3/T13 work as live courses of action. Use it as stimulus, not as a model.
- **The real model in one breath.** 3 value streams (VS-01 concept-to-benefit, VS-02 telemetry-to-configuration, VS-03 brief-to-campaign) with 14 stages; 17 catalogue capabilities (C-01…C-17); 7 live courses of action (COA-01…07); a Motivation spine of 8 stakeholders, 10 drivers, 8 assessments, 12 goals, 14 requirements, 8 constraints (as requirement tagged *constraint*), and two competing principle catalogues (SPEC P1–P11 vs PF-1 P1–P10).
- **Root cause of the disjointment.** Two schemas with no join: strategy/marketing rows (`strategy_set` 0200, `campaign`/`lead` 0208, `lead_*` 0212) link only to document/approval/card/user; the change machinery has no first-class Driver/Goal/Outcome/Course-of-Action/Resource rows; `benefit_link` references are TEXT (`0044`); the `models.*` graph exists but `trace_link::END_TYPES` cannot write a `model_element` end.
- **Recommended capability (3 lines).** One `models.*` graph under `conveyor-archimate-3.2-v1` is the single Motivation/Strategy graph; existing typed rows (`capability`, SAFe `value_stream`, `governed_asset`, `benefit_profile`, `strategy_set`, `campaign`) stay authoritative and are bound through `trace_link` (principle/requirement via the existing `meta.governed_asset_id`); `architecture_artifact` stays the ADM deliverable layer, hash-bound to a published model revision.
- **Shape of the change.** One expand-only migration `0217` (proposed; next ledger id after `0216`, verified), extended `trace_link` ends, new reads `benefits.trace` and `campaign.get|list`, a new `strategy-architect` skill + extended `archimate-modeller`, and one console tab. No new per-kind tables.
- **Top 5 priorities.** (0) Phase 0: resolve the principle namespace and the 0187/§8.2 capability drift; (1) CU1 trace bridge; (2) CU3 strategy/campaign/programme join (`0217`); (3) CU2 model-backed artefacts + staleness gate; (4) CU6 skill, CU5 console tab, CU7 conveyor's own model. Parallel track: benefits baselines BL-01…BL-05 and the 100 live contracts without a compliance review.
- **Owner decisions needed:** 10 (§10). Top 3: the principle namespace; capability spec text vs merged `capability`; campaign linkage strictness + system of record for leads/campaigns.

---

## 2. Method & evidence rules

**Sources.** Agent A `01-prior/02-strategy-motivation-analysis.md`; Agent B `01-prior/03-app-capability-analysis.md`; owner deck 1 `03-sources/01-deck-togaf-adm-non-agentic.md`; owner deck 2 `03-sources/02-deck-adm-applied-architecture-capability.md`; `03-sources/03-articles-digest.md` (8 URLs, 7 readable, 1 JS-only unreadable); `03-sources/04-gemini-model-ideas.md`; `03-sources/05-repo-evidence.md`.

**Evidence labels** (used throughout):
- **BUILT** — migration, action, seed row, test or code present at `origin/main` (`d1e3b86951`). Seed rows are "BUILT (seed row present)".
- **CLAIMED** — SPEC_V2 / plan / decision text or a committed model snapshot only.
- **ABSENT** — no row, action or model element anywhere.
- **PROPOSED** — design in this report; not built.
- **UNVERIFIED** — not checkable from the repo (e.g. live DB state, JS-only article).

**Verification done for this report (read-only, `git show origin/main:<path>`):** `origin/main` = `d1e3b86951` (2026-12-18); worktree HEAD `62564aa679` lags one commit; latest migration `migrations/0216_process_step_wait_kind.sql` (so `0217` is the next free id); `docs/design/data/coverage.json` is absent from `origin/main` (`git show` exit 128); profile = 30 element kinds / 11 relationships with `outcome` in `Layer::Motivation` and `constraint` deferred (`crates/domain/src/profile/archimate.rs`); `trace_link::END_TYPES` = 10 types, no `model_element` (`crates/store/src/trace_link.rs`); `strategy_set` columns (`migrations/0200_strategy_capability.sql:12–40`) and `campaign` columns (`migrations/0208_campaign_lead_sales.sql:10–30`) re-read. No live DB was queried; no browser was used.

**Where A and B differ — resolved here:**
| Topic | Agent A | Agent B | Resolution |
|---|---|---|---|
| ID naming | `COA-N1..N6` (courses of action), `G-01..12` | `CU1..CU7` (delivery units), `ARCH-CU*` | Different abstraction levels, not competing names; mapping in §7. Gaps stay `G-xx`; units stay `CU#`. |
| Home for Motivation/Strategy | `models.*` graph *or* canonical link (`COA-N1`) | `models.*` graph is the single representation | Adopt B: `models.*` graph, typed rows bound. |
| Join mechanism | `trace_link` or "a thin link table" | extend existing `trace_link`; no new tables | Adopt B: extend `trace_link`; no new table. |
| Value-stream stages | rows only "if a named procedure reads them" | stages exist only in the model; SAFe row linked by `trace_link` | Adopt B: stages in the model only; SAFe `value_stream` row linked; no stage table. |
| B §4.1 diagram | — | draws `COA →\|realization\| CAP` | **Reversed** vs B's own prose, ArchiMate 3.2 and A: correct form is `CAPABILITY →\|realization\| COURSE_OF_ACTION`. Fixed in §6. |
| Migration id | none | `0217` proposed | Confirmed next free id after `0216`; still must pass `scripts/check-migration-ledger.py`. |

**Source limitations.** Horizzon "ArchiMate Strategy Elements" (URL 1) returned a JS shell — nothing is claimed from it. The two decks are TOGAF ADM slide captures (59 slides each, fully transcribed). No source covers the AI-agent vs business capability distinction; that is conveyor-specific (SPEC §8.2, D79). Agent A's inventory has no standalone Outcome table: `OUT-xx` ids appear only inside the trace chains (from the P0 model and benefit links).

---

## 3. As-is — what the conveyor is and what architecture capability exists today

The conveyor is a multi-tenant, three-surface (Leptos web, Bevy Walk, `/mcp`) record engine whose thesis is "an organisation is a set of positions making decisions and doing work under governance" (SPEC §2); every handoff, decision and claim is a durable row (SPEC §2 L236–238).

| Area | Built at `origin/main` (evidence) | Gap |
|---|---|---|
| Model layer | `models.*` tables from `0009_s08_models.sql` (language widened by `0153`); profile `conveyor-archimate-3.2-v1` = 30 kinds (Strategy 4, Motivation 7) / 11 relationships; actions `models.create\|get\|list\|update\|delete\|validate\|publish\|render\|compare\|import_xmi\|export_xmi\|export_bpmn\|gaps\|impact\|completeness\|traceability`, `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`, `view_connections.*` (`crates/actions/src/model/`). Validates profile legality, dangling ends, `meta.governed_asset_id`. | `model.project_id` nullable only — no programme/portfolio anchor (`0009:41–67`); `trace_link::END_TYPES` omits `model_element` though `models.traceability` counts it (Agent B: `store/src/model.rs:1344–1370` vs `trace_link.rs:43–56`); same-layer rule for 4 structural kinds only — no full 30×11 matrix (by design, §8.6). |
| ADM artefact repository (T9) | `0054_architecture.sql`: `artifact_type` (38 seeded types incl. `principles_catalog`, `stakeholder_map`, `driver_goal_objective`, `requirements_catalog`, `business_capability_map`, `benefits_diagram`), `adm_profile`, `governance_body`, `architecture_contract` (4 kinds; `0207` metadata), `architecture_artifact` + `_entry` + `_link`, `architecture_compliance_review` (6 levels), `architecture_waiver`, `architecture_maturity` (9 dims), `architecture_skill_assessment` (7 categories); `0141` iterations; `architecture.*` actions (~40) incl. `phases_advance`, `board_decide`, `reviews_*`, `waivers_*`. | `architecture_artifact_link` is artefact↔artefact only; `meta.model_id/graph_hash/render_sha256` are written by the skill, not validated; no `Board` model subject; `phases_advance` does not check a bound model is published or current. |
| Change machinery (MSP / SAFe / PMP) | `0044, 0089, 0136, 0140, 0144–0148, 0187`: `programme`, `programme_tranche`, `benefit_profile`, `benefit_link`, `benefit_transition`, `stakeholder_profile`, SAFe `value_stream` (flat, portfolio-scoped, `0144:14–45`), `strategic_theme` (`0147:14–32`), `capability` (merged `business_capability` by `0187`), `wbs_node`, `project_baseline`, `governed_asset` (principle/requirement). | No Driver/Assessment/Goal/Outcome/Course-of-Action/Resource rows (model element kinds or JSON entries only — G-01); `benefit_link.capability_ref` / `strategic_objective` / `operational_outcome` are TEXT, `benefit_profile.capabilities` JSONB (`0044:264–340`); no value-stream stages (G-05); baselines mostly unmeasured (G-06). |
| Strategy / marketing rows | `0200_strategy_capability.sql`: `strategy_set`, `strategy_claim`, `strategy_brand_fact`, `strategy_brand_identity`; `strategy.set_create\|set_get\|claim_add\|claim_use\|brand_identity_set`; gates `strategy.claim.approve`, `strategy.brand_identity.approve`. `0208_campaign_lead_sales.sql`: `campaign`, `lead`, `sales_transition`; `campaign.create`, `lead.*`, `sales.*`. `0212`: `lead_qualification`, `lead_handover`; `lead.qualify\|handover`. `0191` `site_publish`, `blog.*`, `content.*`, `media.*`, `produce.*`. | No FK from `strategy_set`, `campaign`, `lead` to programme/portfolio/project/capability/goal/outcome/benefit (G-02); `strategy_set.subject` free text (G-11); no `campaign.get\|list`; no course-of-action provenance. Sibling repos (`merqi-site`, `marketing`, `growth`, `w2v_orchestrator`) never reference conveyor. |
| Trace & governance | `trace_link` (10 end types, 5 edge kinds `traces\|realises\|derives\|satisfies\|conflicts`), `governed_asset` principle/requirement + `principles.*`/`requirements.*`, compliance reviews/waivers/board, `architecture.phases_advance`, `benefit_profile` six field groups. | 173 compliance reviews cover 51 of 151 live contracts → **100 live contracts have no compliance review**; 20 of 73 projects have no live contract (study 2026-12-16) — G-07. Two principle catalogues (G-04). |
| Skills & surfaces | `.claude/skills/{archimate-modeller,programme-architect,benefits-manager,programme-manager,uml-modeller,bpmn-modeller,…}` with allowlist tests; `apps/web` Architecture destination; MCP parity (`parity_http_mcp.rs`). | No `strategy-architect` skill; no Motivation & Strategy tab/read; no benefit rail trace. |
| Seeds & coverage | `seed/programme.json`, `seed/programme-definition.json` (frozen); 120 committed `.archimate.json` snapshots under `docs/architecture/`; P0 `preliminary_psa.archimate.json` uses the legal motivation edges. | `coverage.json` cited by SPEC §0.2 not tracked on `origin/main` (G-12); `capability-model.md` is a static draft, not a `models.*` row (G-10). |

**Drift findings (fix or decide first).**

| ID | Drift | Evidence | Where resolved |
|---|---|---|---|
| D-01 | Two principle catalogues: SPEC §3 **P1–P11** invariants vs live PF-1 architecture principles **P1–P10** (One model one store; Every mutation is an action; …; One deployable service per concept). `programme-architecture.md` §2 L38–40 claims PF-1 = SPEC P1–P11 "adopted unchanged". | `SPEC_V2.md:254–264`; `preliminary_psa.archimate.json` `p1–p10`; `docs/evidence/architecture-links/2026-12-12-reissue.md` | Phase 0, owner decision 1 (G-04) |
| D-02 | `0187_capability_merge.sql` merged `business_capability` into `capability` (ids preserved; business identity via `portfolio_id`/`parent_id`/`domain_id`), but SPEC §8.2 L1380/L1389 and D79 L2455 still say two tables; `capability-model.md` §5 lists retired `business_capabilities.*` actions (0 hits in code). | `0187`; SPEC §8.2; D79; `crates/store/src/architecture.rs` | Phase 0, owner decision 2 (G-09) |
| D-03 | 17-capability catalogue (C-01…C-17) and resource catalogue live only in a draft static document; explicitly "not a `models.*` row". | `docs/plans/architecture/capability-model.md` L17, §2 L60–85 | CU7 (G-10) |
| D-04 | Status source `coverage.json` absent from `origin/main`. | `git show origin/main:docs/design/data/coverage.json` → exit 128 (re-verified) | Phase 0 (G-12) |
| D-05 | `value_stream` name collision: SAFe portfolio row (`0144`) vs ArchiMate element kind; no stages on the row. | `0144_safe_levels.sql:14–45` | Owner decision 7 |
| D-06 | "Approved strategy set" undefined: only per-claim and brand-identity approvals exist. | `0200_strategy_capability.sql:51–186` | Owner decision 4 |
| D-07 | SPEC §8.6 says "no ArchiMate modelling tool… not a live metamodel"; `models.*` now validates profile kinds/relationships. | SPEC §8.6 L1510–1527 vs `crates/domain/src/validate.rs` | Wording stays §8.6-honest (R10) |
| D-08 | 2026-12-16 study: 13 benefit profiles, 18 benefit links, 31 measurements, 13 transitions; seed B1–B12 baselines mostly "not measured"; BL-01…BL-05 all `unmeasured`. | `docs/design/Program_Architecture_and_Benefits_Realization.md` §5; `M1/benefit-baselines.md` §1 | Parallel track (G-06) |

---

## 4. The corrected Motivation & Strategy architecture model

**Inventory summary.** Full definitions, evidence and status per element are in Agent A §3. Counts below are inventory entries, not a claim that all are BUILT: most Motivation/Strategy content is CLAIMED (SPEC/plan/snapshot); mechanisms (tables/actions/validation) are BUILT.

| ArchiMate layer | Concept | Inventory IDs | Count | Notes |
|---|---|---|---|---|
| Motivation | Stakeholder | SH-01…SH-08 | 8 | `stakeholder_profile` table BUILT; no link to model elements |
| Motivation | Driver | DR-01…DR-10 | 10 | No row; model kind / JSON only |
| Motivation | Assessment | AS-01…AS-08 | 8 | No row; maturity/skills are architecture-capability assessments |
| Motivation | Goal | GO-01…GO-12 | 12 | No row; P0 model `goal-audit` etc.; B1–B12 seed links |
| Motivation | Outcome | OUT-xx (in chains: OUT-02…05, 07…10) | — | Motivation layer (`archimate.rs:113–116`); no standalone inventory table in A |
| Motivation | Principle | PR-01…PR-11 (SPEC); PF-01…PF-10 (PF-1) | 11 + 10 | `governed_asset(kind='principle')` + `principles.*` BUILT; two catalogues (D-01) |
| Motivation | Requirement | RQ-01…RQ-14 | 14 | `governed_asset(kind='requirement')` + `requirements.*` BUILT; Catalog types `condition\|constraint\|assumption\|delta` |
| Motivation | Constraint | CON-01…CON-08 | 8 | Modelled as `requirement` tagged *constraint* (`constraint` kind deferred) |
| Strategy | Resource | RES-01…RES-14 | 14 | No row; catalogue in `capability-model.md` §3 (draft) |
| Strategy | Capability | CAP-01…CAP-14 rows ↔ C-01…C-17 | 14 rows / 17 C-IDs | `capability` table BUILT (0187); catalogue CLAIMED; CAP-10 sales deferred (M3, ruling 26) |
| Strategy | Value Stream | VS-01…VS-03 + ST-01…ST-14 | 3 + 14 | CLAIMED only; SAFe `value_stream` row is flat/portfolio-scoped, not this concept |
| Strategy | Course of Action | COA-01…COA-07 | 7 | No row; live COAs (M8 closure, Wave D, Wave B, T20/C2, M7, CMMI-5, tool estate) |

**Most important legal corrections vs the Gemini draft** (full critique in Agent A §2).

| Gemini claim | Verdict | Legal form |
|---|---|---|
| `C1` «Constraint» (Non-Goals) | **ILLEGAL kind** — profile defers `constraint` (`archimate.rs:5–7, 96`) | `requirement` governed_asset tagged *constraint*; the Requirements Catalog already has the `constraint` type (SPEC §8.1 L1318–1320). Adding `constraint` is a profile data change, not a diagram workaround. |
| `G1/G2/G3 --realizes--> O1/O2` | **REVERSED** | `OUTCOME -[realization]-> GOAL` (the pinned motivation edge; P0 model `d3` `out-reviewed → goal-audit`). |
| `COA1/2/3 --realizes--> CAP*` | **REVERSED** | `CAPABILITY -[realization]-> COURSE_OF_ACTION`; the course of action realizes/influences Goal or Outcome; a change initiative is `work_package\|deliverable -[realization]-> capability`. |
| `C1 --restricts--> G1/G3` | **ILLEGAL kind** — no `restricts` among the 11 relationships | `requirement -[influence]-> goal` (influence with +/- modifier) or same-layer `association`. |
| Outcome drawn in Strategy layer (and NILUS lists it there) | **MIS-LAYERED** | `outcome` is `Layer::Motivation`; `VALUE_STREAM -[realization]-> OUTCOME` is a legal cross-layer edge. |
| 5 coarse capabilities `CAP1–CAP5` | **MIS-TYPED / coarse** | Repo catalogue is 17 (C-01…C-17); §0.2's five items are capability *domains* (groupings of projects); CAP4 hides deferred sales (M3) and video (D84). |
| `RES1–RES5` resource bundles | **OVER-BUNDLED** | `resource` is profile-legal and `resource -[assignment]-> capability` is correct; the elements mix Business/Application/Technology layers (`capability-model.md` §3 R-A/R-T/R-D/R-H/R-E). |
| `COA1–3` = T0–T3 + T13 spine first | **OUTDATED** | T0, T1, T2, T3, T13 are all `closed` in `seed/programme.json`; live COAs are COA-01…COA-07. |
| `P1–P5, P11` as principles; `D1` = closed triage sets | **MISLABELLED / MIS-CITED** | Two P-series conflict (D-01); closed remedy set/recursion cap come from SPEC §1.4/§6.2, not D31 (D31 = meta-jobs). |
| `S1` tenants = nonagentic, merqi.nl, raisemytickets, w2v, AHTAPol | **CONFLATED** | Tenants: `nonagentic`, `AHTAPol`, `w2v` (SPEC §4.6, D60). `merqi.nl` and `raisemytickets.com` are product applications (§0.4, D82); `commonpractice` is an M8 strategy subject. |

**Corrected core chain (legal edges only; direction = source → target).** The four full trace chains (outcome chain, CMMI-5 loop, benefits chain, marketing/content chain) and their evidence are in Agent A §4.

```mermaid
flowchart LR
  subgraph MOT["Motivation (models.*)"]
    DR[driver] -->|influence| GO[goal]
    AS[assessment] -->|influence| GO
    PR[principle] -->|influence| GO
    RQ[requirement] -->|realization| PR
    OU[outcome] -->|realization| GO
  end
  subgraph STR["Strategy (models.*)"]
    RES[resource] -->|assignment| CAP[capability]
    CAP -->|realization| COA[course_of_action]
    COA -->|realization| GO
    CAP -->|serving| VS[value_stream]
    VS -->|composition| ST1[stage]
    VS -->|composition| ST2[stage]
    ST1 -->|flow| ST2
    VS -->|realization| OU
  end
```

Key chains: **VS-01** ST-01→ST-04 (Strategy → tactical ADM → project → work package) realizes OUT-04, which realizes GO-01; **VS-02** ST-05→ST-08 (detect → diagnose → change → measure/adopt) realizes OUT-10 → GO-06; **VS-03** ST-09→ST-14 (strategy/brand → prospecting → content → placement → qualification/handover → sales deferred) realizes OUT-07…09 → GO-08. Constraints: model `constraint` as tagged requirement; no `restricts`; Outcome stays Motivation; capability realizes course of action.

---

## 5. The disjointment, diagnosed

**Two schemas, two philosophies.** Change machinery: `programme, portfolio, programme_tranche, programme_cadence, benefit_profile, benefit_link, benefit_transition, benefit_dependency, architecture_artifact/contract/compliance_review/waiver, adm_profile, governance_body, meeting_type/meeting, position/authority/raci, work_package_spec, capability, value_stream, strategic_theme, nonfunctional_requirement` (migrations `0044, 0054, 0089, 0136, 0140, 0144–0148, 0187`). Strategy/marketing machinery: `strategy_set, strategy_claim, strategy_brand_fact, strategy_brand_identity` (`0200`; `strategy.*`), `campaign, lead, sales_transition` (`0208`; `campaign.create, lead.*, sales.*`), `lead_qualification`/`lead_handover` (`0212`), plus `blog.*, site.*, email.*, content.*, media.*, produce.*, documents.*`.

| # | Root cause (ArchiMate terms) | Schema reality (verified) | Consequence |
|---|---|---|---|
| 1 | **Strategy/marketing rows unlinked from the spine** (G-02) | `strategy_set`: `tenant_id, subject text, title, document_id, positioning/icp/personas/messaging` — no FK to portfolio/programme/project/capability/goal/outcome/benefit/theme/application (`0200:14–49`). `campaign`: `name, brief, accountable_seat, status, lead_card_id` — no programme/project/strategy_set (`0208:13–37`). `lead`: `campaign_id, card_id, consent, qualification` — no capability/goal/outcome. `sales_transition` links only card/process (`0208:42–106`). Incidental card→board→project path only when a lead card sits on a project board. | D1 ("every campaign is a regular MSP programme") exists on paper, not in schema; cannot answer "which goal/capability/benefit does this strategy set or campaign serve?". |
| 2 | **Benefits map documentary, not relational** (G-03) | `benefit_link.capability_ref`, `operational_outcome`, `strategic_objective` are TEXT; `benefit_profile.capabilities` JSONB (`0044:264–340`); 15 seed links. | "Which benefit is at risk when a capability/project slips" cannot resolve relationally; capability↔value-stream cross-map is text matching. |
| 3 | **Motivation & Strategy concepts have no first-class rows** (G-01) | `driver, goal, outcome, assessment, course_of_action, resource` exist only as `model_element.kind` strings or JSON `architecture_artifact_entry` values (`driver_goal_objective`, `stakeholder_map`); never as tables/actions. | The programme cannot be queried or steered by its own motivation/strategy; the application cannot do this architecture for itself. |
| 4 | **No value-stream stages; COAs not rows** (G-05) | SAFe `value_stream` is portfolio-scoped and flat (`0144:14–45`); a programme names one; no stage rows; `strategic_theme` (`0147:14–32`) is a portfolio tag with no links. No `course_of_action` table; priorities live in V2-ROADMAP/SPEC §12 prose. | Capability→stage cross-map cannot be stored; "what next" is ungoverned and cannot drive portfolio/tranche review. |
| 5 | **Subject identity free text** (G-11) | `strategy_set.subject` is text; tenants are `nonagentic`, `AHTAPol`, `w2v`; `merqi.nl`/`raisemytickets.com` are product applications; `commonpractice` an M8 subject; none is an FK. | No per-application/portfolio strategy reporting or reuse; tenant RLS boundary cannot scope a product-app strategy. |
| 6 | **Trace channel cannot reach the graph** | `trace_link::END_TYPES` = 10 types (`governed_asset, card, project, document, feature, architecture_artifact, run, step, artefact, evidence`) — no `model_element` (`trace_link.rs:43–56`), while `models.traceability` counts `from_type/to_type='model_element'` (Agent B: `store/src/model.rs:1344–1370`). | The read query exists; there is no write path. A model element can never be traced to a benefit, capability, strategy set or campaign. |
| 7 | **Two definitions / two catalogues** | PF-1 P1–P10 vs SPEC §3 P1–P11; `capability` merged (0187) vs §8.2/D79 `business_capability`; static `capability-model.md` vs live rows. | Any model/requirement citing "P1/P5" is ambiguous; a gate cannot check conformity against two texts. |
| 8 | **Evidence gaps that make links decorative** | BL-01…BL-05 unmeasured; 100 live contracts without compliance review; 20/73 projects without a live contract (2026-12-16 study). | Even a perfect trace graph proves linkage, not realised benefit (MSP: capability ≠ use ≠ improvement; P5). |

**What a single connected model must add** (legal): one Motivation spine (Stakeholder, Driver, Assessment, Goal, Outcome, Principle, Requirement, constraint-as-requirement); one Strategy spine (Resource, Capability, Course of Action, Value Stream with composed stages); links from existing rows (`capability`, SAFe `value_stream`, `governed_asset`, `stakeholder_profile`, `nonfunctional_requirement`, `benefit_profile`, `strategy_set`, `campaign`); one shared value-stream catalogue; one resolved principle namespace; resolved subject identity.

---

## 6. To-be: conveyor as an architecture-capable application

**Design decision — hybrid, centre of gravity `models.*`** (Agent B §3). Options assessed: (i) extend `models.*` + links; (ii) new typed table per kind — rejected (duplicates the graph the app already owns; P1); (iii) `architecture_artifact` entries as store — rejected (JSON rows, no typed edges, no legality); (iv) **hybrid chosen** — graph in `models.*`, typed rows remain authoritative and bound by `trace_link`; `architecture_artifact` stays the ADM deliverable/publication.

**Five pillars**
1. **Single Motivation + Strategy + Business graph** = one `models.*` model under `conveyor-archimate-3.2-v1` (7 Motivation + 4 Strategy kinds and 11 relationship kinds already exist). No new per-kind tables or per-kind action families (`drivers.*`, `goals.*`, …).
2. **Typed rows stay authoritative, bound never copied.** `capability` row (0187) ↔ `capability` element via `trace_link`; SAFe `value_stream` row ↔ `value_stream` element via `trace_link`; `governed_asset` principle/requirement ↔ element via the **existing** `meta.governed_asset_id` (no duplicate `trace_link` pair); `stakeholder_profile`, `nonfunctional_requirement` ↔ `trace_link`; `benefit_profile` ↔ `outcome` element; `strategy_set`/`campaign` ↔ elements.
3. **`architecture_artifact` remains the deliverable/publication layer.** A model-backed artefact names `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`; create/update validates against the model's **published** revision. Legacy artefacts with no `meta.model_id` remain valid and report `model_binding: unbacked` (never guessed).
4. **One join: `trace_link`.** Add `model_element` plus `benefit_profile, programme, capability, value_stream, nonfunctional_requirement, strategy_set, campaign` to `END_TYPES`/`end_table` (each resolves `tenant_id, id`); the five edge kinds are unchanged.
5. **Scope anchors.** `model` gains nullable `programme_id`, `portfolio_id` with `CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1)`; `strategy_set` gains nullable `programme_id`, `portfolio_id`; `campaign` gains nullable `programme_id`, `project_id`, `strategy_set_id` (+ indexes).

```mermaid
flowchart LR
  subgraph MOT["Motivation — models.*"]
    DR[driver] -->|influence| GO[goal]
    AS[assessment] -->|influence| GO
    OU[outcome] -->|realization| GO
    PR[principle] -->|influence| GO
    RQ[requirement] -->|realization| PR
  end
  subgraph STR["Strategy — models.* + typed rows"]
    RES[resource] -->|assignment| CAPE[capability element]
    CAPE -->|realization| COA[course_of_action]
    COA -->|realization| GO
    CAPE -->|serving| VSE[value_stream element]
    VSE -->|realization| OU
    CAPE <-.trace_link.-> CAPR[(capability row 0187)]
    VSE <-.trace_link.-> VSR[(value_stream row SAFe)]
    PR -.meta.governed_asset_id.-> GA[(governed_asset)]
    RQ -.meta.governed_asset_id.-> GA
  end
  subgraph CHG["Change machinery"]
    BP[(benefit_profile)] --> PROG[(programme → tranche)]
    PROG --> PRJ[(project)] --> WBS[wbs_node] --> CARD[card] --> RUN[run] --> EV[evidence]
    ART[architecture_artifact] -.meta.model_id/graph_hash.-> STR
  end
  subgraph GTM["Strategy / marketing rows"]
    SS[(strategy_set + claims + brand)] -->|trace_link derives| GO
    SS --> CAMP[(campaign)]
    CAMP -->|trace_link realises| COA
    CAMP --> LEAD[(lead → qualification → handover)]
    CAMP --> CONTENT[blog / site / content / media rows]
  end
  OU -.trace_link realises.-> BP
  CAMP -.programme_id.-> PROG
```

**Proposed migration and action changes** (all PROPOSED; Agent B §3.3):

| Change | Kind | Detail |
|---|---|---|
| `migrations/0217_strategy_architecture_join.sql` | NEW migration (expand-only; next id after `0216`) | Columns/check/indexes from pillar 5; no new tables; no grants change; update `crates/store/src/migrate.rs` expected vector + `scripts/check-migration-ledger.py`. |
| `crates/store/src/trace_link.rs` | existing code | Extend `END_TYPES`/`end_table` (and `lineage.rs` map if enumerated); in-tenant resolution in the same transaction; unknown type refused. |
| `trace_links.create\|list\|view\|delete` | existing actions, extended ends | No rename; both directions validated in tenant. |
| `models.traceability` | existing action | Real counts/edges once `model_element` ends can be written; optionally neighbour `(type, id)` list. |
| `architecture.artifacts_create\|update\|get`, `phases_advance`, `board_decide` | existing actions | Validate model binding (`422 artifact_model_unpublished`, `artifact_model_stale`, `artifact_view_mismatch`); phase advance refuses a stale/unpublished bound mandatory artefact; add `subject_kind='model'` (decision 8). |
| `strategy.set_create\|set_get` | existing actions | Accept/return nullable `programme_id`, `portfolio_id` (tenant-resolved). |
| `campaign.create` | existing action | Accept `programme_id`, `project_id`, `strategy_set_id`, `course_of_action_element_id`; validate tenant, kind `course_of_action`, **published** model (`422`); write `trace_link campaign -[realises]-> model_element` in the same transaction. |
| `campaign.get`, `campaign.list` | NEW actions | Campaign with strategy set, programme/project, course-of-action trace, derived lead counts (captured / qualified / handed over). |
| `benefits.trace` | NEW read action | For a `benefit_profile_id`: linked outcome → goal/driver/principle path, capability, value stream, campaigns + derived lead counts, strategy sets; empty stated as `unlinked`, never guessed. |
| `apps/web` Architecture destination; L2 benefit rail | existing surface | "Motivation & Strategy" tab (rendered view, element list by kind, trace chips, gaps/completeness); derived counts only; explicit empty/unlinked states (§10.5.9); Playwright spec in `web.yml`. |
| Skills | skill files | NEW `.claude/skills/strategy-architect/SKILL.md` (authoring + link allowlist, never `*.approve`, `board_decide`, `approvals.decide`); extend `.claude/skills/archimate-modeller/SKILL.md` viewpoint table; update `harness_role_skills.rs`, `skill_allowlists.rs`, `parity_http_mcp.rs`. |

**Merqi and w2v path.** M8's shipped strategy + brand set (`strategy_set`, claims with person approval, brand identity) is anchored by `trace_link` to its subject's `course_of_action`/`goal` elements and `programme_id`; M4 projects become `campaign.project_id`; `lead.capture → lead.qualify → lead.handover` is unchanged and now reaches a benefit profile via its campaign; `benefits.trace` returns derived counts and `benefits.measure` records a value with those rows as evidence. w2v (second tenant, D60) owns its own model rows under the same profile; `w2v_orchestrator`/`w2v_frontend` keep their runtime. Nothing here claims a conveyor↔Twenty sync or automatic lead→benefit attribution.

**What stays out (boundaries).** No per-kind typed tables; no second capability table (keep 0187); no full ArchiMate 3.2 conformance/61-concept/certification claim (§8.6); no duplicate `trace_link` for a principle/requirement using `meta.governed_asset_id`; no new interaction surface (D83) or Walk room (D5); no absorption of product runtimes, website harness, agent platform, marketing/growth/Twenty runtime, video render (D81/D82/D84, D7); no LLM approval/selection (D30/P4); no hard-coded completeness thresholds (D50/D85); no editing frozen seeds; no client-authored percentages (§10.5.9).

---

## 7. Prioritised courses of action / roadmap

Agent A's `COA-N1…N6` are **courses of action** (Strategy concepts); they map onto phases and units, not onto a second unit numbering: COA-N1 → CU1 + CU2 + CU6 (+ CU8); COA-N2 → CU3 (+ CU8); COA-N3 → parallel track + CU4/CU8; COA-N4 → CU7; COA-N5 → CU4/CU5 + CU7 read; COA-N6 → guardrails (§9).

| Phase | What lands | Gaps | Units | Strategic rationale | Gate / must not proceed until it lands |
|---|---|---|---|---|---|
| **0 — Prerequisites** | Resolve PF-1 vs SPEC P1–P11 namespace; amend §8.2/D79 to merged `capability`; restore `coverage.json` to `origin/main` or fix SPEC §0.2 pointer; confirm `0217` ledger slot | G-04, G-09 (text), G-12 | CU0 (docs/governance; owner decisions 1–2) | A model or gate cannot cite "P1/P5" while two catalogues claim it; spec text must match 0187 | Do not let any model, requirement or gate cite "P1/P5" until one catalogue is authoritative |
| **1 — Model + trace bridge** | `model_element` + operational ends in `trace_link`; model-backed artefacts validated against published revision/hash; phase advance refuses stale binding; programme Motivation+Strategy model authored with existing `models.*` actions | G-01, G-05 (model half), G-10 | CU1, CU2 (parallel) | Without the bridge the graph is an island; without hash binding artefacts drift from the graph they claim | Stop adding a second strategy store, per-kind tables or a parallel Goal/Outcome row |
| **2 — Strategy / marketing join** | Migration `0217`; `strategy_set` anchors; gated `campaign.create` + atomic trace link; `campaign.get\|list` | G-02, G-11 | CU3 | Smallest change that makes VS-03 traceable end to end and realises D1 in schema | **Stop expanding marketing/content surface** (new Wave B/D units, new M5A/M5B actions, new strategy documents) until this lands |
| **3 — Gates & reads** | `benefits.trace`; `benefit_link` text refs resolved to rows; `strategy-architect` skill + viewpoint pack | G-03, G-05 (read), G-01 (read) | CU4, CU8 (new), CU6 | A named procedure must read the model (P10), else executive wallpaper; allowlist keeps agents on authoring/link only | Do not expose a UI read before the reads exist; no approve/decide in any new allowlist |
| **4 — Surface** | Architecture destination "Motivation & Strategy" tab; L2 benefit rail with derived counts and explicit unlinked state | visible capability | CU5 | Makes the architecture challengeable in the product, not a document; derived counts only | Do not author percentages or add a fourth surface |
| **5 — Conveyor models itself (proof)** | One published Motivation/Strategy model for tenant `nonagentic`; 17-capability catalogue as live model/view (retire static drift); trace B1–B12; anchor M8 set + one M4 campaign | G-10, G-09, G-05 | CU7 | Dogfooding + vendor evidence before any tenant product application; proves the capability on the owner's own estate | No CU7 before CU1–CU6; one bounded model, never a self-referential meta-model |
| **Parallel track** | Benefit baselines BL-01…BL-05 measured while old practice is observable; close the 100 live contracts without a compliance review; 20 projects without a live contract | G-06, G-07 | PT-1, PT-2 (governed programme work, not CU units) | MSP: capability ≠ use ≠ improvement; P5/P3 make an unmeasured claim a wish. CU4/CU7 can prove **linkage** only until baselines exist | Not a technical prerequisite for CU1–CU6; prerequisite for any *benefit realisation* claim — start immediately, do not conflate with the capability build |

**Also do not (guardrails tied to the plan).** Do not expand the ArchiMate profile (`constraint`, `meaning`, `value`, junctions, `plateau` stay deferred — `archimate.rs:5–14`); do not treat historical T0–T3/T13 as live courses of action; do not reactivate deferred/paused M2 (ADR 0037), M3 sales (ruling 26), M6/Twenty (D4), video/render (D84/D7), book product (ruling 29), SAFe Large Solution (D79); keep the agent platform an MCP consumer (D81) and the web harness external (D82).

---

## 8. Candidate delivery units (merged, deduplicated)

Full Gherkin, INVEST, DoD commands and dependencies for **CU1–CU7** are in Agent B §5 (`01-prior/03-app-capability-analysis.md`). **CU0** (from Agent A Phase 0) and **CU8** (from Agent A COA-N2 / G-03) are new in this merge and are skeletons only — they need a full issue body before pickup. One unit = one issue = one branch = one PR (repo CLAUDE.md).

| Unit | Title | BDD story (one line) | Size / independence | Depends on | Phase |
|---|---|---|---|---|---|
| **CU0** | Principle namespace & spec-drift reconciliation | As the owner, I want one authoritative principle catalogue and one capability definition in SPEC_V2, so that models, requirements and gates cite unambiguous references. | S — docs + owner decision; no schema | Owner decisions 1–2 | 0 |
| **CU1** | Trace bridge: model elements link to operational records | As a portfolio architect, I want a model element to carry a validated trace link to the operational record it governs (benefit, capability, value stream, NFR, programme, strategy set, campaign), so the motivation-to-benefit chain is one queryable graph rather than parallel stores. | S — one store module (`trace_link.rs`) + whitelist + tests; independent, no migration | none (first) | 1 |
| **CU2** | Model-backed ADM artefacts & phase-gate staleness check | As a programme architect, I want an approved ADM artefact to name the published model revision it renders and a phase advance to refuse a stale or unpublished binding, so an artefact cannot silently drift from the graph it claims. | S — one action module + tests; parallel with CU1 | none | 1 |
| **CU3** | Strategy, campaign and programme join (`0217` + gated campaign creation) | As a GTM lead, I want a campaign created only from a tenant strategy set and a published course-of-action element and to carry its programme/project, so marketing realisation is tied to the strategy it executes and rolls up to the programme it serves. | M — one additive migration + two action modules; independent once CU1 lands | CU1; owner decisions 3–6 | 2 |
| **CU4** | Motivation-to-benefit trace read (`benefits.trace`) | As a programme manager, I want one read to return, for a benefit profile, the outcome, goal, driver, principle, capability, value-stream and campaign path that realises it, so a tranche review reads strategy-to-benefit linkage from rows rather than documents. | S — one read action + tests | CU1, CU3 | 3 |
| **CU8** | Resolve benefit-map text references to rows | As a BCM, I want `benefit_link` text references (`capability_ref`, `strategic_objective`, `operational_outcome`) resolved to capability/model rows via `trace_link`, so benefit lineage is relational rather than string matching. *(New in this merge; from Agent A G-03/COA-N2.)* | M — backfill/resolve procedure + validation; needs a full issue body | CU1, CU3 | 3 |
| **CU6** | Strategy-architecture role skill & viewpoint pack | As an agent operating the conveyor, I want a skill that binds my allowlist, viewpoints and decision rights for Motivation/Strategy authoring and strategy links, so the capability runs through agents under the same gates instead of ad-hoc prompts. | S — skill files + existing allowlist/viewpoint tests | CU1, CU3, CU4 | 3 |
| **CU5** | Console surface: "Motivation & Strategy" tab and benefit rail | As an operator, I want the Architecture destination and the programme benefit rail to show the motivation-to-benefit path and campaign/lead counts, so I can see and challenge strategy execution in the product rather than in a document. | S — read-only UI + Playwright spec; no new surface | CU2, CU4 | 4 |
| **CU7** | Conveyor's own Motivation & Strategy architecture, authored and linked (operational proof) | As the owner, I want the conveyor's own drivers, goals, outcomes, capabilities, value streams and courses of action published as a live model with benefit and campaign links, so the application proves the capability on its own estate (tenant `nonagentic`) before any tenant product application. | M — live authoring via actions/skills, no code; live-action acceptance | CU1–CU6 | 5 |

Parallel-track work items **PT-1** (measure BL-01…BL-05 baselines) and **PT-2** (close 100 live contracts without compliance review + 20 projects without a live contract) are governed programme/tranche items, not capability units.

---

## 9. Risks and guardrails

| # | Risk | How this plan could cause it | Guardrail in the design |
|---|---|---|---|
| 1 | **Profile legality traps / profile expansion** | Copying Gemini (`constraint` kind, `restricts`, reversed realization, Outcome in Strategy) or quietly adding kinds to make a diagram fit | `models.validate` enforces 30 kinds / 11 relationships; constraints = requirement tagged *constraint*; Outcome = Motivation; profile change is a reviewed data change (decision 9) |
| 2 | **Governance theatre (R5)** | "Board approved a model" with no consequence | CU2 phase-advance and CU3 `campaign.create` refuse stale/unpublished bindings; Board decision names a revision hash |
| 3 | **Standards cosplay (R10)** | Calling profile legality "ArchiMate conformance" or claiming full TOGAF/SAFe | Keep §8.6 wording; profile-scoped claim; no 30×11 matrix claim unless owner decides; no certification language |
| 4 | **Over-abstraction / executive wallpaper (R1)** | Every capability and outcome modelled; nobody reads it | Lean model; `models.gaps`/`completeness` show coverage instead of demanding a full map; one named procedure reads it (P10) |
| 5 | **Second store / reimplementation drift (R3, P1)** | New per-kind tables, or `architecture_artifact_entry` JSON as a store | One graph (`models.*`), one edge table (`trace_link`), one deliverable layer (`architecture_artifact`); no per-kind tables |
| 6 | **Meta-job recursion (R2) / self-development runaway (R6)** | Conveyor's own model endlessly rewritten by meta-jobs | CU7 is one bounded model; published revisions immutable; changes are a new superseded version; bounded skill allowlist |
| 7 | **Scope creep into deferred work** | Adding Wave D/M2/M3/M6/video/product runtimes because "the model suggests it" | D81/D82/D84, ruling 26, ADR 0037, CON-01…CON-06; no `campaign_id` on content in step 1 (decision 10) |
| 8 | **LLM decision creep (R4) / authoring injection (R17)** | Agent infers a link or "approves" a model; untrusted documents carry instructions into `strategy_set`/claims | Links only through validated actions; approvals stay `approvals.*`/Board; skill allowlists forbid approve/decide; claims cite approved documents; drafts behind person approval |
| 9 | **`trace_link` blast radius, stale-hash gate, duplicate binding** | 8 new polymorphic ends; wrong resolution leaks cross-tenant; existing artefacts with hand-written hashes fail phase advance | In-tenant resolution in the same transaction; unknown type refused; tests per end; validate only when `meta.model_id` present (unbacked reported, CU2.5); document one binding per pair |
| 10 | **Unverified claims / drift / unmeasured evidence (G-06, G-07)** | Citing PF-1 vs SPEC P labels, stale spec text, historical 348 flows/35 error exits, or claiming realised benefits | Phase 0 fixes; CLAIMED vs BUILT labelling; baselines and compliance reviews run on the parallel track before any realisation claim |

---

## 10. Owner decisions required (deduplicated from Agent B's 12 + Agent A's G-04; owner-only)

| # | Decision | If yes | If no / defer | Default recommendation |
|---|---|---|---|---|
| 1 | **Principle namespace (G-04).** Which catalogue is authoritative — SPEC §3 P1–P11 invariants or PF-1 P1–P10 principles? Namespace or retire the other? | One unambiguous catalogue; models/requirements can cite P-labels | Any model citing "P1/P5" stays ambiguous; Phase 1 model citation blocked | Recommended: keep SPEC §3 as "invariants" (rename labels), PF-1 as "architecture principles"; amend `programme-architecture.md` §2; retire or namespace the loser |
| 2 | **Capability aggregate vs spec text (B Q1 + Q11).** Amend §8.2/D79 to the merged `capability` aggregate (business identity columns + `capability_agent`); re-point the SAFE conformance check (`framework_targets.rs`)? | Spec, model and `capability` row agree; capability element binds one table | Capability→project→benefit trace stays ambiguous; SAFE claim drifts | Recommended: yes — amend to "one definition, two usages"; re-point the check if needed |
| 3 | **Model scope anchors (B Q3 + Q12).** Nullable `project_id` / `programme_id` / `portfolio_id` (at most one per model)? For merqi/commonpractice and w2v: portfolio-scoped in the owning tenant or own tenant (D60)? | `0217` CHECK; strategy models have a home | Models stay project-only; programme/portfolio Mot-Strategy models homeless | Recommended: all three anchors with the CHECK; merqi/commonpractice portfolio-scoped in tenant `nonagentic`; w2v in its own tenant |
| 4 | **Strategy-set approval and scope (B Q4 + Q5).** Are per-claim (`strategy.claim.approve`) + brand-identity approvals sufficient to treat a set as usable, or is a set-level gate needed (owner: SRO/BCM/person)? `strategy_set` gains `programme_id`/`portfolio_id`; no direct `capability_id`? | CU3 uses existing approvals; set anchors programmes/portfolios; capability only via trace | Need a new set-level approval gate before CU3 | Recommended: existing per-claim + brand-identity approvals suffice; add the two nullable anchors; no direct `capability_id` |
| 5 | **Campaign creation strictness (B Q7).** Must `campaign.create` refuse a campaign with no strategy set / published course of action (strict), or allow unlinked campaigns and show them "unlinked"? | Strongest trace guarantee; Wave D callers must pass links | Compatible with current callers; untraced campaigns accumulate | Recommended: strict (matches pre-prod forward-only: no backward-compat shims) |
| 6 | **System of record for campaigns/leads (B Q6).** Conveyor rows (D33) or the sibling `marketing` repo / Twenty CRM? | Conveyor owns campaign/lead rows; no integration work in this plan | Stop CU3 until the integration boundary is decided | Recommended: conveyor rows are the SoR; any Twenty integration is a separate bounded decision |
| 7 | **`value_stream` naming collision (B Q2).** Keep the SAFe row and the ArchiMate element as two concepts linked by `trace_link`, or rename one (a migration)? | Keep both + explicit link + naming rule in the skill | A rename migration lands before CU1 | Recommended: keep both, link, document naming rule; rename only if it hurts |
| 8 | **Board on models (B Q8).** Should `architecture.board_decide` gain `subject_kind='model'` (approving one published revision), or does the Board only decide derived `architecture_artifact` rows? | CU2 includes the model subject; Board decision names a revision hash | Board approves artefacts only; model approval implied via artefact | Recommended: add `subject_kind='model'` |
| 9 | **Relationship legality & profile expansion (B Q9).** Keep the profile permissive (same-layer structural rule only) and `constraint`/`meaning`/`value`/junctions/`plateau` deferred, or invest in the full 30×11 validity matrix (data change)? | No data change; profile-scoped legality claim kept | Larger data change + R10 exposure; separate unit | Recommended: keep permissive profile and deferred kinds; constraints as requirement tagged *constraint* |
| 10 | **Content provenance (B Q10).** Should `site.plan`, `blog.start`, `produce.brief` accept `campaign_id`, or is card→campaign metadata enough for W1/BLOG/M5 provenance? | Later migration once CU3 reads prove demand | Card→campaign metadata / explicit unlinked is enough for now | Recommended: defer; revisit after CU7 |

Decisions 1–2 block Phase 0; 3–6 block CU3; 7 touches CU1/CU3 naming; 8 is CU2 scope; 9 closes the profile question; 10 is deferred.

---

## 11. Open questions and limits of this analysis

- **No live DB queried.** BUILT means code/migration/seed/test at `origin/main`; live row counts (benefits, compliance reviews, board rows) come from the 2026-12-16 study snapshot or seed files only.
- **`coverage.json` is not on `origin/main`** (re-verified: `git show` exit 128); status in this report derives from `seed/programme.json`, `seed/programme-definition.json`, plans and the study snapshot.
- **Horizzon strategy-elements article (URL 1) unreadable** (JS shell); no content claimed from it. The other 7 articles are readable.
- **Timing.** Evidence is `origin/main` `d1e3b86951` (2026-12-18 20:29 UTC), read 2026-12-19; worktree HEAD `62564aa679` is one commit behind. Line numbers drift — re-verify by path/section.
- **Agent B's §4.1 diagram** draws `COA →|realization| CAP`; reversed vs its own prose, ArchiMate 3.2 and Agent A. Corrected in this report (`CAPABILITY →|realization| COURSE_OF_ACTION`).
- **Agent A's inventory** has no standalone Outcome table; `OUT-xx` ids appear only in the trace chains (from the P0 model and benefit links).
- **Historical claims** such as "348 n8n flows" and "35 uncovered error exits (E1–E35)" are CLAIMED-historical; the upstream `n8n-designs/design/choices/v4` source docs are not in this repo, so they cannot be re-measured here.
- **Migration id `0217`** is proposed and unallocated (latest on `origin/main` is `0216_process_step_wait_kind.sql`); it must pass `scripts/check-migration-ledger.py` and the migrate vector.
- **Roadmap drift:** e.g. `V2-ROADMAP` still calls lead qualification/handover "absent — V1 build" while `crates/actions/src/lead_handover.rs` exists; not all plan text was reconciled.
- **Sibling repo state** (`merqi-site`, `marketing`, `growth`, `w2v_orchestrator`) is from the 2026-12-19 survey only; not re-checked.

---

## 12. Artifact index (package-relative paths)

| File | What it is |
|---|---|
| `03-sources/01-deck-togaf-adm-non-agentic.md` | Owner deck 1 — TOGAF ADM slide capture (Preliminary, Phases A–H, Architecture Board, compliance, contracts, maturity, skills, enterprise constraints, business/architecture principles). |
| `03-sources/02-deck-adm-applied-architecture-capability.md` | Owner deck 2 — second TOGAF ADM deck variant (applied architecture capability, 59 slides). |
| `03-sources/03-articles-digest.md` | Digest of 8 URLs (7 readable: NILUS metamodel, Bizzdesign/Lankhorst business architecture, etc.; URL 1 Horizzon JS-only unreadable). |
| `03-sources/04-gemini-model-ideas.md` | Gemini-drafted Motivation and Strategy Mermaid models + mapping table — stimulus under critique. |
| `03-sources/05-repo-evidence.md` | Read-only repo survey: SPEC_V2 anchors, change machinery, strategy/marketing machinery, sibling repos, disjointness evidence. |
| `01-prior/02-strategy-motivation-analysis.md` | Agent A — Motivation/Strategy source synthesis, Gemini legality critique, element inventory, trace chains, gaps G-01…G-12, disjointment diagnosis, COA-N1…N6. |
| `01-prior/03-app-capability-analysis.md` | Agent B — product capability design: as-is, target behaviour, option analysis, migration/action changes, merqi/w2v path, CU1…CU7 with BDD, risks, 12 owner decisions. |
| `01-prior/01-strategy-motivation-report-plan.md` | This report — merged executive report + roadmap + merged units + deduplicated owner decisions. |


---

# ===== FILE: 01-prior/02-strategy-motivation-analysis.md =====

# ArchiMate 3.2 Motivation & Strategy analysis — the conveyor programme

> **PRIOR INPUT — historical working document, not a decision.** This is a prior input; where it differs from `00-decisions/*`, the decisions win (read `00-decisions/` in order; the package landing page is `INDEX.md`). Original text is retained below.
>
> **Still authoritative as input:** §3 element inventory definitions — stakeholders `SH-01…SH-08`, drivers `DR-01…DR-10`, assessments `AS-01…AS-08`, goals `GO-01…GO-12`, outcomes `OUT-xx`, requirements `RQ-01…RQ-14`, constraints `CON-01…CON-08` (modelled as `requirement` tagged *constraint*), resources `RES-01…RES-14`, value streams `VS-01…VS-03` with stages `ST-01…ST-14`, courses of action `COA-01…COA-07`; §2 Gemini legality critique; §5 gaps `G-01…G-12`; §6 disjointment diagnosis; §7 strategic implications.
>
> **Superseded where different:**
> - **Capability catalogue** — the prior 17-capability catalogue and `CAP-01…CAP-14` rows → decided **22 defined / 21 active** `C-01…C-22` (`C-11` DEFERRED) in `00-decisions/02-capability-catalogue-decision.md` §3. There is no one-to-one `CAP-##` → `C-##` table; do not rename mechanically.
> - **Principles** — `PR-01…PR-11` (old SPEC P1–P11) → **AP-01…AP-20** in `00-decisions/01-principles-authoritative.md` §2; old `P#` → `AP-##` crosswalk is `00-decisions/01-principles-authoritative.md` §4a (e.g. `PR-03` = SPEC P3 → `AP-02`). `PF-01…PF-10` is old PF-1 P1–P10.
> - **Courses of action** — `COA-N1…COA-N6` (§7) are prior analysis-only proposals, not the canonical `COA-01…COA-07` (§3.11; `00-decisions/02-capability-catalogue-decision.md` §3b).
> - **Unit names** — prior `CU0…CU8` are not canonical; see top-level `UNITS.md` (and `00-decisions/06-final-review-readiness.md` §1).
> - **Migrations** — prior `0217–0219` → decided `0226–0228` (`00-decisions/03-data-architecture-evolution.md` §4).
> - **`coverage.json`** — not a missing file to restore: it is a gitignored build product; `scripts/build-programme-seed.py` is retired (D-7, `00-decisions/03-data-architecture-evolution.md` §8).
>
> **Edge legality (`00-decisions/03-data-architecture-evolution.md` §3.1; profile `crates/domain/src/profile/archimate.rs`):** the relationship kind is `serving` (not Gemini's `serves`); pinned directions are `capability -[serving]-> value_stream`, `capability -[realization]-> course_of_action`, `outcome -[realization]-> goal`. The §4 trace-chain diagrams below are corrected to these pinned directions; their old ids (`PR-##`, `CAP-##`) are the prior namespaces listed above and are not renamed.

**Scope.** Evidence-grounded Motivation + Strategy model for `nonagenticai/conveyor` (SPEC_V2), used to steer the programme's further development and the conveyor application's own architecture capability.

**Evidence basis.** Repo citations read at `origin/main` `d1e3b86951` (worktree HEAD `62564aa679` is one commit behind; `git show origin/main:<path>` used). Live DB rows were not queried: **BUILT** = migration, action, seed row, test or code exists in the tree ("seed row present" where it is a seed); **CLAIMED** = SPEC_V2 / plan / decision text or a committed model snapshot only; **ABSENT** = no row, action or model element. `docs/design/data/coverage.json` (cited by SPEC §0.2) is **not tracked on origin/main** (exists only in the local worktree), so status comes from `seed/programme.json`, `seed/programme-definition.json`, plans and the committed 2026-12-16 study snapshot.

**Sources.** `03-sources/01-deck-togaf-adm-non-agentic.md`, `03-sources/02-deck-adm-applied-architecture-capability.md`, `03-sources/03-articles-digest.md` (7 readable of 8), `03-sources/04-gemini-model-ideas.md` (draft under critique), `03-sources/05-repo-evidence.md` (survey re-verified); `crates/domain/src/profile/archimate.rs`; `.claude/skills/archimate-modeller/SKILL.md`.

## 1. Source synthesis — Motivation & Strategy elements and legal relationships

- **Two adjacent layers.** ArchiMate 3.2 Motivation (why: Stakeholder, Driver, Assessment, Goal, Outcome, Principle, Requirement, Constraint, Meaning, Value) and Strategy (Resource, Capability, Course of Action, Value Stream). The conveyor profile `conveyor-archimate-3.2-v1` takes **30 of 61** concepts: Strategy 4/4; Motivation **7/10** (`stakeholder, driver, assessment, goal, outcome, requirement, principle`); **`constraint`, `meaning`, `value` deferred** (`crates/domain/src/profile/archimate.rs:1–14, 79–124`). `outcome` is a **Motivation** kind (`archimate.rs:113–116`), not Strategy.
- **11 relationships, two rules.** `composition, aggregation, assignment, realization, serving, access, influence, triggering, flow, specialization, association`. Structural four (`composition, aggregation, specialization, association`) are **SameLayer**; the other seven **Any** (`archimate.rs:150–199`). There is **no `restricts`** kind and no junction; cross-layer `association` is a validation finding.
- **Relationship semantics.** NILUS: structure→behaviour→passive-structure; Association is "the most abused line" (<20% of lines heuristic); no formal matrix in the articles. Realization = concrete achieves abstract; Assignment = responsibility holder→held; Serving = provider→consumer; Influence = motivation affects motivation (+/-); Flow = transfer between behaviour.
- **Motivation chain (ArchiMate 3.2 + conveyor pins).** `archimate-modeller/SKILL.md` fixes: `driver|assessment|stakeholder -[influence]-> goal`; **`outcome -[realization]-> goal`**; `principle -[influence]-> goal|outcome`; `requirement -[realization]-> principle`; `work_package|deliverable|application_component|business_service -[realization]-> outcome`. The committed P0 model uses these (`docs/architecture/p0/models/preliminary_psa.archimate.json` relationships `d1–d3`, `r1–r10`). Requirement→realization→Goal and Stakeholder→influence→Goal are standard; Constraint restricts via Influence/Association.
- **Strategy relationships (ArchiMate 3.2).** Resource **assigned to** Capability; **Capability realizes Course of Action** (reverse is a common error); **Capability serves Value Stream / stage**; **Value Stream realizes Outcome**; Course of Action realizes/influences Goal or Outcome; Value Stream **composes** stages with **flow** between them; business/application/technology elements **realize** Capability or Resource; Strategy elements realize/influence Requirements and Outcomes.
- **Capability vs value stream = potential vs performance.** Lankhorst: capabilities are the enterprise "at rest", value streams "in motion", linked by cross-mapping capability → value-stream stage; strategy configures capabilities/resources toward goals (existing capabilities can open new ventures). Capability is implementation-neutral yet "without such an implementation you don't have that capability." Resource = "any asset owned or controlled by an individual or organization".
- **Capability hygiene.** Bizzdesign: capability = "an ability an organization needs to achieve a business outcome"; it persists while teams, processes and applications change. NILUS: capabilities are not departments/budget lines; capability maps become "executive wallpaper" unless tied to investment and prioritisation.
- **BIZBOK → ArchiMate.** Match by definition not name: Value Stream + Stage both map to `value_stream` (composition at lower level, no fixed hierarchy); Stakeholder = Stakeholder generally, Business Role for operational roles; Business Process realizes a Value Stream stage; Business Function realizes a Capability. Full mapping sits only in the article's figures.
- **Traceability is the shared justification.** Lankhorst's "traceability backbone": stakeholders and drivers → goals/outcomes → capability development → supporting architecture → change initiatives; BIZBOK's "line of sight" from strategic intent to operating model. NILUS: the Implementation & Migration layer (Work Package, Deliverable, Gap, Plateau) must exist or targets become fantasy; plateaus aggregate what is current in their timeframe.
- **Viewpoints and audience.** ArchiMate Ch.14 stakeholder-oriented views/viewpoints; standard notation targets architects and may not suit business audiences; NILUS warns against model maximalism (sufficient precision for a decision: one capability map, 2–3 focused viewpoints, a transition view, a dependency matrix).
- **TOGAF ADM decks.** Preliminary establishes the architecture capability: principles catalogue, tailored ADM profile, artefact standard/repository, Architecture Board, governance/contracts/waivers, maturity (9 dimensions) and skills (7 categories) baselines. Phase A: Stakeholder Map/Matrix, Driver/Goal/Objective Catalog, Requirements Catalog, Solution Concept, Statement of Architecture Work; Requirements Catalog types are **`condition | constraint | assumption | delta`** and requirements management is continuous; Phase B: Value Stream, Value Stream Stages, Business Capabilities, Value Stream/Capability and Strategy/Capability matrices; compliance review records one of six levels; waivers name owner and review date; the Board assesses changes against the roadmap and applies principles where it is incomplete.
- **Deck constraints & principles are separate artefacts.** Decks 1–2 treat "enterprise constraints" (slide 38) and "business and architecture principles" (slide 39) as distinct inputs; the ADM works "within organizational constraints and stakeholder drivers". Business Model Canvas is used per planning horizon.
- **Where sources disagree.** NILUS puts Outcome under Strategy; the conveyor profile and ArchiMate 3.1+/3.2 place Outcome in **Motivation**. Capability↔Course of Action realization direction is reversed by some guides; use the standard's Capability→Course of Action. No source addresses AI capabilities: the business-capability vs AI-agent `capability` distinction is conveyor-specific (SPEC §8.2, D79).

## 2. Critique of the Gemini draft (element kinds, relationships, evidence)

**Legality reference:** profile 30 kinds / 11 relationships (`archimate.rs:19–199`); motivation pins `archimate-modeller/SKILL.md`; exemplar `docs/architecture/p0/models/preliminary_psa.archimate.json`.

### 2.1 Element kinds

| # | Gemini item | Verdict | Evidence / legal re-model |
|---|---|---|---|
| 1 | `C1` «Constraint» (Non-Goals) | **ILLEGAL kind under profile** (deferred) | `constraint` is deferred (`archimate.rs:5–7, 96`). Profile-legal: `requirement` governed_asset tagged *constraint* (Requirements Catalog types include `constraint`, SPEC §8.1 L1318–1320). Adding `constraint` is a profile data change, not a diagram workaround. |
| 2 | `OUT` «Outcome» drawn in Strategy layer | **MIS-LAYERED** | `outcome` is `Layer::Motivation` (`archimate.rs:113–116`). Keep Outcome in Motivation; Value Stream→Outcome realization is a legal cross-layer edge. |
| 3 | `RES1–RES5` «Resource» | **MIS-TYPED / over-bundled** | `resource` is profile-legal, but RES1 (Positions/Releases/RACI/Cards) is a data-object bundle; RES2 mixes behaviour (PDDL procedures), data (Strata packs) and a technology node (MinIO); RES3 mixes tech services and instruments; RES4 mixes app component (broker), external backends and fleet; RES5 "3 interaction surfaces" are app components/nodes. The repo's capability model puts these across Business/Application/Technology layers (`capability-model.md` §3 R-A/R-T/R-D/R-H/R-E) and keeps `resource` a Strategy abstraction. |
| 4 | `CAP1–CAP5` «Capability» (5) | **MIS-TYPED / coarse** | §0.2's five **domains** group projects, not capabilities; the repo catalogue is **17** capabilities C-01…C-17 (`docs/plans/architecture/capability-model.md` §2 L60–85). CAP4 merges marketing + sales + content, hiding deferred sales (M3) and deferred video (D84). |
| 5 | `O1/O2` «Outcome» | **MIXED TYPE** | "Measurable Benefit Realization Against Frozen Baselines" is a Goal/measure (GO-04); "Single Auditable Decision Ledger (Zero Shadow Stores)" mixes an outcome with P1. Split into Goal + Outcome (OUT-04, GO-01, GO-02). |
| 6 | `S1` "Tenants (nonagentic, merqi.nl, raisemytickets, w2v, AHTAPol)" | **CONFLATED** | Tenants: `nonagentic`, `AHTAPol` (health-technology-assessment), `w2v` (media) — SPEC §4.6 L411–415; D60 L2435. `merqi.nl` and `raisemytickets.com` are **product applications** (§0.4 L93–103; D82). `commonpractice` is M8's second strategy **subject**, not a seeded tenant. |
| 7 | `P1–P5, P11` «Principle» | **MISLABELED / INCOMPLETE / CONFLICTED** | SPEC §3 has **P1–P11** distinct invariants (L254–264); Gemini merges P3+P4 and omits P6–P10. The live **PF-1 catalogue** carries a *different* P1–P10 (§3.5). Two P-series must not share labels. |
| 8 | `G3` "Automate … Multi-Media Content" | **OVER-SCOPED** | D84 L2461: video/render deferred; multimedia = text/documents, stills, audio, website. merqi ruling 26 defers sales (M3); V2-ROADMAP L80. |
| 9 | `VS1–VS3` «Value Stream» | **CLAIMED only** | No seeded `value_stream` rows evidenced; SAFe `value_stream` (`0144_safe_levels.sql:14`) is portfolio-scoped and flat (no stages). Flows are SPEC/plan prose (§0.1; §9.4; V2-ROADMAP L58–90). |
| 10 | `COA1` "T0–T3 + T13 Spine First" | **OUTDATED** | `seed/programme.json`: T0, T1, T2, T3, T13 all `closed`. Historical wave, not a live course of action. |

### 2.2 Relationships

| # | Gemini edge | Verdict | Legal alternative / evidence |
|---|---|---|---|
| 11 | `S1/S2 --associated--> D1/D2`; `D1/D2 --associated--> A1` | **LEGAL** | Same-layer association (`archimate.rs:196–198`); standard stakeholder–driver and driver–assessment association. |
| 12 | `D1/D2 --influences--> G1/G2/G3` | **LEGAL** | Driver/Assessment→Influence→Goal (SKILL.md; P0 model `d1`, `d2`). |
| 13 | `P1…P5 --influences--> G1/G2` | **LEGAL** | Principle→Influence→Goal/Outcome (SKILL.md; P0 `d4–d13`). |
| 14 | `R1 --realizes--> P3` | **LEGAL** | Requirement→Realization→Principle (SKILL.md `principle_realization`); semantics fit P3 (card/action/evidence). |
| 15 | **`G1/G2/G3 --realizes--> O1/O2`** | **REVERSED [ILLEGAL]** | `OUT -->\|realization\| GOAL` (SKILL.md `outcome -[realization]-> goal`; P0 `d3` `out-reviewed → goal-audit`). Swap edge ends. |
| 16 | **`C1 --restricts--> G1/G3`** | **ILLEGAL kind** | `restricts` is not one of the 11 kinds. Legal: `requirement -[influence]-> goal` or same-layer `association`. |
| 17 | `RES* --assigned to--> CAP*` | **LEGAL (assignment is right)** | ArchiMate 3.2: Resource **assigned to** Capability; profile `assignment: Any` (`archimate.rs:163–166`). Fault is element typing (#3), not the relationship. |
| 18 | **`COA1/2/3 --realizes--> CAP*`** | **REVERSED [ILLEGAL semantics]** | Standard: **Capability realizes Course of Action** (`CAP -->\|realization\| COA`); Course of Action realizes/influences Goal/Outcome. To say "the change creates the capability": `work_package/deliverable/business_function/application_component -[realization]-> capability`. |
| 19 | `CAP* --serves--> VS*` | **LEGAL** | Serving is provider→consumer (`archimate.rs:171–174`; Lankhorst cross-mapping); the profile relationship kind is `serving` (not `serves`). Add Value Stream **stages** by `composition` and `flow`. |
| 20 | `VS* --realizes--> OUT` | **LEGAL** | Value Stream realizes Outcome (Realization Any), once OUT is Motivation-typed (SKILL.md `benefits_diagram`). |

### 2.3 Numbers / evidence claims

| Claim | Verdict | Evidence |
|---|---|---|
| "348 n8n flows" | **SUPPORTED (historical, not current)** | `docs/SPEC.md:22` "348 workflows, 332 active — 280 card-type×list"; `SPEC_V2.md` §1.3 L189. Legacy n8n estate replaced by V1/S13/S14 (closed). |
| "35 uncovered error exits" | **SUPPORTED (spec-claimed; not re-measurable here)** | `SPEC_V2.md` §1.4 L209 and Appendix C L2619, L2621 ("E1–E35"). Source `n8n-designs/design/choices/v4` is not in this repo — CLAIMED-historical, not UNVERIFIED. |
| "CMMI-5 continuous improvement" | **SUPPORTED as claim; partially built** | §0.5 L105–112; §9.4 L1586; D86 L2463; B11; C1 active; baselines unmeasured. |
| "Zero Shadow Stores / single decision ledger" | **SUPPORTED as principle/claim** | P1 L254; D33 L2408; §10.1 L1606–1631; §0.1 L62–64. |
| "SRO, BCM, Architecture Board, On-Call" | **SUPPORTED** | `seed/programme-definition.json` jobs (`sro, bcm, sponsoring_group, board`); `governance_body` (0054 L75); §9.2 L1554. |
| "T0–T3 + T13 spine first" | **OUTDATED** | All `closed` in `seed/programme.json`. |
| "Rewrite legacy KAG & w2v in Rust (D54/D58)" | **PARTIALLY SUPPORTED** | D54 L2429, D58 L2433; w2v absorption partial (M7 draft); R19 L2383 kag components archived. |
| "Closed triage/remedy sets (D31)" | **MIS-CITED** | D31 = meta-jobs; closed remedy set and recursion cap come from §1.4 L208–209, §6.2, R2. |

## 3. Element inventory — the real conveyor programme Motivation + Strategy model

IDs are stable here. Constraints are modelled as `requirement` tagged *constraint* (profile defers `constraint`).

### 3.1 Stakeholders (Motivation)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| SH-01 | Programme owner / sponsoring group / SRO | Accountable for coherent capability and benefits; authorises mandate, brief, tranches. | SPEC §0.1 L58; §8.3; `seed/programme-definition.json` jobs; BENEFITS-STRATEGY §Roles | BUILT (seed jobs; `stakeholder_profile` 0044 L377) |
| SH-02 | BCM (Business Change Manager) | Owns benefit profile, measurement and realisation transition. | seed job `bcm`; §8.3; `docs/plans/benefits/BENEFITS-STRATEGY.md` | BUILT (seed job; benefit rows) |
| SH-03 | Architecture Board | Approves principles catalogue, contracts, compliance, waivers; charter + decision limits. | SPEC §8.1; `0054_architecture.sql:75` (`governance_body`); `architecture.board_*` | BUILT (table + actions) |
| SH-04 | Programme governance seats | Programme board, PMO lead, programme manager/architect, quality manager. | §0.1 L58–59; §8.3; `docs/plans/P0-programme-definition.md` §3.8 | BUILT (seed/job catalogue) |
| SH-05 | Delivery teams and agent sessions | Implementers bound via `job_binding`; claim units as issues/lanes. | §2 L236–238; D33 L2408; `docs/plans/merqi/M0/stakeholders.md` | BUILT (job catalogue, `job_binding`) |
| SH-06 | Tenant operators and client tenants | Tenants `nonagentic`, `AHTAPol` (health-technology-assessment), `w2v` (media); `app_user` seats. | §4.6 L411–415; D60 L2435; `seed/organisation.json` (3 industries) | BUILT (seed industries; tenant rows runtime) |
| SH-07 | Operations / on-call | Incident, runbook, postmortem, andon; release gate. | §9.2 L1554; seed T7 `closed` | BUILT (T7 closed) |
| SH-08 | Marketing/sales staff and product-application audiences | Operating staff and target audiences of merqi.nl, raisemytickets.com, w2v. | `merqi/M0/stakeholders.md`; §0.4 L93–103; D82 L2459 | CLAIMED (plan profiles only) |

### 3.2 Drivers (Motivation)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| DR-01 | Organisations run on positions, gates and evidence — not conversations | Field builds agent conversations; gap is positions, work products, gates, baselines, evidence. | SPEC §1.3 L176–196; §2 L236–238 | CLAIMED |
| DR-02 | Programme judged on realized benefits | Benefit profiles and benefits map measure the programme; capability ≠ benefit. | P0 model `drv-benefits`; §8.3 L1400; D62 L2437; `seed/programme-definition.json` | CLAIMED (snapshot + benefit rows BUILT) |
| DR-03 | One record per fact; conveyor owns its whole model | No concept stored twice; no runtime dependency on agent/w2v/fr/care-bus. | P1 L254; D33 L2408; §10.1 L1606; D81–D82 | CLAIMED (ownership matrix; T0 closed) |
| DR-04 | CMMI-5 measurement-driven improvement by design | Telemetry → configuration improvement is standing; adoption on measurement. | §0.5 L105–112; §9.4 L1586; D86 L2463; B11 | CLAIMED |
| DR-05 | Duplicated, drifting, distrusted marketing/sales/growth apps and old w2v control plane | Cross-app mismatch, hallucinated/broken features; separate Studio duplicates primitives. | `merqi/M0/mandate.md` §2; `M0/programme-brief.md` §2; D4 | CLAIMED (M1 delivered; old apps input-only) |
| DR-06 | Legacy n8n flow sprawl and governance failure | 348 workflows (280 generated matrix), 35 uncovered error exits, duplicate card birth, no kata closed. | SPEC §1.3 L189; §1.4 L198–214; Appendix C L2619–2621; `SPEC.md:22` | CLAIMED (historical; v4 docs absent) |
| DR-07 | Every handoff, decision and claim is a durable row with owner, state, proof | Decision-system thesis and auditable record. | §2 L236–238; §13 L2332; B1 | CLAIMED |
| DR-08 | Multi-tenant and product-application scale with strict boundaries | Serves own estate + product applications; does not absorb runtimes or own web harness. | §0.4 L93–103; D80–D82 L2457–2459; §4.6 L411–415 | CLAIMED |
| DR-09 | Public, reviewable design and outside collaboration | Public repository, published outputs; outside review changes an output (B4). | seed B4; DESIGN-PUBLISH closed; study §5 (2,203 published docs) | CLAIMED/BUILT |
| DR-10 | Tool sprawl, integration risk and agent-platform boundary | Every service a versioned toolkit; one broker; agent platform MCP consumer only. | §11; R13–R15; D81 L2458; B2/B12 | CLAIMED/BUILT (T13–T15, A1 closed) |

### 3.3 Assessments (Motivation)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| AS-01 | Field assessment — agent frameworks model conversations, not organisations | CrewAI/ChatDev/n8n lack portfolios, gates, baselines, evidence. | SPEC §1.3 L176–196 | CLAIMED |
| AS-02 | Legacy v4/n8n design assessment | 280 generated flows, 35 uncovered error exits (E1–E35), E32 duplicate card, open coach rung fixed 0/22 blocks. | SPEC §1.4 L198–214; Appendix C L2619–2621 | CLAIMED (historical) |
| AS-03 | The record is the programme's evidence | Every decision, output and gate result is one computed record (PF-1 rationale). | P0 model `asm-record`; `docs/evidence/architecture-links/2026-12-12-reissue.md` | CLAIMED (snapshot) |
| AS-04 | Marketing/sales applications distrusted; baselines unmeasured | Duplicated surfaces, silent contract mismatches; BL-01…BL-05 all `unmeasured`. | `M0/mandate.md` §2; `M1/benefit-baselines.md` §1; `M0/programme-brief.md` §2 | CLAIMED (M1 delivered) |
| AS-05 | W2V/legacy kag components duplicate the control plane; kag components archived | Orchestrator/Studio and kag gateway, karma, hirag, orchestrator archived. | `M0/mandate.md` §2(3); SPEC R19 L2383; `M0/programme-brief.md` §7 | CLAIMED |
| AS-06 | Architecture capability baseline — maturity and skills | Nine maturity dimensions 0–5; seven skill categories; P0 baseline documents proposed. | T9 §2 L47–50; SPEC §8.1; `0054` maturity/skills tables | CLAIMED (rows/actions BUILT) |
| AS-07 | Data scope and lineage gaps | 239 record tables in 13 contexts; 24 migration files/88 service tables; findings DA-R01–R10. | `programme-architecture.md` §6; `data-architecture-review.md` §2 | CLAIMED |
| AS-08 | Benefit measurement state (2026-12-16 snapshot) | 13 benefit profiles, 18 benefit links, 31 measurements, 13 transitions; seed B1–B12 baselines mostly "not measured". | `Program_Architecture_and_Benefits_Realization.md` §5; `seed/programme-definition.json`; BENEFITS-STRATEGY | CLAIMED (mixed snapshot) |

### 3.4 Goals (Motivation)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| GO-01 | Auditable decisions (B1) | Every choice traces to a policy, a person and its evidence; reviewable after the fact. | P0 model `goal-audit`; seed B1; T6 inception PSA-3 (GOAL-1/2); §13 L2332 | CLAIMED (seed B1 + snapshot) |
| GO-02 | One model, one store; jobs not code paths (B5, B6) | A concept has one table; a second store is a defect; roles are jobs, not code. | seed links B5/O1 and B6/O2; T0 closed; P1 L254; §10.1 | CLAIMED/BUILT (T0 gate) |
| GO-03 | Governed delivery-item completion | Every work package has BDD story, Gherkin `@verify`, INVEST DoR and acceptance DoD. | SPEC §5.8 L735; D69 L2444; `work_package_spec` | BUILT (spec + tests) |
| GO-04 | Benefits realised against frozen baselines | Measurable operational improvement after projects close vs pre-transition baseline. | §8.3 L1400; D62 L2437; BENEFITS-STRATEGY; seed B1–B12 | CLAIMED (tables BUILT; baselines mostly unmeasured) |
| GO-05 | Self-development under own gates (B3) | Conveyor changes itself and dependencies through lane→PR→CI→review→merge→deploy. | §9.1 L1532; P7 L260; D34; B3; T6 closed | CLAIMED/BUILT (T6 closed) |
| GO-06 | CMMI-5 loop standing (B11) | Baseline, causal analysis, versioned configuration change, adoption decision. | §0.5 L105; §9.4 L1586; D86 L2463; B11; C1 | CLAIMED |
| GO-07 | Tool estate governed through one broker (B2) | Every service a versioned toolkit; zero-call toolkits retired or justified. | §11; B2; T13–T15 closed | CLAIMED/BUILT |
| GO-08 | Pull-based marketing and sales on governed runs (B8) | Targets, campaigns, leads and handover as governed rows/cards/procedures for product applications. | §0.2 L75; `M0/programme-brief.md` §1; V2-ROADMAP L15; seed B8; D1/D5 | CLAIMED (M8/campaign/lead BUILT; M3 deferred) |
| GO-09 | Strategy-to-completed-work-package outcome chain | One record and one gate set across Strategy→Tactical→Project→Work package. | §0.1 L52–65; `outcome-chain.mmd`; `programme-capability-map.mmd` | CLAIMED/BUILT (mechanism in parts) |
| GO-10 | Public, reviewable design record (B4) | Every output reachable; an outside review changes a published output. | seed B4; study §5 (2,203 published docs); DESIGN-PUBLISH closed | CLAIMED/BUILT |
| GO-11 | Tenant-owned model and three surfaces; agent platform MCP-only (B12) | `apps/web`, `apps/walk`, `/mcp`; agent platform consumes MCP, no shared runtime. | D33; D81; D83; §0.3 L80–91; A1 closed; B12 | CLAIMED/BUILT |
| GO-12 | Predictable delivery (B6) | Seed, coverage and published checklist agree at every tranche review. | seed B6; §0.2; `00-INDEX.md` (check-coverage.cjs) | CLAIMED (coverage.json not on origin/main) |

### 3.5 Principles (Motivation) — two distinct catalogues

**SPEC_V2 §3 hard invariants (P1–P11)** — `docs/SPEC_V2.md:254–264`:

| ID | Principle (verbatim heading + gist) | Evidence | Status |
|---|---|---|---|
| PR-01 | P1 One record per fact — join by pinned reference | §3 L254; D33 | CLAIMED (governed_asset `principle` kind BUILT) |
| PR-02 | P2 Rule → laya → generation → human — LLM never selects/routes/classifies/approves | §3 L255; §7; D30 | CLAIMED/BUILT (T2 closed) |
| PR-03 | P3 No work without a card; no transition without an action; no completion without evidence | §3 L256; §5.8 | BUILT |
| PR-04 | P4 The executor never approves its own work (D77 sole-holder exception) | §3 L257; §5.4 | BUILT |
| PR-05 | P5 Measurement before adoption — instrument, frozen version, noise band | §3 L258; D85 L2462; §9.3 | CLAIMED (instruments exist; standing config subjects C1) |
| PR-06 | P6 Meta-jobs are ordinary jobs | §3 L259; §6 | CLAIMED/BUILT (T3–T7) |
| PR-07 | P7 The system builds itself under its own gates | §3 L260; §9; D34 | CLAIMED/BUILT (T6 closed) |
| PR-08 | P8 Fail closed on missing configuration (409 `*_not_ready`) | §3 L261 | CLAIMED/BUILT (mechanism) |
| PR-09 | P9 Every model call is ledgered and budgeted | §3 L262; `inference_call` | BUILT (S16 closed) |
| PR-10 | P10 No speculative aggregates — named procedure + metric | §3 L263; D40 | CLAIMED |
| PR-11 | P11 Tenant configuration over code | §3 L264; D50 | BUILT (policy rows) |

**PF-1 architecture principles catalogue — separate P1–P10 set.** Evidence: `docs/architecture/p0/models/preliminary_psa.archimate.json` `p1–p10` (citing PF-1 row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0`); `docs/evidence/architecture-links/2026-12-12-reissue.md` (v4 `01a26a20-…` "carries P1–P10 verbatim", approved). Status **BUILT (snapshot/reissue receipt; live row not re-queried)**. Entries: **P1** One model, one store, one action registry · **P2** Every mutation is an action; the database is not the API · **P3** Tenant isolation is structural, not a filter · **P4** Publication is a decision, never a side effect · **P5** Every output is versioned, attributable and reversible · **P6** Programme truth is computed, never hand-written · **P7** Gates refuse; a gate that never refuses is broken · **P8** Typed dependencies, explicit gates · **P9** Secrets never leave their boundary · **P10** The estate is one deployable service per concept, absorbed not duplicated.

**Conflict to resolve.** `docs/plans/architecture/programme-architecture.md` §2 L38–40 says the live PF-1 catalogue is SPEC §3 P1–P11 "adopted here unchanged", but the committed PF-1 model/reissue carries a different P1–P10. Both cannot be true (Gap G-04).

### 3.6 Requirements (Motivation)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| RQ-01 | Delivery-item standard (D69) | Work package spec: one BDD story, Gherkin `@verify` per scenario, INVEST DoR, derived acceptance DoD. | §5.8 L735–900; D69 L2444; `work_package_spec` | BUILT |
| RQ-02 | Typed ADM artefacts and phase gates (D63) | Artifacts are catalog/matrix/diagram with phase, plateau, entries, links; mandatory set refuses phase advance. | §8.1 L1263–1358; D63 L2438; `0054_architecture.sql`; `architecture.*` | BUILT |
| RQ-03 | Benefit profile six field groups | Refuse a benefit without baseline, target, method and owner; transitions measured before/after. | §8.3 L1400–1477; D62 L2437; `0044_plan_spine.sql:264`; `0089`/`0136` | BUILT |
| RQ-04 | Requirements Catalog types and trace links | Requirements typed `condition\|constraint\|assumption\|delta`; requirements, principles, ADRs are governed assets with `trace_link`. | §8.1 L1318–1320; §8.5 L1495; `0044:414`; `requirements.*`/`principles.*`/`decisions.*` | BUILT |
| RQ-05 | Decision ladder enforcement | Rule→laya→generation→human; generation has no path to a state transition. | §7; P2; D30 | BUILT (T2 closed) |
| RQ-06 | Dual control on gates | Approver ≠ assignee/executor; D77 sole-holder exception recorded on the decision. | §5.4; P4; D77 | BUILT |
| RQ-07 | Fail closed on missing configuration | Unresolved binding/pack/prompt/tool refuses `409 *_not_ready` before first call/action. | P8 L261 | BUILT |
| RQ-08 | Every model call ledgered and budgeted | `inference_call`; per-run/per-tenant budgets. | P9 L262; §7.5 | BUILT |
| RQ-09 | Measured configuration change | Frozen instrument, held-out case, noise band before adoption; config is an eval subject. | P5 L258; D85 L2462; §0.5 | BUILT (instruments) / CLAIMED (standing) |
| RQ-10 | Tenant policy rows over code | Policy, threshold, limit, gate condition, approval kind as versioned tenant rows with defaults. | P11 L264; D50 | BUILT |
| RQ-11 | Three interaction surfaces only | `apps/web`, `apps/walk`, `/mcp`; agent platform is an MCP client, not a fourth surface. | §0.3 L80–91; D83; A1 closed | BUILT |
| RQ-12 | Strategy claim evidence and person approval (M8) | Claim cites approved source; person approves claim and brand identity; unapproved cannot publish/be used. | `M8/strategy-capability.md`; `0200_strategy_capability.sql:51–186`; `strategy.*` | BUILT |
| RQ-13 | Campaign is a regular MSP programme with SAFe projects | Every marketing/sales campaign registers as programme + projects/WBS/cards. | `M0/decisions/D1-gemba-marketing-sales-placement.md`; D5 | **CLAIMED (not built)** — `campaign` (`0208:13`) has no programme FK |
| RQ-14 | Tenant isolation structural | RLS ENABLE+FORCE on every tenant table | PF-1 P3; migrations (e.g. `0200`, `0208`) | BUILT |

### 3.7 Constraints (modelled as `requirement` tagged *constraint* — profile defers `constraint`)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| CON-01 | Video/render deferred | Multimedia = text/docs, stills, audio, website content; video/render needs a new owner decision. | D7, D84 L2461; §0.6 L114–121 | CLAIMED |
| CON-02 | Agent platform not absorbed | Separate product and MCP consumer; no shared runtime, no second decision store. | D59, D81 L2458; §0.6 | CLAIMED |
| CON-03 | Web harness not owned | Website scaffolding/hosting is a separate shared harness; conveyor authors/publishes content only. | D82 L2459; §0.4; W1 | CLAIMED |
| CON-04 | Customer care stays agent-platform work | Conveyor is for project, continuous-line and line-management work. | D48 L2423; §0.6 | CLAIMED |
| CON-05 | Tenant provisioning outside conveyor | Stays with the estate provisioning automation. | §0.6 L114–121; §11.2 | CLAIMED |
| CON-06 | SAFe Large Solution excluded | No solution trains, solution intent or supplier coordination. | D79 L2455; §8.2/§8.6 | CLAIMED |
| CON-07 | One service = one database = one database user | No shared service credentials; no cross-service DB reuse. | owner rule; `M0/mandate.md` §6; `M0/blueprint-delta.md` §4 | CLAIMED |
| CON-08 | No local Rust compilation | `preflight.yml` is the compile/lint verdict; hooks block local cargo. | owner direction 2026-11-20; `CLAUDE.md`; hook/test | BUILT |

### 3.8 Resources (Strategy)

| ID | Name | Definition | Evidence | Status |
|---|---|---|---|---|
| RES-01 | Conveyor binary + action registry | `apps/server`, `crates/actions`; one binary, one action registry. | `capability-model.md` §3.1 R-A01/A05; §10.4 | BUILT |
| RES-02 | Operator UI and Walk client | `apps/web` (Leptos), `apps/walk` (Bevy). | R-A02/A03; §0.3; ADR 0021 | BUILT |
| RES-03 | PostgreSQL 19 record DB | One schema, only system of record for conveyor rows. | R-T01; §10.6 | BUILT |
| RES-04 | MinIO + document store | Document bytes under tenant prefixes; content hash. | R-T02/R-D10; §10.1; §11.10 | BUILT |
| RES-05 | Inference, System-1 and knowledge services | inference-router, laya, strata (`strata_ingest`/`strata_rag`). | R-T04/05/06; §10.2; §7 | BUILT |
| RES-06 | Tool estate and broker | Toolkit versions, bindings, credentials, effect classes, `tool_call` ledger. | R-D11; §11; T13–T15 closed | BUILT |
| RES-07 | Coding fleet, tool backends, Kubernetes | Reached only through the broker/toolkit, namespace-scoped. | R-E03, R-T08; §10.1; §11.2 | BUILT/CLAIMED |
| RES-08 | Organisation spine and position graph | industry/department/job_catalogue/job_release/job_binding/position/authority/RACI. | R-D01/02/07; §4.1; T0 closed; T20 active | BUILT |
| RES-09 | Work, programme and governance record | project, programme, tranche, benefit, architecture_artifact, meeting, baseline rows. | R-D03/04/05/06; §5; §8; 0044/0054 | BUILT |
| RES-10 | Human seats and jobs | SRO, BCM, programme manager/architect, PMO/quality, PM, coach, kata, ops, implementer seats. | R-H01–R-H12; §4; `seed/organisation.json` (51 jobs) | BUILT (seed/job catalogue) |
| RES-11 | Strategy and brand set | `strategy_set`, `strategy_claim`, `strategy_brand_fact`, `strategy_brand_identity`. | `0200_strategy_capability.sql:14–186`; `strategy.*`; M8 | BUILT (M8 #2849 merged) |
| RES-12 | Campaign, lead and sales transition rows | `campaign`, `lead`, `sales_transition`; consent, qualification, handover. | `0208_campaign_lead_sales.sql:13–106`; `campaign.create`, `lead.*`, `sales.*` | BUILT |
| RES-13 | Procedures, knowledge and capability catalogue | procedures/steps, knowledge packs, `capability` (merged business capability). | §5.6; §7.6; `0187_capability_merge.sql`; `capabilities.*` | BUILT |
| RES-14 | External systems and product applications | merqi.nl, raisemytickets.com, w2v estate, shared website harness, agent platform. | R-E01/02/05; §0.4; D81–D82 | CLAIMED boundary (external, not owned) |

### 3.9 Capabilities (Strategy) — repo catalogue C-01…C-17 (draft model document)

Catalogue source: `docs/plans/architecture/capability-model.md` §2 L60–85 (17 capabilities; **static model document, not a `models.*` row**, L17). Capability mechanism (`capability` table/actions, merged 0187) is BUILT; catalogue values CLAIMED.

| ID | Capability (repo C-ID) | Definition | Delivered by | Status |
|---|---|---|---|---|
| CAP-01 | Portfolio & programme management (C-01) | Portfolio, programme, tranche, WBS, baseline, benefit rows. | T1, T10, T11 | mechanism BUILT; catalogue CLAIMED |
| CAP-02 | Architecture management / ADM (C-02) | Tailored ADM capability/project; typed artefacts, contracts, compliance, waivers. | T9, T19F, T20 | mechanism BUILT; catalogue CLAIMED |
| CAP-03 | Project delivery (C-03) | Charter, plan, baseline, gate and close any project type. | T3, T6, T10 | mechanism BUILT; catalogue CLAIMED |
| CAP-04 | Work-package completion (C-04) | §5.8 story/Gherkin/INVEST/DoD through card, run, approval, evidence. | T0, T1, T18 | mechanism BUILT; catalogue CLAIMED |
| CAP-05 | Decision forums & accountability (C-05, C-06) | Typed meetings resolving approvals; one accountable seat via RACI. | T19, T19F, T20 | mechanism BUILT; catalogue CLAIMED |
| CAP-06 | Measurement & improvement (C-07) | Baseline, causal analysis, versioned config change, adoption decision (CMMI-5). | T5, T11, S17–S21, C1, C2 | mechanism BUILT; catalogue CLAIMED |
| CAP-07 | Tool governance (C-08) | Toolkit versions, bindings, credential profiles, effect classes, tool ledger. | T13, T14, T15 | mechanism BUILT; catalogue CLAIMED |
| CAP-08 | Software delivery & operations (C-09 + ops) | Development project pipeline + incident/runbook/postmortem/andon. | T6, T13, T16, T7 | mechanism BUILT; catalogue CLAIMED |
| CAP-09 | Marketing (C-10) | Brief → campaign/content work; leads as typed cards; handover. | M4, M6, BLOG-PROGRAMME | partial BUILT (M4); catalogue CLAIMED |
| CAP-10 | Sales (C-11) | Qualified lead → governed sales card and sales procedure. | M3, M6 | **deferred** (merqi ruling 26); seed M3 active |
| CAP-11 | Content production & analysis (C-12, C-13) | Text/docs/stills/audio/website content; QC, performance, research analysis. | M5A, M5B, M5T, M5V, ASSET, BLOG | partial BUILT; receipts pending (V2-ROADMAP) |
| CAP-12 | Website review & web presence (C-14, C-15) | Site review/redesign docs; page spec, review, publish into shared harness. | M5C, W1 | partial (W1 delivered pending receipt; web-presence gaps) |
| CAP-13 | Knowledge & memory (C-16) | Pin knowledge packs, query domain knowledge, promote lessons. | T8, T16, S15 | BUILT/CLAIMED |
| CAP-14 | Agent integration (C-17) | Serves agent platform as MCP consumer; binds capabilities through channels. | A1, S06b–S06d | BUILT (A1 closed) |

*Drift:* D79/§8.2 says the SAFe business capability is `business_capability` distinct from the AI `capability`; `0187_capability_merge.sql` merged `business_capability` into `capability` and retired `business_capabilities.*` actions (0 hits in code; `capability-model.md` §5 still lists them).

### 3.10 Value Streams and stages (Strategy)

| ID | Value Stream | Definition | Stages (ID, name, evidence, status) | Status |
|---|---|---|---|---|
| VS-01 | Concept-to-realized-benefit (§0.1 outcome chain) | Strategy → tactical architecture → project execution → work-package completion; one record and gate set. | **ST-01 Strategy** (mandate/portfolio/programme/benefit/tranche; §0.1 L58; BUILT rows) → **ST-02 Tactical architecture** (`architecture_artifact`/`contract`/`governance_body`; §0.1 L59; BUILT) → **ST-03 Project execution** (`project`/`wbs_node`/`project_baseline`; §0.1 L60; BUILT) → **ST-04 Work-package completion** (`card`/`run`/`approval`/evidence; §0.1 L61; §5.8; BUILT); computed composition + flow | CLAIMED (no seeded `value_stream` row evidenced) |
| VS-02 | Telemetry-to-configuration improvement (CMMI-5 loop) | Alert/eval delta/coach escalation → coach → kata → change → measure → adopt. | **ST-05 Detect/escalate** (§9.4 L1589; CLAIMED) → **ST-06 Diagnose** (coach card → kata; §6.2–6.3; T4 closed, T5 active) → **ST-07 Change** (dev project or config; §9.1; T6 closed) → **ST-08 Measure & adopt** (benchmark/eval/held-out → adoption gate; P5, D85; C1); composition + flow | CLAIMED (mechanism partial; C1 closed/pending receipt) |
| VS-03 | Brief-to-published campaign/site (merqi M0–M8 motion) | Strategy/brand → prospecting → content → placement → demand → qualification/handover → sales. | **ST-09 Strategy + brand set** (`strategy.*`; §0200; BUILT, M8 shipped) → **ST-10 Prospecting/reconnaissance** (V2-ROADMAP L74–75; CLAIMED partial) → **ST-11 Content plan & production** (L76; M5A/M5T/M5V/BLOG; CLAIMED/BUILT partial) → **ST-12 Placement & demand** (L77–78; W1/site/email/landing; CLAIMED partial; newsletter/nurture absent per L78) → **ST-13 Lead qualification & handover** (`lead_handover.rs` `lead.qualify`/`lead.handover`; BUILT; roadmap L79 still says "absent" — stale) → **ST-14 Sales** (L80; **deferred**, ruling 26; seed M3 active); composition + flow | CLAIMED (M8 BUILT; Wave D planned; M3 deferred) |

### 3.11 Courses of Action (Strategy) — current, not historical

| ID | Course of Action | Definition | Evidence | Status |
|---|---|---|---|---|
| COA-01 | Strategy-first closure (M8 strategy + brand set) | Author/approve conveyor's strategy + brand set as governed, evidence-cited documents; first subject conveyor, then commonpractice. | V2-ROADMAP rulings 30–35, L72, L102; `M8/strategy-capability.md`; `0200`; `strategy.*` | BUILT (PR #2849 merged; receipt pending) |
| COA-02 | Pull demand generation (Wave D) | Discovery, reconnaissance, content plan, placement, landing/lead capture, newsletter/email, qualification/handover, diagnostics. | V2-ROADMAP L114–122, L138–146; `M4-marketing-capability.md`; M2 paused ADR 0037 | CLAIMED (not delivered) |
| COA-03 | Content & web publishing (Wave B) | Land W1 page-spec/publish seam, blog pipeline, w2v flows, conveyor's own pages/article/deck/still assets. | V2-ROADMAP L105–113; `docs/plans/web-presence.md`; W1 active | CLAIMED/BUILT partial (receipts pending; web-presence gaps 2026-12-13) |
| COA-04 | Organisation & governance spine continuation | T20 org charts/RACI, T3 PM job, T5 kata, C2 data governance and maturity roadmap H0–H3. | seed `active` rows; D87 L2464; `programme-architecture.md` §6 | CLAIMED/BUILT partial |
| COA-05 | Retire legacy w2v services; keep old marketing/sales/growth/Twenty input-only | M7 cutover/decommission with parity evidence; old apps untouched (D4). | `M7-cutover-decommission.md`; D4; V2-ROADMAP Wave E; M7 seed `draft` | CLAIMED |
| COA-06 | Run the CMMI-5 measurement loop standing | Baseline per configuration subject, causal analysis, versioned change, adoption decision. | §0.5; D86 L2463; B11; C1; `C1-measurement-and-improvement.md` | CLAIMED (C1 closed/pending receipt) |
| COA-07 | Governed tool estate and single MCP boundary | Every service a toolkit; zero-call retirement; agent platform via `/mcp` only. | §11; B2/B12; T13–T15 closed; A1 closed | BUILT/ongoing |

## 4. Trace chains (legal edges only; direction = source→target semantics)

### Chain 1 — §0.1 outcome chain: Strategy → ADM → Project → Work package

Text: **DR-02** (judged on benefits) and **DR-07** (durable decision rows) influence **GO-04** and **GO-01**; **PR-03** (P3) and **PR-07** (P7) influence the goals; **RQ-01** (D69) realizes **PR-03**, **RQ-02** (D63) realizes **PR-07**; **CAP-01…CAP-04** realize the requirements and **serve VS-01**; **VS-01** composes **ST-01→ST-04** with `flow`; **VS-01 realizes OUT-04** (O3) and **OUT-04 realizes GO-01**. Refs: SPEC §0.1 L52–65, §8.5 L1495; `outcome-chain.mmd`; P0 `preliminary_psa.archimate.json`.

```mermaid
flowchart TB
  classDef m fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef s fill:#f6ecd2,stroke:#8a6d1f,color:#111
  DR02["DR-02 judged on benefits"]:::m
  DR07["DR-07 durable decision rows"]:::m
  GO04["GO-04 benefits vs baselines"]:::m
  GO01["GO-01 auditable decisions B1"]:::m
  PR03["PR-03 P3 card-action-evidence"]:::m
  PR07["PR-07 P7 builds itself under gates"]:::m
  RQ01["RQ-01 delivery-item standard D69"]:::m
  RQ02["RQ-02 typed ADM artefacts D63"]:::m
  OUT04["OUT-04 / O3 every decision auditable"]:::m
  CAPS["CAP-01..04 portfolio, ADM, project, work-package"]:::s
  VS01["VS-01 concept-to-realized-benefit"]:::s
  ST01["ST-01 Strategy"]:::s
  ST02["ST-02 Tactical architecture"]:::s
  ST03["ST-03 Project execution"]:::s
  ST04["ST-04 Work-package completion"]:::s
  DR02 -->|influence| GO04
  DR07 -->|influence| GO01
  PR03 -->|influence| GO01
  PR07 -->|influence| GO04
  RQ01 -->|realization| PR03
  RQ02 -->|realization| PR07
  CAPS -->|realization| RQ01 & RQ02
  CAPS -->|serving| VS01
  VS01 -->|composition| ST01 & ST02 & ST03 & ST04
  ST01 -->|flow| ST02 -->|flow| ST03 -->|flow| ST04
  VS01 -->|realization| OUT04
  OUT04 -->|realization| GO01
```

*Diagram ids/edges: `PR-##` = old SPEC principle labels → `AP-##` via the crosswalk in `00-decisions/01-principles-authoritative.md` §4a; `CAP-##` = prior 17-capability rows → canonical `C-##` (`00-decisions/02-capability-catalogue-decision.md` §3; no one-to-one rename). Edges use profile kind `serving` (`capability -[serving]-> value_stream`) and pinned `outcome -[realization]-> goal` (`00-decisions/03-data-architecture-evolution.md` §3.1).*

### Chain 2 — §9 self-development and CMMI-5 loop

Text: **DR-04** (CMMI-5 by design) influences **GO-06** and **GO-05**; **PR-05** (measurement before adoption), **PR-04** (executor never approves own work), **PR-07** (builds itself) influence the goals; **RQ-09** (frozen instrument, held-out case, noise band) realizes **PR-05**, **RQ-06** realizes **PR-04**; **CAP-04/06/08** realize them; **COA-06** realizes **GO-06** and is realized by **CAP-06**; the capabilities **serve VS-02**, whose stages **ST-05→ST-08** flow; **VS-02 realizes OUT-10** (O11) and **OUT-10 realizes GO-06**; **OUT-05 realizes GO-05**. Refs: SPEC §9.1 L1532, §9.3 L1573, §9.4 L1586–1602, §0.5 L105; D34/D85/D86; `outcome-chain.mmd`.

```mermaid
flowchart LR
  classDef m fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef s fill:#f6ecd2,stroke:#8a6d1f,color:#111
  DR04["DR-04 CMMI-5 by design"]:::m
  GO06["GO-06 CMMI-5 loop standing"]:::m
  GO05["GO-05 self-development under gates"]:::m
  PR05["PR-05 P5 measurement before adoption"]:::m
  PR04["PR-04 P4 executor never approves own work"]:::m
  PR07["PR-07 P7 builds itself under gates"]:::m
  RQ09["RQ-09 frozen instrument and noise band D85"]:::m
  RQ06["RQ-06 dual control"]:::m
  OUT10["OUT-10 / O11 config changes measured"]:::m
  OUT05["OUT-05 / O5 conveyor runs itself"]:::m
  CAPS["CAP-04/06/08 work-package, measurement, delivery/ops"]:::s
  COA06["COA-06 run CMMI-5 loop standing"]:::s
  VS02["VS-02 telemetry-to-configuration loop"]:::s
  ST05["ST-05 detect escalate"]:::s
  ST06["ST-06 diagnose coach and kata"]:::s
  ST07["ST-07 change code or config"]:::s
  ST08["ST-08 measure and adopt"]:::s
  DR04 -->|influence| GO06
  PR05 -->|influence| GO06
  PR04 -->|influence| GO05
  PR07 -->|influence| GO05
  RQ09 -->|realization| PR05
  RQ06 -->|realization| PR04
  CAPS -->|realization| RQ09 & RQ06
  CAPS -->|realization| COA06
  COA06 -->|realization| GO06
  CAPS -->|serving| VS02
  VS02 -->|composition| ST05 & ST06 & ST07 & ST08
  ST05 -->|flow| ST06 -->|flow| ST07 -->|flow| ST08
  VS02 -->|realization| OUT10
  OUT10 -->|realization| GO06
  OUT05 -->|realization| GO05
```

*Diagram ids/edges: `PR-##` = old SPEC principle labels → `AP-##` via the crosswalk in `00-decisions/01-principles-authoritative.md` §4a; `CAP-##` = prior 17-capability rows → canonical `C-##` (`00-decisions/02-capability-catalogue-decision.md` §3; no one-to-one rename). Edges use profile kind `serving` (`capability -[serving]-> value_stream`) and pinned `outcome -[realization]-> goal` (`00-decisions/03-data-architecture-evolution.md` §3.1).*

### Chain 3 — §8.3 benefits / measurement chain (MSP)

Text: **DR-02** and **AS-08** (baselines unmeasured) influence **GO-04**; **PR-05** influences **GO-04**; **RQ-03** (benefit profile six groups; missing baseline/target/method/owner refused) realizes **PR-05**; **CAP-01/03** realize **RQ-03** and serve **VS-01**; **COA-01** realizes **GO-04** and is realized by **CAP-01**; **VS-01** stages **ST-01→ST-04** flow; **VS-01 realizes OUT-04** and **OUT-04 realizes GO-04**. Benefits map: `benefit_link` rows `output_ref → capability_ref → operational_outcome → benefit_id → strategic_objective` (`0044_plan_spine.sql:314–340`; 15 seed links; 2026-12-16 snapshot: 13 profiles, 31 measurements, 13 transitions). **Note:** `capability_ref` and `strategic_objective` are TEXT, not FKs.

```mermaid
flowchart TB
  classDef m fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef s fill:#f6ecd2,stroke:#8a6d1f,color:#111
  DR02["DR-02 judged on realized benefits"]:::m
  AS08["AS-08 baselines mostly unmeasured"]:::m
  GO04["GO-04 benefits vs frozen baselines"]:::m
  PR05["PR-05 P5 measurement before adoption"]:::m
  RQ03["RQ-03 benefit profile six groups"]:::m
  OUT04["OUT-04 / O3 every decision auditable"]:::m
  CAPS["CAP-01/03 portfolio and project delivery"]:::s
  COA01["COA-01 strategy-first closure M8"]:::s
  VS01["VS-01 concept-to-realized-benefit"]:::s
  ST01["ST-01 Strategy and benefit_profile"]:::s
  ST02["ST-02 Tactical ADM artefacts"]:::s
  ST03["ST-03 Project baseline"]:::s
  ST04["ST-04 Work package and evidence"]:::s
  DR02 -->|influence| GO04
  AS08 -->|influence| GO04
  PR05 -->|influence| GO04
  RQ03 -->|realization| PR05
  CAPS -->|realization| RQ03
  CAPS -->|realization| COA01
  COA01 -->|realization| GO04
  CAPS -->|serving| VS01
  VS01 -->|composition| ST01 & ST02 & ST03 & ST04
  ST01 -->|flow| ST02 -->|flow| ST03 -->|flow| ST04
  VS01 -->|realization| OUT04
  OUT04 -->|realization| GO04
```

*Diagram ids/edges: `PR-##` = old SPEC principle labels → `AP-##` via the crosswalk in `00-decisions/01-principles-authoritative.md` §4a; `CAP-##` = prior 17-capability rows → canonical `C-##` (`00-decisions/02-capability-catalogue-decision.md` §3; no one-to-one rename). Edges use profile kind `serving` (`capability -[serving]-> value_stream`) and pinned `outcome -[realization]-> goal` (`00-decisions/03-data-architecture-evolution.md` §3.1).*

### Chain 4 — Marketing / sales / content chain (merqi M0–M8, Wave D)

Text: **DR-05** (duplicated/distrusted apps) and **AS-04** (baselines unmeasured) influence **GO-08**; **PR-04** influences **GO-08**; **RQ-14** (M8 claim evidence + person approval, BUILT) realizes **PR-04**; **RQ-13** ("campaign is a regular MSP programme", **CLAIMED — not built**) realizes **GO-08**; **CAP-09…CAP-12** realize the requirements and **serve VS-03**; **COA-01** (M8 shipped) and **COA-02** (Wave D planned) realize **GO-08**; **VS-03** composes **ST-09→ST-14** flowing; **VS-03 realizes OUT-07** and **OUT-07 realizes GO-08**. **GAP:** `strategy_set` (`0200:14`), `campaign` (`0208:13`) and `lead` (`0208:42`) carry no FK to programme, project, portfolio, capability, goal, outcome or benefit (§6).

```mermaid
flowchart TB
  classDef m fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef s fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef g fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111
  DR05["DR-05 duplicated distrusted apps"]:::m
  AS04["AS-04 drift and unmeasured baselines"]:::m
  GO08["GO-08 pull marketing and sales on governed runs"]:::m
  PR04["PR-04 P4 executor never approves own work"]:::m
  RQ14["RQ-14 claim evidence and person approval M8"]:::m
  RQ13["RQ-13 campaign is an MSP programme D1"]:::g
  OUT07["OUT-07 / O8 marketing and sales run on governed runs"]:::m
  CAPS["CAP-09/10/11/12 marketing, sales deferred, content, web"]:::s
  COA01["COA-01 M8 strategy and brand set"]:::s
  COA02["COA-02 Wave D pull demand generation"]:::s
  VS03["VS-03 brief-to-published campaign and site"]:::s
  ST09["ST-09 Strategy and brand set M8"]:::s
  ST10["ST-10 prospecting and reconnaissance"]:::s
  ST11["ST-11 content plan and production"]:::s
  ST12["ST-12 placement and demand generation"]:::s
  ST13["ST-13 lead qualification and handover"]:::s
  ST14["ST-14 sales deferred"]:::s
  NOTE["GAP NOTE not an ArchiMate relation: strategy_set, campaign, lead have no FK to programme, capability, goal, outcome, benefit"]:::g
  DR05 -->|influence| GO08
  AS04 -->|influence| GO08
  PR04 -->|influence| GO08
  RQ14 -->|realization| PR04
  RQ13 -->|realization| GO08
  CAPS -->|realization| RQ14 & RQ13
  CAPS -->|serving| VS03
  CAPS -->|realization| COA02
  COA01 -->|realization| GO08
  COA02 -->|realization| GO08
  VS03 -->|composition| ST09 & ST10 & ST11 & ST12 & ST13 & ST14
  ST09 -->|flow| ST10 -->|flow| ST11 -->|flow| ST12 -->|flow| ST13 -->|flow| ST14
  VS03 -->|realization| OUT07
  OUT07 -->|realization| GO08
```

*Diagram ids/edges: `PR-##` = old SPEC principle labels → `AP-##` via the crosswalk in `00-decisions/01-principles-authoritative.md` §4a; `CAP-##` = prior 17-capability rows → canonical `C-##` (`00-decisions/02-capability-catalogue-decision.md` §3; no one-to-one rename). Edges use profile kind `serving` (`capability -[serving]-> value_stream`) and pinned `outcome -[realization]-> goal` (`00-decisions/03-data-architecture-evolution.md` §3.1).*

## 5. Gap analysis — claimed vs built vs absent (most important first)

| ID | Gap | Evidence | Why it matters strategically |
|---|---|---|---|
| G-01 | **Motivation/Strategy have no first-class rows.** `driver, goal, outcome, assessment, course_of_action, resource` exist only as `model_element.kind` strings or generic `architecture_artifact_entry` values (`driver_goal_objective`, `stakeholder_map`), never tables/actions. | `git grep CREATE TABLE`/action names → 0; profile kinds `archimate.rs`; `crates/store/src/architecture.rs:629–911`; `capability-model.md` L17 (static doc, not `models.*` row) | The programme cannot query or steer by its own motivation/strategy rows; the app cannot yet do this architecture for itself. |
| G-02 | **Strategy/marketing rows unlinked from change machinery.** `strategy_set` (tenant, subject text, document, JSON fields); `campaign` (name, brief, accountable_seat, lead_card_id); `lead` (campaign_id, card_id); `sales_transition` (card/process) — no programme/portfolio/project/capability/goal/outcome/benefit FK. | `0200_strategy_capability.sql:14–49`; `0208_campaign_lead_sales.sql:13–106`; D1 (`M0/decisions/D1-…`) says campaign **is** an MSP programme; D5 | Breaks the §0.1 chain: no answer to "which goal/capability/benefit does this campaign or strategy set serve?"; D1 exists on paper, not in schema. |
| G-03 | **Benefits map documentary, not relational.** `benefit_link.capability_ref`, `operational_outcome`, `strategic_objective` are TEXT; `benefit_profile.capabilities` is JSONB; no FK to capability, goal or outcome. | `0044_plan_spine.sql:264–340`; `seed/programme-definition.json` links (15) | "Which benefit is at risk when a capability/project slips" cannot resolve relationally; Lankhorst capability↔stage cross-mapping is text matching. |
| G-04 | **Two conflicting principle catalogues.** SPEC §3 P1–P11 vs PF-1 P1–P10; `programme-architecture.md` §2 L38–40 claims PF-1 = SPEC P1–P11 unchanged. | `SPEC_V2.md:254–264`; `preliminary_psa.archimate.json` `p1–p10`; `2026-12-12-reissue.md`; `programme-architecture.md` §2 | Any model/requirement citing "P1"/"P5" is ambiguous; a gate cannot check conformity against two texts (R10). |
| G-05 | **Value streams and courses of action are not rows.** SAFe `value_stream` is flat/portfolio-scoped (no stages); no `course_of_action` table; priorities live in plan prose (V2-ROADMAP waves, SPEC §12). | `0144_safe_levels.sql:14–45`; `0147` `strategic_theme`; no stage/COA migrations | Strategy cannot be prioritised or read by portfolio/tranche procedures; capability→stage cross-map cannot be stored. |
| G-06 | **Benefits baselines mostly unmeasured.** Seed B1–B12 baselines "not measured — no instrument exists"; M1 BL-01…BL-05 all `unmeasured`; 2026-12-16 snapshot shows mixed 13 profiles/31 measurements/13 transitions. | `seed/programme-definition.json`; `M1/benefit-baselines.md` §1; study §5; BENEFITS-STRATEGY | Benefit realisation cannot be claimed; P5/P3 make an unmeasured claim a wish (capability ≠ use ≠ improvement). |
| G-07 | **Phase-G governance incomplete.** 173 compliance reviews cover 51 of 151 live contracts → **100 live contracts carry no compliance review**; 20 of 73 projects have no live contract. | Study §5 (measured 2026-12-16); #526 rework lane cited there | The claim→evidence chain breaks at the delivery gate; governance-theatre risk (R5). |
| G-08 | **Marketing/content value stream incomplete.** M2 paused (ADR 0037); M3 deferred (ruling 26); W1 page-spec/publish seam ABSENT 2026-12-13 in its plan, "delivered pending receipt" 2026-12-17 in roadmap; newsletter/nurture absent; M7 draft. | `M0/mandate.md` §2; `M0/programme-brief.md` §2; `web-presence.md` Starting state; V2-ROADMAP L78–80, L105–122; seed statuses | Benefits B8/B9/B10 cannot realise; marketing chain stops before sales and lacks measured outcomes. |
| G-09 | **Capability catalogue drift.** 17-capability model is a draft static doc; `0187` merged `business_capability` into `capability` and retired `business_capabilities.*` actions, while D79/§8.2 says `business_capability` is distinct; `capability-model.md` §5 still lists the retired family. | `capability-model.md` §2, §5; `0187_capability_merge.sql`; §8.2 L1360–1398; D79 L2455 | Capability→project→benefit trace is ambiguous; SAFe L1/L3 conformance claim drifts from code. |
| G-10 | **Model layer underused for the programme's own strategy.** 120 committed `.archimate.json` snapshots under `docs/architecture/`; P0 `preliminary_psa` is a static snapshot; no committed programme-level Motivation+Strategy model covers the 3 value streams/courses. | `git ls-tree` (120 files); `docs/architecture/p0/models/`; `models.*` actions exist (`crates/actions/src/model/`) | The conveyor can validate ArchiMate 3.2 but does not model its own strategy in its own model layer — tool and subject are disjoint. |
| G-11 | **Tenant/product-application subject identity unmodelled.** `strategy_set.subject` is free text; merqi.nl/raisemytickets.com are product applications (not tenants); w2v/AHTAPol are tenants; no FK to tenant/application/portfolio. | `0200:14–49`; §0.4 L93–103; §4.6 L411–415; D60; M8 plan (`conveyor`, `commonpractice`) | Strategy cannot resolve per application/portfolio; multi-tenant strategy reporting and reuse impossible. |
| G-12 | **Coverage record not in origin/main.** SPEC §0.2 says status is `docs/design/data/coverage.json`; the path is not tracked on origin/main (local worktree only). | `git show origin/main:docs/design/data/coverage.json` → fatal; `git ls-files docs/design/data/` lists only actions.json/issues.json | "Status is the coverage record" has no committed source of truth in the default branch; this analysis used seed + plans + study snapshot. |

## 6. Disjointment diagnosis — in ArchiMate terms

**Two schemas, two philosophies.** The **change machinery** carries `programme, portfolio, programme_tranche, programme_cadence, benefit_profile, benefit_link, benefit_transition, benefit_dependency, architecture_artifact/contract/compliance_review/waiver, adm_profile, governance_body, meeting_type/meeting, position/authority/raci, work_package_spec, capabilities, value_stream, strategic_theme, nonfunctional_requirement` (migrations `0044, 0054, 0089, 0136, 0140, 0144–0148, 0187`; actions `programmes.*, tranches.*, benefits.*, architecture.*, portfolios.*, value_streams.*, strategic_themes.*, capabilities.*, meetings.*`). The **strategy/marketing machinery** carries `strategy_set, strategy_claim, strategy_brand_fact, strategy_brand_identity` (`0200`; `strategy.*`), `campaign, lead, sales_transition` (`0208`; `campaign.create, lead.*, sales.*`), plus `blog.*, site.*, email.*, content.*, media.*, produce.*, documents.*`.

**Element types on one side only.**

| ArchiMate element | Change machinery | Strategy/marketing machinery |
|---|---|---|
| Stakeholder | `stakeholder_profile` (programme/project-scoped, `0044:377`) | none (M0 `stakeholders.md` prose) |
| Driver, Assessment | none as rows; only model kinds / generic artefact entries (`driver_goal_objective` type) | none |
| Goal, Outcome | none as rows; `benefit_link.strategic_objective` and `operational_outcome` are TEXT; `strategic_theme` is a portfolio tag | none — `strategy_set` is positioning/ICP/messaging, not Goal/Outcome |
| Principle | `governed_asset(kind='principle')` + `principles.*`; PF-1 `architecture_artifact(type=principles_catalog)` | none |
| Requirement | `governed_asset(kind='requirement')` + `requirements.*`; Requirements Catalog entries typed `condition\|constraint\|assumption\|delta` | claim evidence only (document citation); no requirement |
| Constraint | requirements typed constraint (no `constraint` kind) | consent/suppression checks (code), no constraint element |
| Capability | `capability` (merged 0187) + `capabilities.*`; `capability-model.md` C-01…C-17 | none (M4/M3 are projects/work packages, not capabilities) |
| Resource | no Strategy `resource` rows; catalogue in `capability-model.md` §3 | strategy documents/claims are content, not modelled resources |
| Course of Action | none | none (campaign is an activity row, not a COA linking Goal→Capability) |
| Value Stream | SAFe `value_stream` row (portfolio-scoped, flat; `programme.value_stream_id` per `0144`) | none |

**The missing links (checked in schema).**
- `strategy_set`: `tenant_id`, `subject` (text), `title`, `document_id`, `positioning, icp, personas, messaging` — **no FK** to portfolio/programme/project/capability/goal/outcome/benefit/strategic_theme/tenant-application (`0200:14–49`). `strategy_claim` cites `source_document_id` and `approval_id` only (`0200:51–100`).
- `campaign`: `tenant_id, name, brief, accountable_seat, status, lead_card_id` — **no programme_id/project_id/portfolio_id** (`0208:13–37`). Merqi D1 says "every marketing and sales campaign is a regular MSP programme with SAFe projects"; the built row is **not** a programme row and has no join. D5's consequence "a pipeline is a project board under the campaign programme" is planned, not a link.
- `lead`: `campaign_id, card_id, name, email, source, accountable_seat, consent, qualification` — no capability/goal/outcome/benefit; `sales_transition` links only card/process/step/list/evidence (`0208:42–106`). A card belongs to a board and boards have `project_id NOT NULL` (D5 evidence), so there is an **incidental** card→board→project path only when the lead card sits on a project board; the campaign/strategy side has no such path.
- Change side: `benefit_link` names `capability_ref` and `strategic_objective` as **TEXT** (`0044:314–340`), `benefit_profile.capabilities` as JSONB (`0044:264–312`); `strategic_theme` (`0147:14–32`) is a portfolio tag with no link to goals/outcomes; there is no `goal`, `outcome`, `course_of_action`, `resource` row to link to. `value_stream` (`0144:14–45`) has no stage rows; a programme names one value stream.
- Subject identity: `strategy_set.subject` is free text; tenants are `nonagentic`, `AHTAPol`, `w2v` (§4.6 L411–415; D60); `merqi.nl`/`raisemytickets.com` are product applications (§0.4; D82); `commonpractice` is an M8 subject; none is an FK.

**BUILT vs planned — honest state.** BUILT: M8 `strategy.*` + `0200` (V2-ROADMAP L72: #2779 closed, PR #2849 merged, receipt pending), M4 campaign/lead + `0208`, lead qualification/handover (`lead_handover.rs`), capability merge (`0187`), SAFe `value_stream`/`strategic_theme` tables, `benefit_*` tables, ADM/architecture rows, ArchiMate model layer (30 kinds/11 rels). PLANNED/CLAIMED: campaign-as-programme (D1/D5), Wave D pull demand, M3 sales (deferred ruling 26), W1 page spec/publish seam, M7 retirement, M2 (paused ADR 0037). **Not planned anywhere found:** any link from `strategy_set/campaign/lead` to programme/capability/goal/outcome/benefit, or a typed Goal/Outcome/Course of Action/Value Stream-stage model — the synthesis gap the owner names.

**What a single connected model must add (ArchiMate-legal).**
1. **One Motivation spine** with typed elements/storage for Stakeholder, Driver, Assessment, Goal, Outcome, Principle, Requirement (Constraint as tagged requirement), and a link from existing rows/artefacts to them (reuse `trace_link` or a thin link table; no second store — P1/P10). Legal: `Driver/Assessment -[influence]-> Goal`; `Outcome -[realization]-> Goal`; `Principle -[influence]-> Goal|Outcome`; `Requirement -[realization]-> Principle|Goal`; `work_package/application_component/business_service -[realization]-> Outcome`.
2. **One Strategy spine** using `capability` (exists) plus first-class Resource, Course of Action and Value Stream (with type-composed stages): `RESOURCE -[assignment]-> CAPABILITY`; `CAPABILITY -[realization]-> COURSE_OF_ACTION`; `CAPABILITY -[serving]-> VALUE_STREAM stage`; `VALUE_STREAM -[realization]-> OUTCOME`; stages `composition` + `flow`. Cross-map capabilities to stages (Lankhorst).
3. **Link marketing rows to the spine**: `strategy_set` → tenant/portfolio/product application/programme and `strategic_theme`/Goal/Outcome; `campaign` → `programme` (or make campaigns programme rows per D1/D5) and → Goal/Outcome/Capability; `lead` (via its card) → capability/goal/outcome/benefit trace; `benefit_link` text refs → resolved capability/strategic_theme/goal rows where they exist; `trace_link` as the generic edge.
4. **Share one value-stream catalogue** (VS-01 outcome chain, VS-02 improvement loop, VS-03 marketing/content) so campaigns, benefits and the buildout are read against the same in-motion stages; register current courses of action (M8 closure, Wave D, Wave B, C2/T20, M7, CMMI-5, tool estate) as rows a named procedure reads (portfolio in-flight read / tranche review / GTM-strategy read).
5. **Fix the principle namespace** (PF-1 vs SPEC P1–P11) before models cite it; one approved catalogue, the other retired or namespaced.
6. **Resolve subject identity**: tenant vs product application vs portfolio as explicit rows/links (merqi.nl, raisemytickets.com, w2v, commonpractice), not free-text `subject`; RLS is per tenant, so a strategy set for an application should carry an application/portfolio reference within its tenant.

## 7. Strategic implications for development — proposed courses of action

Architecture-level steering only; tied to gaps in §5.

**Do first (proposed Course of Action elements, each realized by existing capabilities):**
1. **COA-N1 — Connect the strategy spine (Motivation + Strategy as linkable rows, not a new store).** Resolve PF-1 vs SPEC P-series (G-04) and give Driver/Goal/Outcome/Assessment/Course of Action/Resource/Value Stream-stage a first-class home or canonical link from existing `architecture_artifact`/`trace_link`/`models.*` rows (G-01, G-05, G-10). Realized by CAP-02; gate: one named procedure must read it (studio/tranche review/portfolio in-flight read; P10), else it is executive wallpaper.
2. **COA-N2 — Finish D1 in the schema: campaign as programme, strategy set linked to goal/outcome/capability/benefit.** Add `campaign.programme_id` (or register campaigns as `programme` rows per D1/D5), link `strategy_set.subject` to tenant/application/portfolio and Goal/Outcome, trace `lead`→capability/goal/outcome via `trace_link`, resolve `benefit_link` text refs to capability/strategic_theme/goal where rows exist (G-02, G-03, G-11). Smallest change making VS-03 traceable end to end.
3. **COA-N3 — Measure before expanding the funnel; close benefits and Phase-G evidence gaps.** Measure BL-01…BL-05 baselines while the old practice is observable, make benefit profiles/links resolve to the capability catalogue, close the 100 live contracts without a compliance review (G-06, G-07, G-02). Without baselines, marketing and buildout outcomes are claims only (P5).
4. **COA-N4 — Publish one programme-level ArchiMate 3.2 Motivation+Strategy model through the existing `models.*` / `architecture.artifacts_*` path** (3 value streams + stages, current courses of action), using the existing 30-kind/11-relation profile and `archimate-modeller`; register the 17-capability catalogue as a live model/view and retire the static capability-model drift (G-09, G-10).
5. **COA-N5 — Register current courses of action and value-stream stages as rows that steer the portfolio and tranche review** (V2-ROADMAP waves, C2 data governance, T20, M7, CMMI-5), replacing plan-prose priorities; add stage rows/composition only if a named procedure reads them (G-05).
6. **COA-N6 — Keep the strategic boundary explicit as the model grows:** the profile's deferred kinds stay deferred (no Constraint/Meaning/Value/Plateau/junctions) and the non-goals hold: content into the shared harness not ownership; agent platform an MCP consumer (CON-01…CON-06).

**Stop / defer:**
- **Stop expanding marketing/content surface (further Wave B/D units, new M5A/M5B actions, new strategy documents) until COA-N1/N2 land** — every new `strategy_set`, `campaign` or `lead` row without a goal/capability/programme/benefit link widens the disjointment (G-01, G-02).
- **Stop maintaining two unlabelled P-series**; retire or namespace one before any model or requirement cites "P1/P5" (G-04).
- **Do not expand the ArchiMate profile** to fit the draft diagram (`constraint`, `meaning`, `value`, junctions, plateau are explicitly deferred; adding one is a profile data change, `archimate.rs:5–14`) — model constraints as requirements typed `constraint` (SPEC §8.1).
- **Do not build a second strategy store** (P1, P10): reuse `capability`, `value_stream`, `strategic_theme`, `benefit_link`, `trace_link`, `models.*`, `architecture_artifact`; add only links a named procedure and metric read.
- **Keep deferred/paused what the programme already decided**: M2 (paused, ADR 0037), M3 sales (merqi ruling 26), M6 growth/Twenty (paused; D4 default no), video/render (D84, D7), book product (ruling 29), Large Solution SAFe (D79), and non-goals: agent-platform absorption (D81), website-harness ownership (D82), customer care (D48), tenant provisioning (§0.6).
- **Do not treat historical completed work as current courses of action** (T0–T3/T13 spine), and do not cite "348 flows / 35 error exits" as live drivers — legacy measurements (SPEC §1.3–§1.4; `SPEC.md:22`).


---

# ===== FILE: 01-prior/03-app-capability-analysis.md =====

# Conveyor application capability — Motivation, Strategy and Business Architecture

> **PRIOR INPUT — historical working document, not a decision.** This is a prior input; where it differs from `00-decisions/*`, the decisions win (read `00-decisions/` in order; the package landing page is `INDEX.md`). Original text is retained below.
>
> **Still authoritative as input:** §2–§4 product capability design (hybrid `models.*` centre of gravity, join design, migration/action changes) and §5 prior `CU1–CU7` BDD skeletons (story, Gherkin `@verify=ARCH-CU#.#`, INVEST, DoD) as input to the canonical unit set; §6 risks and owner questions.
>
> **Superseded where different:**
> - **Unit names** — prior `CU1–CU7` here (and `CU0–CU8` in `01-prior/01`) are NOT the canonical `C-U#` / `P-U#` / `DU4` units; they were renumbered, merged and split — see top-level `UNITS.md` and `00-decisions/06-final-review-readiness.md` §1. `ARCH-CU#.#` @verify tags are prior ids, not the issue contract.
> - **Migrations** — `0217` in prior CU3 → decided `0226_strategy_architecture_join.sql` (C-U4); `0218` → `0227` (C-U1); `0219` → `0228` (`DU4`), in `00-decisions/03-data-architecture-evolution.md` §4.
> - **Capabilities** — the prior 17-capability catalogue (`C-01…C-17`, static document) → **22 defined / 21 active** `C-01…C-22` (`C-11` DEFERRED) in `00-decisions/02-capability-catalogue-decision.md` §3.
> - **`coverage.json`** — not a missing file to restore: it is a gitignored build product; `scripts/build-programme-seed.py` is retired (D-7, `00-decisions/03-data-architecture-evolution.md` §8).
> - **Join design** — the §4.1 diagram below is corrected to the pinned directions: `capability -[realization]-> course_of_action` and `outcome -[realization]-> goal`; the profile relationship kind is `serving` (not `serves`) — `00-decisions/03-data-architecture-evolution.md` §3.1 and `crates/domain/src/profile/archimate.rs`.

**Agent B — product capability design.** Evidence read from the conveyor repository at `origin/main` `d1e3b86951` (2026-12-19), read-only. Sources read: `03-sources/01-deck-togaf-adm-non-agentic.md`, `03-sources/02-deck-adm-applied-architecture-capability.md` (TOGAF ADM decks), `03-sources/03-articles-digest.md` (7 readable BIZZdesign/NILUS articles; URL 1 JS-only), `03-sources/04-gemini-model-ideas.md`, `03-sources/05-repo-evidence.md`. Agent A's `01-prior/02-strategy-motivation-analysis.md` did not exist when this was written; IDs here are self-contained (`ARCH-CU*`). Existing facts cite path; every design is `PROPOSED`.

---

## 1. What exists today (verified)

### 1.1 The notation-agnostic model layer and ArchiMate 3.2 profile

| Piece | State | Evidence |
|---|---|---|
| Tables | `model`, `model_element` (`kind` free text validated against the profile; `meta` jsonb; `parent_element_id`), `model_relationship` (`kind` free text; endpoints resolved by store; no FK), `model_view`, `view_object`, `view_connection`, `model_validation_run` | `migrations/0009_s08_models.sql`; language widened to `archimate\|uml\|bpmn` by `0153_bpmn_model_language.sql` |
| Profile | `conveyor-archimate-3.2-v1`: **30 element kinds, 11 relationships** — Business 6, Application 4, Technology 4, **Strategy 4** (`resource`, `capability`, `course_of_action`, `value_stream`), **Motivation 7** (`stakeholder`, `driver`, `assessment`, `goal`, `outcome`, `requirement`, `principle`), Implementation 3, Composite 2; 31 of 61 registry concepts deferred; same-layer rule for `composition`/`aggregation`/`specialization`/`association`, any-layer for `assignment`/`realization`/`serving`/`access`/`influence`/`triggering`/`flow`; views `diagram`/`archimate_view` | `crates/domain/src/profile/archimate.rs` |
| Actions | `models.create\|get\|list\|update\|delete\|validate\|publish\|render\|compare\|import_xmi\|export_xmi\|export_bpmn\|gaps\|impact\|completeness\|traceability`; `model_elements.*`, `model_relationships.*`, `model_views.*` (incl. `generate`), `view_objects.*`, `view_connections.*` | `crates/actions/src/model/` (`tools.rs`, `documents.rs`, `elements.rs`, …) |
| Scope | `model.project_id` nullable (project-scoped or tenant-wide); no programme/portfolio anchor | `0009_s08_models.sql:41-67` |
| Trace | `models.traceability` counts `trace_link` rows with `from_type/to_type='model_element'` — but `trace_link::END_TYPES` omits `model_element`, so no write path exists through `trace_links.create` | `crates/store/src/model.rs:1344-1370` vs `crates/store/src/trace_link.rs:43-56` |
| Validation | profile legality, dangling ends, `meta.governed_asset_id` resolves in tenant; `models.gaps` flags isolated / undrawn / unlinked governed kind | `crates/domain/src/validate.rs`; `crates/actions/src/model/tools.rs:102-180` |

### 1.2 `architecture.*` artefact repository (T9, built)

- Tables (`migrations/0054_architecture.sql`): `artifact_type` (38 seeded rows in `crates/store/src/architecture.rs:seed_standard_tx`, incl. `principles_catalog`, `stakeholder_map`, `driver_goal_objective`, `requirements_catalog`, `business_capability_map`, `gap_analysis`, `benefits_diagram`, `project_context_diagram`, `solution_concept`, `implementation_migration_plan`); `adm_profile`; `governance_body`; `architecture_contract` (4 kinds, + metadata `0207`); `architecture_artifact` (`project_id`, `document_id`, `contract_id`, `change_initiative` text, `phase_code`, `plateau`, `artifact_kind`, `meta`); `architecture_artifact_entry` (`axis_a`, `axis_b`, `value` jsonb); `architecture_artifact_link` (**artefact↔artefact only**, 4 kinds); `architecture_compliance_review` (6 levels); `architecture_waiver`; `architecture_maturity` (9 dims); `architecture_skill_assessment` (7 categories). Iterations in `0141_project_stage_iterations.sql`.
- Actions (`crates/actions/src/architecture.rs`): `architecture.artifacts_list|get|create|update|approve|supersede|retire|delete|link|entries|links`, `architecture.repository_search`, `architecture.types_create`, `architecture.profile_get|tailor`, `architecture.iterations_*`, `architecture.contracts_request|get|list|approve|supersede`, `architecture.phases_advance`, `architecture.reviews_list|record|get|waive`, `architecture.waivers_list|close|renew`, `architecture.board_open|get|list|decide|sit_open|sit_decide`, `architecture.maturity_assess|plan|list`, `architecture.skills_assess|list`. `board_decide.subject_kind ∈ board|contract|artifact|adm_profile|compliance_review|waiver`.
- Plan `docs/plans/T9-architecture-capability.md` (status `built`; §11 not claimed: no ArchiMate editor, no live metamodel claim, no full conformance, no automatic compliance verdict). Skill `.claude/skills/archimate-modeller/SKILL.md`: "the model is the source of truth; the artefact row is the standard's row; the document is a render of the published graph"; artefact `meta` carries `model_id`, `view_id`, `graph_hash`, `render_sha256`, `building_block`, `viewpoint`.
- Static docs (not rows): `docs/plans/architecture/capability-model.md` (draft; C-01…C-17, R-*; explicitly "a model document, not a `models.*` row"), `programme-architecture.md` (PF-1 principles adopted), `CAPABILITY-PROGRAMME-DOSSIER.md`; committed snapshots under `docs/architecture/`.

### 1.3 Motivation / Strategy concepts: typed vs JSON-only vs absent

| ArchiMate concept | Profile kind | Typed row + actions today | Model/JSON only | Note |
|---|---|---|---|---|
| Stakeholder | `stakeholder` | `stakeholder_profile` (`0044_plan_spine.sql:377`; `stakeholders.profile_*`), `project_stakeholder` (`0008`), `stakeholders.*` | `model_element.kind`; `stakeholder_map` entries | no link to `stakeholder_profile` |
| Driver | `driver` | — | `model_element.kind`; `driver_goal_objective` catalogue entries (JSON) | absent as row |
| Assessment | `assessment` | — | model element; JSON | absent as row (maturity/skills are architecture-capability assessments, not Motivation) |
| Goal | `goal` | — | model element; JSON; `benefit_link.strategic_objective` free text (`0044:314`) | absent as row |
| Outcome | `outcome` | — | model element; JSON; `benefit_profile.observable_outcome`, `benefit_link.operational_outcome` free text | absent as row |
| Requirement | `requirement` | `governed_asset` kind `requirement` + `requirements.*`; `nonfunctional_requirement` (`0148_safe_runway.sql:16`; `nonfunctional_requirements.*`) | model element with `meta.governed_asset_id` | NFR↔`architecture_artifact` rides `trace_link` (`0148` header) |
| Principle | `principle` | `governed_asset` kind `principle` + `principles.*` (`crates/actions/src/governance/assets.rs`) | `principles_catalog` artefact; model element | meta binding exists and is validated |
| Resource | `resource` | — | model element; static capability-model.md §3; JSON | absent as row |
| Capability | `capability` | `capability` table — **business_capability merged into it by `0187_capability_merge.sql`** (`portfolio_id`, `parent_id`, `domain_id`; ids preserved); `capabilities.*`, `capability_domains.*` | model element; `business_capability_map` artefact | also carries AI-agent `capability_agent` rows (0020) |
| Course of action | `course_of_action` | — | model element; JSON | absent as row |
| Value stream | `value_stream` | `value_stream` table (`0144_safe_levels.sql:16`) is SAFe's **portfolio→programme grouping** + `value_stream_budgets.*`, `value_streams.*` — no stages, **not** the ArchiMate value stream | model element; JSON | name collision, no link |
| (SAFe extra) | — | `strategic_theme` (`0147:14`, portfolio-scoped, `strategic_themes.*`) | — | no columns to goals/capabilities/campaigns |

**Doc/schema drift found:** SPEC_V2 §8.2 (L1380, L1389) and D79 (L2455) still say the business capability is the separate `business_capability` table ("two capabilities, two tables"); `0187` (D12 ruling 2, #2377) merged it into `capability`. Ground truth at `origin/main` is one `capability` table with business identity columns; treat the spec text as stale and flag it (open decision Q1).

### 1.4 Strategy / marketing rows (disjoint today)

| Table / actions | Migration | Links it has | Links it lacks |
|---|---|---|---|
| `strategy_set` (subject, title, `document_id`, positioning/icp/personas/messaging JSON), `strategy_claim` (approved status, approval id, source document), `strategy_brand_fact`, `strategy_brand_identity`; `strategy.set_create\|set_get\|claim_add\|claim_use\|brand_identity_set`; gates `strategy.claim.approve`, `strategy.brand_identity.approve` | `0200_strategy_capability.sql` | `document`, `approval`, `app_user` | no programme / portfolio / capability / model link; set itself is created by `set_create` with no "approved set" state — claims and brand identity are approved individually |
| `campaign` (name, `brief` jsonb, accountable_seat, status, `lead_card_id`), `lead` (`campaign_id`, `card_id`, consent, qualification JSON), `sales_transition`; `campaign.create` (requires `brief.reviewed=true` + published campaign contract), `lead.capture\|intake`, `sales.advance\|approve`; no `campaign.get/list` action found | `0208_campaign_lead_sales.sql` | card, app_user, process | no programme / project / strategy_set / course_of_action |
| `lead_qualification`, `lead_handover`; `lead.qualify`, `lead.handover`, `lead.qualification_get`, `lead.handover_get\|list` | `0212_lead_qualification_handover.sql` | card, qualification, owner | same |
| `site_publish` (site, plan_sha, repo, branch, PR, files); `site.plan\|publish\|publish_page\|verify\|inventory_list` | `0191_site_publish.sql` | repository, tenant | no campaign / card / strategy |
| `blog.*` (37 actions), `content.*`, `channels.*`, `youtube.*`, `produce.*`, `media.*` (24), `blog_claim` etc. | `0167_blog_evidence.sql`, others | documents/cards where wired | no campaign / course_of_action provenance |
| Sibling repos `merqi-site`, `marketing` (`rmt_marketing` + Twenty SoR), `growth`, `w2v_orchestrator` | — | none | never reference conveyor (survey in `03-sources/05-repo-evidence.md`) |

Plans: `docs/plans/merqi/M8/strategy-capability.md` (M8 shipped strategy+brand set); `M0/briefs/M4-marketing-capability.md` ("campaign work rides the existing Portfolio & plan destinations", planned not built); `V2-ROADMAP.md` rulings 25–36 (M8 is its own project row; Wave D = pull demand generation, campaign/lead/qualification/handover). Change machinery (`programme`, `programme_tranche`, `benefit_profile`, `benefit_link`, `benefit_transition`, `governed_asset`, `architecture_*`, `capacity`/portfolio tables) is in §8.1–§8.5 / §10.3 and T9.

---

## 2. Target capability — what "conveyor does Motivation + Strategy + business architecture itself" means

All items `PROPOSED` unless describing an existing action. The capability is **rows, validation, links and gates inside the existing three surfaces** — not a document library, not a new tool, not a full ArchiMate product.

| Behaviour | Product behaviour (action family → intent) | Existing primitives reused |
|---|---|---|
| **Authoring** | Agent or person authors a tenant-scoped Motivation/Strategy/Business model: `models.create` (Archimate 3.2) → `model_elements.create` for `stakeholder/driver/assessment/goal/outcome/requirement/principle/resource/capability/course_of_action/value_stream`, `model_relationships.create` with profile kinds; strategies via `strategy.set_create/claim_add/brand_identity_set`; campaigns via `campaign.create` | `models.*`, `strategy.*`, `campaign.*`, ActionSpec → HTTP/MCP/OpenAPI/client |
| **Validating** | `models.validate`: only the 30 profile kinds and 11 relationships; same-layer structural rule; dangling ends; `meta.governed_asset_id` resolves; NEW: an artefact naming a model must match the model's **published** revision hash; `models.gaps` and `models.completeness` report isolated/undrawn/unlinked kinds. Profile legality only — no semantic verdict, no full 3.2 validity matrix, no certification (§8.6) | `models.validate`, `models.gaps`, `models.completeness`, `architecture.artifacts_*` |
| **Tracing** | One chain across records: `stakeholder/driver → goal → principle/requirement → capability → value stream → outcome → benefit_profile → programme/tranche/project → WBS → card → run → step → evidence`; strategy side `strategy_set → course_of_action ← campaign → lead`; links are `trace_link` rows (plus `model_relationship` inside the model and `meta.governed_asset_id` for principle/requirement) | `trace_links.create\|list\|view\|delete` (extended end types), `models.traceability`, `models.impact`, `benefits.trace` (NEW) |
| **Querying / views** | Filtered reads and impact: what a driver change affects (`models.impact`), trace coverage (`models.traceability`), benefit lineage (`benefits.trace`), repository search (`architecture.repository_search`); diagram views `model_views.create` (`archimate_view`, `meta.viewpoint`) rendered by `models.render`; catalogue/matrix deliverables as `architecture_artifact` + entries | `model_views.*`, `view_objects.*`, `view_connections.*`, `models.render`, `architecture.artifacts_entries`, `architecture.repository_search` |
| **Publishing** | `models.validate` → `models.publish` (frozen revision, `content_hash`) → `models.render` → `documents.*` → `architecture.artifacts_create` with `meta.model_id/view_id/graph_hash/render_sha256` → `architecture.artifacts_approve` / `architecture.board_decide`; immutable once approved, superseded by new version | `models.publish`, `documents.*`, `architecture.artifacts_*`, `architecture.board_decide` |
| **Gating** | ADM Preliminary/A/B gates unchanged in name: `architecture.phases_advance` refuses a missing/draft mandatory artefact (`driver_goal_objective`, `stakeholder_map`, `requirements_catalog`, `principles_catalog`, `business_capability_map`) and NEW refuses a model-backed artefact whose bound model is not published or whose hash is stale; Board decides `subject_kind='artifact'` and (PROPOSED) `'model'`; `strategy.claim.approve` / `strategy.brand_identity.approve` unchanged; `campaign.create` refuses an unapproved/unpublished source (see §4); compliance reviews/waivers unchanged | `architecture.phases_advance`, `architecture.board_*`, `approvals.*`, `benefits.measure` |
| **Human / agent workflow** | `programme-architect` owns ADM phase artefacts and Board submissions; `archimate-modeller` draws and publishes the graph and artefacts; `benefits-manager` owns benefit_profile and outcome traces; `programme-manager` reads the benefit rail at tranche review; NEW skill `strategy-architect` owns `strategy_set` links, `course_of_action` elements and campaign provenance. No authoring role may approve its own artefact or claim (P4/D30; `benefits-manager` owns measurement; SRO/BCM/person signs) | `.claude/skills/archimate-modeller`, `programme-architect`, `benefits-manager`, `programme-manager`; new `strategy-architect` |
| **Console surface** | Only via the three surfaces (§0.3, D83): Leptos `apps/web` **Architecture destination** gains a "Motivation & Strategy" tab (model views rendered, element list by kind, trace chips to benefit / campaign / strategy set, gaps/completeness); L2 programme benefit rail shows the linked outcome/driver path and derived campaign/lead counts. §10.5.9 applies: counts derived, empty/linked states explicit ("unlinked", "no model"), never authored percentages. MCP gets the same actions through ActionSpec parity; no new Walk room (D5) | `apps/web`, `architecture` destination (T9 D6), `work`/`measure` read model, Playwright spec in `web.yml` |

---

## 3. Design decision — where the elements live

### 3.1 Options against the constraints

| Criterion | (i) Extend `models.*` + links | (ii) New typed table per kind | (iii) `architecture_artifact` entries as store | (iv) Hybrid (recommended) |
|---|---|---|---|---|
| P1 one record per fact | Good: graph is the one representation; but typed rows already exist for capability/value_stream/principle/requirement/stakeholder and would duplicate unless bound | Poor: duplicates `model_element` graph, relationship semantics and render | Poor: entries are `axis_a/axis_b/value` JSON rows; no typed edges; duplicates free text | Good: graph is the representation; typed rows stay authoritative for their own facts; one link table |
| P3 evidence | trace rows + validation runs + published revision | trace rows need yet another link table | entries are evidence-shaped but unvalidated | same as (i) |
| P8 fail closed | profile validation exists; missing element→record binding currently impossible | new validation per table | nothing refused on legality | profile validation + tenant-resolved links + stale-hash refusals |
| D30 ladder / P4 | generation drafts model; publish/approve gate remains human/Board | same | same | same |
| D33 conveyor owns everything | yes (rows in conveyor) | yes | yes | yes |
| D50/D85 tenant config | profile/rules can be tenant versioned; no policy hard-coded | policy per table would be code | entries free-form | tenant config (adm_profile, decision_policy) for any completeness policy |
| D63 ADM as capability | artefact layer can be derived from the graph | splits model across tables | matches T9 deliverable layer | artefact = deliverable/publication bound to model |
| D80–D83 boundaries | inside conveyor; MCP/HTTP/UI surfaces | same | same | same; no runtime absorption |
| §8.2 business vs AI capability / 0187 | `capability` element must bind to merged `capability` row; avoids third definition | would create a fourth capability notion | JSON only | capability element ↔ `capability` row by link; row remains authoritative |
| §8.6 no full ArchiMate tool | profile-scoped legality only; honest claim | no legality claim at all | none | profile-scoped legality only; no 30×11 matrix claim |
| Strategy rows lack scope | needs join to `strategy_set`/`campaign` | unrelated | unrelated | nullable FKs + trace_link; smallest schema delta |
| Cost | small code change + one migration | large (8+ tables, actions, tests) | small but wrong shape | small: no new tables |

**Rejected:** (ii) duplicates a graph the app already owns and produces a second place where a driver or a goal lives — exactly P1/R3; only the pre-existing operational rows (`capability`, `value_stream`, `governed_asset` principle/requirement, `stakeholder_profile`, `nonfunctional_requirement`) are kept. (iii) cannot express ArchiMate relationship legality or direction and is already the deliverable format; using it as the store recreates the "catalog of strings" the profile layer replaced.

### 3.2 Recommendation — hybrid, centre of gravity (i)

1. **The live Motivation + Strategy + Business architecture graph is a `models.*` model** under `conveyor-archimate-3.2-v1` — the 7 Motivation and 4 Strategy kinds and 11 relationship kinds already exist. No new per-kind tables or per-kind action families (`drivers.*`, `goals.*`, …) are created.
2. **Existing typed rows stay authoritative for their facts and are bound — never copied:**
   - `capability` row (merged 0187, business identity `portfolio_id`/`parent_id`/`domain_id`) ←→ `capability` model element via `trace_link`; capability maps and heat maps read the row.
   - `value_stream` row (SAFe portfolio grouping) ←→ ArchiMate `value_stream` element via `trace_link`; the two concepts are distinct and the link is explicit; stages exist only in the model.
   - `governed_asset` kind `principle` / `requirement` ←→ element by the **existing** `meta.governed_asset_id` (resolved by `models.validate`); no parallel `trace_link` edge for the same pair.
   - `stakeholder_profile`, `nonfunctional_requirement` ←→ element via `trace_link`.
   - `benefit_profile` ←→ model `outcome` element via `trace_link`.
   - `strategy_set` / `campaign` ←→ elements via `trace_link`; scope columns added (below).
3. **`architecture_artifact` remains the ADM deliverable/publication layer** (catalog/matrix/diagram with phase, plateau, type, entries, contract, document). A diagram/catalog artefact backed by the graph names `meta.model_id`, `meta.view_id`, `meta.graph_hash`, `meta.render_sha256`, and create/update validates the hash against the model's published revision; it is a rendered view, not a second store.
4. **One join table: `trace_link`.** Add `model_element` to `END_TYPES` (the read already expects it) plus the operational end types the chain needs; kinds stay the five existing (`traces|realises|derives|satisfies|conflicts`).
5. **Scope anchor:** `model` gains nullable `programme_id` and `portfolio_id` so a Motivation/Strategy model can belong to a programme or portfolio (e.g. merqi / tenant product application) as well as a project; at most one of `project_id`, `programme_id`, `portfolio_id` is set (project resolves upward).

### 3.3 Exact migration and action changes (`PROPOSED`)

| Change | Kind | Detail |
|---|---|---|
| `migrations/0217_strategy_architecture_join.sql` | NEW migration (expand-only; next ledger id after `0216`) | `strategy_set` + nullable `programme_id → programme(id)`, `portfolio_id → portfolio(id)`; `campaign` + nullable `programme_id → programme(id)`, `project_id → project(id)`, `strategy_set_id → strategy_set(id)` + indexes `(tenant_id, programme_id)`, `(tenant_id, strategy_set_id)`; `model` + nullable `programme_id`, `portfolio_id` + `CHECK (num_nonnulls(project_id, programme_id, portfolio_id) <= 1)` + indexes. No new tables; no grants change. Update `crates/store/src/migrate.rs` expected vector + `scripts/check-migration-ledger.py` |
| `crates/store/src/trace_link.rs` `END_TYPES` / `end_table` | existing code | add `model_element`, `benefit_profile`, `programme`, `capability`, `value_stream`, `nonfunctional_requirement`, `strategy_set`, `campaign` (each resolves `tenant_id,id`); update `lineage.rs` end-type map if enumerated; error text |
| `trace_links.create\|list\|view\|delete` | existing actions, extended ends | no name change; both directions validated in-tenant; unknown type refused |
| `models.traceability` | existing action | returns real counts/edges once links can be written (read SQL already present); optionally include neighbour `(type,id)` list |
| `architecture.artifacts_create\|update\|get` | existing actions | validate `meta.model_id`/`view_id`/`graph_hash` against published model revision when present (`422 artifact_model_unpublished`, `artifact_model_stale`, `artifact_view_mismatch`); `get` returns `model_binding` |
| `architecture.phases_advance` | existing action | a mandatory artefact with `meta.model_id` whose model is unpublished or hash-stale refuses the advance naming the artefact (fail closed) |
| `architecture.board_decide` | existing action | add `subject_kind='model'` (PROPOSED) so the Board can record approval of one published revision; existing `'artifact'` remains |
| `strategy.set_create\|set_get` | existing actions | accept/return nullable `programme_id`, `portfolio_id` (tenant-resolved; unknown/foreign id refused) |
| `campaign.create` | existing action | accept optional `programme_id`, `project_id`, `strategy_set_id`, `course_of_action_element_id`; validate strategy set/programme/project in tenant; `course_of_action_element_id` must be kind `course_of_action` in a **published** model of this tenant (`422 course_of_action_not_published`/`wrong_element_kind`); write `trace_link` `campaign -[realises]-> model_element` in the same transaction |
| `campaign.get`, `campaign.list` | NEW actions (`campaign.*`, unversioned `/api/actions/campaign.get/invocations`) | read campaign with its strategy set, programme/project, course_of_action trace and derived lead counts (captured / qualified / handed over) |
| `benefits.trace` | NEW read action (`benefits.*`) | input `benefit_profile_id`: linked `outcome` element(s), their goal/driver/principle path, linked capabilities/value streams, linked campaigns + derived lead counts, linked strategy sets; empty links stated as empty, never guessed |
| `apps/web` Architecture destination; L2 benefit rail | existing surface | "Motivation & Strategy" tab; derived counts only; Playwright spec |
| `.claude/skills/archimate-modeller/SKILL.md`; NEW `.claude/skills/strategy-architect/SKILL.md` | skill files | viewpoint table for motivation/strategy diagram keys; strategy-architect allowlist (authoring + link actions only; never `*.approve`, `board_decide`, `approvals.decide`); update `crates/actions/tests/harness_role_skills.rs`, `skill_allowlists.rs`, `parity_http_mcp.rs` samples |

Action-naming check: all actions are `family.noun_verb` with exactly one dot, invoked at `/api/actions/<name>/invocations` (`crates/api/src/actions.rs:259`), unversioned; the names above follow `architecture.*`, `models.*`, `trace_links.*`, `strategy.*`, `campaign.*`, `benefits.*` exactly.

---

## 4. Unifying change machinery with strategy/marketing machinery

### 4.1 Join design

```mermaid
flowchart LR
  subgraph MOT["Motivation — models.* (ArchiMate profile)"]
    ST[stakeholder] -->|influence| DR[driver]
    DR -->|influence| GO[goal]
    AS[assessment] -->|influence| GO
    PR[principle] -->|influence| GO
    REQ[requirement] -->|realization| PR
    OU[outcome] -.->|realization| GO
  end
  subgraph STR["Strategy — models.* + typed rows"]
    CAPE[capability element] -->|realization| COA[course_of_action]
    CAPE -->|serving| VSE[value_stream element]
    RES[resource] -->|assignment| CAPE
    CAPE <-.trace_link.-> CAPR[(capability row 0187)]
    VSE <-.trace_link.-> VSR[(value_stream row SAFe)]
    PR -.meta.governed_asset_id.-> GA[(governed_asset PF-1)]
    REQ -.meta.governed_asset_id.-> GA
  end
  subgraph CHG["Change machinery"]
    BP[(benefit_profile)] --> PROG[(programme → tranche)]
    PROG --> PRJ[(project: M4, M8, W1…)] --> WBS[wbs_node] --> CARD[card] --> RUN[run] --> EV[evidence]
    ART[architecture_artifact] -.meta.model_id/hash.-> STR
  end
  subgraph GTM["Strategy / marketing machinery"]
    SS[(strategy_set + claims + brand)] -->|trace_link derives| GO
    SS --> CAMP[(campaign)]
    CAMP -->|trace_link realises| COA
    CAMP --> LEAD[(lead → qualification → handover)]
    CAMP --> CONTENT[blog / site / content / media rows]
  end
  OU -.trace_link realises.-> BP
  CAMP -.programme_id.-> PROG
```

*Join-diagram corrections and pinned legality: `CAPE[capability element] -[realization]-> COA[course_of_action]` and `OU[outcome] -[realization]-> GO[goal]` (the pinned directions in `00-decisions/03-data-architecture-evolution.md` §3.1); the profile relationship kind is `serving` (not `serves`); profile `crates/domain/src/profile/archimate.rs` has 11 relationship kinds. No old `PR-##`/`CAP-##`/`COA-N#` ids appear in this diagram.*

| Join | From → to | Mechanism | Today |
|---|---|---|---|
| Motivation → benefit | `model_element(outcome)` → `benefit_profile` | `trace_link` kind `realises` | impossible: `END_TYPES` lacks `model_element` (`trace_link.rs:43-56`) though the read query exists (`store/src/model.rs:1355`) |
| Capability graph ↔ catalogue | `model_element(capability)` → `capability` row | `trace_link` `traces` | absent; `benefit_profile.capabilities` is free JSON (`0044:264-290`) |
| Value stream graph ↔ SAFe stream | `model_element(value_stream)` → `value_stream` row | `trace_link` `traces` | absent; naming collision undocumented in data |
| Principle / requirement ↔ asset | `model_element.meta.governed_asset_id` | existing validated binding | exists; the one exception to trace_link |
| Stakeholder / NFR ↔ rows | `model_element(stakeholder\|requirement)` → `stakeholder_profile` / `nonfunctional_requirement` | `trace_link` | absent |
| Strategy set → motivation/strategy | `strategy_set` → `model_element(goal\|outcome\|course_of_action\|stakeholder)` | `trace_link` `derives`/`traces`; `strategy_set.programme_id`/`portfolio_id` nullable | strategy rows link only to document/approval (`0200`, `0208`) |
| Campaign → strategy | `campaign.strategy_set_id`, `campaign.programme_id\|project_id`; `trace_link` `campaign → model_element(course_of_action)` | `campaign.create` validates and writes atomically | `campaign` has no scope columns (`0208:13-30`) |
| Leads → benefit measurement | `lead.campaign_id` (`0208:46`) → campaign → course_of_action → outcome → benefit; `lead_qualification`/`lead_handover` (`0212`); `benefits.trace` derives counts; `benefits.measure` records the measured value with evidence refs | existing `campaign_id` + new read | no join or read |
| Content / media / site / blog → campaign | `PROPOSED` optional `campaign_id` on `site.plan`/`blog.start`/`produce.brief` inputs, or card→campaign `meta`; **not in the first step** | later migration | rows carry no campaign link |
| Artefact ↔ model | `architecture_artifact.meta` (`model_id`, `view_id`, `graph_hash`, `render_sha256`) | validated against published revision (CU2) | skill writes meta only; no validation |

**What stays in tenant product apps (D81/D82):** product runtimes, site hosting/scaffolding (W1 harness), the agent platform as MCP consumer, `marketing`/`growth`/Twenty CRM runtime and `w2v_orchestrator` project→deliverable→run runtime, video/render production (D84). **What conveyor owns (D33):** the Motivation/Strategy/Business model rows, capability/value_stream catalogue rows, programme/tranche/ benefit rows, strategy sets/claims/brand identity, campaigns/leads/qualification/handover, content authoring + publish ledgers (`site_publish`, `blog.*`), approvals and trace evidence — not the runtime that renders or hosts them.

### 4.2 Merqi path and w2v/media needs

- **M8 (`docs/plans/merqi/M8/strategy-capability.md`)** shipped the strategy + brand set (`strategy_set`, claims with person approval, brand identity) for subjects conveyor (tenant A) and commonpractice. PROPOSED next: anchor the existing M8 set with `trace_link` to the subject's `course_of_action`/`goal` elements and set `strategy_set.programme_id` once the merqi programme row is the anchor; claims stay approved through `strategy.claim.approve`; no new claims store.
- **M4 (`M0/briefs/M4-marketing-capability.md`, V2-ROADMAP Wave D)** "campaigns ride the existing Portfolio & plan destinations": after CU3, M4 projects are the `project_id`; `campaign.create` takes `strategy_set_id` + `course_of_action_element_id` + `programme_id`/`project_id`; `lead.capture` → `lead.qualify` → `lead.handover` stays unchanged but now reaches a benefit profile through its campaign; `benefits.trace` returns qualified/handover counts as derived measures; `benefits.measure` records the measured value with those rows as evidence. Wave D newsletter/nurture and landing pages remain W1/M4 work.
- **W1/BLOG/M5 content**: `site_publish`, `blog.*`, `produce.*`, `media.*` rows stay content facts; their provenance to the campaign is `PROPOSED` (card `meta.campaign_id` / later `campaign_id`), not required for the first step.
- **w2v/media**: second tenant (`w2v`, D60) owns its own model rows under the same profile — media capability/value stream elements (mapped to C-12/C-13 of `capability-model.md`) and its own strategy set if it markets; `produce.*`/`media.*` remain conveyor tools, `w2v_orchestrator`/`w2v_frontend` keep their runtime; D84 leaves video render outside this capability. A `PROPOSED` w2v need is optional campaign/ course-of-action provenance on `produce.brief` and `media.*` job inputs, and a tenant-scoped model for the media value stream.
- `PROPOSED` and **not supported by evidence today**: a conveyor↔Twenty/Twenty CRM sync, a `marketing` repo migration, automatic lead→benefit attribution, or any claim that campaign/lead rows currently participate in benefits (they do not — no columns, no actions).

---

## 5. Candidate delivery units (`PROPOSED`; one issue = one branch = one PR each)

Per repo CLAUDE.md: unversioned actions; DoD is one row per scenario; scenario `Verify:` lines are the commands (run through CI/preflight, not local compile — owner rule 2026-11-20); local pre-PR gate `bash scripts/ci/gate-affected.sh`. Issue bodies follow SPEC_V2 §5.8 (story, Gherkin, INVEST, derived DoD).

### CU1 — Trace bridge: model elements link to operational records

**Story:** As a portfolio architect, I want a model element to carry a validated trace link to the operational record it governs (benefit, capability, value stream, NFR, programme, strategy set, campaign), so that the motivation-to-benefit chain is one queryable graph rather than parallel stores.
**Scope:** `crates/store/src/trace_link.rs` END_TYPES/end_table (+ `lineage.rs` if enumerated); tests only, no migration.

```gherkin
@verify=ARCH-CU1.1
Scenario: An outcome element traces to a benefit profile
  Given a published model with an outcome element and a benefit_profile in the tenant
  When trace_links.create records model_element -> benefit_profile kind realises
  Then the link is stored and models.traceability counts one outgoing edge for the element
@verify=ARCH-CU1.2
Scenario: A missing or foreign end is refused
  Given a benefit_profile id from another tenant
  When trace_links.create names it as the target
  Then the action refuses with not-found and no trace_link row is written
@verify=ARCH-CU1.3
Scenario: An unknown end type is refused
  When trace_links.create names an end type outside the whitelist
  Then it is refused naming the allowed end types
@verify=ARCH-CU1.4
Scenario: A course of action links to a strategy set and a campaign
  Given a published model, a strategy_set and a campaign
  When links are created from both to the course_of_action element
  Then trace_links.list filtered on the element returns both edges
@verify=ARCH-CU1.5
Scenario: Existing governed-asset trace links are unchanged
  Given a governed_asset -> card link created before this change
  When it is read after the change
  Then it is returned unchanged
```

- **INVEST:** Independent (no schema, no dependency); Negotiable (end-type subset); Valuable (chain is the deliverable); Estimable (one module + whitelist + integration tests); Small (one store file + tests); Testable (`@verify` on every scenario).
- **DoD:** ARCH-CU1.1 `cargo test -p conveyor-api --test trace_link_ends cu1_outcome_to_benefit` → 1 passed; CU1.2 `... cu1_foreign_end_refused` → 1 passed; CU1.3 `... cu1_unknown_end_refused` → 1 passed; CU1.4 `... cu1_strategy_and_campaign_edges` → 1 passed; CU1.5 `... cu1_existing_links_unchanged` → 1 passed.
- **Dependencies:** none (first). **Blocks:** CU3, CU4.

### CU2 — Model-backed ADM artefacts and phase-gate staleness check

**Story:** As a programme architect, I want an approved ADM artefact to name the published model revision it renders and a phase advance to refuse a stale or unpublished binding, so an artefact cannot silently drift from the graph it claims.
**Scope:** `crates/actions/src/architecture.rs` (`artifacts_create|update|get`, `phases_advance`; PROPOSED `board_decide.subject_kind='model'`); `crates/actions/src/model/` unchanged; skill viewpoint table extension; no migration.

```gherkin
@verify=ARCH-CU2.1
Scenario: An artefact binds a published model view
  Given a published model with a rendered view and its graph_hash
  When architecture.artifacts_create creates a driver_goal_objective artefact with meta.model_id, view_id and graph_hash
  Then it is accepted and artifacts_get returns the model binding
@verify=ARCH-CU2.2
Scenario: A draft or stale model binding is refused
  Given a draft model, or a model published at a different graph_hash
  When artifacts_create names it
  Then the action refuses 422 artifact_model_unpublished or artifact_model_stale and writes no row
@verify=ARCH-CU2.3
Scenario: A view from another model is refused
  When the named view_id belongs to a different model or another tenant
  Then the action refuses and no artefact is created
@verify=ARCH-CU2.4
Scenario: Phase advance refuses a stale bound artefact
  Given an approved mandatory artefact whose bound model was superseded after approval
  When architecture.phases_advance is called
  Then it is refused naming the artefact and the phase does not advance
@verify=ARCH-CU2.5
Scenario: A legacy entry-only artefact still creates and states its binding
  Given an artefact with no meta.model_id
  When it is created and read
  Then it is accepted and artifacts_get reports model_binding as unbacked, not guessed
```

- **INVEST:** Independent of CU1; Negotiable (board model subject is separate); Valuable (stops drift); Estimable (validation over existing meta + published revision); Small (one action module + tests); Testable.
- **DoD:** CU2.1 `cargo test -p conveyor-api --test architecture_artifacts cu2_artefact_binds_published_model` → 1 passed; CU2.2 `... cu2_stale_or_draft_model_refused` → 1 passed; CU2.3 `... cu2_view_mismatch_refused` → 1 passed; CU2.4 `cargo test -p conveyor-api --test togaf_architecture_phases cu2_stale_artefact_refuses_advance` → 1 passed; CU2.5 `... cu2_unbacked_artefact_allowed_and_stated` → 1 passed.
- **Dependencies:** none (parallel with CU1). **Blocks:** CU5 (read).

### CU3 — Strategy, campaign and programme join (migration 0217 + gated campaign creation)

**Story:** As a GTM lead, I want a campaign to be created only from a tenant strategy set and a published course-of-action element and to carry its programme/project, so marketing realisation is tied to the strategy it executes and rolls up to the programme it serves.
**Scope:** `migrations/0217_strategy_architecture_join.sql` (columns in §3.3; no new tables); `strategy.set_create|set_get`, `campaign.create`, NEW `campaign.get|list`; migration ledger.

```gherkin
@verify=ARCH-CU3.1
Scenario: A strategy set is anchored to a programme and portfolio
  Given a tenant programme and portfolio
  When strategy.set_create supplies programme_id and portfolio_id
  Then strategy.set_get returns both anchors
@verify=ARCH-CU3.2
Scenario: A campaign created from an approved strategy set and published course of action
  Given an approved strategy set, a published model with a course_of_action element, a programme and a project
  When campaign.create names strategy_set_id, course_of_action_element_id, programme_id and project_id
  Then the campaign row carries the columns and a trace_link campaign -> course_of_action exists
@verify=ARCH-CU3.3
Scenario: A foreign or missing strategy set is refused
  When campaign.create names a strategy_set_id that is absent or from another tenant
  Then it refuses not-found and writes no campaign or trace_link
@verify=ARCH-CU3.4
Scenario: A non-course-of-action or unpublished element is refused
  Given an element of kind goal, or an element in a draft model
  When campaign.create names it as course_of_action_element_id
  Then it refuses 422 and writes nothing
@verify=ARCH-CU3.5
Scenario: campaign.get returns the join and derived lead counts
  Given a campaign with two leads, one qualified and one handed over
  When campaign.get is called
  Then it returns the strategy set, programme, project, course of action and counts captured 2, qualified 1, handed over 1
```

- **INVEST:** Independent once CU1 lands; Negotiable (optional columns can be trimmed to programme_id + strategy_set_id); Valuable (the disjointness fix); Estimable (one migration + two action modules); Small (one migration, additive columns); Testable.
- **DoD:** CU3.1 `cargo test -p conveyor-api --test strategy_join cu3_set_anchors` → 1 passed; CU3.2 `cargo test -p conveyor-api --test campaign_join cu3_campaign_from_strategy` → 1 passed; CU3.3 `... cu3_foreign_strategy_set_refused` → 1 passed; CU3.4 `... cu3_bad_course_of_action_refused` → 1 passed; CU3.5 `... cu3_campaign_get_counts` → 1 passed; migration ledger: `python3 scripts/check-migration-ledger.py` → exit 0.
- **Dependencies:** CU1 (trace_link write for `campaign`→`model_element`). **Blocks:** CU4, CU5.

### CU4 — Motivation-to-benefit trace read (`benefits.trace`)

**Story:** As a programme manager, I want one read to return, for a benefit profile, the outcome, goal, driver, principle, capability, value-stream and campaign path that realises it, so a tranche review reads strategy-to-benefit linkage from rows rather than documents.
**Scope:** NEW read action `benefits.trace` in the benefits family; no schema.

```gherkin
@verify=ARCH-CU4.1
Scenario: The full path is returned for a linked benefit
  Given an outcome traced to a benefit_profile, related to a goal influenced by a driver and a principle, and a campaign traced to its course_of_action
  When benefits.trace is called with the benefit_profile_id
  Then it returns the outcome, goal, driver, principle, capability, value stream, campaign and strategy set with their ids and kinds
@verify=ARCH-CU4.2
Scenario: An unlinked benefit is reported empty, not guessed
  Given a benefit_profile with no linked outcome element
  When benefits.trace is called
  Then outcome is null and the response states unlinked without inventing a path
@verify=ARCH-CU4.3
Scenario: Another tenant's benefit is not found
  When benefits.trace is called with a benefit_profile_id from another tenant
  Then it refuses not-found
@verify=ARCH-CU4.4
Scenario: Lead measure counts are derived from campaign rows
  Given a campaign linked to the path with leads captured, qualified and handed over
  When benefits.trace is called
  Then the counts equal the lead rows and no count is stored
```

- **INVEST:** Independent read; Negotiable (output shape); Valuable (review evidence); Estimable (queries over trace_link + existing tables); Small (one action + tests); Testable.
- **DoD:** CU4.1 `cargo test -p conveyor-api --test benefits_trace cu4_full_path` → 1 passed; CU4.2 `... cu4_unlinked_empty` → 1 passed; CU4.3 `... cu4_foreign_benefit_refused` → 1 passed; CU4.4 `... cu4_derived_lead_counts` → 1 passed; `crates/actions/tests/parity_http_mcp.rs` sample added.
- **Dependencies:** CU1, CU3. **Blocks:** CU5.

### CU5 — Console surface: Architecture destination "Motivation & Strategy" tab and benefit rail

**Story:** As an operator, I want the Architecture destination and the programme benefit rail to show the motivation-to-benefit path and campaign/lead counts, so I can see and challenge strategy execution in the product rather than in a document.
**Scope:** `apps/web` (Leptos) Architecture destination (fifth tab) and L2 benefit rail; Playwright spec (`web.yml`); read model fields derived, §10.5.9; no new surface (D83).

```gherkin
@verify=ARCH-CU5.1
Scenario: The Motivation & Strategy tab shows a published model and its traces
  Given a published model, a model-backed artefact and a traced benefit
  When the Architecture destination opens the Motivation & Strategy tab
  Then the rendered view, element list by kind and trace chips render from rows
@verify=ARCH-CU5.2
Scenario: An unlinked benefit states unlinked
  Given a benefit with no outcome trace
  When the L2 benefit rail renders
  Then it shows "unlinked" and no invented driver, goal or percentage
@verify=ARCH-CU5.3
Scenario: Counts are derived and never authored
  Given two leads captured for a linked campaign
  When the benefit rail renders
  Then the count is 2 from rows and no percentage is authored by a client
@verify=ARCH-CU5.4
Scenario: The Playwright spec covers empty, error, happy and one refusal
  When the web gate runs the destination spec
  Then the spec passes in web.yml
```

- **INVEST:** Independent UI after reads exist; Negotiable (tab layout); Valuable (visible capability); Estimable (one destination + one spec); Small (read-only UI); Testable via Playwright.
- **DoD:** CU5.1 `cargo test -p conveyor-web --test architecture_destination cu5_tab_renders` (or the destination spec command named in the PR) → 1 passed; CU5.2 `... cu5_unlinked_stated` → 1 passed; CU5.3 `... cu5_counts_derived` → 1 passed; CU5.4 `web.yml` Playwright spec `apps/web/e2e/motivation-strategy.spec.ts` → passed; `node docs/design/scripts/check-v2.cjs` → exit 0.
- **Dependencies:** CU2, CU4. **Blocks:** CU7.

### CU6 — Strategy-architecture role skill and viewpoint pack

**Story:** As an agent operating the conveyor, I want a skill that binds my allowlist, viewpoints and decision rights for Motivation/Strategy authoring and strategy links, so the capability runs through agents under the same gates instead of ad-hoc prompts.
**Scope:** NEW `.claude/skills/strategy-architect/SKILL.md`; update `.claude/skills/archimate-modeller/SKILL.md` viewpoint table; `harness_role_skills.rs`, `skill_allowlists.rs`; docs/table rows in repo CLAUDE.md? (role table is a rule file — owner applies; unit delivers the skill + test, notes owner edit).

```gherkin
@verify=ARCH-CU6.1
Scenario: The strategy-architect allowlist admits authoring and link actions only
  When the skill allowlist test reads strategy-architect
  Then it lists models.*, model_elements.create, model_relationships.create, architecture.artifacts_*, strategy.*, campaign.create, trace_links.*, benefits.trace and no approve/decide action
@verify=ARCH-CU6.2
Scenario: An approval action in the skill allowlist fails the test
  Given a temporary allowlist containing architecture.board_decide or strategy.claim.approve
  When the allowlist test runs
  Then it fails naming the forbidden action
@verify=ARCH-CU6.3
Scenario: Every viewpoint diagram key resolves to a profile kind set
  When the archimate-modeller viewpoint test reads stakeholder_map, driver_goal_objective, business_capability_map, value_stream_map, benefits_diagram
  Then each edge kind named is in the profile's 11 relationship kinds
```

- **INVEST:** Independent; Negotiable (skill text); Valuable (agent workflow + P4); Estimable (skill files + existing tests); Small (skill + tests); Testable (allowlist assertions).
- **DoD:** CU6.1 `cargo test -p conveyor-actions --test skill_allowlists cu6_strategy_architect_allowlist` → 1 passed; CU6.2 `... cu6_forbidden_approval_rejected` → 1 passed; CU6.3 `cargo test -p conveyor-domain --test profile_viewpoints cu6_viewpoint_kinds` → 1 passed.
- **Dependencies:** CU1, CU3, CU4 (action names in allowlist). **Blocks:** CU7.

### CU7 — Conveyor's own Motivation & Strategy architecture, authored and linked (operational proof)

**Story:** As the owner, I want the conveyor's own drivers, goals, outcomes, capabilities, value streams and courses of action published as a live model with benefit and campaign links, so the application proves the capability on its own estate (tenant nonagentic) before any tenant product application.
**Scope:** live authoring through actions/skills (no code); publishes one Motivation/Strategy model, the model-backed ADM artefacts, traces benefit profiles B1–B12 (`seed/programme-definition.json`) where they exist, and anchors merqi's M8 strategy set + an M4 campaign once CU3 is live; evidence in the programme row. Acceptance is live action invocation (operator path `scripts/programme-record.py` / deployed pod).

```gherkin
@verify=ARCH-CU7.1
Scenario: The conveyor motivation model validates and publishes
  Given the authored model with driver, goal, outcome, principle, capability, value_stream and course_of_action elements
  When models.validate and models.publish run
  Then validate returns no error findings and publish returns a revision content_hash
@verify=ARCH-CU7.2
Scenario: Phase A artefacts are model-backed and approved
  When architecture.artifacts_create creates driver_goal_objective, stakeholder_map and requirements_catalog with the published hash and the Board approves them
  Then architecture.phases_advance passes Phase A
@verify=ARCH-CU7.3
Scenario: Every registered benefit profile that has an outcome is traced
  Given the published outcome elements and the benefit profiles
  When benefits.trace runs for each linked profile
  Then each returns its outcome-goal-driver path and every unlinked profile is listed as unlinked
@verify=ARCH-CU7.4
Scenario: The M8 strategy set links to a course of action and an M4 campaign
  Given the M8 strategy set and an M4 project
  When trace_links.create links the set to the course_of_action element and campaign.create names the set, element and project
  Then campaign.get returns both joins and the counts are derived
```

- **INVEST:** Independent of code once CU1–CU6 land; Negotiable (which capabilities/benefits to trace first); Valuable (dogfooding + vendor evidence); Estimable (named model and artefacts); Small (one tenant's model); Testable (live action responses + `benefits.trace`).
- **DoD:** CU7.1 `conveyor admin action invoke models.validate` then `models.publish` → no error findings, `content_hash` returned; CU7.2 `architecture.phases_advance` → phase A closed; CU7.3 `benefits.trace` per linked profile → path returned, unlinked list matches profiles; CU7.4 `campaign.get` → joins and counts; DoD rows recorded in the issue with the invocation IDs.
- **Dependencies:** CU1–CU6. **Blocks:** none (merqi Wave D follows).

**What NOT to do (all units):** no per-kind typed tables (`driver`, `goal`, `outcome`, `assessment`, `course_of_action`, `resource`); no new free-text model kinds outside `conveyor-archimate-3.2-v1` (a profile change is reviewed data); no full ArchiMate 3.2 conformance / 61-concept / certification claim (§8.6); no second capability table (keep the 0187 merge); no duplicate `trace_link` edge for a principle/requirement that uses `meta.governed_asset_id`; no new interaction surface (D83) or Walk room (D5); no absorption of product-app runtimes (D81/D82) or video render (D84); no LLM approval/selection (D30/P4); no hard-coded completeness thresholds (tenant config, D50/D85); no editing frozen seeds (`seed/programme.json`, output-standard) in these units; no client-authored percentages (§10.5.9).

---

## 6. Risks and open owner decisions

### 6.1 Risks (SPEC_V2 §14 mapping + design-specific)

| Risk | How this design could cause it | Mitigation in design |
|---|---|---|
| R1 over-abstraction | Every capability/outcome modelled; model becomes wallpaper (NILUS: model maximalism) | Lean profile, only artefacts that gate decisions; `models.gaps`/`completeness` show coverage instead of demanding a full map |
| R2 meta-job recursion | Modelling "the model of the model"; conveyor's own meta-jobs authoring architecture endlessly | CU7 is one bounded model for the estate; no self-referential meta-model project; CU6 allowlist bounded |
| R3 reimplementation drift | Rebuilding a typed store or UI over `architecture_artifact_entry` JSON | One graph (`models.*`), one edge table (`trace_link`), one deliverable layer (`architecture_artifact`) |
| R4 LLM decision creep | Agent infers a trace/link or "approves" a model or strategy set | Links only through validated actions; `campaign.create` refuses unpublished/wrong-kind; approvals stay `approvals.*` / Board; skill allowlists forbid approve/decide |
| R5 governance theatre | "Board approved a model" with no consequence | Phase gate and campaign creation refuse stale/unpublished bindings (CU2/CU3); Board decision names a revision hash |
| R6 self-development runaway | Conveyor's own model continuously rewritten | Published revisions immutable; changes are a new version superseded through existing gates |
| R7 cost/latency | Render/LLM authoring of large models; repeated publishes | Small models; `models.render` deterministic; P9 budgets; bounded `models.impact`/`benefits.trace` reads |
| R9 catalogue scale | Hundreds of elements in `models.impact`/UI lists | Keyset reads; `benefits.trace` anchored on one benefit; caps as in `trace_links.view` |
| R10 standards cosplay | Calling profile legality "ArchiMate conformance" or claiming full TOGAF/SAFe | Keep §8.6 wording; profile-scoped claim; relationship validation stays as shipped (same-layer rule only) unless owner decides otherwise |
| R17 authoring injection | Web/strategy documents ingested into strategy_set/claims/model documentation carry instructions | Sources untrusted; claims cite approved documents; drafts behind person approval; provenance recorded |
| R18 tenant-configuration sprawl | Per-tenant trace/completeness policies diverge | Any policy is versioned tenant config with platform default; no policy values in code (P11) |
| R20 meeting theatre | Board records a decision without evidence | `board_decide` requires evidence and a named subject/revision |
| New D1 — spec/schema drift | SPEC_V2 §8.2 and D79 still name `business_capability`; 0187 merged it | Amend §8.2/D79 in the first doc pass; check `framework_targets.rs` SAFE claim (Q1) |
| New D2 — `value_stream` collision | SAFE row and ArchiMate element share a name | Explicit trace link + naming rule in skill; never auto-merge |
| New D3 — trace_link blast radius | Eight new polymorphic ends; each is code; wrong resolution leaks cross-tenant | In-tenant resolution in the same transaction (existing `ensure_end_tx`), unknown type refused, tests per end |
| New D4 — stale hash blocks gates | Existing approved artefacts with hand-written hashes could fail phase advance | Only validate when `meta.model_id` is present; legacy unbacked artefacts stay valid and are reported unbacked (CU2.5) |
| New D5 — duplicate binding | `meta.governed_asset_id` and trace_link both recorded for the same pair | Documented rule + validation finding/gap for duplicate |
| New D6 — "approved strategy set" undefined | `strategy_set` has no set-level approval; claims/brand identity approved individually | Do not invent a set approval in CU3; campaign requires existing tenant set + published course_of_action; approval semantics is Q4 |
| New D7 — existing models and new scope check | `model` gains `programme_id`/`portfolio_id` and at-most-one check | Expand-only nullable columns; existing rows have both null so the check passes |
| New D8 — console growth/§10.5.9 | New tab adds authored figures or a fourth surface | Leptos Architecture destination only; derived counts; explicit empty/unlinked states; Playwright spec |

### 6.2 Open owner decisions (questions — answers not assumed)

1. **Capability spec text vs 0187:** Should SPEC_V2 §8.2/D79 be amended to the merged `capability` aggregate (business identity columns + `capability_agent`), or is a split still intended? Does the SAFE conformance check (`framework_targets.rs`) need re-pointing?
2. **`value_stream` naming:** Keep the SAFe `value_stream` row and the ArchiMate `value_stream` element as two concepts linked by `trace_link`, or rename one (a migration) to remove the collision?
3. **Model scope:** Should a Motivation/Strategy model be anchored to a project, a programme, or a portfolio — or all three as proposed (at most one anchor per model)? For merqi, which anchor?
4. **Approval of a strategy set:** Are per-claim approval (`strategy.claim.approve`) + brand identity approval (`strategy.brand_identity.approve`) sufficient to treat a set as usable, or is a set-level approval gate needed, owned by whom (SRO / BCM / person)?
5. **Strategy-set scope:** Should `strategy_set` carry `programme_id`/`portfolio_id` as proposed? Is a direct `capability_id` ever wanted (this design says no — trace link only)?
6. **System of record for leads/campaigns:** D33 says conveyor owns everything, while the sibling `marketing` repo owns its own Postgres and Twenty as system of record, and `growth` runs over Twenty. Which becomes the SoR for merqi campaigns/leads — conveyor rows or a bounded integration?
7. **Strictness of campaign creation:** Must `campaign.create` refuse a campaign with no linked course_of_action/strategy set (strict), or allow unlinked campaigns and surface them as "unlinked" (compatible with current callers)?
8. **Board on models:** Should `architecture.board_decide` gain `subject_kind='model'` (approving one published revision), or does the Board only decide derived `architecture_artifact` rows?
9. **Relationship legality:** Keep the profile permissive (same-layer structural rule only) or invest in the full ArchiMate 3.2 relationship-validity matrix for the 30 kinds (data change, larger claim)?
10. **Content provenance:** Should `site.plan`, `blog.start`, `produce.brief` accept `campaign_id`, or is card → campaign metadata enough for W1/BLOG/M5 provenance?
11. **Tenant/AI capability distinction:** With the merge in `capability`, confirm how business capability rows and AI-agent capability rows are distinguished (e.g. rows with `portfolio_id`/domain vs `capability_agent`), and whether §8.2's "two capabilities" wording should be rewritten as "one definition, two usages".
12. **Tenant model for product applications:** For commonpractice/merqi and w2v, should each live as its own tenant's model (D60 tenants) or as a portfolio-scoped model in the current tenant?


---

# ===== FILE: 02-inputs/01-argument-spec-invariants.md =====

# Argument: why SPEC_V2 §3 P1–P11 should be the authoritative principle catalogue

> **Advocate input — argument as submitted; the decision is 00-decisions/01 §2 (AP-01…AP-20).**
>
> **Numbering note:** `P#` in this input is NOT the `AP-##` numbering. In the decision (`00-decisions/01-principles-authoritative.md` §2), **AP-01…AP-10 = SPEC_V2 §3 system invariants** (SPEC P2→AP-01, P3→AP-02, P4→AP-03, P5→AP-04, P6→AP-05, P7→AP-06, P8→AP-07, P9→AP-08, P10→AP-09, P11→AP-10; SPEC P1 merges into AP-11 with PF-1 P1) and **AP-11…AP-20 = PF-1 P1…P10**; the §4a crosswalk maps old `P#` to `AP-##`. Do not read an input `P#` as `AP-##`.

Repo evidence read at `origin/main` = `d1e3b86951`; no live DB queried. "Verified" = read from repo at that ref.
"Assumed" is marked. Companion analysis: `01-prior/01-strategy-motivation-report-plan.md`
§3/§7/G-04, `01-prior/02-strategy-motivation-analysis.md` §3.5.

## 1. The two catalogues as they actually stand

| | SPEC §3 "Principles — hard invariants" | PF-1 architecture principles |
|---|---|---|
| Where | `docs/SPEC_V2.md:250-264` (11 rows, each with an Enforcement column) | `docs/architecture/p0/models/preliminary_psa.archimate.json:39-63` (elements `p1`–`p10`, titles only) |
| Texts | P1 One record per fact; P2 Rule → laya → generation → human; P3 no work/transition/completion without card/action/evidence; P4 executor never approves own work (D77 sole-holder exception); P5 measurement before adoption; P6 meta-jobs are ordinary jobs; P7 system builds itself under its own gates; P8 fail closed on missing configuration (`409 *_not_ready blocking[]`); P9 every model call ledgered and budgeted; P10 no speculative aggregates; P11 tenant configuration over code | P1 One model, one store, one action registry; P2 Every mutation is an action; DB is not the API; P3 Tenant isolation is structural, not a filter; P4 Publication is a decision, never a side effect; P5 Every output is versioned, attributable and reversible; P6 Programme truth is computed, never hand-written; P7 Gates refuse; a gate that never refuses is broken; P8 Typed dependencies, explicit gates; P9 Secrets never leave their boundary; P10 The estate is one deployable service per concept, absorbed not duplicated |
| Provenance | SPEC table; in this clone the earliest blame-bearing commit for §3 is `d6ec843c48` (2026-12-03; history boundary). Evolves with SPEC (e.g. D77 added at `SPEC_V2.md:257,632,2453`). No Board approval row found | Drafted as P0 Preliminary PF-1, "proposed for P0 acceptance" (`docs/plans/T9-architecture-capability.md:48`); P0 model committed 2026-12-06 (`2665c7181d`); Board-approved online 2026-12-10/11 (`docs/evidence/t9-live/README.md` ART.14, `pf1-20261210T200252Z.json`); re-issued project-scoped 2026-12-12 to `01a26a20-e88e-71d6-87b4-8aaacace8015` (10 entries, approved; doc `01a2757c-9199-7578-9358-31365340f499`) superseding `01a2618d-…` (`docs/evidence/architecture-links/2026-12-12-reissue.md`, `.measure.json`) |
| Rationale/implications | Not per-principle in §3; Enforcement column instead | Claimed per entry in the live `principles_catalog` (`{uid, statement, rationale, implications}`, SPEC §8.1 `SPEC_V2.md:1273`); full statement/rationale/implications are not committed verbatim — only titles are in the model |
| Where cited (verified) | `programme-architecture.md:42-54` (full table) and body `:126` P3, `:133` P2, `:141` P5, `:143` P6, `:219` P5, `:239` P3, `:282` P1/P10; `future-state.md:179`; `plateau-plan.md:61`; inception designs `C1:112-119`, `T12:77-86`, `T17:117-119`, `W1:131-133` ("Principles applied (SPEC_V2 §3)"); `t0/models/b_hld.archimate.json:18-19` (P1, P11); `crates/actions/src/toolkits/usage.rs:2` (P10); `docs/decisions/0006-tool-absorption-grouping.md:35` (P10); tests cite P4 (`approval_policies.rs:6`) | `programme-architecture.md:38` ("governed by the live principles catalog PF-1"); P0 manifest/derivation/realization artefacts; benefit edges B5→P1, B1→P4/P5/P7, B4→P9, B6→P8, B2→P10 (7 of 10; successor doc `docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-…md`); realization rows to files (`…/01a2024b-6fec-…md`); `scripts/ci/check-p0-notation.py:30,102-116,142`; `scripts/ci/tests/architecture_reissue_evidence.sh`; tests use `PF-1` only as charter fixture text |
| Enforced by | Product mechanisms named in the table and verified: §10.1 ownership matrix (`SPEC_V2.md:1606`), decision ladder §7, domain card/action/evidence, dual control + `self_approval='allowed'` refused (`approval_policies.rs:665`), `eval/benchmark` pins, `job_key`, gates, `409 *_not_ready`, `inference_call` ledger tests, `tools.usage` zero-use report, `*_policy` rows | Only artefact-shape checks: P0 notation check (10 principle elements drawn/realized), reissue receipt (ten entries verbatim), ART.14 page supersession. No test validates PF-1's content or that it conforms to SPEC §3 |
| Conflict | `programme-architecture.md:38-40` says "live principles catalog PF-1 … eleven principles P1–P11 … adopted here unchanged" — false against the committed P0 model, which carries the different P1–P10. The page's own body (above) cites the SPEC meanings | Third drift already present: design-pack fixture `docs/design/v2.js:5984-5990` lists `P-01…P-06` (a mix: One record per fact, Rows and gates, Tenant configuration over code, Reuse before build, executor cannot approve own gate, baseline measured) |

Honest note on PF-1's full texts: the committed model carries titles and says each is "the PF-1 architecture principle (the live principles catalogue, row …, entry Pn)". The `statement/rationale/implications` bodies live in the live artefact/document, which I did not query; my reading of the content is from the P0 model, the t9-live proof (entries list 10), and the prior analysis.

## 2. The case for SPEC §3 P1–P11

1. **Category and altitude.** SPEC §3 is titled "Principles — hard invariants": rules the whole system, every
   job, every tenant and the architecture capability itself must obey. PF-1 is output of the architecture
   capability (T9, P0 Preliminary). An authority must bind the artefact it produces, not be produced by it;
   otherwise the architecture catalogue (Board-approved by the same capability) can silently contradict the
   invariants the product is built and tested against — which is exactly what happened: PF-1 has no rule
   against an LLM selecting/routing/approving (SPEC P2), no separation of duties (P4), no measurement-before-
   adoption (P5), no ledgered model calls (P9), no tenant-config-over-code (P11).
2. **Coverage of what conveyor uniquely is.** SPEC §3 covers the AI decision ladder (P2), dual control (P4),
   empirical adoption (P5), ordinary meta-jobs (P6), self-development under gates (P7), fail-closed config
   (P8), model-call accounting (P9) and multi-tenant configuration (P11). PF-1 omits all eight; it maps
   partially to P1/P3/P10 and adds architecture-estate rules (structural RLS, publish-as-decision,
   version/reversibility, secrets boundary, absorb-don't-duplicate). Dropping SPEC P2/P4/P5/P9/P11 from
   authority would demote explicit, enforced safety and governance invariants to unstated background.
3. **Enforcement is real and named.** Every SPEC row names a built mechanism, and tests exist for the sharp
   ones: `self_approval='allowed'` cannot be stored (`crates/actions/tests/approval_policies.rs:665`, comment
   `:6` "under §5.4/P4"); D77 is written into the SPEC (`SPEC_V2.md:2453`); `tools.usage` cites "§3 P10"
   (`toolkits/usage.rs:2`); `inference_call` rows are asserted in many tests; the ownership matrix is
   `SPEC_V2.md:1606`; fail-closed refusals are `409 *_not_ready` with `blocking[]`. PF-1's "realization" is a
   dated document mirror (`main@f14b7d36`) naming files, plus a P0 view check; no gate asserts a PF-1 entry's
   meaning or conformance.
4. **Citation practice is already SPEC-centred.** Inception architecture designs state "Principles applied
   (SPEC_V2 §3)" and list SPEC P-numbers (C1, T12, T17, W1); `programme-architecture.md`'s body cites P1, P2,
   P3, P5, P6, P10 with SPEC meanings at eight places; T0's HLD model documents capabilities with "carrier
   SPEC_V2 §3 P1/P11"; an ADR cites P10. PF-1 is cited as an artefact object (P0 model, links, receipts),
   not as the vocabulary delivery projects use to justify designs.
5. **Stability.** SPEC §3 is a long-lived, versioned contract referenced by decisions D31/D34/D40/D77 and the
   whole §10.1/§11/§8 surface. PF-1 has been re-versioned three times in under a month (v2→v3→v4), was
   stranded with `project_id: null` until the 2026-12-12 re-issue, and its derivation edges cover only 7 of
   10 principles. Sunk evidence work around the re-issue is real but is process cost, not content authority.
6. **SPEC §8.1 already prescribes the governed form.** `SPEC_V2.md:1273` says the architecture principles are
   `architecture_artifact(type='principles_catalog')` with entries `{uid, statement, rationale, implications}`
   approved by the Board. Authority does not require PF-1's text to survive: it requires the SPEC content to
   be materialised in that row. Keeping SPEC as source and the artefact as approved presentation loses
   nothing in TOGAF terms.

## 3. Steelman of PF-1, then rebuttal/accommodation

**Strongest PF-1 case (conceded):**
- It is the only catalogue actually approved through the governance path: Board decision + `artifacts_approve`
  (ART.14), then project-scoped re-issue under owner direction. SPEC §3 has no approval row.
- It is a real TOGAF Preliminary artefact: ten entries with `statement/rationale/implications`, a derivation
  diagram to benefits B1–B6, a realization diagram to code/gates, and links in the artefact repository that
  compliance and phase gates can traverse. It is queryable by uid; SPEC §3 is Markdown.
- Its content is concrete, architecture-level and partly unique: structural tenant isolation, publication as
  a decision, versioned/attributable/reversible outputs, gates that refuse (and are tested to refuse), typed
  dependencies, secrets boundary, one deployable service per concept. Some of these (RLS) are among the few
  rules genuinely backed by schema-wide migrations.
- `programme-architecture.md` names PF-1 as the governing live catalogue; the T9/Board machinery expects a
  `principles_catalog` row.

**Rebuttal:**
- Board approval of an artefact makes it a valid *architecture instantiation*; it cannot supersede the
  invariants the architecture is assessed against. The approval trace itself records the artefact as
  "proposed for P0 acceptance" and the 2026-12-12 act was a project-scoping repair, not a content decision
  choosing between catalogues.
- The TOGAF strengths are form, not content: they can be had while the authority is SPEC §3 (see §4–§5).
- PF-1 cannot serve as the citation vocabulary for the delivery designs already written: T17 and W1 cite
  P1/P2/P3/P4/P5/P6/P8/P10/P11 in SPEC meanings; PF-1 has no P2 (LLM decision ladder), P4 (separation of
  duties), P5 (measurement), P6, P9, P11 (tenant config). Adopting PF-1 wholesale would orphan those
  citations or silently reinterpret them.
- Where PF-1 and SPEC overlap, they also collide in granularity: PF-1's P1 folds "one model/store" with
  "one action registry" (SPEC P1 + part of P3); PF-1's P2 is SPEC P3's action rule recast as an API rule;
  PF-1's P7 (gates refuse) is adjacent to SPEC P8 (fail-closed config) but a different obligation.
- PF-1's unique content is worth keeping — as architecture principles derived from, or additional to, the
  invariants, not as a rival P-series.

## 4. Operational definition of "authoritative" for conveyor

If SPEC §3 is authoritative, it must mean all of the following, not a slogan:
1. **One ID namespace.** `P1…P11` = SPEC §3 only, everywhere (docs, models, requirements, contracts, tests,
   gates, PR text). PF-1's entries get distinct IDs (`AP1…AP10` or `A1…A10`) or are retired. "P4" unambiguously
   means "executor never approves own work"; no two texts may share an ID.
2. **One source of record and one approved projection.** Normative text lives in `docs/SPEC_V2.md` §3
   (reviewed by spec change). The served/Board-approved form is one `architecture_artifact(type=
   'principles_catalog')` in project PLATFORM/P0 whose entries are the same statements with `uid, statement,
   rationale, implications`, generated/checked from SPEC. Its published `document_id` is the principles page.
   `governed_asset(kind='principle')` / `principles.*` rows (`migrations/0002_domain.sql:256`,
   `crates/actions/src/governance/assets.rs:1001-1125`) must either bind to the same rows (one record per fact,
   SPEC P1!) or be explicitly retired for principle catalogues; they are currently a third, unused store.
3. **Citation rules.** Models: an ArchiMate `principle` element's `key`/`documentation` names `SPEC_V2 §3 P#`
   and the catalogue entry uid; derivation/realization edges point at entries, not prose. Requirements,
   capabilities and contracts cite `P#` plus the entry uid, with `trace_link` edges (`traces|realises|derives|
   satisfies`) to the `architecture_artifact_entry`; a contract's compliance review cites the P#s it conforms
   to or waives. A citation of "P#" must resolve to exactly one row in the catalogue.
4. **Gate validation.** (a) A CI check (extend `scripts/ci/check-p0-notation.py`, which currently hardcodes
   `PRINCIPLE_KEYS = p1..p10` at line 30) asserts the catalogue artefact's 11 entries equal SPEC §3 texts and
   that every model requirement/contract citation resolves. (b) `architecture.phases_advance` requires a live,
   approved `principles_catalog` derived from the SPEC (link `derivation` from catalogue to the SPEC/P0
   requirements), so Preliminary cannot close on a conflicting catalogue. (c) A doc check refuses a file that
   names a P# whose meaning contradicts SPEC §3 (catches `programme-architecture.md:38-40` drift and the
   `v2.js` P-01…P-06 fixture). (d) Compliance reviews record one level per project against these entries.
5. **Where it lives.** Text: `docs/SPEC_V2.md` §3. Governing row: `architecture_artifact` +
   `architecture_artifact_entry` + `document` in the live record (Board-approved). Model: `models.*` under
   `docs/architecture/p0/`. Not in `seed/` (no principle rows are seeded today) and not in a second
   governance table.

## 5. Recommended structure (layering/synthesis, with migration)

Recommendation: **SPEC §3 P1–P11 is the authoritative catalogue; PF-1 is re-issued as a derived architecture-
principles artefact, not a parallel catalogue.**
- Keep `docs/SPEC_V2.md` §3 P1–P11 as the single normative ID set. Add a short rationale/implications clause
  per row or keep the Enforcement column and host rationale in the catalogue entry.
- Author the `principles_catalog` artefact (new version superseding `01a26a20-…`, approved by the Board)
  whose entries are P1–P11 with `{uid, statement, rationale, implications}`. Retain PF-1's genuinely
  architecture-specific content as a second, namespaced set in the same artefact (or a linked
  `principles_catalog` in the same project): `AP1` structural tenant isolation, `AP2` every mutation is an
  action / DB is not the API, `AP3` publication is a decision, `AP4` outputs versioned/attributable/
  reversible, `AP5` gates must be able to refuse (tested), `AP6` typed dependencies and explicit gates,
  `AP7` secrets never leave their boundary, `AP8` absorbed not duplicated — each with a `derivation` link to
  the SPEC P# it serves (or "additional architecture principle").
- Migration: (1) Board action to supersede `01a26a20-e88e-71d6-87b4-8aaacace8015` with the new version (approved rows are
  immutable); (2) relink the derivation/realization artefacts and benefit edges to the new entry uids;
  (3) rewrite P0 `preliminary_psa.archimate.json` `p1…p10` to the P1–P11 (plus AP) keys, update
  `check-p0-notation.py` `PRINCIPLE_KEYS`, and update `programme-architecture.md` §2 to state the true
  relationship (SPEC §3 authoritative; catalogue derived); (4) update `v2.js` fixture P-01…P-06 and any
  doc citing "P#" with PF-1 meanings; (5) run the new catalogue check and re-issue the T9/live receipts.
- If the owner prefers PF-1's text as the catalogue, the minimum honest fix is still one namespace: rename
  PF-1's IDs to `AP#` (or retire it) and point every "P#" citation at SPEC §3; do not leave two P-series.

## 6. Weaknesses of my side / what would change my mind

- SPEC §3 is not (verifiably in the repo) Board-approved, has no per-principle rationale/implications, no
  derivation/realization links, and no single gate checks its text; its enforcement is a table of mechanisms
  plus distributed tests, not per-principle conformance tooling. PF-1 has stronger artefact hygiene and
  governance ceremony today.
- I did not query the live record; I rely on committed receipts and JSON evidence. The live PF-1 entries'
  full statements could contain obligations closer to SPEC P2/P5/P9/P11 than their titles suggest (assumed
  unlikely from the ten titles, but unverified).
- Several PF-1 principles (RLS tenant isolation, secrets boundary, version/reversibility) are implemented
  and arguably more day-to-day operative than some SPEC rows. A synthesis that lifts them into `AP#` is not
  a rejection of their value.
- What would change my mind: (a) a Board/owner decision that the architecture capability's
  `principles_catalog` is by definition the sole principle vocabulary and SPEC §3 is only historical
  preamble; (b) evidence that delivery gates/compliance reviews already test conformance against PF-1
  entries and not SPEC P#s (I found none; tests use PF-1 only as fixture text); (c) discovery in the live
  record that PF-1 entries are explicitly labelled "derived from SPEC §3 P1–P11" and map one-to-one (the
  committed P0 model says the opposite by carrying different P-numbers); (d) a finding that SPEC §3 texts are
  actively contradicted by implemented behaviour while PF-1 matches behaviour. None of these are established
  by the committed evidence at `origin/main`.


---

# ===== FILE: 02-inputs/02-argument-pf1-architecture-principles.md =====

# PF-1 is the authoritative principle catalogue

> **Advocate input — argument as submitted; the decision is 00-decisions/01 §2 (AP-01…AP-20).**
>
> **Numbering note:** `P#` in this input is NOT the `AP-##` numbering. In the decision (`00-decisions/01-principles-authoritative.md` §2), **AP-01…AP-10 = SPEC_V2 §3 system invariants** and **AP-11…AP-20 = PF-1 P1…P10**; the §4a crosswalk maps old `P#` to `AP-##`. In particular this input's proposed v5 `P1…P10` (retained PF-1) map to `AP-11…AP-20`, and its promoted `P11…P20` (SPEC invariants) map to `AP-01…AP-10`. Do not read an input `P#` as `AP-##`.

Verified against repo `origin/main` = `d1e3b869511441b15a6bb189d49c0da1f2ccc898` (no live database queried; all repo references are `git show origin/main:<path>`). Named source files are referenced by package-relative paths.

**Position in one paragraph.** PF-1 is the authoritative **architecture-principles catalogue**: it is the only Board-governed `principles_catalog` artefact, it has the required statement/rationale/implications structure, a derivation to benefits, a realization to code/gates, and CI that asserts it. SPEC_V2 §3 is not a competing architecture-principles catalogue; it is the operating model's **engineering-invariant register** (it says so in its own heading, "hard invariants", and its only columns are rule and enforcement). It must be re-keyed out of the `P#` namespace (e.g. `INV-SPEC-1..11`), crosswalked to PF-1, and the invariants PF-1 does not yet state must be promoted into a Board-approved PF-1 v5. The strongest honest outcome is therefore **an evolved PF-1, not PF-1 unchanged and not SPEC §3 as the catalogue**.

## 1. The two catalogues as they actually stand

### SPEC_V2 §3 — "Principles — hard invariants" (`docs/SPEC_V2.md` L250-264)

| # | Text (verbatim) | Enforcement column |
|---|---|---|
| P1 | **One record per fact.** No concept is stored in two systems; systems join by pinned reference | Ownership matrix (§10.1); a contract test per seam |
| P2 | **Rule → laya → generation → human.** An LLM never selects, routes, classifies or approves | The decision ladder (§7); generation results have no path to a state transition |
| P3 | **No work without a card; no transition without an action; no completion without evidence** | Domain layer; `card_type.definition` acceptance; `run`/`approval` rows |
| P4 | **The executor never approves its own work** | Dual control on gates; `decided_by_kind`; approver ≠ assignee/executor. D77 sole-human exception |
| P5 | **Measurement before adoption.** A change to a procedure, prompt, job or code path needs an instrument | Eval/benchmark version pin; sign-offs; noise band |
| P6 | **The meta-jobs are ordinary jobs.** PM, coach, kata, development and operations use the same catalogue, card, run and approval primitives | No hard-coded role logic; every role is a `job_key` |
| P7 | **The system builds itself under its own gates.** Development projects change conveyor and its dependency repos through the same process | D34 guardrails; merge/deploy gates |
| P8 | **Fail closed on missing configuration.** An unresolved binding, pack, prompt source or tool refuses before the first model call or action | `409 *_not_ready` with `blocking[]` |
| P9 | **Every model call is ledgered and budgeted** | `inference_call`; per-run/per-tenant budgets |
| P10 | **No speculative aggregates.** A table exists because a named procedure uses it and a metric reads it | Design review; `D40`; usage measured after one programme cycle |
| P11 | **Tenant configuration over code.** Every policy, threshold, limit, gate condition and approval kind is a versioned tenant-scoped row with a platform default; code implements mechanisms, never policy values | `*_policy`/`*_config` rows; policy change is a gate; hard-coded value is a review finding |

**Provenance and citation.** SPEC_V2 is adopted (V2 adoption record `docs/SPEC_V2.md` L19, L25), but §3 is a spec table: no `architecture_artifact` row, no Architecture Board approval, no statement/rationale/implications fields, no derivation or realization artefact. It is cited throughout the SPEC body (e.g. P4 L814; P5 L109, L702; P8 L2025; P10 L728, L1104, L1111, L1475, L2258, L2328; P11 L527, L1049; P1 L1981) and by decisions D30 L2405, D31 L2406, D34 L2409, D40 L2415, D50 L2425, D77 L2453, D85 L2462. Delivery inceptions use it: `docs/plans/inception/T6/02-architecture-design.md` L77 "Principles applied (SPEC §3): P1..P11"; `T17/02-architecture-design.md` L112-127 ("P4 no self-approval"); `W1/...` L127; `C1/...` L112; `T12/...` L77. The SUPERSEDED/approved SPEC-V2 Requirements Catalog encodes P1, P3, P4, P8, P9, P10, P11 as typed constraints in `docs/evidence/record-w3/facts/requirements-catalog.facts.json` L1147-1255. `docs/plans/architecture/capability-model.md` L311-320 maps invariants `INV-SVC-1..8` to "P1, §3", "P3", "P8", etc. One code comment cites "SPEC_V2 §11.9, §3 P10": `crates/actions/src/toolkits/usage.rs:2`.

### PF-1 — "Conveyor architecture principles — PF-1"

The live artefact is v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`, **approved**, project-scoped to `01a1d039-0d39-79ce-84b6-1173b94bc67f`, phase `preliminary`, plateau `psa`, type `principles_catalog`, ten entries P1-P10; its published page (the re-authored successor of `01a1e9cf-f6c3-745f-8cfe-69a178d287b5`) is document `01a2757c-9199-7578-9358-31365340f499`, title "Architecture principles", PROVEN (`docs/evidence/claims.json` L1576; body at `docs/evidence/reauthor/2026-12-14/ready-batch-01/publish.json.evidence.md` L6661). The #2340 re-issue receipt and measurement are `docs/evidence/architecture-links/2026-12-12-reissue.md` L1-29 and `2026-12-12-reissue.measure.json`; v3 `01a2618d-3b2b-7f17-a5e9-71499e5278db` is superseded, and the receipt records a fresh verifier TRUE that v4 carries P1-P10 verbatim and derives the Architecture Requirement Catalog (AR1 from P6/P4/P5; AR2 from P2 via P1; AR3 from P1+P2; AR4 from P7/P8). CI asserts the receipt: `scripts/ci/tests/architecture_reissue_evidence.sh`. `docs/evidence/t9-live/README.md` records ART.14 PASS.

Each v4 entry is identical to the v3 entries in `docs/evidence/t9-live/pf1-20261210T200252Z.json` L337-474 (statement, rationale, implications, evidence):

- **P1 — One model, one store, one action registry.** Statement: rows in one Postgres database through one action registry; one concept = one table and one set of actions. Rationale: fragments of one model are the estate's pain; one registry makes permission, audit and replay uniform. Implications: new capability = table + actions, not a new service; no private file/cache as truth. Evidence: `crates/actions/src/lib.rs`; `migrations/*.sql`; `crates/actions/tests/registry.rs`.
- **P2 — Every mutation is an action; the database is not the API.** Statement: a write goes through an action with scope, tenant, precondition and event; no handler, UI or script writes SQL. Rationale: RFC 9457 errors, `If-Match`/`_version`, revision history and audit hang off the action envelope. Implications: new write = action with schema, scope and test; read-only probe = `BEGIN READ ONLY`. Evidence: `crates/actions/src/invoke.rs`; `committed_action_dump_matches_the_registry`.
- **P3 — Tenant isolation is structural, not a filter.** Statement: every tenant-owned table has RLS enabled and forced; every query runs under the tenant scope; cross-tenant id resolves to 404. Rationale: `begin_scoped` is the only path setting the tenant GUC; a filtered query is one forgotten predicate from a leak. Implications: new table ships policy in same migration + foreign-tenant 404 test; session GUC through pooler forbidden. Evidence: `crates/store/src/scope.rs`; `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write`.
- **P4 — Publication is a decision, never a side effect.** Statement: a row is public only when an admin's publish decision makes it public; author writes never publish; author markup is never executable. Rationale: the executor never approves its own work; `documents.publish` is the only action moving the public bit; renderer neutralises raw HTML. Implications: public surfaces filter on the public bit and tenant; preview uses the same renderer. Evidence: `crates/actions/src/documents/revisions.rs`; `crates/render/src/markdown.rs`.
- **P5 — Every output is versioned, attributable and reversible.** Statement: a text output carries author, content hash and revision history; every edit is versioned and restore copies a version forward. Rationale: an output a reviewer cannot trace to author, version and evidence is not auditable. Implications: work-product aggregates reuse the document model or carry same provenance; deletion is a tombstone. Evidence: `migrations/0042_document_workflow.sql`; `crates/store/src/document.rs`.
- **P6 — Programme truth is computed, never hand-written.** Statement: project status, units, dependencies and expected outputs come from measured sources and are regenerated by scripts; a checklist derives from the standard. Rationale: hand-written status rots first. Implications: new programme fact gets a generator and `--check`; a document may explain truth but not be its only home. Evidence: `scripts/build-coverage.py`; `scripts/build-programme-seed.py`; `scripts/check-output-standard.py`.
- **P7 — Gates refuse; a gate that never refuses is broken.** Statement: a quality gate is a refusal with an actionable reason, exercised by a test proving the refusal; a gate that never refused in a full cycle is treated as broken. Rationale: publish and dependency gates exist because a publish without evidence happened. Implications: gate names what is missing and next step; refusal covered at the caller boundary. Evidence: `crates/actions/tests/authoring_standard.rs`; `crates/actions/src/programme.rs` (`409 blocked_by`).
- **P8 — Typed dependencies, explicit gates.** Statement: a dependency between projects is typed and the programme gate enforces the blocking kind; a tranche review is a programme decision on evidence. Rationale: untyped coupling hides the order the programme needs. Implications: inception names dependencies and contract; deviation is a decision record. Evidence: `migrations/0044_plan_spine.sql`; `crates/actions/tests/plan_spine.rs`.
- **P9 — Secrets never leave their boundary.** Statement: a secret is write-only; no action returns its value; no secret, token or private host enters the public repo or published output. Rationale: the repository is public, so a leak is permanent; the secret aggregate stores only sealed form. Implications: credentials referenced, never printed; public output/snapshot scanned before publication. Evidence: `crates/actions/src/documents/secrets.rs`; `scripts/ci/no-private-refs.sh`.
- **P10 — The estate is one deployable service per concept, absorbed not duplicated.** Statement: a service the organisation depends on is this workspace's own code or an absorbed, contract-tested module behind an action; a second deployment of the same concept is retired. Rationale: ADR 0005 fixes the absorption sequence; the public repo cannot carry a hidden dependency on a private host. Implications: new integration adds an action + client here; retired service data is migrated, not forked. Evidence: `docs/decisions/0005-absorption-sequence-and-repo-scope.md`; `crates/actions/src/ops/`.

**PF-1's committed machinery.** P0's ArchiMate model carries `p1`-`p10` as principles (`docs/architecture/p0/models/preliminary_psa.archimate.json` L37-93), with influence edges `d4`-`d13` and realization edges `r1`-`r10`. Bindings: `docs/architecture/p0/artefacts/principle_derivation.json`, `principle_realization.json`. `scripts/ci/check-p0-notation.py` L27 hardcodes `PRINCIPLE_KEYS = [p1..p10]` and L102-116 fails unless every principle is in the derivation view and realized in the realization view. `crates/actions/tests/architecture_phase_review.rs` L17-20 makes `principles_catalog`, `principle_derivation`, `principle_realization` the mandatory Preliminary set. Successor evidence maps PF-1 to benefits B1-B6 (`docs/evidence/reauthor/2026-12-15/authoring/successors/01a2024b-189b-74a4-ab47-d84fcb283a8d.md`: B5→P1, B1→P4/P5/P7, B4→P9, B6→P8, B2→P10) and to code/gates (`...01a2024b-6fec-76e7-9b7d-4c8f89fcead8.md`: one realization row per P1-P10). 18 of the 19 realization evidence paths exist at `origin/main`; `scripts/build-programme-seed.py` does not (a real defect to fix). The P0 model manifest and model description still name the older PF-1 row `01a2024a-b65e-7ac0-85ae-9d5faa632ab0` (`preliminary_psa.archimate.json` L10 and L40-94; `manifest.json` sources), another drift to fix.

**Where authority is currently confused.** `docs/plans/architecture/programme-architecture.md` frontmatter is `status: draft` (L4); §2 L38-54 says "governed by the live principles catalog PF-1" and then lists SPEC §3 P1-P11 "adopted here unchanged". Its own later text cites SPEC meanings: P3 L126, P2 (decision ladder) L133, P5 L141/219, P6 L143, P1/P10 L153/282. Other local P-series add to the collision: `docs/design/architecture/data-architecture.md` §2 L42-64 has data principles P1-P6; `docs/plans/architecture/data-architecture-review.md` §3.1 L146-154 extends them to P7-P13; the architecture record snapshot has 7 principles catalogs (`docs/plans/PROGRAMME-PROGRESS.md` L434). `T6/02-architecture-design.md` L77/L81 says both "Principles applied (SPEC §3): P1..P11" and "reuses PF-1" in the same document; `T17` L117 says "P4 no self-approval" while PF-1 P4 is "Publication is a decision". Prior analysis records the same defect as G-04/D-01 (`01-prior/01-strategy-motivation-report-plan.md` L64, L224-284; `01-prior/02-strategy-motivation-analysis.md` L152-154, L416).

## 2. The case for PF-1

1. **It is the only artefact that is actually an architecture-principles catalogue.** SPEC §8.1 L1273 defines the catalogue row as `architecture_artifact(type='principles_catalog')` with each entry `{uid, statement, rationale, implications}`, approved by the Architecture Board. The P0 plan §3 item 14 (`docs/plans/P0-programme-definition.md` L91-96) repeats that requirement. PF-1 has exactly those fields (plus `evidence`); SPEC §3 has only a rule and an enforcement cell, no rationale or implications.
2. **It has governing provenance, not just publication.** PF-1 v4 is approved, project-scoped, versioned and superseded from v3; the re-issue was an owner-directed record repair (#2340) verified by a fresh verifier and a CI test; its published page is PROVEN; its document says a delivery project applies the principles in its inception and "a deviation is a decision record, not a silent fork" and "binding on T1-T19" (`publish.json.evidence.md` L6661). SPEC §3 has no Board approval row, no approval gate, no versioned supersession chain and no `principles_catalog` row.
3. **It has the full ADM chain: derivation and realization.** PF-1 is the only catalogue with committed `principle_derivation` and `principle_realization` views, a P0 ArchiMate model whose `p1-p10` elements are checked by CI, a derivation document naming benefits, and a realization document naming concrete code/gates. `architecture_phase_review.rs` L17-20 makes those three artefacts mandatory for Preliminary; `check-p0-notation.py` L102-116 refuses a principle that is derived nowhere or unrealized. That is the TOGAF compliance shape: a principle without rationale, implications, derivation or realization is slogan text.
4. **Its principles are architectural constraints on the target, at the right altitude.** One store/action registry, mutation=action, structural tenancy, publication as a gate, versioned/attributable outputs, computed truth, refusing gates, typed dependencies, secret boundary, absorbed-not-duplicated services are exactly the structural choices a solution or delivery architecture must obey. SPEC §3 mixes these with operating-model behaviour (decision ladder, meta-jobs, model-call budgeting, eval adoption, tenant-config rows) whose natural home is the organisation procedures/contracts and requirements catalogue, as the SPEC-V2 Requirements Catalog already does (R1-R7 constraints).
5. **It is testable and enforceable where the record says enforcement matters.** PF-1 entries name tests/files; two of the named registry tests exist (`the_registry_is_exactly_the_declared_set` L1394, `committed_action_dump_matches_the_registry` L2177, `a_foreign_tenant_parent_id_resolves_to_404_never_to_a_write` L1762), `crates/store/src/scope.rs` literally implements the transaction-local tenant GUC and RLS path, and `architecture_artifact` immutability/supersession is tested. The Phase-G compliance review/waiver machinery (`docs/SPEC_V2.md` §8.1; `T9-architecture-capability.md` §4.4 L148-162) attaches to architecture artefacts and contracts, so PF-1 is the thing a gate can check conformity against.
6. **Adopting PF-1 as authority is cheaper than replacing it.** Keeping `P#` on the approved artefact and re-keying SPEC §3 to `INV-SPEC-*` preserves the approvals, the P0 model keys `p1..p10`, the CI check, the published page and the requirement-catalog derivation edge. It also gives one migration path rather than two competing edits.

## 3. Steelman of SPEC §3, and the rebuttal

**Steelman.** (a) SPEC §3 is older as an adopted text (V2 adopted 2026-11-26), broader (11 rules spanning decisions, work, gates, measurement, jobs, self-build, fail-closed, inference budget, aggregates, tenant policy) and is cited by the SPEC body, decisions D30/D31/D34/D40/D50/D77/D85, every delivery inception and the requirements catalogue. By citation mass and day-to-day enforcement it is the de facto code of conduct. (b) PF-1 covers only part of it: P1 overlaps SPEC P1; P2 covers the action half of SPEC P3; P4 only publication (not all approvals/dual control); P5 touches evidence; P7 touches gate refusal; P10 touches one-concept-per-service. SPEC P2/P5/P6/P7/P9/P11 and the card/completion-evidence half of P3 are not PF-1 principles at all. (c) PF-1 reads as platform engineering (Postgres, RLS, renderer, migrations, action registry) rather than enterprise architecture; the "one model one store" principle could be read as a design decision rather than a durable principle. (d) Its evidence is imperfect: one realization path is missing, the P0 model still cites the old PF-1 row, the derivation successor has only seven benefit edges for ten principles (P2/P3/P6 have none), and the P0 binding's scope names B1 only though the later reauthor maps B1-B6. (e) `programme-architecture.md` says PF-1 is SPEC P1-P11 "adopted unchanged", suggesting the two were meant to be the same list. (f) Calling PF-1 sole authority while it omits the operating invariants risks standards cosplay and loses real controls.

**Rebuttal / accommodation.**
- The breadth argument proves SPEC §3 is an **invariant/requirement register**, not that it is the architecture-principles catalogue. Its own heading says "hard invariants"; SPEC §8.1 and the T9 plan reserve "principles catalogue" for a Board-approved `principles_catalog` artefact with statement/rationale/implications. The SPEC-V2 Requirements Catalog already converts the §3 rules into typed constraints (R1-R7); the proper source form is `INV-SPEC-*` rows, not `P#` rows.
- Citation mass is the disease, not the verdict. `T6` cites both "SPEC §3 P1..P11" and "reuses PF-1"; `T17` cites SPEC P4 as "no self-approval" while PF-1 P4 is "publication is a decision". That ambiguity is precisely what an owner decision must end. Citations are updated documents; Board approval and a complete derivation/realization chain are governance.
- `programme-architecture.md` is a **draft** (L4) and is factually contradicted by the committed P0 model (`p1-p10` texts), the v4 receipt and the live artifact id. It is a defect to amend, not evidence of equivalence. Its later citations (P2 as decision ladder, P5 as measurement) show the author was reading SPEC §3, which is the migration work.
- Coverage is a real gap, and the honest answer is **PF-1 v5**: retain P1-P10, promote the uncovered SPEC invariants into new PF-1 principles with proper statement/rationale/implications/evidence, and map the rest. Do not retire SPEC §3 until every invariant has a destination (PF-1 entry or namespaced `INV-SPEC-*` bound in the contract).
- "Platform engineering" is not a defect here: this programme's target architecture *is* a multi-tenant software system; PF-1's P0 model derives it from the programme driver/assessment/goal/outcome and realizes it in the conveyor image, governance record, definition set, unit ledger and architecture assurance. The thin benefit derivation and missing evidence path are defects to repair in the v5 derivation/realization, not reasons to elevate a spec table.
- Prior analysis reached the same practical split: keep SPEC §3 as "invariants" with renamed labels and PF-1 as "architecture principles", amend `programme-architecture.md` §2 (`01-prior/01-strategy-motivation-report-plan.md` L283). This brief takes the next step: because PF-1 is the approved artefact, the invariants that are genuinely architectural should be **folded into PF-1**, not maintained as a parallel catalogue under new names.

## 4. What "authoritative" must mean operationally

1. **One ID namespace.** `P<n>` means only an entry of the single PF-1 `principles_catalog` artefact (currently v4; v5 after the merge). SPEC §3 rows become `INV-SPEC-1..11` (or domain-prefixed like the existing `INV-SVC-1..8` in `capability-model.md` L311-320). Data-architecture principles become `DP-1..DP-13` until folded. No other document may define a `P#` principle or cite a bare `P3`.
2. **One governed row set and one document.** The authoritative object is the `architecture_artifact` row `artifact_kind='principles_catalog'`, phase `preliminary`, plateau `psa`, project-scoped (PLATFORM/ programme), status `approved`, with entries `{axis_a: "P<n>", axis_b: name, value: {statement, rationale, implications, evidence}}`. Its published page is the gated document. Change is only a new version that supersedes the old, with Board approval and the reissue/verification receipt; approved bodies are immutable (`architecture_artifacts` tests; `2026-12-12-reissue.md`).
3. **No second catalogue in `governed_asset`.** `governed_asset(kind='principle')` + `principles.*` exists for the generic requirement/principle/ADR lifecycle (S07; `docs/plans/slices/S07-requirements-search.md` L76-80) and can remain for local/project principles, but it must not hold a second copy of PF-1's text. If conflict listing or revision history is wanted, mirror each PF-1 entry into one `governed_asset` row by generated binding (`meta.pf1_artifact_id` / entry id) with a check that title and statement hash match; never hand-author both. `models.*` `principle` elements remain references (`meta.governed_asset_id`/`meta.pf1_ref`) to PF-1, not new definitions.
4. **Citation syntax for models, requirements, capabilities and contracts.** Every citation is `PF-1 P<n>` (optionally `@version`/artifact id); a model principle element must resolve to the PF-1 entry and its title must match; requirements cite `PF-1 P<n>` and/or `INV-SPEC-n`; capabilities and benefits link via `trace_link`/derivation to the principle element or requirement; architecture contracts and waivers name the principle they deviate from, with owner, reason, cost/risk and reassessment date. In prose, "P1" without `PF-1` is a lint failure.
5. **How a gate validates conformity.** (a) Structure: Preliminary mandatory set `principles_catalog` + `principle_derivation` + `principle_realization` (`architecture_phase_review.rs` L17-20); `check-p0-notation.py` L102-116 requires every P1-P10 in both views; model/profile validation rejects unknown or unrealized IDs. (b) Content: a CI/schema check requires non-empty statement, rationale, implications and evidence for each entry; every evidence path resolves at HEAD (fix `scripts/build-programme-seed.py`); named tests exist. (c) Delivery conformance: `architecture_compliance_review` records one level and findings; deviation only by `architecture_waiver` with owner/date; Phase-G and design-gate refusals are enforced (`T9` §4.4; `SPEC §8.1`). (d) Namespace lint: a new `scripts/ci/check-principle-namespace.py` refuses a new bare `P#` outside PF-1, requires `PF-1 P#`/`INV-*` to resolve, and checks SPEC §3 has no P# labels.
6. **Where it lives.** Source of truth is the live `architecture_artifact` row (v4 `01a26a20...`; its published page `01a2757c...`) and its entries. Committed mirrors: `docs/architecture/p0/models/preliminary_psa.archimate.json` + `docs/architecture/p0/artefacts/principle_{derivation,realization}.json`, with a reconciliation check that the mirror matches the snapshot. `docs/SPEC_V2.md` §3 becomes a pointer ("architecture principles: PF-1 ...; engineering invariants: INV-SPEC-1..11") plus the invariant table, not a second principle table. `docs/plans/architecture/programme-architecture.md` §2 is corrected to PF-1 P1-P10 and cites `INV-*` for SPEC meanings.
7. **Reconciliation order.** (1) Owner/Board confirms PF-1 as the single architecture-principles authority; (2) approve PF-1 v5 merging the promoted invariants and expanding P4; (3) re-key SPEC §3 to `INV-SPEC-1..11` and publish the crosswalk; (4) fix `programme-architecture.md` §2 and all P# citations in inception docs, requirements catalogues and architecture docs; (5) run `check-p0-notation`, namespace lint, reissue receipt check and Phase-G tests; (6) only then retire the old SPEC §3 title "Principles — hard invariants" to "Engineering invariants".

## 5. Recommended structure: an evolved PF-1 (v5), not a new third catalogue

The strongest honest position is a **synthesis with PF-1 as the authority**. Retain the approved P1-P10 content and numbering so existing approvals, P0 model keys and CI checks survive; add the uncovered operating invariants as P11-P20 in a Board-approved v5 that supersedes v4:

| New entry | Source / merge |
|---|---|
| P1-P10 | Retain PF-1 v4 text, rationale, implications and evidence. Expand P4 to all approval/publication decisions (the current P4 statement is publication; its rationale already says "the executor never approves its own work"). P1 absorbs SPEC P1; P2 absorbs the action half of SPEC P3; P7 absorbs the gate-refusal test requirement of SPEC P8; P10 absorbs the one-concept-per-service part of SPEC P1/P10. |
| P11 Decision ladder | SPEC P2 / D30: Rule → laya → generation → human; an LLM never selects, routes, classifies or approves. |
| P12 Card, action and evidence | SPEC P3 remainder: no work without a card; no transition without an action; no completion without evidence. |
| P13 Independent approval | SPEC P4 remainder: executor never approves its own work; dual control; D77 sole-human exception recorded on the decision. |
| P14 Measurement before adoption | SPEC P5 / D85: frozen instrument, version pin, held-out case, noise band, sign-off before a change to procedure/prompt/job/code. |
| P15 Meta-jobs are ordinary jobs | SPEC P6 / D31: PM, coach, kata, development and operations are `job_key`s on the same catalogue/card/run/approval primitives. |
| P16 The system builds itself under its gates | SPEC P7 / D34: development projects change conveyor and dependencies through the same gates; they cannot change their own gates. |
| P17 Fail closed on missing configuration | SPEC P8: unresolved binding/pack/prompt/tool refuses before the first model call or action, naming `blocking[]`. |
| P18 Every model call is ledgered and budgeted | SPEC P9: `inference_call` rows; per-run and per-tenant budgets. |
| P19 No speculative aggregates | SPEC P10 / D40: a table exists because a named procedure uses it and a metric reads it; zero-use is retired. |
| P20 Tenant configuration over code | SPEC P11 / D50: policies, thresholds, limits, gates and approval kinds are versioned tenant rows with platform defaults. |

For each promoted entry require the same four fields and one derivation edge to a benefit (the current derivation has B5→P1, B1→P4/P5/P7, B4→P9, B6→P8, B2→P10; add missing B edges for P2/P3/P6 and for P11-P20) and one realization path to code/gate (fix the `scripts/build-programme-seed.py` evidence path). Keep `INV-SPEC-1..11` as a crosswalk table, not a second principle list. Fold or namespace `DP-1..DP-13` the same way. Do not create a new "synthesized" fourth catalogue: v5 is the same governed artefact with a new version.

## 6. Weaknesses of my side and what would change my mind

- **PF-1 alone does not cover the operating model.** Six-plus SPEC invariants (decision ladder, card/evidence, dual control, measurement, meta-jobs, self-build, fail-closed, inference budget, no speculative aggregates, tenant config) are real controls. Choosing PF-1 without v5 would either lose them or leave them as uncatalogued prose. That is why the recommendation is v5, not v4-as-is.
- **PF-1's governance is recent and partly retrospective.** The P0 document says the catalogue was originally "proposed for P0 acceptance" and typed acceptance was T9 work; the v4 reissue was a 2026-12-12 record repair to fix a null `project_id`; the P0 model still cites old row `01a2024a...`; `scripts/build-programme-seed.py` is missing; the derivation covers only 7 edges for 10 principles. If these cannot be repaired, PF-1 is weaker as an evidentiary authority than its approval suggests.
- **Its content may be too implementation-specific for a durable enterprise catalogue.** Postgres, RLS, the renderer and migration paths can become stale as the architecture changes. If the owner's definition of "architecture principle" is the durable business/operating principle (rules a human organisation would recognise), SPEC §3's concepts are better candidates for the top layer, and PF-1 is the expression layer. That would argue for a v5 in which SPEC concepts lead and implementation detail is evidence/implications, not the principle statement.
- **What would change my mind:** (i) a live/approved artifact showing PF-1 v4 is invalid, superseded without replacement, or not actually Board-approved; (ii) an owner/Board ruling that "architecture principles" must cover the whole operating model with SPEC §3's concepts as the normative text; (iii) inability to repair PF-1's evidence paths/derivation and add the promoted invariants under the architecture gate; or (iv) evidence that the live record's 7 principles catalogs show PF-1 is project-local noise and another programme catalogue is the real governing one. None of those is in the repo evidence at `origin/main`; on the contrary, the reissue receipt, published PROVEN page, P0 model and CI checks make PF-1 the only governed candidate.


---

# ===== FILE: 03-sources/01-deck-togaf-adm-non-agentic.md =====

# TOGAF ADM - Non-Agentic - English - Reviewed

Faithful transcript of `TOGAF ADM - Non-Agentic - English - Reviewed.pptx`.

## Slide 1 — TOGAF ADM

ENTERPRISE ARCHITECTURE

TOGAF ADM

Developing an architecture capability

01

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 2 — TOGAF Preliminary Phase

01

Establish an architecture capability through the ADM

02

Architecture Board

03

Architecture compliance

04

Architecture contracts

05

Architecture governance

06

Architecture maturity analysis and development planning

07

Architecture Skills Framework

Non-Agentic

02

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 3 — Phase A: Architecture Vision

Establishing an architecture capability

01

Project plan and architecture vision

02

Stakeholders, concerns, drivers, assessments and business requirements

03

Enterprise vision and the architecture capability it requires

04

Business goals and drivers: to be defined

05

Project scope: to be defined

06

Enterprise constraints

07

Business and architecture principles

08

Statement of Architecture Work and approval

Non-Agentic

03

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 4 — Phase B: Business Architecture

Establishing an architecture capability

01

Architecture terminology and definitions

02

Architecture process: adapted ADM and RCDA

03

Stakeholder viewpoints and views

04

Architecture framework: adapted TOGAF and RCDA

05

Accountability matrix: RACI based on the architecture process

06

Architecture performance metrics and KPIs

07

Governance framework, including governance and escalation processes

Non-Agentic

04

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 5 — Phases C and D: Architecture tooling

C  Data and application architecture

D  Technology architecture

Define the artifacts, data and applications used by the architecture practice.

Document the technology used to support architecture work.

Align these definitions with ADM and RCDA.

Examples include modeling tools, a shared repository, presentation tools and document editors.

Non-Agentic

05

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 6 — Phase E: Opportunities and Solutions

Organizational change for working with architecture

01

Position architecture within the organization

02

Define architect roles and development paths

03

Establish meeting and decision forums

04

Define review points, recurring practices, supporting artifacts and consequences for non-compliance

Non-Agentic

06

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 7 — Phases F, G and H: Implementation

F  Migration Planning

G  Implementation Governance

H  Architecture Change Management

Plan the organizational transformation.

Execute the transformation.

Establish continuous improvement.

Report progress.

Define the project plan, milestones, stakeholder agreements and requirements.

Monitor whether the architecture practice continues to fit the organization.

Non-Agentic

07

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 8 — TOGAF Preliminary Phase

TOGAF ADM

TOGAF Preliminary Phase

08

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 9 — Architecture capability foundations

01

Architecture Board

02

Architecture compliance

03

Architecture contracts

04

Architecture governance

05

Architecture maturity analysis and development planning

06

Architecture Skills Framework

Non-Agentic

09

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 10 — Architecture Board

TOGAF ADM

Architecture Board

10

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 11 — Architecture Board

Purpose and authority

Membership and charter

Support the architecture roadmap and assess proposed changes against it. Apply architecture principles when the roadmap is incomplete.

Enterprise architects, the CIO and business unit leaders.

Make the gap between the current state and ambitions clear for roadmap decisions. Define commissioning authority and decision limits.

Develop approved changes into solution architectures and submit them to the Design Board before implementation.

To complete: the board’s organizational role and an updated charter.

Typical triggers: a new CIO, cloud strategy, weak business–IT alignment, renewed enterprise architecture or a complex organization-wide solution.

Non-Agentic

11

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 12 — Architecture compliance

TOGAF ADM

Architecture compliance

12

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 13 — Architecture compliance

Reviews assess a project against architectural criteria, intent and business objectives.

| Category | Relationship to the architecture specification |
| --- | --- |
| Irrelevant | No common features. Conformance does not apply. |
| Consistent | Common features follow the specification. Some specified features are missing, and extra features exist. |
| Compliant | Some specified features are missing. Every implemented feature is covered by, and follows, the specification. |
| Conformant | All specified features follow the specification. Extra features exist outside its scope. |
| Fully conformant | An exact match: all specified features are implemented, with no extras. |
| Non-conformant | At least one specified feature is implemented contrary to the specification. |

To define: a formal review process, waiver approval and ongoing waiver management.

**Visual content (image, not text runs).** The table above is a **paraphrase**; the Open Group compliance illustration (retained as an image in the companion deck, D2 Slide 13) is the authoritative wording. In the **Conformant** row the image says extra features "are implemented that are not in accordance with it" (not "outside its scope"). The six category definitions:

- **Irrelevant** — no features in common; the question of conformance does not arise.
- **Consistent** — common features follow the specification; some specified features missing, extra features exist.
- **Compliant** — some specified features missing, but all implemented features are covered by and in accordance with the specification.
- **Conformant** — all specified features implemented in accordance with the specification, but some more features are implemented not in accordance with it.
- **Fully Conformant** — full correspondence: all specified features implemented in accordance, no uncovered features.
- **Non-conformant** — any of the above where some specified features are implemented not in accordance.

Non-Agentic

13

> Notes: Compliance definitions paraphrase the source illustration, © The Open Group. The categories describe different relationships, not a simple maturity ladder.
> Reference: https://www.opengroup.org/architecture/togaf7-doc/arch/p4/comp/comp.htm
> Visual style: https://nonagentic.ai/

## Slide 14 — Architecture contracts

TOGAF ADM

Architecture contracts

14

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 15 — Architecture contracts across the ADM

Example operating model

Phase A

Statement of Architecture Work

Agree the assignment, scope, responsibilities and acceptance criteria.

After Phase F

Delivery contract

Record delivery commitments and the method for assessing compliance.

At completion

Business usage agreement

Record intended use, ownership and the measures of effectiveness.

Phase H

Request for Architecture Work

Initiate further architecture work when the current architecture no longer meets its purpose.

Non-Agentic

15

> Notes: This is the contract sequence in the supplied operating model. Tailor contract timing and ownership to the organization. The Statement of Architecture Work is distinct from the architecture designs produced under that assignment.
> The source ADM figure also lists architecture development activities: select reference models, viewpoints and tools; describe the baseline and target; perform gap analysis; define roadmap components; resolve impacts across the Architecture Landscape; obtain stakeholder review; finalize the architecture; create the Architecture Definition Document. Requirements Management continues across the ADM.
> Visual style: https://nonagentic.ai/

## Slide 16 — Architecture contract responsibilities

| Contract | Review or ownership |
| --- | --- |
| Statement of Architecture Work | Review in the architecture forum |
| Delivery Contract | Solution design and delivery commitments |
| Statement of Intent | Usage agreement with the asset owner |
| Request for Architecture Work | Business request and Lean Canvas, reviewed by the Design Board |

Non-Agentic

16

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 17 — Architecture governance

TOGAF ADM

Architecture governance

17

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 18 — Architecture governance

Architecture governance is one dimension of the maturity model. The project plan describes the current governance arrangements and the changes needed at each maturity stage.

The governance framework supports architecture compliance and provides the foundation for Implementation Governance in ADM Phase G.

Non-Agentic

18

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 19 — Architecture maturity and development planning

TOGAF ADM

Architecture maturity and development planning

19

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 20 — Architecture capability maturity

Illustrative baseline and development stages

| Dimension | Baseline | Stage 1 | Stage 2 |
| --- | --- | --- | --- |
| Architecture process | 2 | 3 | 4 |
| Architecture development | 1 | 2 | 3 |
| Business linkage | 1 | 2 | 3 |
| Senior management involvement | 1 | 2 | 3 |
| Operating unit participation | 1 | 2 | 3 |
| Architecture communication | 1 | 2 | 3 |
| IT security | 1 | 2 | 3 |
| Architecture governance | 1 | 2 | 3 |
| IT investment and acquisition strategy | 1 | 2 | 3 |

0 None    1 Initial    2 Under development    3 Defined    4 Managed    5 Measured

Non-Agentic

20

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 21 — Architecture maturity profile

Illustrative baseline and development stages

[chart: RADAR_MARKERS — Chart]

Scale 0–5: 0 None, 1 Initial, 2 Under development, 3 Defined, 4 Managed, 5 Measured

**Visual content (chart data, not text runs).** The radar chart (`chart1.xml`, scale 0–5) plots three series — **Baseline**, **Stage 1**, **Stage 2** — across nine dimensions. Values: Architecture process 2 / 3 / 4; the other eight dimensions — Architecture development, Business linkage, Senior management involvement, Operating unit participation, Architecture communication, IT security, Architecture governance, IT investment and acquisition strategy — are 1 / 2 / 3. The same dimension names and values appear in the Slide 20 table.

Non-Agentic

21

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 22 — Maturity assessment: baseline

Illustrative assessment

| Dimension | Baseline description |
| --- | --- |
| Architecture process | 2  Basic process documented using internal control standards, with a RACI of roles and responsibilities. |
| Architecture development | 1  Architecture processes, documents and standards established informally and ad hoc. |
| Business linkage | 1  Minimal or implicit connection to business strategy and drivers. |
| Senior management involvement | 1  Limited management awareness of, or involvement in, the architecture process. |
| Operating unit participation | 1  Limited acceptance of the architecture process within technology and change functions. |
| Architecture communication | 1  Documents stored in a shared repository, with little attention to the process or its improvement. |
| IT security | 1  Security involvement depends on individual initiative and ad hoc requests. |
| Architecture governance | 1  No explicit governance of architecture standards. |
| IT investment and acquisition strategy | 1  Limited strategy and portfolio involvement in architecture, with little use of standards. |

Non-Agentic

22

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 23 — Maturity milestones: Stage 1

Illustrative development plan

| Dimension | Stage 1 milestone |
| --- | --- |
| Architecture process | 3  Process implemented, communicated to business and IT, and generally followed. |
| Architecture development | 2  IT vision, principles, business–IT alignment, baseline and target states documented. Standards exist but do not always link to targets. Technical reference model and patterns defined. |
| Business linkage | 2  Explicit connection to business strategy. |
| Senior management involvement | 2  Management understands the architecture work. |
| Operating unit participation | 2  Responsibilities assigned. |
| Architecture communication | 2  Architecture artifacts updated and shared periodically. |
| IT security | 2  Clear security roles and responsibilities. |
| Architecture governance | 2  Governance covers selected standards and patterns. |
| IT investment and acquisition strategy | 2  Limited investment and acquisition strategy, with some adherence to patterns and standards. |

Non-Agentic

23

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 24 — Architecture Skills Framework

TOGAF ADM

Architecture Skills Framework

24

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 25 — Architecture Skills Framework

| Skill category | Examples |
| --- | --- |
| General skills | Leadership, teamwork and interpersonal skills |
| Business skills and methods | Business cases, business processes and strategic planning |
| Architecture skills | Modeling, building blocks, application and role design, systems integration |
| Program and project management | Business change, project methods and tools |
| General IT knowledge | Application brokering, asset management, migration planning and service levels |
| Technical IT skills | Software engineering, security, data exchange and data management |
| Legal environment | Data protection, contracts, procurement and fraud |

Align skills development with the maturity stages to guide training and recruitment.

Non-Agentic

25

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
>
> Source: https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap46.html

## Slide 26 — Skills assessment

Work in progress

Use a detailed skills assessment to support individual development.

Compare current capabilities with the skills needed at each maturity stage.

The skills radar chart and supporting assessment remain to be completed.

Non-Agentic

26

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 27 — Architecture capability project plan / Phase A: Architecture Vision

TOGAF ADM

Architecture capability project plan

Phase A: Architecture Vision

27

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 28 — Architecture capability project plan

01

Architecture vision

02

Stakeholders, concerns, drivers, assessments and business requirements

03

Enterprise vision and the required architecture capability

04

Business goals and drivers for architecture

05

Project scope

06

Enterprise constraints

07

Business and architecture principles

08

Statement of Architecture Work

09

Approval

Non-Agentic

28

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 29 — Architecture vision

Enterprise architecture

Solution architecture

Supports long-term strategic direction by analyzing tactical decisions against current and possible future states.

Clarifies design choices for operational challenges.

Assesses solutions against the enterprise architecture.

Makes trade-offs visible to stakeholders.

Driven by value and opportunity.

Driven by risk and cost.

Non-Agentic

29

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 30 — Stakeholder analysis

Assessment approach

Stakeholder groups

Identify and group stakeholders.

Executive leadership, by role

Map their interest and decision-making power.

Business unit leadership, by role

Portfolio, program and project management

Interview stakeholders about concerns and drivers.

IT management

Assess business requirements for the architecture capability.

Operations, development, technical leads and product owners

Non-Agentic

30

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 31 — Stakeholder map

Illustrative positions by power and interest

Power

Executive leadership

Business unit leaders

Asset owners

IT management

Portfolio management

Project managers

Product owners

IT operations / DevOps

Interest

Non-Agentic

31

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 32 — Architecture responsibilities

Enterprise

Domain

Solution

Identify opportunities and support their value through changes to business and IT.

Guide the medium-term development of a business area, such as sales or operations.

Develop and guide individual solutions.

Use Risk and Cost Driven Architecture (RCDA).

Work within enterprise constraints and stakeholder drivers.

Balance opportunity with implementation risk and cost.

Focus on the most expensive or risky aspects of the solution.

Oversee initiatives with business stakeholders.

Use TOGAF and the ADM.

Non-Agentic

32

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 33 — Architecture ways of working

Enterprise architecture

Domain architecture

Solution architecture

Strategic direction

Tactical direction

Solution decisions

Enterprise vision and architecture definition

Segment vision, roadmaps and coordinated initiatives

Capability design with attention to risk and cost

Architecture layers across all three levels

Business

Data

Applications

Technology

TOGAF provides the architecture framework. RCDA supports decisions about individual solutions.

Non-Agentic

33

> Notes: Adapted from the architecture levels illustration in the source deck, © The Open Group. Enterprise, segment and capability work differ in breadth and level. Business, data, application and technology layers apply across those levels. The supplied operating model combines TOGAF with Risk and Cost Driven Architecture (RCDA).
> Visual style: https://nonagentic.ai/

## Slide 34 — Business and IT domains

Illustrative organization

Sales and customer operations

Operations

Corporate services

Shared IT domains support every business domain

Data

Information systems

Infrastructure

Corporate services include finance, legal, risk management, compliance and general affairs.

Non-Agentic

34

> Notes: Generic domain model adapted from the source. The IT domains cross business boundaries. The layout intentionally does not map a particular business domain to a single IT domain.
> Visual style: https://nonagentic.ai/

## Slide 35 — Architecture methods

Work in progress

Enterprise architecture: TOGAF ADM

Operations domain

Commercial domain

Corporate domain

Solution architecture: RCDA decision cycle

Identify and prioritize
architectural concerns

Research possible
solutions

Decide the best-fitting
solution

Repeat as concerns and evidence change.

User features and architecture improvements enter the product backlog. Decisions develop through the architecture microcycle and delivery sprints.

Architecture in delivery

Non-Agentic

35

> Notes: The source RCDA visuals connect prioritized architectural concerns, research and decisions in an iterative cycle. Architectural decisions feed the product and sprint backlogs alongside user features and architecture runway improvements. The architecture microcycle works with daily and sprint delivery to produce solution increments.
> Visual style: https://nonagentic.ai/

## Slide 36 — Enterprise architecture areas

Each area requires a target architecture and roadmap

01

Integration

02

Data

03

Business

04

Infrastructure

05

Interaction and channels

06

Security

07

Applications and software

Non-Agentic

36

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 37 — Project scope by maturity stage

Stage 1

Stage 2

Enterprise architecture supports strategic decisions.

Enterprise architecture supports strategic decisions.

Solution architecture supports operational decisions.

Domain architecture adds tactical direction.

Solution architecture supports operational decisions.

Non-Agentic

37

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 38 — Enterprise constraints

01

Industry choice, including market size and audit requirements

02

Collaboration and partnership structure

03

Target market

04

Distribution and reseller proposition

05

Product and service categories

Non-Agentic

38

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 39 — Business and architecture principles

Example project status

Status: complete

The detailed principle definitions are not included in this deck.

Non-Agentic

39

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 40 — Statement of Architecture Work

Architecture capability development

Develop the architecture capability to support future enterprise ambitions.

Establish enterprise architecture and strengthen solution architecture.

Record this scope in the Statement of Architecture Work and the initial project architecture.

Non-Agentic

40

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 41 — Phase B: Business Architecture

TOGAF ADM

Phase B: Business Architecture

41

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 42 — Business architecture deliverables

| Deliverable | Status or dependency |
| --- | --- |
| Architecture terminology and definitions | Separate terminology register |
| Architecture process: adapted ADM and RCDA | Process designs |
| Stakeholder viewpoints and views | Following stakeholder interviews |
| Architecture framework: TOGAF and RCDA | Work in progress |
| RACI accountability matrix | Aligned with the process designs |
| Architecture performance metrics and KPIs | Work in progress |
| Governance framework | Governance and escalation processes |

Non-Agentic

42

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 43 — Architecture framework

TOGAF ADM

Architecture framework

43

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 44 — Architecture framework

Standards

Deliverables and relationships

TOGAF and RCDA

01

Architecture principles guide design

02

Enterprise Architecture Definition Document records the architecture

03

Domain architecture roadmaps constrain solution design

04

Solution architectures implement the agreed direction

The framework defines deliverables, their dependencies, and the rules for creating them. Stakeholder viewpoints and views guide its design.

Non-Agentic

44

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
>
> References: https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap20.html
> https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap32.html#tag_32_02_03

## Slide 45 — Enterprise architecture artifacts

An artifact inventory defines what to create, when to use it and how to maintain it.

Catalogs

Matrices

Diagrams

Lists of related items

Relationships between items

Views of structure or behavior

Examples: principles, applications and technology standards

Examples: stakeholder maps and application-to-function mappings

Examples: solution concepts, data models and application interactions

Create templates for each maturity stage, with usage guidance and a common metadata standard.

Non-Agentic

45

> Notes: The supplied artifact overview, © The Open Group, distinguishes catalogs, matrices and diagrams across the ADM and architecture domains. The complete reference illustration remains on slide 58. Template scope should follow the maturity stages.
> Visual style: https://nonagentic.ai/

## Slide 46 — Architecture reuse

Solution architecture

Domain architecture

Enterprise architecture

Solution repository

Domain repository

Enterprise repository

Principles, patterns and guidelines support reuse across architecture levels.

Deliverables use catalogs, matrices and diagrams to describe building blocks. Repositories retain these building blocks and architecture deliverables for future work.

Non-Agentic

46

> Notes: Adapted from the source architecture reuse diagram and The Open Group diagram of architecture deliverables and repository content. Bidirectional links indicate contribution and reuse, not a one-way handoff.
> Visual style: https://nonagentic.ai/

## Slide 47 — Architecture artifact metadata

Common metadata

Artifact-specific metadata

Status, version, author and date

Diagram: repository building block and viewpoint

Reviewer and review date

Catalog: unique identifier, title or item name, and description of use and structure

Related change initiative or project

Purpose, stakeholders and scope

Matrix: number of axes, usually two

Publication document or architecture contract

Non-Agentic

47

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 48 — Architecture KPIs

TOGAF ADM

Architecture KPIs

48

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 49 — Architecture performance measures

Objective

Business and IT configurations that support current and future strategies.

Critical success factors

Example indicators

Planning: schedule architecture work and runway
Governance: apply principles and waiver controls
Management: identify IT opportunities using ROI
Communication and support across ADM and RCDA
Documentation and reuse of patterns and blocks
Stakeholder participation in the process
Process adoption and continuous improvement
Architect skills aligned with business needs

Application compliance with standards
Application total cost of ownership
Application strategic fit
Application value contribution
Degree of standardization
Functional redundancy
Total number of applications

For each KPI: indicator, measurement frequency, measurement method and target.

Non-Agentic

49

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
>
> Source cited in the supplied material: A Review of Critical Success Factors of Enterprise Architecture Implementation (ResearchGate). The source emphasizes planning, governance, management, communication and support as key factors.

## Slide 50 — Architecture governance framework

TOGAF ADM

Architecture governance framework

50

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 51 — Governance, waivers and risk

Governance process

Deviation decisions and review

Apply relevant governance requirements through a Plan–Do–Check–Act cycle.

Reject the proposed change.

Mitigate the deviation.

Define the waiver approval and reassessment processes.

Accept it for a defined period through a waiver.

Asset owners accept the risks of deviations, including outages, maintenance and additional cost.

Maintain a review calendar. The example plan reviews, investigates, reports and publishes risks six times a year.

Non-Agentic

51

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 52 — Strategic workshops

TOGAF ADM

Strategic workshops

52

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 53 — Strategic workshop sequence

Inputs

Workshop 1

Workshop 2

Workshop 3

Ambition

Three horizons

Business Model Canvas

Adaptive architecture

Vision

Business Model Canvas

Target operating model

Value stream map

Public policy

Power grid

Business blueprint

Capability map

Market

The Business Model Canvas spans Workshops 1 and 2.

Non-Agentic

53

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 54 — Three-horizon planning

| Planning horizon | Shared strategy | Department strategy |
| --- | --- | --- |
| Horizon 1<br>Improvements to the current situation |  |  |
| Horizon 2<br>Renewal and new business |  |  |
| Horizon 3<br>Innovation and future developments |  |  |

Non-Agentic

54

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 55 — Business Model Canvas by horizon

Key partners

Key activities

Value propositions

Customer relationships

Customer segments

Key resources

Channels

Cost structure

Revenue streams

Non-Agentic

55

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
>
> Business Model Canvas framework by Alexander Osterwalder / Strategyzer. Source template retained in concept from the supplied presentation. Use one canvas for each planning horizon. The source includes prompts covering partners and suppliers, activities, resources, value, relationships, channels, customer segments, cost structure and revenue streams.

## Slide 56 — Workshop notes

Non-Agentic

56

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 57 — Appendix

TOGAF ADM

Appendix

57

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 58 — TOGAF artifact reference

[image: unnamed]

© The Open Group

**Visual content (image, not text runs).** `ppt/media/image.png` (1024x663) is the Open Group **TOGAF artifact reference** chart: catalogs, matrices, core diagrams and extension diagrams by ADM phase/domain. Summary of the image:

| Phase / domain | Catalogs | Matrices | Diagrams |
| --- | --- | --- | --- |
| Preliminary | Principles Catalog | — | — |
| Architecture Vision | — | Stakeholder Map Matrix | Value Chain Diagram; Solution Concept Diagram |
| Requirements Management | Requirements Catalog | — | — |
| Opportunities and Solutions | — | — | Project Context Diagram; Benefits Diagram |
| Business Architecture | Organization/Actor, Role, Business Service/Function, Location, Process/Event/Control/Product, Value Stream, Business Capabilities, Value Stream Stages, Driver/Goal/Objective, Contract/Measure catalogs | Business Interaction, Actor/Role, Value Stream/Capability, Strategy/Capability, Capability/Organization matrices | Business Footprint, Business Service/Information, Functional Decomposition, Product Lifecycle, Business Model, Business Capability Map, Value Stream Map, Organization maps; Goal/Objective/Service, Business Use-Case, Organization Decomposition, Process Flow, Event diagrams |
| Data Architecture | Data Entity/Data Component catalog | Data Entity/Business Function, Application/Data matrices | Conceptual Data, Logical Data, Data Dissemination diagrams; Data Security, Data Migration, Data Lifecycle diagrams |
| Application Architecture | Application Portfolio, Interface catalogs | Application/Organization, Role/Application, Application/Function, Application Interaction matrices | Application Communication, Application and User Location, Application Use-Case diagrams; Enterprise Manageability, Process/Application Realization, Software Engineering, Application Migration, Software Distribution diagrams |
| Technology Architecture | Technology Standards, Technology Portfolio catalogs | Application/Technology matrix | Environments and Locations, Platform Decomposition diagrams; Processing, Networked Computing/Hardware, Network and Communications diagrams |

Colour legend in the chart: Core Content + Infrastructure Consolidation, Governance, Motivation, Process Modeling, Data Modeling, Services. This is a summary of the image, not a verbatim transcription of every cell.

Non-Agentic

58

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 59 — Architecture capability development

Enterprise architecture identifies opportunities and supports their realization through changes to business and IT. It works within organizational constraints and stakeholder drivers, using TOGAF and the ADM.

Solution architecture develops and guides solutions through RCDA, maintaining attention on the most costly or risky aspects.

Domain architecture guides the medium-term development of a business area, such as sales or operations. Introduce this capability as enterprise architecture maturity increases.

Business, data, application and technology architecture apply across these levels. The initial emphasis is on data and applications, with solution architecture addressing business cases and infrastructure. Over time, enterprise architecture develops broader coverage of all four layers.

Non-Agentic

59

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Coverage

- Slides found on disk (`unzip -l` count of `ppt/slides/slideN.xml`): 59
- Slide headings emitted: 59
- Match: yes
- Presentation slide count: 59 slides in PPTX part order (`ppt/slides/slide1.xml` … `slide59.xml`)
- Partial extraction notes:
  - S21 — radar chart placeholder (`[chart: RADAR_MARKERS — Chart]`): chart data is not in the text runs; values are recorded under Slide 21 (also on the Slide 20 table).
  - S58 — Open Group TOGAF artifact reference chart image: image only, no text runs; summary under Slide 58.


---

# ===== FILE: 03-sources/02-deck-adm-applied-architecture-capability.md =====

## Slide 1 — TOGAF ADM

Non-Agentic

ENTERPRISE ARCHITECTURE

TOGAF ADM

Developing an architecture capability

Non-Agentic

01

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 2 — TOGAF Preliminary Phase

TOGAF Preliminary Phase

01

Establish an architecture capability through the ADM

02

Architecture Board

03

Architecture compliance

04

Architecture contracts

05

Architecture governance

06

Architecture maturity analysis and development planning

07

Architecture Skills Framework

Non-Agentic

02

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 3 — Phase A: Architecture Vision

Phase A: Architecture Vision

Establishing an architecture capability

01

Project plan and architecture vision

02

Stakeholders, concerns, drivers, assessments and business requirements

03

Enterprise vision and the architecture capability it requires

04

Business goals and drivers: to be defined

05

Project scope: to be defined

06

Enterprise constraints

07

Business and architecture principles

08

Statement of Architecture Work and approval

Non-Agentic

03

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 4 — Phase B: Business Architecture

Phase B: Business Architecture

Establishing an architecture capability

01

Architecture terminology and definitions

02

Architecture process: adapted ADM and RCDA

03

Stakeholder viewpoints and views

04

Architecture framework: adapted TOGAF and RCDA

05

Accountability matrix: RACI based on the architecture process

06

Architecture performance metrics and KPIs

07

Governance framework, including governance and escalation processes

Non-Agentic

04

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 5 — Phases C and D: Architecture tooling

Phases C and D: Architecture tooling

C  Data and application architecture

Define the artifacts, data and applications used by the architecture practice.

Align these definitions with ADM and RCDA.

D  Technology architecture

Document the technology used to support architecture work.

Examples include modeling tools, a shared repository, presentation tools and document editors.

Non-Agentic

05

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 6 — Phase E: Opportunities and Solutions

Phase E: Opportunities and Solutions

Organizational change for working with architecture

01

Position architecture within the organization

02

Define architect roles and development paths

03

Establish meeting and decision forums

04

Define review points, recurring practices, supporting artifacts and consequences for non-compliance

Non-Agentic

06

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 7 — Phases F, G and H: Implementation

Phases F, G and H: Implementation

F  Migration Planning

Plan the organizational transformation.

Define the project plan, milestones, stakeholder agreements and requirements.

G  Implementation Governance

Execute the transformation.

Report progress.

H  Architecture Change Management

Establish continuous improvement.

Monitor whether the architecture practice continues to fit the organization.

Non-Agentic

07

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 8 — TOGAF Preliminary Phase

Non-Agentic

TOGAF ADM

TOGAF Preliminary Phase

Non-Agentic

08

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 9 — Architecture capability foundations

Architecture capability foundations

01

Architecture Board

02

Architecture compliance

03

Architecture contracts

04

Architecture governance

05

Architecture maturity analysis and development planning

06

Architecture Skills Framework

Non-Agentic

09

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 10 — Architecture Board

Non-Agentic

TOGAF ADM

Architecture Board

Non-Agentic

10

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 11 — Architecture Board

Architecture Board

Purpose and authority

Support the architecture roadmap and assess proposed changes against it. Apply architecture principles when the roadmap is incomplete.

Develop approved changes into solution architectures and submit them to the Design Board before implementation.

Membership and charter

Enterprise architects, the CIO and business unit leaders.

Make the gap between the current state and ambitions clear for roadmap decisions. Define commissioning authority and decision limits.

To complete: the board’s organizational role and an updated charter.

Typical triggers: a new CIO, cloud strategy, weak business–IT alignment, renewed enterprise architecture or a complex organization-wide solution.

Non-Agentic

11

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 12 — Architecture compliance

Non-Agentic

TOGAF ADM

Architecture compliance

Non-Agentic

12

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 13 — Architecture compliance

Architecture compliance

An architecture compliance review assesses a project against established architectural criteria, intent and business objectives.

A formal review process forms the core of an architecture compliance strategy.

To define: a compliance process that supports waivers and waiver management.

[image: picture]

Compliance categories: The Open Group

**Visual content (image, not text runs).** `media/image.png` (732x768): Open Group compliance categories illustration. The six categories and definitions as worded in the illustration (no text runs in the deck carry them):

- **Irrelevant** — no features in common, question of conformance does not arise
- **Consistent** — common features follow the specification; some specified features missing, extra features exist
- **Compliant** — some specified features missing, but all implemented features are covered by and in accordance with the specification
- **Conformant** — all specified features implemented in accordance with the specification, but some more features are implemented not in accordance with it
- **Fully Conformant** — full correspondence, all specified features implemented in accordance, no uncovered features
- **Non-conformant** — any of the above where some specified features are implemented not in accordance

Non-Agentic

13

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Reference illustration retained from the supplied deck. Copyright notices remain with the illustration.

## Slide 14 — Architecture contracts

Non-Agentic

TOGAF ADM

Architecture contracts

Non-Agentic

14

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 15 — Architecture contracts across the ADM

Architecture contracts across the ADM

The Statement of Architecture Work authorizes the architecture assignment and its initial project architecture.

After Phase F, a delivery contract records the implementing party’s intent and how to measure compliance.

At technical completion, an agreement with business users records intended use and how to assess effectiveness.

If Phase H shows that the architecture no longer serves its purpose, raise a Request for Architecture Work.

[image: picture]

ADM and contract reference from the source material

**Visual content (image, not text runs).** `media/image2.png` (1090x792): TOGAF ADM cycle + ADM Steps panel. ADM cycle: phase circle `Preliminary, A–H, Requirements Management`; flow labels `Request for Architecture Work`, `Statement of Architecture Work`, `Contract`, `Planning / Design / Transition / Execution`, `Architecture Domains: Business / Data / Application / Technology`. ADM Steps 1–9:

1. Select reference models, viewpoints and tools
2. Develop Baseline Architecture Description (high-level model of existing building blocks, re-using definitions from Architecture Repository)
3. Develop Target Architecture Description (create catalog/matrices/diagrams, document building blocks and rationale, identify impacted building blocks from Architecture Repository, define new blocks, select standards from reference models in Architecture Continuum, map to Architecture Landscape, publish reusable standards)
4. Perform Gap Analysis
5. Define Roadmap Components
6. Resolve impacts across the Architecture Landscape
7. Formal stakeholder review
8. Finalize the architecture
9. Create the Architecture Definition Document

Also: `A. Architecture Vision: High level model of candidate building blocks`; `E. Opportunities and Solutions: Associate building block gaps with work packages`. The same nine steps are in D1 Slide 15's speaker note.

Non-Agentic

15

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Reference illustration retained from the supplied deck. Copyright notices remain with the illustration.

## Slide 16 — Architecture contract responsibilities

Architecture contract responsibilities

| Contract | Review or ownership |
| --- | --- |
| Statement of Architecture Work | Review in the architecture forum |
| Delivery Contract | Solution design and delivery commitments |
| Statement of Intent | Usage agreement with the asset owner |
| Request for Architecture Work | Business request and Lean Canvas, reviewed by the Design Board |

Non-Agentic

16

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 17 — Architecture governance

Non-Agentic

TOGAF ADM

Architecture governance

Non-Agentic

17

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 18 — Architecture governance

Architecture governance

Architecture governance is one dimension of the maturity model. The project plan describes the current governance arrangements and the changes needed at each maturity stage.

The governance framework supports architecture compliance and provides the foundation for Implementation Governance in ADM Phase G.

Non-Agentic

18

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 19 — Architecture maturity and development planning

Non-Agentic

TOGAF ADM

Architecture maturity and development planning

Non-Agentic

19

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 20 — Architecture capability maturity

Architecture capability maturity

Illustrative baseline and development stages

| Dimension | Baseline | Stage 1 | Stage 2 |
| --- | --- | --- | --- |
| Architecture process | 2 | 3 | 4 |
| Architecture development | 1 | 2 | 3 |
| Business linkage | 1 | 2 | 3 |
| Senior management involvement | 1 | 2 | 3 |
| Operating unit participation | 1 | 2 | 3 |
| Architecture communication | 1 | 2 | 3 |
| IT security | 1 | 2 | 3 |
| Architecture governance | 1 | 2 | 3 |
| IT investment and acquisition strategy | 1 | 2 | 3 |

0 None    1 Initial    2 Under development    3 Defined    4 Managed    5 Measured

Non-Agentic

20

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 21 — Architecture maturity profile

Architecture maturity profile

Illustrative baseline and development stages

[chart: RADAR_MARKERS (81)]

**Visual content (chart data, not text runs).** Radar chart (`chart1.xml`) with three series — **Baseline**, **Stage 1**, **Stage 2** — across nine dimensions. Values: Architecture process 2 / 3 / 4; the other eight dimensions (Architecture development, Business linkage, Senior management involvement, Operating unit participation, Architecture communication, IT security, Architecture governance, IT investment and acquisition strategy) are 1 / 2 / 3. The scale line (0–5) is on the Slide 20 table.

Non-Agentic

21

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 22 — Maturity assessment: baseline

Maturity assessment: baseline

Illustrative assessment

| Dimension | Baseline description |
| --- | --- |
| Architecture process | 2  Basic process documented using internal control standards, with a RACI of roles and responsibilities. |
| Architecture development | 1  Architecture processes, documents and standards established informally and ad hoc. |
| Business linkage | 1  Minimal or implicit connection to business strategy and drivers. |
| Senior management involvement | 1  Limited management awareness of, or involvement in, the architecture process. |
| Operating unit participation | 1  Limited acceptance of the architecture process within technology and change functions. |
| Architecture communication | 1  Documents stored in a shared repository, with little attention to the process or its improvement. |
| IT security | 1  Security involvement depends on individual initiative and ad hoc requests. |
| Architecture governance | 1  No explicit governance of architecture standards. |
| IT investment and acquisition strategy | 1  Limited strategy and portfolio involvement in architecture, with little use of standards. |

Non-Agentic

22

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 23 — Maturity milestones: Stage 1

Maturity milestones: Stage 1

Illustrative development plan

| Dimension | Stage 1 milestone |
| --- | --- |
| Architecture process | 3  Process implemented, communicated to business and IT, and generally followed. |
| Architecture development | 2  IT vision, principles, business–IT alignment, baseline and target states documented. Standards exist but do not always link to targets. Technical reference model and patterns defined. |
| Business linkage | 2  Explicit connection to business strategy. |
| Senior management involvement | 2  Management understands the architecture work. |
| Operating unit participation | 2  Responsibilities assigned. |
| Architecture communication | 2  Architecture artifacts updated and shared periodically. |
| IT security | 2  Clear security roles and responsibilities. |
| Architecture governance | 2  Governance covers selected standards and patterns. |
| IT investment and acquisition strategy | 2  Limited investment and acquisition strategy, with some adherence to patterns and standards. |

Non-Agentic

23

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 24 — Architecture Skills Framework

Non-Agentic

TOGAF ADM

Architecture Skills Framework

Non-Agentic

24

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 25 — Architecture Skills Framework

Architecture Skills Framework

| Skill category | Examples |
| --- | --- |
| General skills | Leadership, teamwork and interpersonal skills |
| Business skills and methods | Business cases, business processes and strategic planning |
| Architecture skills | Modeling, building blocks, application and role design, systems integration |
| Program and project management | Business change, project methods and tools |
| General IT knowledge | Application brokering, asset management, migration planning and service levels |
| Technical IT skills | Software engineering, security, data exchange and data management |
| Legal environment | Data protection, contracts, procurement and fraud |

Align skills development with the maturity stages to guide training and recruitment.

Non-Agentic

25

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Source: https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap46.html

## Slide 26 — Skills assessment

Skills assessment

Work in progress

Use a detailed skills assessment to support individual development.

Compare current capabilities with the skills needed at each maturity stage.

The skills radar chart and supporting assessment remain to be completed.

Non-Agentic

26

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 27 — Architecture capability project plan

Non-Agentic

TOGAF ADM

Architecture capability project plan

Phase A: Architecture Vision

Non-Agentic

27

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 28 — Architecture capability project plan

Architecture capability project plan

01

Architecture vision

02

Stakeholders, concerns, drivers, assessments and business requirements

03

Enterprise vision and the required architecture capability

04

Business goals and drivers for architecture

05

Project scope

06

Enterprise constraints

07

Business and architecture principles

08

Statement of Architecture Work

09

Approval

Non-Agentic

28

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 29 — Architecture vision

Architecture vision

Enterprise architecture

Supports long-term strategic direction by analyzing tactical decisions against current and possible future states.

Makes trade-offs visible to stakeholders.

Driven by value and opportunity.

Solution architecture

Clarifies design choices for operational challenges.

Assesses solutions against the enterprise architecture.

Driven by risk and cost.

Non-Agentic

29

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 30 — Stakeholder analysis

Stakeholder analysis

Assessment approach

Identify and group stakeholders.

Map their interest and decision-making power.

Interview stakeholders about concerns and drivers.

Assess business requirements for the architecture capability.

Stakeholder groups

Executive leadership, by role

Business unit leadership, by role

Portfolio, program and project management

IT management

Operations, development, technical leads and product owners

Non-Agentic

30

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 31 — Stakeholder map

Stakeholder map

Illustrative positions by power and interest

Power

Interest

Executive leadership

Business unit leaders

Asset owners

Portfolio management

IT management

Project managers

Product owners

IT operations / DevOps

Non-Agentic

31

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 32 — Architecture responsibilities

Architecture responsibilities

Enterprise

Identify opportunities and support their value through changes to business and IT.

Work within enterprise constraints and stakeholder drivers.

Use TOGAF and the ADM.

Domain

Guide the medium-term development of a business area, such as sales or operations.

Balance opportunity with implementation risk and cost.

Oversee initiatives with business stakeholders.

Solution

Develop and guide individual solutions.

Use Risk and Cost Driven Architecture (RCDA).

Focus on the most expensive or risky aspects of the solution.

Non-Agentic

32

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 33 — Architecture ways of working

Architecture ways of working

Enterprise architecture provides strategic direction.

Domain architecture guides a segment of the enterprise.

Solution architecture addresses individual capabilities and solutions.

RCDA supports solution decisions by prioritizing risk and cost.

[image: picture]

Architecture levels: The Open Group

**Visual content (image, not text runs).** `media/image3.png` (768x546): architecture levels. `STRATEGIC ARCHITECTURE` — Enterprise Vision and Architecture Definition · Enterprise-Level Initiatives; `SEGMENT ARCHITECTURE` — Segment Vision & Architecture Definition · Segment-Level Initiatives; `CAPABILITY ARCHITECTURE` — Capability Vision & Architecture Definition · Capability-Level Initiatives. Architecture Domains: Technology, Application, Data, Business. Axes: Breadth and Level. ADM phase circles per level.

Non-Agentic

33

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Reference illustration retained from the supplied deck. Copyright notices remain with the illustration.

## Slide 34 — Business and IT domains

Business and IT domains

Illustrative organization

Enterprise

| Business domains | IT domains |
| --- | --- |
| Corporate services | Data |
| Sales and customer operations | Information systems |
| Operations | Infrastructure |

Corporate services include general affairs, finance, legal, risk management and compliance.

Non-Agentic

34

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 35 — Architecture methods

Architecture methods

Work in progress

Enterprise architecture: TOGAF ADM

Operations domain

Solution architecture: RCDA

Commercial domain

Solution architecture: RCDA

Corporate domain

Solution architecture: RCDA

RCDA decision cycle

Architecture within delivery

[image: picture]

[image: picture]

**Visual content (image, not text runs).** `media/image4.png` (1423x792) — RCDA decision cycle: Architectural decisions; Identify & prioritize architectural concerns; Architectural concerns (backlog); Research possible solutions; Decide best fitting solution. `media/image5.png` (1962x953) — Architecture within delivery: User features; Architectural runway improvements; Product backlog; Sprint backlog; Architectural decisions; Architectural concerns; Architecture microcycle; Daily; Sprint; Solution increment.

Non-Agentic

35

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> The source includes RCDA illustrations of architectural concerns, decisions, the product and sprint backlogs, the architecture microcycle and solution increments. Architecture runway improvements enter the delivery backlog alongside user features. Decisions respond to prioritized concerns throughout delivery.

## Slide 36 — Enterprise architecture areas

Enterprise architecture areas

Each area requires a target architecture and roadmap

01

Integration

02

Data

03

Business

04

Infrastructure

05

Interaction and channels

06

Security

07

Applications and software

Non-Agentic

36

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 37 — Project scope by maturity stage

Project scope by maturity stage

Stage 1

Enterprise architecture supports strategic decisions.

Solution architecture supports operational decisions.

Stage 2

Enterprise architecture supports strategic decisions.

Domain architecture adds tactical direction.

Solution architecture supports operational decisions.

Non-Agentic

37

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 38 — Enterprise constraints

Enterprise constraints

01

Industry choice, including market size and audit requirements

02

Collaboration and partnership structure

03

Target market

04

Distribution and reseller proposition

05

Product and service categories

Non-Agentic

38

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 39 — Business and architecture principles

Business and architecture principles

Completed in the source plan

The project plan marks this activity as complete.

The detailed principles are maintained separately from this presentation.

Non-Agentic

39

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 40 — Statement of Architecture Work

Statement of Architecture Work

Architecture capability development

Develop the architecture capability to support future enterprise ambitions.

Establish enterprise architecture and strengthen solution architecture.

Record this scope in the Statement of Architecture Work and the initial project architecture.

Non-Agentic

40

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 41 — Phase B: Business Architecture

Non-Agentic

TOGAF ADM

Phase B: Business Architecture

Non-Agentic

41

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 42 — Business architecture deliverables

Business architecture deliverables

| Deliverable | Status or dependency |
| --- | --- |
| Architecture terminology and definitions | Separate terminology register |
| Architecture process: adapted ADM and RCDA | Process designs |
| Stakeholder viewpoints and views | Following stakeholder interviews |
| Architecture framework: TOGAF and RCDA | Work in progress |
| RACI accountability matrix | Aligned with the process designs |
| Architecture performance metrics and KPIs | Work in progress |
| Governance framework | Governance and escalation processes |

Non-Agentic

42

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 43 — Architecture framework

Non-Agentic

TOGAF ADM

Architecture framework

Non-Agentic

43

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 44 — Architecture framework

Architecture framework

Standards

TOGAF and RCDA

Deliverables and relationships

01

Architecture principles guide design

02

Enterprise Architecture Definition Document records the architecture

03

Domain architecture roadmaps constrain solution design

04

Solution architectures implement the agreed direction

The framework defines deliverables, their dependencies, and the rules for creating them. Stakeholder viewpoints and views guide its design.

Non-Agentic

44

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> References: https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap20.html
> https://pubs.opengroup.org/architecture/togaf9-doc/arch/chap32.html#tag_32_02_03

## Slide 45 — Enterprise architecture artifacts

Enterprise architecture artifacts

Maintain a central inventory of architecture artifacts.

Define the templates needed for each maturity stage.

Document when and how to use each artifact.

Use the TOGAF catalog of artifacts as a reference.

[image: picture]

Artifact overview: The Open Group

**Visual content (image, not text runs).** `media/image6.png` (1024x663): the Open Group TOGAF artifact overview chart — the same catalog/matrix/diagram taxonomy by phase/domain as D1 Slide 58. Summary of the image: see `01-deck-togaf-adm-non-agentic.md` under Slide 58 ("Visual content"). The transcript's four prose bullets carry none of the artefact names; the chart also has an extension legend.

Non-Agentic

45

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Reference illustration retained from the supplied deck. Copyright notices remain with the illustration.

## Slide 46 — Architecture reuse

Architecture reuse

Solution architecture

Solution repository

Domain architecture

Domain repository

Enterprise architecture

Enterprise repository

Shared principles, patterns and guidelines support reuse across all three levels.

Architecture deliverables contain catalogs, matrices and diagrams that describe building blocks. Repositories preserve reusable building blocks and architecture deliverables.

Non-Agentic

46

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Source reference: The Open Group, architecture deliverables and architecture repository relationship. Catalogs, matrices and diagrams are exchanged between deliverables and reusable repository content.

## Slide 47 — Architecture artifact metadata

Architecture artifact metadata

Common metadata

Status, version, author and date

Reviewer and review date

Related change initiative or project

Purpose, stakeholders and scope

Publication document or architecture contract

Artifact-specific metadata

Diagram: repository building block and viewpoint

Catalog: unique identifier, title or item name, and description of use and structure

Matrix: number of axes, usually two

Non-Agentic

47

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 48 — Architecture KPIs

Non-Agentic

TOGAF ADM

Architecture KPIs

Non-Agentic

48

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 49 — Architecture performance measures

Architecture performance measures

Objective

Business and IT configurations that support current and future strategies.

Critical success factors

Planning: schedule architecture work and runway
Governance: apply principles and waiver controls
Management: identify IT opportunities using ROI
Communication and support across ADM and RCDA
Documentation and reuse of patterns and blocks
Stakeholder participation in the process
Process adoption and continuous improvement
Architect skills aligned with business needs

Example indicators

Application compliance with standards
Application total cost of ownership
Application strategic fit
Application value contribution
Degree of standardization
Functional redundancy
Total number of applications

For each KPI: indicator, measurement frequency, measurement method and target.

Non-Agentic

49

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Source cited in the supplied material: A Review of Critical Success Factors of Enterprise Architecture Implementation (ResearchGate). The source emphasizes planning, governance, management, communication and support as key factors.

## Slide 50 — Architecture governance framework

Non-Agentic

TOGAF ADM

Architecture governance framework

Non-Agentic

50

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 51 — Governance, waivers and risk

Governance, waivers and risk

Governance process

Apply relevant governance requirements through a Plan–Do–Check–Act cycle.

Define the waiver approval and reassessment processes.

Asset owners accept the risks of deviations, including outages, maintenance and additional cost.

Deviation decisions and review

Reject the proposed change.

Mitigate the deviation.

Accept it for a defined period through a waiver.

Maintain a review calendar. The example plan reviews, investigates, reports and publishes risks six times a year.

Non-Agentic

51

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 52 — Strategic workshops

Non-Agentic

TOGAF ADM

Strategic workshops

Non-Agentic

52

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 53 — Strategic workshop sequence

Strategic workshop sequence

Inputs

Ambition

Vision

Public policy

Market

Workshop 1

Three horizons

Business Model Canvas

Power grid

Workshop 2

Business Model Canvas

Target operating model

Business blueprint

Workshop 3

Adaptive architecture

Value stream map

Capability map

The Business Model Canvas spans Workshops 1 and 2.

Non-Agentic

53

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 54 — Three-horizon planning

Three-horizon planning

| Planning horizon | Shared strategy | Department strategy |
| --- | --- | --- |
| Horizon 1<br>Improvements to the current situation |  |  |
| Horizon 2<br>Renewal and new business |  |  |
| Horizon 3<br>Innovation and future developments |  |  |

Non-Agentic

54

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 55 — Business Model Canvas by horizon

Business Model Canvas by horizon

Key partners

Key activities

Key resources

Value propositions

Customer relationships

Channels

Customer segments

Cost structure

Revenue streams

Non-Agentic

55

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.
> 
> Business Model Canvas framework by Alexander Osterwalder / Strategyzer. Source template retained in concept from the supplied presentation. Use one canvas for each planning horizon. The source includes prompts covering partners and suppliers, activities, resources, value, relationships, channels, customer segments, cost structure and revenue streams.

## Slide 56 — Workshop notes

Workshop notes

Non-Agentic

56

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 57 — Appendix

Non-Agentic

TOGAF ADM

Appendix

Non-Agentic

57

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 58 — TOGAF artifact reference

TOGAF artifact reference

[image: picture]

© The Open Group

**Visual content (image, not text runs).** `media/image7.png` (1024x663, byte-identical copy of S45 `media/image6.png`, sha256 `eea2d0…`): the same Open Group TOGAF artifact reference chart as D1 Slide 58. Summary of the image: see `01-deck-togaf-adm-non-agentic.md` under Slide 58 ("Visual content").

Non-Agentic

58

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Slide 59 — Architecture capability development

Architecture capability development

Enterprise architecture identifies opportunities and supports their realization through changes to business and IT. It works within organizational constraints and stakeholder drivers, using TOGAF and the ADM.

Solution architecture develops and guides solutions through RCDA, maintaining attention on the most costly or risky aspects.

Domain architecture guides the medium-term development of a business area, such as sales or operations. Introduce this capability as enterprise architecture maturity increases.

Business, data, application and technology architecture apply across these levels. The initial emphasis is on data and applications, with solution architecture addressing business cases and infrastructure. Over time, enterprise architecture develops broader coverage of all four layers.

Non-Agentic

59

> Notes: Visual style reference: https://nonagentic.ai/
> TOGAF and ADM terminology follows the supplied architecture planning material.

## Coverage

- Slides found on disk (`ppt/slides/slideN.xml`): 59
- Slide headings emitted: 59
- Match: yes (59 = 59)
- Layouts: Blank on all 59 slides; no title placeholders present, so each title is the slide main heading (largest explicit font size; first non-empty text otherwise).
- Speaker notes: 59 of 59 slides have non-empty notes.
- Non-text placeholders: 8 tables rendered as markdown, 1 chart, 7 image(s).
- SmartArt/diagram parts: none; XML-only diagram text fallbacks triggered: 0.
- Partial extraction notes (diagram-only slides — text runs do not carry the diagram content):
  - S13 — image: six Open Group compliance category definitions lost.
  - S15 — image: ADM phase circle, flow labels and ADM Steps 1–9 lost.
  - S21 — chart placeholder: radar chart data lost (values are on the S20 table).
  - S33 — image: Strategic/Segment/Capability architecture levels, axes and domains lost.
  - S35 — two images: RCDA decision cycle nodes and Architecture-within-delivery labels lost.
  - S45 — image: full Open Group artifact reference chart lost.
  - S58 — image: full Open Group artifact reference chart lost (byte-identical to the S45 image).


---

# ===== FILE: 03-sources/03-articles-digest.md =====

# ArchiMate Source Articles Digest

## 1. ArchiMate Strategy Elements (Bizzdesign Horizzon help)
- URL: https://help.bizzdesign.com/articles/#!horizzon-help/archimate-strategy-elements
- Source/author/date if stated: Not stated (Bizzdesign help site, Horizzon help section; no author or date in the delivered content).
- Verdict: UNREADABLE (JS shell only) (re-checked 2026-12-19: still JS shell)
- Definition/claims:
  - Plain WebFetch returned only the Bizzdesign support-site chrome: header logos, search widgets, footer links, and repeated "Loading…" placeholders; no article body, element definitions, or relationships were delivered.
  - One alternative was attempted — a WebSearch for the Horizzon "ArchiMate strategy elements" article content / mirror. It returned unrelated or generic results (ITANA Bizzdesign presentation notes, the ArchiMate specification's strategy-layer definitions, vendor glossaries, etc.); no mirror or cached copy of this Horizzon article body was found.
  - No content from this article is claimed or inferred here.
- Notable quotes: None (no article body retrieved).

## 2. ArchiMate Metamodel Explained: A Practical Guide for Architects
- URL: https://www.nilus.be/blog/archimate_metamodel_explained_a_practical_guide_for_architects/
- Source/author/date if stated: NILUS (NILUS Training & Consulting SPRL, Brussels, Belgium); no individual author named; no publication or update date stated (footer carries a 2026 copyright notice; 19-minute read).
- Verdict: READABLE
- Definition/claims:
  - The metamodel is the rule system beneath ArchiMate: it specifies which kinds of things may be modelled, how they relate, which layer an element belongs to, and what relationship types mean — "the grammar of enterprise architecture diagrams." ArchiMate supplies the language; the metamodel supplies the rules. The FAQ describes it as formal definitions of element types, relationship types, and layer-validity rules, making ArchiMate a formal language/ontology rather than a drawing convention.
  - Core structural pattern repeated in every layer: Structure (something that exists), Behaviour (what something does), Passive structure (something used, moved, or accessed, e.g. data or objects). Business example: Business Role (Fraud Analyst) = structure; Business Process (Investigate suspicious transaction) = behaviour; Business Object (Fraud Case) = passive structure.
  - Layers named: Strategy, Business, Application, Technology, Physical (less common in digital-first organisations but still useful), and Implementation & Migration.
  - Strategy layer elements listed: Capability, Resource, Course of Action, Value Stream, Outcome. Bank example: Capability = Fraud Management; Value Stream = Process Customer Payment; Outcome = Reduced fraud loss on instant payments; Course of Action = Introduce event-driven fraud scoring before settlement.
  - Capabilities are explicitly not departments or budget lines ("Retail Banking IT" is rejected; Identity and Access Management and Real-Time Payment Risk Assessment are offered as valid examples). Capability maps are argued to be frequently overrated and can become "executive wallpaper"; they are useful when tied to investment and prioritisation, not as a generic taxonomy.
  - No separate motivation-layer exposition appears; Goals are mentioned only incidentally (e.g. fraud-reduction example), with strategy expressed through outcomes, capabilities, value streams, resources, and courses of action.
  - Business layer elements: Business Actor, Business Role, Business Collaboration, Business Process, Business Function, Business Service, Business Event, Business Object. Distinctions: Business Process = sequence of activities with flow and an outcome; Business Function = grouping of behaviour by capability or expertise; Business Service = externally visible behaviour offered to consumers. Modelling everything as a process is criticised as flattening the enterprise into workflow — "BPM with a fancier font."
  - Application layer elements: Application Component, Application Collaboration, Application Interface, Application Function, Application Process, Application Service, Data Object. Application services are argued to be underused; jumping from an application component directly to a business process or capability skips the abstraction of what the application actually offers. Kafka should not be drawn merely as an "integration layer"; a richer model uses an Event Streaming Platform component, Event Publication/Subscription services, a Payment Event data object, and application-interface topic/API conventions.
  - Technology layer elements: Node, Device, System Software, Technology Service, Technology Interface, Artifact, Communication Network, Path. Advice: model deployment and runtime structure relevant to architectural reasoning (identity boundaries, network trust zones, managed platform dependencies, runtime locations, resilience topology, data residency), not every subnet, VM, or security group.
  - Implementation & Migration layer elements: Work Package, Deliverable, Plateau, Gap, Implementation Event. Example: current plateau (batch fraud monitoring), target plateau (real-time fraud controls), gap (no event-driven scoring before payment settlement), work packages (deploy Kafka-based payment event stream; integrate IAM with partner authentication), deliverable (fraud decision API and event schema catalog). This layer is described as neglected because architects stop at target-state diagrams; without it, target architectures become fantasy.
  - Relationship types listed (nine): Serving, Realization, Assignment, Access, Triggering, Flow, Composition, Aggregation, Association. Definitions/examples supplied: Serving (one element provides functionality to another; Fraud Scoring Application Service serves Payment Authorization Process); Realization (one element implements or fulfils another; OAuth API realizes Token Issuance Service); Assignment (responsibility/allocation; Fraud Analyst role assigned to Investigate Fraud Case process); Access (reads/writes/uses passive structure; Case Management Application accesses Fraud Case data object); Triggering (temporal/causal sequence; Suspicious Login Detected triggers Step-Up Authentication); Flow (transfer between behaviour or structure elements; Payment Event flows from Core Banking to Fraud Engine through the event stream); Composition (strong whole-part; Fraud Operations composed of Review Alert, Investigate Case, Escalate Decision); Aggregation (listed only; no definition or example provided); Association (default, least precise relationship — "the most abused line in enterprise architecture" and the "I got tired" relationship; practical rule — the author's opinion, not an ArchiMate specification rule: a model with more than 20% association lines is probably under-modelled or under-thought).
  - No formal relationship-validity matrix is supplied; treatment is practical and definitional.
  - Extended retail-bank modernisation example traces three goals (reduce fraud in instant payments, improve customer login with modern IAM, move key digital workloads to cloud without governance chaos) through strategy view (Payments Processing, Fraud Management, Identity and Access Management capabilities; outcomes; course of action; value stream Fulfill Customer Payment), business view, application view, technology view, and implementation & migration view. Application relationships described include Mobile Banking App uses Authentication Token Service; IAM Platform realizes Authentication Token Service; Core Banking Platform publishes Payment Event; Kafka Event Streaming Platform serves Payment Event Publication Service; Fraud Decision Engine consumes Payment Event and realizes Risk Scoring Service; Risk Scoring Service serves Assess Payment Risk business process; Case Management System accesses Fraud Alert data object.
  - Metamodel prevents category errors: a SaaS IAM service should not be drawn as an internal custom application without reason; managed Kafka should be modelled as a managed platform; trust boundaries are represented through technology structure and interfaces, not notes.
  - Five benefits named: better stakeholder conversations; separating concerns without isolating them; impact analysis; reducing accidental complexity; governance without bureaucracy (shared language for design reviews, investment cases, roadmap alignment, but can become gatekeeping if used badly).
  - Common mistakes identified: modelling everything at the same abstraction level; treating capabilities as processes; skipping services; overusing generic associations; producing target-state fantasies without migration models; over-modelling infrastructure; confusing ownership with architecture (mirroring team boundaries rather than enterprise logic).
  - Contrarian position: rejects model maximalism; sufficient precision for a decision may be one capability map, two or three focused viewpoints, a transition architecture, and a dependency matrix for a critical initiative. Recommended sequence: start with business outcomes and capabilities; model two or three value-heavy or risk-heavy processes/services; map enabling application services; model only technology elements affecting risk, resilience, security, or cost; create a migration view early; tailor viewpoints to stakeholders.
  - Dependency-flow summary: top-down traceability (strategy drives business drives applications and technology); cross-layer dependency (business processes consume application services; applications rely on technology services and nodes); change planning (implementation elements realize or modify target architecture elements across layers).
  - Governance FAQ: consistent cross-team modelling, automated validation, impact analysis, traceability, and a "queryable knowledge base" instead of separate diagrams. Notation = drawing with symbols; ontology = formal assertions about what exists and how it relates, enabling reasoning, querying, and consistency checking.
- Notable quotes:
  - "the grammar of enterprise architecture diagrams"
  - Association is "the most abused line in enterprise architecture" and the "I got tired" relationship.
  - "Are we willing to model with enough honesty and precision that the diagrams can challenge our assumptions?"

## 3. Business Architecture With ArchiMate®
- URL: https://bizzdesign.com/blog/business-architecture-with-archimate
- Source/author/date if stated: Marc Lankhorst, Managing Consultant & Chief Technology Evangelist at Bizzdesign; published September 28, 2025; 5-minute read; Enterprise Architecture category.
- Verdict: READABLE
- Definition/claims:
  - Business architecture is becoming essential for organizations facing market volatility, regulatory pressure, and digital disruption. ArchiMate provides a common modelling framework linking strategy, business models, capabilities, value streams, outcomes, and the supporting IT landscape.
  - Organizations must adapt while managing many internal and external stakeholders and influences (customers, partners, regulators, competitors, political uncertainty; Brexit and the US–China trade relationship cited). Without an architectural approach, changes and effects become overwhelming and direction is lost.
  - Business architecture designs how an enterprise's business models translate into operating models. A business model explains how value is created for customers and the business sustained; an operating model describes concrete ways of delivering that value and running the business.
  - Business architecture provides insight into capabilities, resources, and value streams within the ecosystem; supports designing the organization and required processes; identifies innovation opportunities; traces the impact of internal and external policies and regulations.
  - Starting point is strategic direction expressed in envisaged business models (e.g. Business Model Canvas) together with assessments such as Balanced Scorecards, SWOT analyses, and scenario analyses.
  - Concretizing techniques include capability-based planning and analysis, organization mapping, information mapping, and business outcome journey maps; these also feed back on feasibility of alternative business models.
  - ArchiMate underpins these techniques; Bizzdesign uses it as the underlying metamodel for all business architecture and strategy views in Enterprise Studio and Horizzon.
  - Communication must adapt to the audience; business stakeholders are often less fluent in technical diagrams. Standard ArchiMate notation was designed for precise communication among architects and may not be ideal for business audiences. The ArchiMate specification emphasises stakeholder-oriented views and viewpoints (mechanism in Chapter 14): views contain selected parts of the overall architecture model depicted in stakeholder-oriented ways to address particular concerns; viewpoints are templates for views. Bizzdesign's platform includes preconfigured viewpoints.
  - Worked examples from one insurance-company model:
    - Stakeholder Power Grid: classical grid of stakeholders connected to a cost-reduction goal; not standard ArchiMate notation, but smiley/frowny faces are ArchiMate Stakeholder elements and connecting arrows are Influence relationships.
    - Ecosystem map: insurance ecosystem shown unconventionally but built on ArchiMate concepts, with Flow relationships among parties and what flows between them.
    - Business Model Canvas: built on ArchiMate, each Canvas element labelled with the ArchiMate element type used; other mappings between ArchiMate concepts and Canvas elements are possible.
    - Capability map: the insurance company's capabilities, with capability icon switched off for simplicity; closest to a standard ArchiMate diagram.
    - Business Outcome Journey map: at the top is the Value Stream concept (article says due in the next ArchiMate version later that year); each value-stream stage shows goals and outcomes, value to be delivered, supporting capabilities, and each capability's added value expressed as a metric.
  - Operational solution architectures (business processes, IT systems, infrastructure, etc.) are not shown but belong to the same model.
  - For business architecture to succeed, it must connect upward to business strategy and downward to operational architecture and design. ArchiMate models provide the traceability backbone bridging free-format strategy models and detailed solution architecture, supporting traceability from stakeholders and drivers, through strategic change goals and desired outcomes, to capability development, supporting architecture, and change initiatives.
  - FAQ claims: business architecture defines how an organization creates and delivers value by connecting strategy to execution, focusing on capabilities, value streams, processes, and stakeholders; representative models include capability maps, business model canvases, stakeholder analysis, ecosystem maps, and business outcome journey maps, all traceable to enterprise goals; stakeholder-oriented views help business and IT teams share understanding.
  - Scope note: the article discusses ArchiMate elements/relationships as used in its examples (stakeholders, influence and flow relationships, value streams, goals, outcomes, capabilities, metrics) but does not systematically enumerate layers or provide a comprehensive element taxonomy.
- Notable quotes:
  - "Business architecture designs how an enterprise's business models translate into operating models."
  - "the traceability backbone" bridging free-format strategy models and detailed solution architecture.
  - "Standard ArchiMate notation was designed for precise communication among architects and may not be ideal for business audiences."

## 4. Relating Capabilities to Strategy and Business Model
- URL: https://bizzdesign.com/blog/relating-capabilities-strategy-and-business-model
- Source/author/date if stated: Marc Lankhorst, Managing Consultant & Chief Technology Evangelist at Bizzdesign; published September 25, 2025; 5-minute read; Enterprise Architecture category. Part of a series on Capabilities and Capability-based Planning (prior installments: why capabilities are useful, how to define them, how to structure Capability Maps, using maps for investment decisions).
- Verdict: READABLE
- Definition/claims:
  - Aligning capabilities with strategy and business models moves organizations from abstract planning toward actionable insight. Linking capabilities to resources, value streams, and investment priorities helps strategy become measurable outcomes and gives business architects a way to guide transformation, support decisions, and build long-term value — an "integrated perspective."
  - Relating business strategy and capabilities is "a two-way street": Strategy → Capabilities (strategy is a way of configuring capabilities and resources to reach goals: improving existing capabilities, developing or acquiring new ones, or divesting non-core/non-strategic ones); Capabilities → Strategy (existing capabilities can open up entirely new ventures). Examples: manufacturers pivoting to PPE and ventilators; Demcon developing, producing, testing, and delivering complete ventilation systems within one month using pre-existing capabilities in related technology.
  - Capability heat map example: combines strategic relevance with cost and investment. Color = total IT cost per capability (dark blue high, light blue low), calculated as a roll-up of operational cost of existing systems (run) plus investment in new IT (change), allocated across capabilities according to how much the customer uses those systems. Line width = strategic importance, computed as a weighted average of a capability's relevance against the company's five strategic, long-term goals. Used by the company's program portfolio board in IT investment planning.
  - Findings in the heat-map example: most IT investment flows to Sales, Customer Management, and Payment, including highly strategic sub-capabilities such as Payment Execution; strategically important capabilities can have low IT investment (example printed as "Customer Bulling", likely a typo for Billing) because the capability is not IT-intensive or budgets are misallocated; some capabilities attract substantial investment (e.g. Communication Management) without being very strategic. Challenge: would strategic management have this insight without capability-based investment planning?
  - Business Model to capabilities: Business Model Canvas is a strong way to depict the business model; in the "(Key) Activities" box the recommendation is to put key capabilities needed for the business model instead of operational activities. Worked example is a customer-centric banking application; reusing the same capabilities inside the Canvas links business analysis practice with architecture practice; strategic/investment analysis can be highlighted on the canvas (Payment Execution's strategic importance and investment level line up with its role in that business model).
  - Capabilities to resources: a capability such as "Asset Management" at an insurance company requires resources — appropriately skilled personnel, information on financial markets, potentially high-speed transactional systems. Capabilities should be defined in an implementation-neutral way, yet "without such an implementation you don't have that capability." Resources can carry strategic value in their own right (copper mining company: the specific mine is central to strategy, not an abstract "Ore Extraction" capability). Tension: strategy work should not get lost in operating-model detail. The ArchiMate® concept Resource — "any asset owned or controlled by an individual or organization" — enables strategy planning at a higher level. Cross-reference to a blog on ArchiMate® 3.0 – Capability Realization.
  - Capabilities and value streams: capabilities are the enterprise "at rest" (abilities and potential); value streams are the enterprise "in motion" (sequences of activities creating value for customers, stakeholders, others). Likened to potential and kinetic energy — "two sides of the same coin." Relationship expressed through cross-mapping, showing how capabilities support value-stream stages.
  - High level: capture the entire value chain of the enterprise and cross-map its stages to top-level capabilities in the Capability Map. Detailed level: a value stream captures how a specific result of value is created for a specific stakeholder or group (e.g. customer segment); its stages are supported by capabilities from a more detailed level of the Capability Map.
  - Business Outcome Journey Map: resembles a Customer Journey Map but at a higher level; instead of an individual customer's specific steps (with exceptions and variants), it shows the value stream's stages, each stage's goals and value propositions, and the capabilities supporting it. Links to investment planning and the Business Model Canvas, where the same value propositions appear. An ArchiMate® model provides the backend: captures the concepts and relationships of both the Business Model Canvas and the Capability Map, "tying everything together."
  - Consolidated element mappings/relationship rules (as tabulated by the article): Business strategy → configures capabilities and resources to achieve goals; strategy decisions → improve, develop/acquire, or divest capabilities; existing capabilities → enable new ventures; capability → IT cost (roll-up of run cost + change investment allocated by system usage); capability → strategic goals (weighted average relevance to five long-term goals); capability → investment level compared visually (color vs line width); capability → Business Model Canvas "(Key) Activities" (key capabilities in place of operational activities); capability → Resource (capabilities require resources to exist; Resource = any asset owned or controlled by an individual or organization); capability → value-stream stage via cross-mapping; value-stream stage → goals and value propositions captured per stage in Business Outcome Journey Map; capability → shown supporting each stage of that map; ArchiMate model → backend capturing concepts/relationships of BMC and Capability Map.
  - Conclusion: best practices for analyzing and generating insights into why specific capabilities should be invested in, plus ways to add context using Business Model Canvas, resource, and value-stream views for strategic and business planning. Next installment: how capabilities are realized by the enterprise's operating model.
  - FAQ: capabilities relate to strategy because strategy configures capabilities/resources to achieve goals and existing capabilities open new ventures; BMC highlights key capabilities needed for value creation; capabilities are potential and value streams are value creation in motion, with cross-mapping showing support for each stage.
- Notable quotes:
  - Capabilities are the enterprise "at rest"; value streams are the enterprise "in motion."
  - "two sides of the same coin"
  - "without such an implementation you don't have that capability."
  - Resource is "any asset owned or controlled by an individual or organization."

## 5. Business Capabilities Guide: What They Are and How to Map Them
- URL: https://bizzdesign.com/blog/business-capabilities-a-complete-guide
- Source/author/date if stated: Bizzdesign blog, Enterprise Architecture category; published August 29, 2024; 10-minute read; no author byline appears in the supplied page content.
- Verdict: READABLE
- Definition/claims:
  - A business capability is "an ability an organization needs to achieve a business outcome." Capabilities are the organization's core functions, breaking an industry down into building blocks displayed in a capability diagram or map; they can be subdivided into sub-capabilities. Example: an airport's need to manage passenger parking, with staff, processes, and applications contributing to delivering that capability; baggage handling is also used (moving luggage from check-in to arrival). Capabilities should be named and defined in business terms.
  - Characteristics: not static — they evolve, and some become irrelevant, are replaced, or are consolidated into another capability. They represent what the organization needs to be able to do, while teams, processes, and applications involved can change; the capability "stays the same" while those enablers change. Capabilities are assessed using criteria such as efficiency, priority, complexity, maturity, strategic importance, and adaptability. They create a shared language between business and IT.
  - Capability versus process: no dedicated comparison section; closest statements are that business processes provide the organizational view of the tasks people perform to support capabilities, and that processes are grouped with teams and applications as things that work together to deliver a capability. FAQ repeats that teams, processes, and applications may change while the capability remains.
  - Capability maps group capabilities into a hierarchy and can show supporting applications; used to identify potential application overlap, expose technology risk to parts of the business, and guide investment; emphasise linking business needs to IT assets. Worked airport map includes a "car parking management" capability supported by applications marked with color-coded icons indicating support. Other illustrations show capabilities alongside applications, projects, strategic roadmaps, value streams, and customer journeys.
  - Five-step method:
    1. Define the scope — understand the organization's direction and executive strategic goals; use the business motivation model to define mission, vision, strategy, tactics, objectives, and goals; work closely with business leaders so capabilities are comprehensive.
    2. Identify capabilities — meet business leaders to agree the level of detail, decompose into sub-capabilities; generic and industry-specific templates exist (BIAN for banking; Business Architecture Guild); review with leaders and establish a regular review process.
    3. Organize into levels — connect applications to capabilities and analyze; since technology components are tied to applications in the EA repository, impact analysis can run from a technology component up to business objectives; indicators such as application lifecycle and business criticality support portfolio decisions.
    4. Validate with business owners — connect capabilities to customer experience; work with epic owners or business leaders on value streams and with marketing/product teams on customer journey maps to identify capabilities satisfying customer needs.
    5. Link supporting applications — assess capabilities by priority, complexity, and efficiency; identify projects that create or transform capabilities; place them on a strategic roadmap and share it across the organization.
  - Business-side concepts linked: business objectives (capabilities connect to objectives so goals are supported and capabilities remain relevant); customer experience (journey maps describe the buying cycle — research, evaluate, purchase — and channels such as website, mobile app, store; touchpoints linked to capabilities give an outside-in view); value streams (stages required to deliver customer value are each enabled by capabilities, exposing required and missing capabilities and informing IT project planning); business objectives and strategy (associating strategy with capabilities lets architects see how projects affect applications and the IT landscape).
  - IT-side concepts linked: applications (one or more applications support a capability; the link reveals an application's business value and whether it supports a critical capability); projects (strategic projects tied to capabilities they transform or create, showing impact on capabilities and related applications); business processes (process mapping shows the tasks people perform to support capabilities).
  - Strategy and value streams: capabilities are described as the foundation of strategic planning; a strategic plan gives long-term direction with action plans and resources; linking strategy to capabilities lets architects view project impact on applications and the IT landscape and plan future architecture. Agile delivery: value streams formalize delivered value; journey maps describe desired customer experience; capabilities can be linked to epics and user stories. Roadmap: capabilities planned over time against strategic objectives form a strategic roadmap from which IT leaders derive projects, applications, and affected architecture.
  - Benefits: visibility of IT's business value (capabilities organize IT assets from a business perspective; CMDBs are important but hard to maintain and do not show business value; capability links focus IT on critical assets and provide common business–IT language); lower IT costs (mapping applications to capabilities exposes redundancy — two applications supporting the same capability likely overlap functionally; cost, end-of-life, and obsolescence data improve remove-or-modernize decisions); greater flexibility (see how new projects/applications fit, whether they duplicate anything, how to streamline and focus resources); improved IT investment (connect strategy to execution; roadmaps reveal related projects and impacted architecture, ensure resources go to suitable work, improve visibility of upcoming projects, make reprioritization easier when objectives change, especially in Agile settings).
  - Additional uses: application rationalization (shows whether applications support critical or minor capabilities and exposes redundancy, particularly after mergers and acquisitions; cost alone should not determine elimination of a business-critical application); technology risk management (technology components such as databases and frameworks link to applications, capabilities, and objectives; monitoring end-of-life or prohibited technology reveals impact on strategic goals; critical capabilities can be checked for exposure to obsolete or prohibited technology).
  - Business capability heat map: color scores capabilities against a criterion such as maturity or strategic importance; comparing views finds capabilities critical to a goal with the largest gaps. Suggested approach: ask how important each capability is to a specific business goal; compare current maturity with the required level across people, processes, technology, and information; assess how readily the capability adapts to changes in demand, regulation, or customer needs. Airport baggage-delay example: prioritize baggage tracking; if teams still update delayed-bag locations manually, the maturity gap identifies a concrete issue before investing.
  - FAQs: business capability = ability needed to achieve a business outcome, with enablers changing while capability persists; capability map = hierarchy of abilities, linking applications reveals gaps, overlaps, and change impact; business capability planning = identifying, documenting, and tracking capabilities to ensure the right mix exists for strategic objectives (new products/services, markets, customer needs, technology); heat map = visual tool showing relationships between capabilities and factors such as goals, processes, and organizational structures, highlighting high- and low-performance areas for resource focus; TOGAF IT business capability map = tool for understanding and managing IT capabilities with common language for analysis, gap identification, and improvement, based on TOGAF; mapping capabilities = identify business areas or functions, then map how they work together and their dependencies using process mapping or value stream mapping.
- Notable quotes:
  - "an ability an organization needs to achieve a business outcome."
  - "the capability stays the same" while teams, processes and applications change.
  - "CMDBs are important but hard to maintain and do not show business value."

## 6. Business Architecture Redefined: Mapping BIZBOK® to ArchiMate®
- URL: https://bizzdesign.com/blog/business-architecture-redefined-mapping-bizbokr-archimater
- Source/author/date if stated: Marc Lankhorst (Managing Consultant & Chief Technology Evangelist) and Bernd Ihnen (Strategic Consultant EMEA), Bizzdesign blog; published September 24, 2025; 5-minute read; Enterprise Architecture category.
- Verdict: READABLE
- Definition/claims:
  - Core argument: BIZBOK® is a widely used reference for business architects, while ArchiMate® is an open enterprise-architecture standard with consistent notation. Mapping the two lets business architecture connect to the wider EA scope, align definitions, avoid "concept drift," and stay tied to planning, change, and investment decisions. Without that connection, business architecture risks becoming a "stand-alone discipline" whose value is hard to measure.
  - BIZBOK® originated with the Business Architecture Guild; first version appeared in 2011; provides concepts, guidelines, and techniques for business architecture. ArchiMate® was first published in 2004 and became an Open Group standard in 2009; broader scope, supplying both notation and metamodel. ArchiMate was designed to relate to other languages including UML and BPMN (e.g. its Application Component corresponds to UML Component). Expressing BIZBOK in ArchiMate gives business architects tool support and a route to more concrete EA elements, making concepts more tangible to non-architects.
  - Mapping is presented in two figures (not machine-readable text): the BIZBOK® metamodel version 3, and the corresponding ArchiMate® 3.2 concepts and relationships. Where names differ, the ArchiMate name is shown in brackets. The mapping draws on ArchiMate's motivation, strategy, business, and implementation and migration elements.
  - Mapping is not one-to-one: concepts should be matched by definition rather than by name. Many terms are already close, but alternatives can exist. Example: BIZBOK's Stakeholder can denote an interested party as in ArchiMate, but may also carry an operational role such as triggering a value stream; for that operational use, ArchiMate's Business Role is a better fit. Described as a practical starting point rather than the only option.
  - Element mappings explicitly stated in the text:
    - Organization → Business Actor
    - Business Unit → Business Actor, composed within the Organization
    - Value Proposition → Value
    - Value Item → Value
    - Value Stream → Value Stream
    - Value Stream Stage → Value Stream, at a lower level
    - Stakeholder → Stakeholder in general; Business Role for operational roles
    - Business Process → can realize a Value Stream stage
    - Business Function → can realize a Capability
  - Additional cited relationships: a Business Process may be shown as automated through realization by an Application Process, which is performed by an Application Component; more concrete operating-model elements are linked by Realization to more abstract business-architecture elements; ArchiMate's Application Component equates to UML's Component.
  - Hierarchy and relationship rules: ArchiMate can use one concept at several hierarchy levels. Organization and Business Unit both become Business Actor, one composed of the other; departments, business units, and teams can be layered similarly. Value Proposition and Value Item both map to Value; Value Stream and Value Stream Stage both map to Value Stream. ArchiMate has no fixed built-in hierarchy; it permits arbitrary composition and aggregation between elements of the same type, allowing drill-down from strategic views to detailed operational models. Unlike BIZBOK's stricter definition, an ArchiMate Value Stream can represent an entire value chain, connecting business architecture to the business model in an economic sense. For a closer fit to BIZBOK's levels, the authors suggest the customization mechanisms in Chapter 15 of the ArchiMate specification to create specializations for distinct hierarchical levels, potentially with custom notation.
  - From business architecture to operating model: Business Processes can realize a Value Stream stage; Business Functions can realize a Capability; a Business Process can be realized by an Application Process, performed by an Application Component. The view can extend to business services and processes, applications, IT infrastructure, and physical technology. This "line of sight" is useful for setting investment priorities, analyzing operational risk, assessing regulatory compliance, and supporting innovation.
  - FAQs: BIZBOK coverage = core metamodel and guidance covering capabilities, value streams, stakeholders, value propositions, and organizational structures; ArchiMate support = standardized notation and metamodel with motivation, strategy, business, implementation, and migration elements, plus hierarchical modelling; why map = connect business architecture to EA, link abstract concepts to concrete processes/applications/roles, avoid isolation, improve non-architect understanding, and maintain a clear path from strategic intent to implementation.
  - Note: the complete concept-by-concept mapping and relationship matrix appear only in the article's two figures and could not be transcribed from the supplied text.
- Notable quotes:
  - "concepts should be matched by definition rather than by name."
  - Business architecture risks becoming a "stand-alone discipline" whose value is hard to measure.
  - ArchiMate has "no fixed built-in hierarchy" and permits arbitrary composition and aggregation between elements of the same type.

## 7. Using ArchiMate® to Visualize the TOGAF® Enterprise Continuum
- URL: https://bizzdesign.com/blog/using-archimate-visualize-togaf-enterprise-continuum
- Source/author/date if stated: Bernd Ihnen, Strategic Consultant EMEA at Bizzdesign; published September 24, 2025; 4-minute read; Enterprise Architecture category. Sources cited: TOGAF® 9.1 and ArchiMate® 3.0 (especially Section 3.6), both Open Group standards; ArchiMate® – From Theory to Practice by Bas van Gils and Sven, p. 71; the Open Group IT4IT reference model.
- Verdict: READABLE
- Definition/claims:
  - The article explains how to use ArchiMate's standard notation to visualize the contents of the TOGAF Enterprise Continuum at different abstraction levels. TOGAF provides the ADM and a classification scheme; ArchiMate supplies the modelling notation.
  - Focus is on Architecture Building Blocks (ABBs) and Solution Building Blocks (SBBs) rather than deployed solutions, because the continuum distinguishes all three. The ABB/SBB distinction is compared to TOGAF's logical-versus-physical application distinction in the Content Model. ArchiMate 3.0 §3.6 notes that at the enterprise-architecture abstraction level, types and exemplars are more commonly modelled than instances.
  - The article explicitly notes that the term "plateaus" is not used here; the relevant levels are ABB, SBB, and deployed solutions.
  - Three ArchiMate approaches, illustrated through the application layer:
    1. New architectures — a physical application component representing the SBB is assigned to a logical application component representing the ABB, modelled as an application function. Author favours this because it uses ArchiMate's behaviour column: rounded-rectangle functions describe the logical architecture/ABBs separately from solution elements, and distinct symbols make meanings easy to read. Suits new project or program architectures: define requirements and desired future behaviour first, then assign the SBB/physical application. Pattern can be extended with application services reflecting architecture-context requirements (conceptual layer); application functions realize those services and can be grouped into a logical application component through composition. Supports multiple levels of granularity, but detail needs vary by project; smaller scopes should avoid modelling overload. Also appears in van Gils and Sven's book, p. 71.
    2. An additional layer — the logical application component is modelled as an application component and realized by physical application components modelled as artifacts (shown as the green element on the right). Reserves the application layer for logical architecture and the technology layer for physical architecture. Author is not enthusiastic: applications are usually modelled as application components in his experience and in many online ArchiMate examples, and architects often need to analyze a specific application's environment and supporting technologies, which is inconvenient with artifacts. ArchiMate artifacts typically represent files such as .exe or .jar. Best combined with the other two approaches when showing which files realize described application components and where they are deployed.
    3. Separate models — logical and physical applications both modelled as application components, understood as two specializations of the ArchiMate application component. Used in the Open Group's IT4IT reference model and, in the author's perception, one of the two most frequently seen approaches alongside the first. Useful for wholly separate ArchiMate models for logical/ABB and physical/SBB architecture. For a reference architecture, one element can represent many business applications under the umbrella "business applications" instead of naming every application. Suits documentation by avoiding too many new concepts; the entire ArchiMate layer and all its concepts can be used at both abstraction levels.
  - Conclusion: ArchiMate offers three ways to represent TOGAF's ABB/SBB continuum with standard notation; because it is a framework, practitioners should use what is useful for their situation. A final article in the series is promised to complete the mapping by connecting the first approach to Deployed Solutions.
  - FAQ: TOGAF Enterprise Continuum = classification system organizing architectural artifacts by abstraction level, including ABBs, SBBs, and deployed solutions; ArchiMate supports it by providing standardized notation so ABBs, SBBs, and their relationships can be visualized consistently and communicated more easily; which approach is best depends on context (first suits new architectures, second adds an artifact layer, third enables separate logical and physical models).
- Notable quotes:
  - "a physical application component, representing the SBB, is assigned to a logical application component, representing the ABB, modeled as an application function."
  - The term "plateaus" is not used here; the relevant levels are ABB, SBB, and deployed solutions.
  - "because it is a framework, practitioners should use what is useful for their situation."

## 8. Planning and Roadmapping Modeling in ArchiMate®
- URL: https://bizzdesign.com/blog/planning-and-roadmapping-modeling-in-archimate
- Source/author/date if stated: Marc Lankhorst, Managing Consultant & Chief Technology Evangelist at Bizzdesign; published September 25, 2025; 4-minute read; Enterprise Architecture category. Second post in a series; the first introduced roadmapping in enterprise architecture and capability-based planning, covering short sprints through multi-year strategic roadmaps. A later installment promises fine-grained time modeling, element lifecycles, and detecting conflicts in transition plans.
- Verdict: READABLE
- Definition/claims:
  - Central ArchiMate construct is the Plateau, defined in the standard as "a relatively stable state of the architecture that exists during a limited period of time."
  - A plateau represents major architectural change; minor changes happen too often to be worth grouping. Example: modelling every individual software patch would be inappropriate, since patches rarely carry architectural significance and an architecture model isn't the right place for them.
  - This approach suits the strategic and tactical levels where enterprise architecture usually operates. A plateau has validity across a time span, typically with a start and end date; it may take effect after a project or an agile release train delivers a change and remain until the next change.
  - In relationship terms, plateaus can aggregate any element or relationship current within their timeframe. Scope can be partial — a business domain or a specific system. Several sub-plateaus can be aggregated into a larger plateau to represent an overall roadmap built from the evolution of different domains.
  - Consistency rule: sub-plateau time periods must align with the parent plateau, or the model is meaningless.
  - Scenarios (alternative paths): plateaus can express alternative routes to a future state. Worked merger example: Transition A — shared CRM system delivered first; Transition B — back-office systems replaced first; Transition C — state where both CRM and back-office systems are consolidated.
  - Practical modelling advice: the graphical plateau notation is better for mapping evolution than for structuring the architecture itself, because many elements belong to several plateaus — anything in the baseline surviving the transitions may be aggregated into all of them. Therefore plateaus are often used in the model but not shown directly in views; instead, aggregation relationships between plateaus and their contents are recorded in a cross-reference table and consumed by views and analyses. A second figure illustrates highlighting architecture elements according to which plateaus contain them, using the same merger scenario.
  - Increments and releases as specializations: beyond coarse roadmap evolution, improving an element over time can be modelled by specialization. Capability increments: maturity growth over time is modelled by making each increment a specialization of a higher-level generic element (the capability), then aggregating those specializations into the relevant plateaus; this preserves both the overall structure — which elements realize the capability — and the sequence of improvements. Software releases: same pattern; a generic element such as "PaymentApp" gets specializations like "PaymentApp 3.3", "PaymentApp 3.4", and "PaymentApp 4.0"; each specialization can relate to a plateau beginning on its release or deployment date and ending when the next version replaces it.
  - Topics requested but not present in the article: the page does not discuss implementation and migration elements (work packages, deliverables, gaps, or implementation events), nor formal relationship rules beyond the aggregation and specialization patterns described above; those belong to other parts of the ArchiMate standard or later installments.
  - Closing reference: Bizzdesign webinars to learn more about these features and others in Enterprise Studio.
- Notable quotes:
  - Plateau: "a relatively stable state of the architecture that exists during a limited period of time."
  - "sub-plateau time periods must align with the parent plateau, or the model is meaningless."
  - "the graphical plateau notation is better for mapping evolution than for structuring the architecture itself."

## Cross-source themes

- **Strategy-layer vocabulary differs in grouping.** NILUS lists Capability, Resource, Course of Action, Value Stream, and Outcome under strategy and gives no separate motivation-layer exposition. Lankhorst's capability articles frame strategy as configuring capabilities and resources toward goals, and place goals/outcomes, value propositions, and value streams in the Business Model Canvas / Business Outcome Journey Map rather than presenting a single canonical strategy element list. BIZBOK-to-ArchiMate mapping draws on ArchiMate's motivation, strategy, business, and implementation/migration elements without enumerating them in the text.
- **Capability versus value stream is consistently potential-versus-performance.** Lankhorst states capabilities are the enterprise "at rest" and value streams "in motion," linked by cross-mapping capabilities to value-stream stages. The capabilities guide says value-stream stages are each enabled by capabilities. BIZBOK mapping maps both Value Stream and Value Stream Stage to ArchiMate Value Stream (at lower level), noting ArchiMate's Value Stream can represent an entire value chain.
- **Capability definition is stable; attitude toward capability maps is not.** The guide defines a capability as "an ability an organization needs to achieve a business outcome," implementation-neutral with changing enablers. NILUS agrees capabilities are not departments/budget lines or processes, but criticises capability maps as frequently overrated and potentially "executive wallpaper." Lankhorst promotes capability maps as the backbone of investment heat maps, Business Model Canvas, and Business Outcome Journey Maps.
- **Capability versus process/function semantics.** NILUS distinguishes Business Process (flow and outcome), Business Function (grouping by capability or expertise), and Business Service (externally visible behaviour), warning against modelling everything as a process. BIZBOK mapping states Business Function can realize a Capability and Business Process can realize a Value Stream stage; a Business Process may be realized by an Application Process performed by an Application Component. The guide likewise groups processes, teams, and applications as enablers that can change while the capability persists.
- **Allowed relationships and hierarchy rules are treated differently by source.** NILUS lists nine relationship types (Serving, Realization, Assignment, Access, Triggering, Flow, Composition, Aggregation, Association), defines most with examples, leaves Aggregation undefined, gives no formal validity matrix, and warns associations should be under 20% of lines (the author's opinion, not an ArchiMate specification rule). BIZBOK mapping says ArchiMate has no fixed built-in hierarchy and permits arbitrary composition/aggregation of same-type elements, with Chapter 15 specialization for distinct levels. Roadmapping says plateaus can aggregate any element or relationship current in their timeframe, with time alignment required between sub-plateaus and parent plateaus.
- **BIZBOK mapping is explicitly not one-to-one.** Concepts must be matched by definition rather than name: Organization and Business Unit both map to Business Actor; Value Proposition and Value Item both map to Value; Value Stream and Stage both map to Value Stream; Stakeholder maps to Stakeholder generally but to Business Role for operational roles. The full mapping and relationship matrix sit only in figures.
- **Plateaus versus TOGAF Enterprise Continuum are separate abstractions.** Roadmapping centres on Plateau (a relatively stable state for a limited period, aggregating elements/relationships, supporting scenarios and specialization for increments/releases) and explicitly excludes work packages/deliverables/gaps/events. TOGAF visualization explicitly says "plateaus" is not used, instead using ABB, SBB, and deployed solutions with three modelling approaches. NILUS's Implementation & Migration layer does include Plateau, Gap, Work Package, Deliverable, and Implementation Event, showing the term is used for migration/transition states, not the TOGAF continuum's abstraction levels.
- **Traceability is the shared justification for ArchiMate.** Lankhorst calls ArchiMate models the "traceability backbone" from stakeholders and drivers through goals/outcomes to capability development, supporting architecture, and change initiatives; BIZBOK mapping describes a "line of sight" from strategic intent to operating model; NILUS traces an executive goal through strategy, business, application, technology, and implementation views.
- **Viewpoints and audience adaptation recur.** Lankhorst notes standard ArchiMate notation targets architects and may not suit business audiences, citing stakeholder-oriented views/viewpoints (Chapter 14) and preconfigured viewpoints; NILUS recommends tailoring viewpoints to executives versus engineers and avoiding model maximalism; TOGAF visualization recommends choosing among three approaches by context.
- **No source addresses AI capabilities.** The seven readable sources discuss business capabilities, ArchiMate strategy/business/application/technology/implementation semantics, BIZBOK, TOGAF, and roadmapping; none makes claims about business-versus-AI capability distinctions or AI-specific capability modelling.

## Coverage

- URL sections: 8
- Readable: 7
- Unreadable: 1 (Section 1, Bizzdesign Horizzon help — JS shell only; WebFetch returned navigation/Loading placeholders only and one WebSearch alternative found no article body/mirror; no content invented).
- Verification (2026-12-19): sections 1–4 and 6 re-fetched and supported (no dead URL; section 1 still a JS shell); sections 5, 7, 8 not re-fetched in that pass.


---

# ===== FILE: 03-sources/04-gemini-model-ideas.md =====

# Source — Gemini-drafted ArchiMate model ideas for conveyor

> **CRITIQUED STIMULUS — not the model.** Uses kinds/relationships outside the repo profile (`constraint`, `restricts`, reversed realizations). The legal analysis is `01-prior/02` §2; the target model is `05-model/`.

Captured verbatim from the owner's message (2026-12-19). This is **proposal material only** — model
elements, relationships and mappings should be verified against the ArchiMate 3.2 metamodel and the
actual conveyor SPEC_V2 / code before being treated as fact.

## 1. Motivation layer (Mermaid flowchart)

```mermaid
flowchart TB
    %% Styling for ArchiMate Motivation Layer (Purple/Lavender)
    classDef stakeholder fill:#E6D8F5,stroke:#6A3D9A,stroke-width:2px,color:#111;
    classDef driver fill:#E6D8F5,stroke:#6A3D9A,stroke-dasharray: 5 5,stroke-width:1.5px,color:#111;
    classDef assessment fill:#F2EBF9,stroke:#6A3D9A,stroke-width:1.5px,color:#111;
    classDef goal fill:#D5B8F0,stroke:#542788,stroke-width:2px,color:#111;
    classDef outcome fill:#C59CE8,stroke:#542788,stroke-width:2px,color:#111;
    classDef principle fill:#DFC6F5,stroke:#542788,stroke-width:1.5px,color:#111;
    classDef requirement fill:#EBD9FA,stroke:#542788,stroke-width:1.5px,color:#111;

    subgraph Stakeholders
        S1["«Stakeholder»<br/>Platform Owner & Tenants<br/>(nonagentic, merqi.nl, raisemytickets, w2v, AHTAPol)"]:::stakeholder
        S2["«Stakeholder»<br/>Governance & Operational Seats<br/>(SRO, BCM, Architecture Board, On-Call)"]:::stakeholder
    end

    subgraph Drivers_Assessments["Drivers & Assessments"]
        D1["«Driver»<br/>End-to-End Autonomous<br/>Product & Org Execution"]:::driver
        D2["«Driver»<br/>Auditability, Quality &<br/>CMMI-5 Continuous Improvement"]:::driver
        A1["«Assessment»<br/>Field Gap: AI frameworks model<br/>chat, not governed orgs/gates<br/>& n8n matrix sprawl (348 flows)"]:::assessment
    end

    subgraph Goals_Outcomes["Goals & Outcomes"]
        G1["«Goal»<br/>Operate as a Self-Contained,<br/>Multi-Tenant AI Organisation"]:::goal
        G2["«Goal»<br/>Self-Develop & Self-Operate<br/>Under Own Governance Gates"]:::goal
        G3["«Goal»<br/>Automate Pull-Based Marketing,<br/>Sales & Multi-Media Content"]:::goal

        O1["«Outcome»<br/>Measurable Benefit Realization<br/>Against Frozen Baselines (MSP)"]:::outcome
        O2["«Outcome»<br/>Single Auditable Decision Ledger<br/>(Zero Shadow Stores)"]:::outcome
    end

    subgraph Principles_Requirements["Architectural Principles & Constraints"]
        P1["«Principle»<br/>P1/D33: One Record Per Fact;<br/>Conveyor Owns Whole Model"]:::principle
        P2["«Principle»<br/>P2/D30: Decision Ladder<br/>(Rule -> Laya -> Gen -> Human)"]:::principle
        P3["«Principle»<br/>P3/P4: Card + Action + Evidence;<br/>Executor Never Approves Own Work"]:::principle
        P4["«Principle»<br/>P5/D85: Measurement Before<br/>Adoption (Frozen Instruments)"]:::principle
        P5["«Principle»<br/>P11/D50: Tenant Configuration<br/>Over Hard-Coded Policy"]:::principle

        R1["«Requirement»<br/>BDD Story, Gherkin @verify,<br/>INVEST DoR & Evidence DoD (D69)"]:::requirement
        C1["«Constraint»<br/>Non-Goals: No Video Render (D84),<br/>No Agent Runtime Absorption (D81),<br/>No Shared Web Harness Ownership (D82)"]:::requirement
    end

    %% Relationships
    S1 -->|associated| D1
    S2 -->|associated| D2
    D1 -->|associated| A1
    D2 -->|associated| A1

    D1 -->|influences| G1
    D1 -->|influences| G3
    D2 -->|influences| G2

    G1 -->|realizes| O2
    G2 -->|realizes| O1
    G3 -->|realizes| O1

    P1 -->|influences| G1
    P2 -->|influences| G2
    P3 -->|influences| G2
    P4 -->|influences| G2
    P5 -->|influences| G1

    R1 -->|realizes| P3
    C1 -->|restricts| G1
    C1 -->|restricts| G3
```

## 2. Strategy layer (Mermaid flowchart LR)

```mermaid
flowchart LR
    %% Styling for ArchiMate Strategy Layer (Warm Beige/Amber)
    classDef resource fill:#F5E6C4,stroke:#B8860B,stroke-width:2px,color:#111;
    classDef capability fill:#F9E0A2,stroke:#B8860B,stroke-width:2px,color:#111;
    classDef valuestream fill:#F2D08A,stroke:#996515,stroke-width:2px,color:#111;
    classDef coa fill:#FCEBB6,stroke:#B8860B,stroke-dasharray: 4 4,stroke-width:1.5px,color:#111;
    classDef outcome fill:#C59CE8,stroke:#542788,stroke-width:2px,color:#111;

    subgraph Resources["Resources (Assets Owned/Controlled)"]
        RES1["«Resource»<br/>Organisational & Work Catalogue<br/>(Positions, Releases, RACI, Cards)"]:::resource
        RES2["«Resource»<br/>Procedural & Domain Knowledge<br/>(PDDL Procedures, Strata Packs, MinIO)"]:::resource
        RES3["«Resource»<br/>Inference & Decision Substrate<br/>(Laya System-1, Inference-Router, Evals)"]:::resource
        RES4["«Resource»<br/>Governed Tool Broker & Fleet<br/>(Coding, Media/w2v, K8s, BYO OpenAPI/MCP)"]:::resource
        RES5["«Resource»<br/>3 Interaction Surfaces<br/>(Leptos Web, Bevy Walk, /mcp)"]:::resource
    end

    subgraph Capabilities["Core Capabilities (§0.2 & §6)"]
        CAP1["«Capability»<br/>Organisational & Forum Governance<br/>(Line/Change Chains, RACI, Meetings)"]:::capability
        CAP2["«Capability»<br/>Programme, Architecture & PM<br/>(MSP Benefits, TOGAF ADM, SAFe PI)"]:::capability
        CAP3["«Capability»<br/>Self-Sustaining Software Delivery<br/>& Operations (Dev Projects, K8s Runbooks)"]:::capability
        CAP4["«Capability»<br/>Pull-Based Marketing, Sales<br/>& Multi-Media Authoring (Text/Still/Audio/Web)"]:::capability
        CAP5["«Capability»<br/>Flow Protection & CMMI-5 Loop<br/>(Kanban Coach, 6-Gets Kata, Telemetry)"]:::capability
    end

    subgraph CoursesOfAction["Courses of Action (Strategic Initiatives)"]
        COA1["«Course of Action»<br/>Implement T0-T3 + T13 Spine First<br/>(Org + Tool Broker Foundation)"]:::coa
        COA2["«Course of Action»<br/>Rewrite Legacy KAG & w2v Fleet<br/>in Rust Monorepo (D54/D58)"]:::coa
        COA3["«Course of Action»<br/>Enforce Closed Triage/Remedy Sets<br/>& Single-Card Recursion Guards (D31)"]:::coa
    end

    subgraph ValueStreams["Primary Value Streams (§0.1 & §9.4)"]
        VS1["«Value Stream»<br/>1. Concept-to-Realized-Benefit<br/>(Strategy -> ADM -> WBS -> Card -> Benefit)"]:::valuestream
        VS2["«Value Stream»<br/>2. Telemetry-to-Configuration Improvement<br/>(Alert -> Coach -> Kata -> Dev -> Eval -> Adopt)"]:::valuestream
        VS3["«Value Stream»<br/>3. Brief-to-Published-Campaign/Site<br/>(Intake -> Draft -> QC -> Gated Publish)"]:::valuestream
    end

    OUT["«Outcome»<br/>Realized Tenant & Self-Build Outcomes"]:::outcome

    %% Resource -> Capability (Assignment/Realization)
    RES1 -->|assigned to| CAP1
    RES1 -->|assigned to| CAP2
    RES2 -->|assigned to| CAP2
    RES2 -->|assigned to| CAP4
    RES3 -->|assigned to| CAP5
    RES4 -->|assigned to| CAP3
    RES4 -->|assigned to| CAP4
    RES5 -->|assigned to| CAP1

    %% Course of Action -> Capability / Value Stream
    COA1 -->|realizes| CAP1
    COA1 -->|realizes| CAP3
    COA2 -->|realizes| CAP4
    COA3 -->|realizes| CAP5

    %% Capability -> Value Stream (Serves)
    CAP1 -->|serves| VS1
    CAP2 -->|serves| VS1
    CAP3 -->|serves| VS1
    CAP5 -->|serves| VS2
    CAP3 -->|serves| VS2
    CAP4 -->|serves| VS3
    CAP1 -->|serves| VS3

    %% Value Stream -> Outcome
    VS1 -->|realizes| OUT
    VS2 -->|realizes| OUT
    VS3 -->|realizes| OUT
```

## 3. ArchiMate element & mapping reference table (as supplied)

| ArchiMate Layer | ArchiMate Element | SPEC V2 Mapping | Key Spec Reference |
|---|---|---|---|
| Motivation | Stakeholder | Tenant Owner, SRO, BCM, Architecture Board, On-Call Engineer, External Customer | §0.4, §4.7, §8.1, §8.3 |
| Motivation | Driver | Self-contained multi-agent execution; CMMI-5 measurement-driven improvement; zero shadow state | §0, §1.2, §2 |
| Motivation | Assessment | Existing agent frameworks lack org/gates; legacy n8n had 348 workflows & 35 uncovered error exits | §1.3, §1.4 |
| Motivation | Goal / Outcome | End-to-end outcome delivery; measurable post-transition benefit realization; single decision ledger | §0.1, §8.3, §13 |
| Motivation | Principle | P1 One record per fact; P2 Rule→Laya→Gen→Human; P4 Dual control; P5 Measure before adopt; P11 Config over code | §3, §15.1 (D28–D87) |
| Motivation | Requirement / Constraint | D69 BDD/Gherkin/INVEST/DoD standard; D81 Agent platform is MCP consumer only; D84 Video render deferred | §0.6, §5.8, §15.1 |
| Strategy | Resource | Position/Job Catalogue, PDDL Procedures, Laya System-1, Inference-Router, Tool Broker, MinIO, Strata RAG, 3 UI Surfaces | §0.3, §4, §7, §10.1, §11 |
| Strategy | Capability | Organisational Governance, Programme/ADM Management, Software Delivery & Ops, Content/Marketing Authoring, Coach/Kata Improvement | §0.2, §6, §8 |
| Strategy | Value Stream | 1) Strategy-to-Work-Package Outcome Chain; 2) Coach-to-Kata CMMI-5 Loop; 3) Tenant Asset & Campaign Publishing | §0.1, §5.7, §9.4 |
| Strategy | Course of Action | T0–T3 + T13 Spine-First Rollout; Rust Monorepo Rewrite (apps/media, legacy KAG); Earned Auto-Merge Policy | §9.1, §11.2, §12 |

### Notes supplied alongside the table (verbatim gist)

- **Business Capability vs. AI Capability (§8.2):** map `business_capability` to the ArchiMate Capability
  element; map conveyor's internal AI `capability` + `procedure` + `job_release` to Resource (or down in
  the Application/Business layer as Application Component / Business Process), matching SPEC V2 §8.2's
  strict distinction.
- **Value Stream Stages (§0.1):** Value Stream 1 can be decomposed into four nested ArchiMate Value
  Stream stages matching §0.1: Strategy (MSP) → Tactical Architecture (TOGAF ADM) → Operational Project
  (PMP/SAFe) → Work-Package Execution (Card/Run/Evidence).


---

# ===== FILE: 03-sources/05-repo-evidence.md =====

# Source — conveyor repo evidence (read-only survey, 2026-12-19)

> **Note (2026-12-19):** read-only survey at the pinned SHA (worktree HEAD `62564aa679`); current baseline `origin/main` `719bff5352`; re-verify any file/line claim at pickup. Evidence claims below are unchanged.

Two read-only Explore passes over the conveyor repository
(worktree HEAD `62564aa679`, local `origin/main` `d1e3b86951` — re-verify any file/line claim
against `git show origin/main:<path>` before
relying on it; line numbers drift). This file is evidence material, not analysis.

## Part A — SPEC_V2, plans, tenants, ownership

### `docs/SPEC_V2.md` §0 Scope and capability envelope (L45–130)
- Product (L47–49): "one **multi-agent framework** that carries a real outcome from strategy to
  completed work package, for the conveyor's own estate and for the tenant product applications it
  serves." One record, one gate set, four layers.
- §0.1 outcome chain (L52–65): Strategy (mandate, portfolio, programme, benefits, tranches; rows
  `programme`, `portfolio`, `benefit_profile`, `programme_tranche`; jobs SRO, BCM, programme manager)
  → Tactical programme and architecture management (`architecture_artifact`, `architecture_contract`,
  `governance_body`; programme architect, PMO lead, quality manager) → Operational project execution
  (charter, WBS, baseline, gates, closure; project manager, PM, coach) → Operational work-package
  completion (story, scenarios, DoR/DoD, card, run, evidence; bound job, kata, operations).
  "Both write the same decision ledger" (L62–64).
- §0.2 capability domains (L67–78): Organisational management; Software delivery; Marketing and
  sales (M1–M4, M6–M7; definition M0); Content, web and media (M5A–M5C, M5T, M5V, W1, blog/asset
  registers); Measurement and improvement (T11, S17–S21, C1, C2). Registered projects live in
  `seed/programme.json`; status in `docs/design/data/coverage.json`.
- §0.3 interaction surfaces (L80–91): "exactly three" — Leptos web UI (`apps/web`), Bevy game UI
  (`apps/walk`, ADR 0021), MCP (`/mcp`); the agent platform is an MCP client, not a fourth surface.
- §0.4 product applications and tenants (L93–103): "the conveyor itself, merqi.nl (marketing),
  raisemytickets.com (ticketing sales, whose conversation runtime is the separate agent platform)
  and the w2v media estate; future tenants add their own." Conveyor authors/publishes marketing,
  sales and website **content**; "it does not absorb the product application's runtime (D80, D82)".
  Website scaffolding/hosting is a separate shared harness (W1 boundary).
- §0.5 measurement (L105–112): configuration (roles, jobs, processes, procedures, prompts, tools) is
  an eval subject (D85); CMMI-5 loop by design (D86).
- §0.6 non-goals (L114–121): video/render production deferred (D7, D84); agent platform not absorbed
  (D81, D59); customer care remains agent platform's product (D48); tenant provisioning outside.
- §0.7 (L123–128): this is a claims envelope, not delivery; status = coverage record + issue queue.

### §1 Context / §2 Thesis / §3 Principles
- §1.1 (L133–147): V1 replaced fr, RM, Planka, procedure_management; lacks organisation (industry,
  department, job, cadence, meta-roles).
- §1.2 convergences (L149–174): agent is MCP user; reuses KH agent-platform ideas not implementation
  (D33); conveyor has work + proof; customer care not conveyor work (D48).
- §1.3 field gap (L176–196): CrewAI/ChatDev/n8n build conversations; gap is "positions, work
  products, gates, baselines and evidence"; TOGAF/SAFe/PMP as "executable rows and gates, not as
  documents."
- §2 thesis (L216–248): "An organisation is a set of positions making decisions and doing work
  under governance." Four units: Job (capability + procedure + inference config + authority), Card,
  Approval, Run (L220–226). Meetings are decision forums; "every handoff, decision and claim is a
  durable row with an owner, a state and a proof" (L236–238).
- §3 principles P1–P11 (L250–265): P1 One record per fact; P2 Rule → laya → generation → human;
  P3 No work without a card; no transition without an action; no completion without evidence;
  P4 Executor never approves its own work (D77 one-human-tenant exception); P5 Measurement before
  adoption; P6 Meta-jobs are ordinary jobs; P7 System builds itself under its own gates; P8 Fail
  closed on missing configuration; P9 Every model call ledgered and budgeted; P10 No speculative
  aggregates; P11 Tenant configuration over code.

### §8 Executable rigour (L1258–1527)
- Framing (L1260–1261): "the rigour is **not a document library**. Every artefact below is a row
  with a lifecycle; every gate is an approval; every claim links to evidence."
- §8.1 TOGAF ADM (L1263–1358): capability first, project second. Preliminary phase: principles
  catalog, tailored `adm_profile`, artifact-type catalogue/repository, Architecture Board
  (`governance_body`), governance/contracts/waivers, maturity & skills. Artefact standard:
  `architecture_artifact` parent with catalog/matrix/diagram types + entries; three plateaus (PSA —
  "drivers/goals/objectives, principles, stakeholders, requirements, actors/roles, application
  portfolio, solution concept, benefits"; HLD; SD); phases A–H (L1304–1316) with mandatory artefacts
  incl. Stakeholder Map, Driver/Goal/Objective Catalog, Requirements Catalog, Value Stream, Business
  Capabilities, Value Stream Stages, Business Capability Map, benefits diagram. Requirements Catalog
  types `condition | constraint | assumption | delta` (L1318–1320). Compliance review six typed
  levels + waivers (L1322–1327). Contracts: SAW, delivery contract, statement of intent/business
  usage agreement, Request for Architecture Work. Maturity 9 dimensions 0–5; skills 7 categories.
  Scope note: tailored profile, no certification claim (L1352–1356).
- §8.2 SAFe 6.0 (L1360–1398): L1 rows / L2 gates / L3 measures; value stream, portfolio, programme,
  tranche/ART, team, PI, PI planning, backlog refinement, epic→feature→enabler→story, architectural
  runway/NFR, business capability, system demo, inspect & adapt, lean governance, release on demand;
  Large Solution excluded. `business_capability` distinct from AI-agent `capability` (L1393–1396).
- §8.3 MSP (L1400–1477): "Capability is not use, and use is not improvement" (L1404); benefit
  definition; artefacts incl. mandate, programme brief, blueprint, business case, benefit profile
  (six mandatory field groups L1431–1442), benefits map (`benefit_link`), projects dossier, programme
  plan/tranches, refined vision, baselines, benefits strategy/realization plan, stakeholder profiles
  (`stakeholder_profile`), transition (`benefit_transition`). "A tranche is not a PI" (L1451);
  `programme_tranche`, review gate `gate='tranche_review'`, sponsoring group approver, evidence =
  baselines, benefit status, risk register.
- §8.4 PMP (L1479–1493): charter, WBS, baselines, registers (`project_register_item`, six kinds),
  change control, closure.
- §8.5 trace chain (L1495–1508): `stakeholder / driver → goal → principle / requirement / ADR →
  architecture artefact → architecture contract → project charter → WBS → card → run → step →
  artefact/evidence → acceptance → closure`.
- §8.6 not claimed (L1510–1527): no certifications; "no ArchiMate modelling tool (a diagram is a
  document with typed metadata and a viewpoint, not a live metamodel)"; no portfolio optimiser.

### §13 What this buys / §14 Risks (L2268–2321)
- §13 (L2268–2292): V1→V2 target table (work, organisation, procedures, self-contained model,
  decisions, LLM generation-only, process rigour, improvement loop, self-development, operations,
  tool estate, metering, authoring, proof). Closing: "the organisation's work becomes auditable at
  the level of a single decision — which option, which confidence, which policy, which person, which
  evidence."
- §14 risks R1–R20 (L2296–2319): R1 over-abstraction; R2 meta-job recursion; R3 reimplementation
  drift; R4 LLM decision creep; R5 governance theatre; R6 self-development runaway; R7 cost/latency;
  R8 release drift; R9 catalogue scale; R10 standards cosplay; R11 MCP contract break; R12 operations
  blast radius; R13 tool sprawl; R14 SSRF/credential leak; R15 tool contract drift; R16 BYO blast
  radius; R17 authoring injection/knowledge poisoning; R18 tenant-configuration sprawl; R19 AHTAPol
  plan rests on archived kag components; R20 meeting theatre.

### §15 Decisions (titles) — SPEC_V2 L2323–2408
D28 Organisation model; D29 Work hierarchy; D30 Decision ladder ("Rule → laya → generation → human.
An LLM never selects, routes, classifies or approves…"); D31 Meta-jobs; D32 Executable rigour;
D33 Ownership — conveyor owns everything; D34 Self-development; D35 Operations; D36 Organisational
memory; D37 Metrics and maturity; D38 Job binding; D39 Scale; D40 Lean governance; D41 Tool estate
ownership; D42 BYO tools; D43 Tool generation; D44 `nonagenticai_mcp_server`; D45 Tool effects and
proof; D46 Procedure and prompt model; D47 SOP ingestion; D48 Scope; D49 Portfolio and programme;
D50 Tenant configuration over code; D51 Per-case decision configuration; D52 Metering; D53
Procedural knowledge and process documents; D54 Legacy kag and w2v; D55 Tenant asset authoring;
D56 Discovery tool; D57 Live-estate classification and storage; D58 Tool code in the conveyor
monorepo; D59 Two tool paths, permanently; D60 AHTAPol and w2v scope; D61 Executor seam;
D62 Programme definition and benefits realization (MSP); D63 TOGAF ADM as an artefact-typed
architecture capability; D64 The real UI is the app; D65 Measure the real routes, not the mock;
D66 Meetings are the decision forum; D67 The Gemba Walk is a candidate primary client; D68 The
Gemba Walk has its own host; D69 The delivery-item standard; D70 One position graph, two chains;
D71 The four org charts are projections; D72 RACI names a position, with exactly one A; D73
Position authority refines meta-role default; D74 Delegation is time-boxed; D75 Messaging is
recorded, never decides; D76 Escalation path is computed; D77 The sole-holder waiver; D78 The
owner's 2026-12-02 core mechanics; D79 SAFe 6.0 conformance target, Large Solution excluded; D80
The scope envelope; D81 The agent platform is a separate consumer; D82 Product applications and
the web-presence boundary; D83 Three interaction surfaces; D84 Content scope stands at D7; D85
Configuration is an evaluation subject; D86 CMMI-5 by design; D87 Data governance is a standing
project. V1 D1–D27 stand except D14/D22 (Appendix B L2528–2542). ADRs `docs/decisions/0001–0039`.

### Tenants and ownership
- Tenants: `nonagentic` (first; industry `software`); **AHTAPol** (health-technology-assessment);
  **w2v** (media) — "each with its own departments and jobs (D60)… neither sits under `nonagentic`"
  (D60 L2372); product applications merqi.nl and raisemytickets.com (§0.4 L95–98); internal `kata`
  tenant for improvement loop (§6.3 L958–960).
- §10.1 Ownership matrix (L1606–1631): conveyor owns everything except tool backends, strata bytes,
  models, billing, agent product.
- §8.3 `stakeholder_profile` rows (L1426, L1673) programme/project-scoped; `governance_body`
  (Architecture Board, programme board); §6.7 authority matrix (L1013–1031); D77 sole-holder
  exception for one-human tenant.

### Existing architecture / strategy documents
- `docs/plans/architecture/capability-model.md` (346 lines, draft, owner programme-architect):
  "an ArchiMate 3.2 capability model that relates each business capability to the resources that
  enable it"; capability catalogue C-## (§2 L60), resource catalogue §3, realization matrix §4,
  layered service map §5, BDD handoff §6, limits §7. **Static model document, not a live `models.*`
  row** (L25–29).
- `docs/plans/architecture/programme-architecture.md` (draft): target architecture; principles P1–P11
  adopted unchanged, live principles catalog **PF-1** (L38–40); five capability domains (§0.2
  L83–90); status from `coverage.json`/`seed/programme.json`, not the page.
- `current-state.md` (as-is TOGAF B–D baseline), `future-state.md`, `resource-gap-analysis.md`,
  `state-by-tranche.md`, `service-catalogue.md`, `data-maturity-roadmap.md`,
  `data-architecture-review.md` — draft strategy/architecture docs.
- `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md` (v2 draft, 810 lines): definition of 17
  capability-envelope projects; "The register is `seed/programme.json`… the row — not this dossier —
  is the authority" (L22–24); output standard `seed/output-standard.json`.
- `docs/plans/benefits/BENEFITS-STRATEGY.md` (draft, BCM owner): benefits B1–B12 in
  `seed/programme-definition.json`, measurement methods, baseline/target/owner rules.
- `docs/design/Program_Architecture_and_Benefits_Realization.md`: public reconstructed study.
- `docs/design/architecture/data-architecture.md` + JSON (`master-data.json`, `data-entities.json`,
  `data-governance.json`, `data-lineage-gaps.json`).
- `docs/plans/merqi/M2/architecture-design.md` + `capability-map.md` (M2 content-workspace target
  design; paused tranche 14, ADR 0037).
- Committed snapshots of typed ArchiMate artefacts/models under `docs/architecture/p0/`,
  `spec-v2/`, `m2/`, `t-##/` (`b_hld.archimate.json`, `business_capability_map.json`,
  `solution_concept.json`, `benefits_diagram.json`, `principle_derivation/realization.json`,
  `project_context_diagram.json`, `business_use_case.json`), exported from live rows, static in repo.
- `docs/plans/T9-architecture-capability.md` (322 lines): TOGAF ADM capability plan — objective §1,
  starting state §2, scope §3, model §4 (artefact standard, Preliminary capability, phases and
  contracts, compliance/change), deliverables D1–D6 §5, data model §6, actions §7, programme §8,
  dependencies §9, DoD §10, not-claimed §11.
- Live vs seeded vs static: `seed/*.json` (`programme.json`, `programme-definition.json`,
  `organisation.json` — 3 industries, 14 departments, 51 jobs, `capability.json`,
  `output-standard.json`, `tenant-install.json`) frozen seeds; `docs/design/data/*.json`
  (`programme.json`, `architecture.json`, `artefacts.json`, `coverage.json`, `msp.json`,
  `assessment.json`) generated snapshots; authoritative live records are conveyor DB rows through
  action families (`architecture.*`, `programmes.*`, `benefits.*`, `tranches.*`, `stakeholders.*`,
  `meas*`).

## Part B — Application capability, change machinery, strategy/marketing disjointness

### Architecture capability today
- Spec: §8.1, §8.6, §10.3 (L1655–1718: `architecture_artifact`, `artifact_type`, `adm_profile`,
  `architecture_contract`, `architecture_compliance_review`, `architecture_waiver`, `governance_body`,
  `architecture_maturity`, `architecture_skill_assessment`), §10.4 (`architecture.*` family),
  §10.5.9 (L1896–1922: L4 renders artefacts by type; notations ArchiMate 3.2 / UML 2.5.1 / BPMN 2.0),
  D63 (L2374).
- Migrations: `migrations/0054_architecture.sql` — `artifact_type` (L20; kinds
  `catalog|matrix|diagram|principles_catalog`, `phase_code`, plateau `psa|hld|sd`), `adm_profile`
  (L48), `governance_body` (L75), `architecture_contract` (L103, kinds
  `statement_of_architecture_work|delivery_contract|statement_of_intent|request_for_architecture`),
  `architecture_artifact` (L144), `architecture_artifact_entry` (L197, `axis_a/axis_b/value`),
  `architecture_artifact_link` (L222, `derivation|realization|reuse|dependency`),
  `architecture_compliance_review` (L247, six levels), `architecture_waiver` (L281),
  `architecture_maturity` (L309, nine dimensions), `architecture_skill_assessment` (L338, seven
  categories). Also `0141_project_stage_iterations.sql` (`architecture_iteration`,
  `architecture_iteration_focus`), `0207_architecture_contract_metadata.sql`. 38 seeded artefact
  types in `crates/store/src/architecture.rs:590–830` (incl. `principles_catalog`, `stakeholder_map`,
  `driver_goal_objective`, `requirements_catalog`, `solution_concept`, `business_capability_map`,
  `gap_analysis`, `candidate_solutions`, `project_context_diagram`, `benefits_diagram`,
  `implementation_migration_plan`, `compliance_review`, `architecture_change_request`, …).
- Actions (`crates/actions/src/architecture.rs`): `architecture.artifacts_list|get|create|update|approve|supersede|retire|delete|link|entries|links`
  (L308–915), `architecture.repository_search` (L958), `architecture.types_create` (L1095),
  `architecture.profile_get|profile_tailor` (L1192, L1446),
  `architecture.iterations_create|list|get|focus_set|focus_clear` (L1621–1747),
  `architecture.contracts_request|get|list|approve|supersede` (L1868–2119),
  `architecture.phases_advance` (L2179), `architecture.reviews_list|record|get` (L2306–2418),
  `architecture.waivers_list`, `architecture.reviews_waive` (L2541, L2589),
  `architecture.board_open|get|list|decide|sit_open|sit_decide` (L2789–3120),
  `architecture.maturity_assess|plan|list`, `architecture.skills_assess|list` (L3200–3441).
- Model layer (`crates/actions/src/model/`): `models.create|get|list|update|delete|validate|publish|render|compare|import_xmi|export_xmi|export_bpmn|gaps|impact|completeness|traceability`,
  `model_elements.*`, `model_relationships.*`, `model_views.*`, `view_objects.*`,
  `view_connections.*`. Notation-agnostic (`migrations/0009_s08_models.sql`; `migrations/0153_bpmn_model_language.sql`
  widens `language` to `archimate|uml|bpmn`). Profile `crates/domain/src/profile/archimate.rs`
  (`conveyor-archimate-3.2-v1`): 30 element kinds, 11 relationships — Business (6):
  `business_actor, business_role, business_process, business_function, business_service,
  business_object`; Application (4): `application_component, application_service,
  application_interface, data_object`; Technology (4): `node, system_software, technology_service,
  artifact`; Strategy (4): `resource, capability, course_of_action, value_stream`; Motivation (7):
  `stakeholder, driver, assessment, goal, outcome, requirement, principle`; Implementation &
  Migration (3): `work_package, deliverable, gap`; Composite (2): `grouping, location`. Deferred (31
  of 61 registry concepts): physical layer, events/interactions, `product`, `contract`,
  `representation`, `meaning`, `value`, `implementation_event`, `plateau`, junctions.
- Typed business rows outside the model layer: `value_stream` (`0144_safe_levels.sql:16`,
  portfolio-scoped; `value_streams.*`, `value_stream_budgets.*`); business capability merged into the
  `capability` aggregate by `0187_capability_merge.sql` (`portfolio_id`, `parent_id`, `domain_id`;
  `capabilities.*`, `capability_domains.*`); `strategic_theme` (`0147_safe_portfolio_governance.sql:14`;
  `strategic_themes.*`); `stakeholder_profile` (`0044_plan_spine.sql:377`;
  `stakeholders.profile_create|update|list|delete`); `project_stakeholder` (`0008_s08_portfolio.sql:36`);
  `principles.*` (`crates/actions/src/governance/assets.rs:1005–1125`); `nonfunctional_requirement`
  (`0148_safe_runway.sql:16`; `nonfunctional_requirements.*`).
- **Absent as typed rows/actions:** `driver`, `goal`, `outcome`, `assessment`, `course_of_action`,
  `resource` — they exist only as `model_element.kind` strings or JSON
  `architecture_artifact_entry` values (e.g. `driver_goal_objective`, `stakeholder_map`).
  `architecture_artifact` is generic, not per-element typed. No `business_capabilities.*` action
  (retired per 0187). Domain `value_stream` (SAFe) is distinct from the ArchiMate `value_stream`
  element.

### Change machinery
- MSP: §8.3; tables in `0044_plan_spine.sql` (`programme_cadence`, `programme_baseline`,
  `programme_tranche` L232, `benefit_profile` L264, `benefit_link` L314, `benefit_transition` L350,
  `stakeholder_profile`), `0051_tranche_review.sql` (`programme_tranche_review`),
  `0056_cadence_tranche.sql`, `0089_benefit_measurement.sql`, `0136_benefit_plan_structures.sql`,
  `0140_programme_streams.sql`. Actions in `crates/actions/src/spine/mod.rs`: `programmes.*`,
  `tranches.create|review|resume|authorise|list|update|delete|review_list|retire`,
  `benefits.*` (20 actions), `governed_assets.*`, `baselines.*`, `programme_config.*`,
  `programme_lessons.*`, `cadences.*`, `pm.charter|plan|close|get|status|route_gate`.
- SAFe: §8.2; `0144`–`0149`; actions in `crates/actions/src/portfolio/`: `portfolios.*`, `epics.*`,
  `features.*`, `teams.*`, `tranche_teams.*`, `value_streams.*`, `value_stream_budgets.*`,
  `strategic_themes.*`, `pi_objectives.*`, `pi_risks.*`, `pi_confidence_votes.*`, `catalogues.*`.
- PMP: §8.4; `wbs_node`, `project_baseline`, `project_register_item`, `project_dependency`;
  `wbs.*`, `baselines.*`, `registers.*`, `project_dependencies.*`, `changes.request`, `pm.*`.
- Skills: `.claude/skills/{programme-manager,pmo-lead,programme-architect,solution-architect,project-manager,benefits-manager,delivery-unit,bdd-delivery,quality-manager,standards-author,business-analyst,programme-sync}`
  (with per-skill allowed-actions lists; tests `crates/actions/tests/harness_role_skills.rs`,
  `skill_allowlists.rs`).
- Architecture modelling skills: `.claude/skills/archimate-modeller`, `uml-modeller`,
  `bpmn-modeller`.

### Strategy/marketing machinery
- In conveyor: `migrations/0200_strategy_capability.sql` — `strategy_set` (L14: subject, positioning,
  icp, personas, messaging, `document_id`), `strategy_claim` (L51), `strategy_brand_fact` (L103),
  `strategy_brand_identity` (L129); actions `strategy.set_create|set_get|claim_add|claim_use|brand_identity_set`
  (`crates/actions/src/strategy.rs`; gates `strategy.claim.approve`, `strategy.brand_identity.approve`);
  plan `docs/plans/merqi/M8/strategy-capability.md`; starter capability `marketing` gains pattern
  `strategy.*` (`crates/store/src/provisioning.rs:78–87`).
- `migrations/0208_campaign_lead_sales.sql` — `campaign` (L13), `lead` (L46), `sales_transition`
  (L90); `campaign.create` (`crates/actions/src/campaign.rs`), `lead.capture|intake|qualify|handover*`,
  `sales.advance|approve`. Plus `0191_site_publish.sql` (`site.*`), `0192_lead_capture.sql`,
  `0193–0195` email, `0167_blog_evidence.sql` and `blog.*` (33 actions), `content.*`, `channels.*`,
  `youtube.*`. Media: `crates/actions/src/media.rs` (`media.*`), `crates/produce/blueprints`,
  `crates/analysis`, `crates/deck`, `apps/media` (`docs/plans/05-W2V-ABSORPTION.md`,
  `08-W2V-GAP-REGISTER.md`, `docs/plans/merqi/M0/briefs/M7-cutover-decommission.md`).
- Sibling repos: `merqi-site` (static hand-authored 8-locale site, Python build → committed `dist/`,
  nginx :8081; no database; no reference to conveyor); `marketing` (FastAPI outbound engine :8003,
  ~90 routes, owns Postgres `rmt_marketing` :5435 + Redis :6382, Twenty as system of record, Keycloak;
  no conveyor rows); `growth` (Twenty app/BFF over an Autonomy Control Service; no conveyor link);
  `w2v_orchestrator` (FastAPI :6300, own Postgres with RLS, Redis, MinIO; projects→deliverables→runs,
  16 blueprints) and `w2v_frontend` (SvelteKit Studio :6183).
- **Disjointness:** sibling repos never reference conveyor; conveyor's `strategy_set`, `campaign`,
  `lead` rows carry no `programme_id`/`portfolio_id`/`project_id`/`capability_id` columns — they link
  only to `document`, `approval`, `card`, `app_user` (`0200`, `0208`). D81/D82 place them as separate
  product applications/consumers. `docs/plans/merqi/V2-ROADMAP.md` (L70+) maps each merqi.nl motion
  stage to conveyor homes and records M8 as the strategy gap closure. M4 brief
  (`docs/plans/merqi/M0/briefs/M4-marketing-capability.md`) says campaigns "ride the existing
  Portfolio & plan destinations" — planned, not built.

### Strategy/vision documents
- `docs/plans/00-INDEX.md` (programme pack, capability envelope, M0/M2/M3–M8/W1/C1/C2/A1 rows).
- `docs/plans/architecture/programme-architecture.md`; `docs/plans/CAPABILITY-PROGRAMME-DOSSIER.md`;
  `docs/design/Program_Architecture_and_Benefits_Realization.md`;
  `docs/design/architecture/diagrams/programme-capability-map.mmd`, `outcome-chain.mmd`.
- merqi: `docs/plans/merqi/00-INDEX.md`, `V2-ROADMAP.md`, `M0-programme-registration.md`,
  `M0/{mandate,programme-brief,stakeholders,projects-dossier,owner-vision-coverage,blueprint-delta}.md`,
  `M1/{capability-inventory,disposition-register,benefit-baselines}.md`,
  `M2/{capability-map,architecture-design}.md`, `M8/strategy-capability.md`,
  `M0/briefs/{M3-sales-capability,M4-marketing-capability,M6-growth-and-twenty,M7-cutover-decommission}.md`.
- `docs/plans/web-presence.md`, `docs/plans/T9-architecture-capability.md`,
  `docs/plans/T20-org-charts-and-chain-of-command.md`, `docs/plans/P0-programme-definition.md`.


---

# ===== FILE: 03-sources/06-framework-application.md =====

# Sources → architecture: what is applied, what is proposed and what was not adopted

Companion to the source transcripts in this directory. It records which concepts from the supplied owner decks (D1 `01-deck-togaf-adm-non-agentic.md`, D2 `02-deck-adm-applied-architecture-capability.md`) and the article digest (`03-articles-digest.md`) the decision pack in `00-decisions/` already applies, which are follow-ups, and which were considered and not adopted. Dispositions in Table B and Table C were decided by the owner on **2026-12-19** (decision date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2b); they are recorded here and change no decided scope in `00-decisions/` beyond the owner's decisions.

## Method statement

TOGAF ADM is the framework of the supplied owner decks. The package uses ADM phase names and artefacts, but its normative profile is the repository's 30-kind / 11-relationship ArchiMate profile (`crates/domain/src/profile/archimate.rs`), so a concept is adopted only where it fits an existing artefact, row or profile kind/relationship — except where the owner decided on 2026-12-19 to extend the profile (Table B #7 `plateau`). Slide numbers are the PPTX slide numbers.

## Table A — Applied in the decisions

| Concept (source slide/section) | Where it is applied in `00-decisions/` | Note |
| --- | --- | --- |
| TOGAF ADM phases Preliminary, A–H and continuous Requirements Management (D1 S2–S7, S15, S41–S44; D2 S1–S7, S15) | `02` §4B ADM cycle table; `01` §4c Preliminary gate; `03` §6 | Phase gates reuse existing `architecture.*` families; C (Data) is strongest, D (Technology) is thin. Owner direction 2026-12-19 (R-06): Strategy (BMC/GTM etc.) + strategic architecture → TOGAF ADM A–E → project start request → MSP programme with SAFe projects; MSP/SAFe cover Phase F/G. |
| ADM artefacts in an `architecture_artifact` repository (D1 S45–S47; D2 S45) | `02` §4B artefact column; `03` §3.2 (`principles_catalog`); `02` C-U3 | Applied as typed artefact rows; the full taxonomy/metadata standard is now adopted (Table B #6). |
| Architecture Board approval and decision gates (D1 S11, S28; D2 S10–S11) | `02` §4A (Board approval row), C-19; O-6 `subject_kind='model'`; `01` §4c `board_decide` | Mechanics; charter/membership/Design Board adopted as a follow-up (Table B #5) on 2026-12-19. |
| Architecture compliance review and waiver record (D1 S13, S51; D2 S13) | `02` §4B Phase G row; `02` §4A; `01` P-U3 | One compliance level and waiver owner+date applied; six categories and PDCA cycle adopted as a follow-up (Table B #4) on 2026-12-19. |
| Architecture contracts: Statement of Architecture Work, Delivery contract, Request for Architecture Work (D1 S15–S16, S40; D2 S15–S16, S40) | `02` §4B Phase A/F/H rows; `02` §4A; `03` §3.3 | Applied as rows and gates; the usage agreement / Statement of Intent and Design Board adopted as a follow-up (Table B #5) on 2026-12-19. |
| Motivation/Strategy traceability and line of sight (articles §2, §3, §6; D1 S29–S31) | `03` §3.1 relation list; `02` §3b; `01` §2; C-U5 `benefits.trace` | Applied through the 30-kind/11-relationship graph. |
| Capability vs value stream; capability catalogue; per-capability maturity (articles §4–§6; D1 S59; D2 S59) | `02` §3a; `03` §3.3; `02` §7 risk rows | Applied; stages are `value_stream` elements with `meta.key='st-xx'`. Owner clarification 2026-12-19 (R-05/R-10): SAFe value stream = inside a project; ArchiMate value stream = enterprise/domain, BMC-linked — distinct concepts. |
| Capability-based planning chain and portfolio review (D1 S28, S37; D2 S28, S37) | `02` §4B planning chain; `02` §4A; `02` §5 | Applied as the planning/reporting spine. Owner direction 2026-12-19 (R-06): architecture capability uses TOGAF capability-based planning (assessment/roadmapping/plateaus) and decides the enterprise capabilities. |
| Viewpoints tailored to audiences; diagram keys (articles §2–§3; D1 S42; D2 S42) | `02` C-U7 viewpoint pack; `04` §6 | Partially applied: five diagram keys named in C-U7; Phase B views authored in `docs/architecture/conveyor-strategy/`. |
| Enterprise constraints modelled without a `constraint` kind (D1 S38; D2 S38) | `03` §3.1 (`requirement` tagged `meta.type='constraint'`) | Applied as a profile mapping; `constraint`/`restricts` remain out of profile. |
| Architecture principles (D1 S39; D2 S39) | `01` §2 (AP-01…AP-20), §4c, P-U1–P-U3; `03` §3.2 | Applied; the best-covered ADM area (Preliminary). |
| Business-layer architecture and BIZBOK mapping (articles §2, §3, §6; deck slides 4, 41–42, 58) | `BUSINESS-ARCHITECTURE.md`; `docs/architecture/conveyor-strategy/`; `05-model/BUSINESS-VIEWPOINTS.md` | **DECIDED 2026-12-19** (P-BA-01): adopt the Business layer by extending C-U9/C-U6; separate Phase B draft with 3 `artifact_type` rows via DB/migration (P-BA-08); model remains offline draft until the units land. |
| Plateau deliberately excluded from the model (articles §8; D1 S44) | `02` §7 risk table ("Standards cosplay / profile expansion"); `03` §3.1 | **Changed 2026-12-19** (Table B #7): owner decided to extend the profile with the `plateau` kind and transition/Implementation & Migration elements. |

## Table B — Follow-ups and gaps: owner dispositions (2026-12-19)

Every row was **PROPOSED** before 2026-12-19 and was decided by the owner on that date (decision
date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2b). Adoption as a follow-up means a
unit issue is opened; no follow-up is delivered by this package.

| # | Gap (source) | Meaning | Exists today in the pack | Owner disposition (2026-12-19) | Follow-up / note |
| --- | --- | --- | --- | --- | --- |
| 1 | RCDA solution-architecture decision cycle and runway (D1 S32, S33, S35, S44, S59; D2 S33, S35) | Decks pair TOGAF ADM (EA) with Risk and Cost Driven Architecture (SA); concerns backlog → research possible solutions → decide best-fit, repeated; architecture runway improvements alongside user features in product/sprint backlogs; architecture microcycle; solution increment. | Nothing in `00-decisions/`; only name overlap with `solution-architect`, C-02 and C-19. | **ADOPTED** — under C-02/C-19 (`P-BA-07`): decision cycle + architecture runway. | Unit and procedure map to be named in the follow-up unit. |
| 2 | 9-dimension architecture maturity model and development plan (D1 S2, S9, S19, S20–S23, S37; D2 S20–S23) | 0–5 scale (None…Measured); nine practice dimensions; Baseline/Stage 1/Stage 2 descriptions and milestones; project scope by maturity stage. | Only per-capability `maturity:{as_is,to_be}` 0–5 (`03` §3.3); no 9-dimension model or milestones. | **ADOPTED** — under Preliminary; deconflict with AS-06. | Author baseline/target, nine dimensions and milestones in the follow-up unit. |
| 3 | 7-category Architecture Skills Framework assessment (D1 S2, S9, S24–S26; D2 S24–S26) | Seven categories (General; Business and methods; Architecture; Programme/project management; General IT; Technical IT; Legal environment); maturity-stage assessment; role development paths/skills radar. | Nothing; `strategy-architect` (C-U7) is an agent skill, not this framework. | **ADOPTED** — under Preliminary beside the maturity model. | Author the 7-category assessment, maturity-stage mapping and role development paths. |
| 4 | Six compliance categories and waiver/risk-acceptance/PDCA cycle (D1 S13, S18, S51; D2 S13) | Categories Irrelevant, Consistent, Compliant, Conformant, Fully Conformant, Non-conformant; formal review; waiver approval and reassessment; Plan–Do–Check–Act; asset owner accepts risk; review calendar. | `architecture_compliance_review` (one level) and `architecture_waiver` (owner + review date); no categories, PDCA or calendar. | **ADOPTED** — in C-19/C-02 (`P-BA-06`). | Map the six categories to the review level; add waiver reassessment/PDCA. |
| 5 | Board charter, Design Board and full contract chain (D1 S11, S15–S16, S40; D2 S15–S16, S40) | Board membership/charter/triggers/decision limits; Design Board approves solution architectures; SoAW → delivery contract → usage agreement/Statement of Intent → Request for Architecture Work. | SoAW, `delivery_contract`, `request_for_architecture`; Board `board_decide`; C-U3. No charter, Design Board, Statement of Intent or Lean Canvas. | **ADOPTED** — in C-19/C-02/C-U3 (`P-BA-06`): Board charter, Design Board, full contract chain. | Do not invent charter text; author in the governance follow-up. |
| 6 | TOGAF artifact taxonomy and metadata standard (D1 S45–S47, S58; D2 S45, S58) | Chart of catalogs, matrices, core and extension diagrams by phase/domain; common and artifact-specific metadata; three-level repositories and reuse. | `architecture_artifact` rows/entries/links, `artifact_type`, named artefacts; no taxonomy names, metadata standard or reuse policy. | **ADOPTED — taxonomy + metadata**: the full TOGAF chart is the required artefact inventory and the metadata standard is mandatory in C-02/C-U3. | Author metadata fields and the taxonomy reference in the follow-up unit. |
| 7 | Plateau, roadmap and transition scenarios (articles §8, §2, §6; D1 S44) | Plateau = stable state for a period aggregating elements/relationships; sub-plateau time alignment; alternative transition scenarios; increments/releases; Implementation & Migration elements. | `plateau` kind deferred by the profile guardrail; `plateau-plan.md` and artefact field names only. | **ADOPTED — extend the profile** with the `plateau` kind and transition/Implementation & Migration elements; model plateaus in ArchiMate. | Profile change (`crates/domain/src/profile/archimate.rs`) and model update in the follow-up unit. |
| 8 | Architecture KPI set (D1 S49; D2 S49) | Objective; 8 critical success factors; 7 example indicators; for each KPI indicator, frequency, method and target. | Only C-19 refusal counts and G-07 coverage; no KPI set. | **ADOPTED** — follow-up under C-07/C-19/C-20 (`P-BA-05`). | No targets invented in this pack. |
| 9 | Capability heat-map assessment (articles §4, §5) | Heat map colour = rolled-up IT run+change cost; line width = weighted strategic importance; assessment criteria (efficiency, priority, complexity, maturity, strategic importance, adaptability); five-step method. | Capability catalogue C-01…C-22 with maturity/owner/consumer and value streams/goals/principles; no heat map or criteria. | **ADOPTED** — follow-up under C-07/C-19/C-20 (`P-BA-05`). | Fund cost/importance data; author criteria in the follow-up unit. |
| 10 | Business-layer elements and BIZBOK mappings beyond value stream (articles §6, §3) | Business Actor/Role/Process/Function/Service/Object; Organization/Business Unit → Business Actor; Business Process realizes Value Stream stage; Business Function realizes Capability; Application Process performed by Application Component; Value Stream as whole value chain. | `BUSINESS-ARCHITECTURE.md`; `docs/architecture/conveyor-strategy/` (162-element Phase B model, 21 active BS, 14 BF, 19 BP, 21 BO, 314 relationships, 5 views); programme model (C-U9) lists Motivation + Strategy only. | **ADOPTED** — extend C-U9/C-U6 with the Business layer (`P-BA-01`); separate Phase B draft and DB-created `artifact_type` rows (`P-BA-08`). | Follow-up unit; no live publish/hash until C-U9/C-U6. |

## Table C — Considered concepts: owner dispositions (2026-12-19)

The owner adopted every concept below. Adoption as a follow-up means a unit issue is opened;
nothing here is delivered by this package.

| Concept (source) | Original reason not adopted | Disposition (2026-12-19) |
| --- | --- | --- |
| Business Model Canvas by planning horizon (D1 S55; D2 S55; articles §4) | A strategy-workshop tool, not an architecture artefact or profile concept; no owner decision to author canvases. | **ADOPTED** — author the Business Model Canvas by planning horizon as a follow-up. |
| Three-horizon planning (D1 S54; D2 S54) | Workshop framing; tranches and the planning chain already carry sequencing. | **ADOPTED** — as a follow-up. |
| SWOT and Balanced Scorecard (articles §3) | Standard strategy inputs, neither modelled nor requested. | **ADOPTED** — as a follow-up (with three-horizon). |
| Strategic-workshop sequence (D1 S52–S56; D2 S52–S56) | A facilitated exercise, not a decision artefact; notes blank in the deck. | **ADOPTED** — author the workshop sequence as a follow-up. |
| Enterprise Continuum: ABB, SBB, deployed solutions (articles §7) | Abstraction framework with no mapping to the 30 kinds/11 relationships; `architecture_artifact` rows carry deliverables instead. | **ADOPTED** — as a follow-up (with industry templates). |
| Industry capability templates — BIAN, Business Architecture Guild (articles §5) | External reference libraries; the C-01…C-22 catalogue is the decided vocabulary. | **ADOPTED** — as reference/templates in the follow-up. |
| Model-maximalism critique and relationship-discipline advice (articles §2, §3, §6) | Guidance rather than a concept; the pack already uses a lean guardrail (AP-09 zero-use, `02` §7 "Catalogue bloat / executive wallpaper", profile-scoped claim). | Not a concept; guidance stands. |


---

# ===== FILE: 05-model/BUSINESS-VIEWPOINTS.md =====

# DRAFT — Business-layer viewpoints (conveyor Phase B)

**Status:** DRAFT model, owner-decided 2026-12-19 (`P-BA-01…P-BA-08`; `../DECISION-REGISTER.md` §2a); mirrors `docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (162 elements, 314 relationships, 5 views; Phase B model, not published, no content_hash). Mermaid node ids drop the hyphen (`BA-01` -> `ba01`); every label starts with its canonical ID. Relationship labels are the model kind; the model direction is `source -> target` (`realization` realizer -> realized; `serving` provider -> consumer; `assignment` holder -> held; `access` user -> object; `triggering` predecessor -> successor; `composition` whole -> part; `flow` sequence).

**Source:** `BUSINESS-ARCHITECTURE.md`; `00-decisions/02` §3, §3b, §4B; `SPEC V2 §0.1`, `§4.7`, `§8.1`, `§8.3`, `§10.3`; `prior §3.10`; `service-catalogue`; `capability-model`.

**Legend.** Business layer: actor, role, process, function, service, object. Strategy reference slice: capabilities C-01..C-10, C-12..C-22 (C-11 DEFERRED and absent), value streams VS-01..VS-03, stages ST-01..ST-14 (ST-14 deferred).

### **(a) Business capability map by the 7 canonical domains** (`00-decisions/02` §3, §3a; 21 active; C-11 Sales DEFERRED, absent).



```mermaid
flowchart LR
  subgraph deliveryoperationsDeliveryoperations["delivery_operations (Delivery & operations)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c09["C-09 Software delivery and operations"]
  end
  subgraph marketcontentMarketcontent["market_content (Market & content)"]
  c10["C-10 Marketing"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  end
  subgraph measurementdataMeasurementdata["measurement_data (Measurement & data)"]
  c07["C-07 Measurement and improvement"]
  c16["C-16 Knowledge and memory"]
  c22["C-22 Data architecture and ownership"]
  end
  subgraph organisationgovernanceOrganisationgovernance["organisation_governance (Organisation & governance)"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  end
  subgraph platformtoolsPlatformtools["platform_tools (Platform & tools)"]
  c08["C-08 Tool governance"]
  c17["C-17 Agent integration"]
  end
  subgraph programmebenefitsProgrammebenefits["programme_benefits (Programme & benefits)"]
  c01["C-01 Portfolio and programme management"]
  c21["C-21 Benefits realisation management"]
  end
  subgraph strategyarchitectureStrategyarchitecture["strategy_architecture (Strategy & architecture)"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  end
```

### **(b) Business service → capability realization** (`BUSINESS-ARCHITECTURE.md` §6; 21 active BS; BS-11 deferred/excluded). Arrows are `service -[realization]-> capability`.



```mermaid
flowchart LR
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  end
  subgraph Capabilities["Capabilities"]
  c01["C-01 Portfolio and programme management"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  c07["C-07 Measurement and improvement"]
  c08["C-08 Tool governance"]
  c09["C-09 Software delivery and operations"]
  c10["C-10 Marketing"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  c16["C-16 Knowledge and memory"]
  c17["C-17 Agent integration"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  c21["C-21 Benefits realisation management"]
  c22["C-22 Data architecture and ownership"]
  end
  bs01 -->|realization| c01
  bs02 -->|realization| c02
  bs03 -->|realization| c03
  bs04 -->|realization| c04
  bs05 -->|realization| c05
  bs06 -->|realization| c06
  bs07 -->|realization| c07
  bs08 -->|realization| c08
  bs09 -->|realization| c09
  bs10 -->|realization| c10
  bs12 -->|realization| c12
  bs13 -->|realization| c13
  bs14 -->|realization| c14
  bs15 -->|realization| c15
  bs16 -->|realization| c16
  bs17 -->|realization| c17
  bs18 -->|realization| c18
  bs19 -->|realization| c19
  bs20 -->|realization| c20
  bs21 -->|realization| c21
  bs22 -->|realization| c22
```

### **(c) Business actor → business role assignment** (`BUSINESS-ARCHITECTURE.md` §3; BA-01..BA-11 grounded from SH-01..SH-08, tenants, governance bodies and the owner; external systems are not business actors). Arrows are `actor -[assignment]-> role`.



```mermaid
flowchart LR
  subgraph Businessactors["Business actors"]
  ba01["BA-01 Tenant nonagentic"]
  ba02["BA-02 Tenant AHTAPol"]
  ba03["BA-03 Tenant w2v"]
  ba04["BA-04 Programme owner (the owner)"]
  ba05["BA-05 Sponsoring group"]
  ba06["BA-06 Programme Board"]
  ba07["BA-07 Architecture Board"]
  ba08["BA-08 Programme office / PMO and governance seats"]
  ba09["BA-09 Delivery teams and agent sessions"]
  ba10["BA-10 Operations / on-call"]
  ba11["BA-11 Marketing/sales staff and product-application audiences"]
  end
  subgraph Businessroles["Business roles"]
  br01["BR-01 SRO (sponsoring group)"]
  br02["BR-02 Business change manager (BCM)"]
  br03["BR-03 Programme manager"]
  br04["BR-04 Programme architect"]
  br05["BR-05 PMO lead"]
  br06["BR-06 Quality manager"]
  br07["BR-07 Project manager"]
  br08["BR-08 Kanban coach"]
  br09["BR-09 Kata owner"]
  br10["BR-10 Operations / on-call engineer"]
  br11["BR-11 Implementer / bound job"]
  br12["BR-12 Accountable seat (RACI A)"]
  br13["BR-13 Position holder / tenant seat holder"]
  br14["BR-14 Independent approver (dual control)"]
  br15["BR-15 Meeting chair"]
  br16["BR-16 Architecture Board chair"]
  br17["BR-17 Architecture Board member"]
  br18["BR-18 Benefit owner"]
  br19["BR-19 Data owner / steward"]
  br20["BR-20 Toolkit owner (per service)"]
  br21["BR-21 Knowledge owner"]
  br22["BR-22 Channel owner / A1 agent-integration seat"]
  br23["BR-23 Release manager / release gate"]
  br24["BR-24 Development job"]
  br25["BR-25 Strategy architect (PROPOSED, C-U7 skill)"]
  br26["BR-26 M4 marketing accountable seat"]
  br27["BR-27 Content production seats (M5A/M5T/M5V/ASSET)"]
  br28["BR-28 Content analysis seat (M5B)"]
  br29["BR-29 Website review seat (M5C)"]
  br30["BR-30 Web presence seat (W1)"]
  br31["BR-31 Sponsoring Group seat"]
  br32["BR-32 Programme Board seat"]
  br33["BR-33 PM job (meta-job)"]
  br34["BR-34 Asset owner (waiver accepting owner)"]
  br35["BR-35 Incident commander"]
  br36["BR-36 Solution architect"]
  br37["BR-37 Business analyst"]
  br38["BR-38 Owner (decision record signatory)"]
  end
  ba01 -->|assignment| br13
  ba02 -->|assignment| br13
  ba03 -->|assignment| br13
  ba04 -->|assignment| br38
  ba05 -->|assignment| br01
  ba05 -->|assignment| br02
  ba05 -->|assignment| br31
  ba06 -->|assignment| br32
  ba07 -->|assignment| br16
  ba07 -->|assignment| br17
  ba07 -->|assignment| br34
  ba08 -->|assignment| br02
  ba08 -->|assignment| br03
  ba08 -->|assignment| br04
  ba08 -->|assignment| br05
  ba08 -->|assignment| br06
  ba08 -->|assignment| br19
  ba08 -->|assignment| br25
  ba09 -->|assignment| br11
  ba09 -->|assignment| br14
  ba09 -->|assignment| br24
  ba09 -->|assignment| br36
  ba09 -->|assignment| br37
  ba10 -->|assignment| br10
  ba10 -->|assignment| br23
  ba10 -->|assignment| br35
  ba11 -->|assignment| br26
  ba11 -->|assignment| br27
  ba11 -->|assignment| br28
  ba11 -->|assignment| br29
  ba11 -->|assignment| br30
```

### **(d) Functional decomposition**: business functions realize capabilities (BF -> C) and business processes realize services (BP -> BS). (`BUSINESS-ARCHITECTURE.md` §7, §8).



```mermaid
flowchart LR
  subgraph Businessfunctions["Business functions"]
  bf01["BF-01 Strategy and architecture design"]
  bf02["BF-02 Architecture governance and compliance"]
  bf03["BF-03 Programme, portfolio and capability planning"]
  bf04["BF-04 Benefits realisation management"]
  bf05["BF-05 Project delivery management"]
  bf06["BF-06 Work-package delivery"]
  bf07["BF-07 Decision and accountability management"]
  bf08["BF-08 Measurement and improvement"]
  bf09["BF-09 Tool governance"]
  bf10["BF-10 Software delivery and operations"]
  bf11["BF-11 Marketing and market content"]
  bf12["BF-12 Knowledge and memory"]
  bf13["BF-13 Agent integration"]
  bf14["BF-14 Data architecture and ownership"]
  end
  subgraph Capabilities["Capabilities"]
  c01["C-01 Portfolio and programme management"]
  c02["C-02 Enterprise architecture design (ADM)"]
  c03["C-03 Project delivery"]
  c04["C-04 Work-package completion"]
  c05["C-05 Decision forums"]
  c06["C-06 Accountability assignment (RACI)"]
  c07["C-07 Measurement and improvement"]
  c08["C-08 Tool governance"]
  c09["C-09 Software delivery and operations"]
  c10["C-10 Marketing"]
  c12["C-12 Content production"]
  c13["C-13 Content analysis"]
  c14["C-14 Website review and redesign"]
  c15["C-15 Web presence"]
  c16["C-16 Knowledge and memory"]
  c17["C-17 Agent integration"]
  c18["C-18 Strategy and motivation modelling"]
  c19["C-19 Architecture governance and compliance"]
  c20["C-20 Capability-based planning"]
  c21["C-21 Benefits realisation management"]
  c22["C-22 Data architecture and ownership"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  end
  bf01 -->|realization| c02
  bf01 -->|realization| c18
  bf02 -->|realization| c19
  bf03 -->|realization| c01
  bf03 -->|realization| c20
  bf04 -->|realization| c21
  bf05 -->|realization| c03
  bf06 -->|realization| c04
  bf07 -->|realization| c05
  bf07 -->|realization| c06
  bf08 -->|realization| c07
  bf09 -->|realization| c08
  bf10 -->|realization| c09
  bf11 -->|realization| c10
  bf11 -->|realization| c12
  bf11 -->|realization| c13
  bf11 -->|realization| c14
  bf11 -->|realization| c15
  bf12 -->|realization| c16
  bf13 -->|realization| c17
  bf14 -->|realization| c22
  bp01 -->|realization| bs01
  bp01 -->|realization| bs20
  bp01 -->|realization| bs21
  bp02 -->|realization| bs02
  bp02 -->|realization| bs18
  bp03 -->|realization| bs19
  bp04 -->|realization| bs20
  bp04 -->|realization| bs01
  bp05 -->|realization| bs03
  bp06 -->|realization| bs04
  bp07 -->|realization| bs09
  bp08 -->|realization| bs05
  bp09 -->|realization| bs06
  bp10 -->|realization| bs01
  bp10 -->|realization| bs21
  bp11 -->|realization| bs21
  bp12 -->|realization| bs07
  bp13 -->|realization| bs08
  bp14 -->|realization| bs16
  bp15 -->|realization| bs10
  bp15 -->|realization| bs18
  bp16 -->|realization| bs10
  bp16 -->|realization| bs12
  bp16 -->|realization| bs13
  bp16 -->|realization| bs14
  bp16 -->|realization| bs15
  bp17 -->|realization| bs09
  bp18 -->|realization| bs17
  bp19 -->|realization| bs22
  bs01 -->|realization| c01
  bs02 -->|realization| c02
  bs03 -->|realization| c03
  bs04 -->|realization| c04
  bs05 -->|realization| c05
  bs06 -->|realization| c06
  bs07 -->|realization| c07
  bs08 -->|realization| c08
  bs09 -->|realization| c09
  bs10 -->|realization| c10
  bs12 -->|realization| c12
  bs13 -->|realization| c13
  bs14 -->|realization| c14
  bs15 -->|realization| c15
  bs16 -->|realization| c16
  bs17 -->|realization| c17
  bs18 -->|realization| c18
  bs19 -->|realization| c19
  bs20 -->|realization| c20
  bs21 -->|realization| c21
  bs22 -->|realization| c22
```

### **(e) Value streams/stages → business processes**: VS composes ST; ST flows; BP realizes ST (`BUSINESS-ARCHITECTURE.md` §5, §8). ST-14 Sales and its processes are DEFERRED; no active process maps to ST-14.



```mermaid
flowchart LR
  subgraph Valuestreamsandstages["Value streams and stages"]
  vs01["VS-01 Concept-to-realized-benefit"]
  vs02["VS-02 Telemetry-to-configuration improvement (CMMI-5 loop)"]
  vs03["VS-03 Brief-to-published campaign/site"]
  st01["ST-01 Strategy"]
  st02["ST-02 Tactical architecture"]
  st03["ST-03 Project execution"]
  st04["ST-04 Work-package completion"]
  st05["ST-05 Detect/escalate"]
  st06["ST-06 Diagnose"]
  st07["ST-07 Change"]
  st08["ST-08 Measure & adopt"]
  st09["ST-09 Strategy + brand set"]
  st10["ST-10 Prospecting/reconnaissance"]
  st11["ST-11 Content plan & production"]
  st12["ST-12 Placement & demand"]
  st13["ST-13 Lead qualification & handover"]
  st14["ST-14 Sales (deferred)"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  vs01 -->|composition| st01
  vs01 -->|composition| st02
  vs01 -->|composition| st03
  vs01 -->|composition| st04
  vs02 -->|composition| st05
  vs02 -->|composition| st06
  vs02 -->|composition| st07
  vs02 -->|composition| st08
  vs03 -->|composition| st09
  vs03 -->|composition| st10
  vs03 -->|composition| st11
  vs03 -->|composition| st12
  vs03 -->|composition| st13
  vs03 -->|composition| st14
  st01 -->|flow| st02
  st02 -->|flow| st03
  st03 -->|flow| st04
  st05 -->|flow| st06
  st06 -->|flow| st07
  st07 -->|flow| st08
  st09 -->|flow| st10
  st10 -->|flow| st11
  st11 -->|flow| st12
  st12 -->|flow| st13
  st13 -->|flow| st14
  bp01 -->|realization| st01
  bp02 -->|realization| st02
  bp03 -->|realization| st02
  bp04 -->|realization| st01
  bp04 -->|realization| st02
  bp05 -->|realization| st03
  bp06 -->|realization| st04
  bp07 -->|realization| st04
  bp07 -->|realization| st07
  bp08 -->|realization| st03
  bp09 -->|realization| st03
  bp10 -->|realization| st01
  bp11 -->|realization| st01
  bp11 -->|realization| st04
  bp12 -->|realization| st05
  bp12 -->|realization| st06
  bp12 -->|realization| st07
  bp12 -->|realization| st08
  bp13 -->|realization| st04
  bp14 -->|realization| st04
  bp14 -->|realization| st06
  bp15 -->|realization| st09
  bp16 -->|realization| st09
  bp16 -->|realization| st10
  bp16 -->|realization| st11
  bp16 -->|realization| st12
  bp16 -->|realization| st13
  bp17 -->|realization| st07
  bp18 -->|realization| st04
  bp19 -->|realization| st02
  bp19 -->|realization| st08
```

### **(f) Business processes → business objects (access)** (`BUSINESS-ARCHITECTURE.md` §8, §9). Arrows are `process -[access]-> object`. Business objects are held in the existing record tables (no second store).



```mermaid
flowchart LR
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  subgraph Businessobjects["Business objects"]
  bo01["BO-01 Portfolio, programme and tranche"]
  bo02["BO-02 WBS, baseline, register and dependency"]
  bo03["BO-03 Benefit profile, link and transition"]
  bo04["BO-04 Work-package specification and card"]
  bo05["BO-05 Run, step and approval"]
  bo06["BO-06 Evidence and proof"]
  bo07["BO-07 Architecture artifact"]
  bo08["BO-08 Architecture contract, compliance review and waiver"]
  bo09["BO-09 Model, element, relationship and view"]
  bo10["BO-10 Governance body, meeting and decision"]
  bo11["BO-11 Position, authority, delegation and RACI"]
  bo12["BO-12 Capability, domain and value-stream catalogue"]
  bo13["BO-13 Strategy set, claim and brand identity"]
  bo14["BO-14 Campaign, lead and sales transition"]
  bo15["BO-15 Tool, toolkit, binding and tool call"]
  bo16["BO-16 Procedure, knowledge pack and lesson"]
  bo17["BO-17 Document and content asset"]
  bo18["BO-18 Data entity catalogue and ownership record"]
  bo19["BO-19 Governed programme definition document"]
  bo20["BO-20 Incident and runbook record"]
  bo21["BO-21 Metric, eval and benchmark record"]
  end
  bp01 -->|access| bo01
  bp01 -->|access| bo03
  bp01 -->|access| bo19
  bp01 -->|access| bo12
  bp02 -->|access| bo07
  bp02 -->|access| bo08
  bp02 -->|access| bo09
  bp02 -->|access| bo12
  bp02 -->|access| bo18
  bp03 -->|access| bo07
  bp03 -->|access| bo08
  bp03 -->|access| bo10
  bp04 -->|access| bo12
  bp04 -->|access| bo01
  bp04 -->|access| bo03
  bp05 -->|access| bo02
  bp05 -->|access| bo01
  bp06 -->|access| bo04
  bp06 -->|access| bo05
  bp06 -->|access| bo06
  bp07 -->|access| bo04
  bp07 -->|access| bo05
  bp07 -->|access| bo06
  bp08 -->|access| bo10
  bp08 -->|access| bo11
  bp09 -->|access| bo11
  bp10 -->|access| bo01
  bp10 -->|access| bo03
  bp10 -->|access| bo02
  bp11 -->|access| bo03
  bp11 -->|access| bo19
  bp11 -->|access| bo21
  bp12 -->|access| bo21
  bp12 -->|access| bo06
  bp13 -->|access| bo15
  bp13 -->|access| bo06
  bp14 -->|access| bo16
  bp14 -->|access| bo17
  bp15 -->|access| bo13
  bp16 -->|access| bo13
  bp16 -->|access| bo14
  bp16 -->|access| bo17
  bp17 -->|access| bo20
  bp17 -->|access| bo06
  bp18 -->|access| bo05
  bp18 -->|access| bo06
  bp19 -->|access| bo18
```

### **(g) Role → business process assignment (accountability at the process surface)** (`BUSINESS-ARCHITECTURE.md` §3, §8). Arrows are `role -[assignment]-> process`. Unknown RACI C/I cells remain GAP in the document.



```mermaid
flowchart LR
  subgraph Businessroles["Business roles"]
  br01["BR-01 SRO (sponsoring group)"]
  br02["BR-02 Business change manager (BCM)"]
  br03["BR-03 Programme manager"]
  br04["BR-04 Programme architect"]
  br05["BR-05 PMO lead"]
  br06["BR-06 Quality manager"]
  br07["BR-07 Project manager"]
  br08["BR-08 Kanban coach"]
  br09["BR-09 Kata owner"]
  br10["BR-10 Operations / on-call engineer"]
  br11["BR-11 Implementer / bound job"]
  br12["BR-12 Accountable seat (RACI A)"]
  br13["BR-13 Position holder / tenant seat holder"]
  br14["BR-14 Independent approver (dual control)"]
  br15["BR-15 Meeting chair"]
  br16["BR-16 Architecture Board chair"]
  br17["BR-17 Architecture Board member"]
  br18["BR-18 Benefit owner"]
  br19["BR-19 Data owner / steward"]
  br20["BR-20 Toolkit owner (per service)"]
  br21["BR-21 Knowledge owner"]
  br22["BR-22 Channel owner / A1 agent-integration seat"]
  br23["BR-23 Release manager / release gate"]
  br24["BR-24 Development job"]
  br25["BR-25 Strategy architect (PROPOSED, C-U7 skill)"]
  br26["BR-26 M4 marketing accountable seat"]
  br27["BR-27 Content production seats (M5A/M5T/M5V/ASSET)"]
  br28["BR-28 Content analysis seat (M5B)"]
  br29["BR-29 Website review seat (M5C)"]
  br30["BR-30 Web presence seat (W1)"]
  br31["BR-31 Sponsoring Group seat"]
  br32["BR-32 Programme Board seat"]
  br33["BR-33 PM job (meta-job)"]
  br34["BR-34 Asset owner (waiver accepting owner)"]
  br35["BR-35 Incident commander"]
  br36["BR-36 Solution architect"]
  br37["BR-37 Business analyst"]
  br38["BR-38 Owner (decision record signatory)"]
  end
  subgraph Businessprocesses["Business processes"]
  bp01["BP-01 Strategy, portfolio and tranche definition"]
  bp02["BP-02 Architecture development (ADM) cycle"]
  bp03["BP-03 Architecture governance, compliance and waiver"]
  bp04["BP-04 Capability-based planning and portfolio review"]
  bp05["BP-05 Project chartering, baseline and closure"]
  bp06["BP-06 Delivery-item completion"]
  bp07["BP-07 Software delivery, release and rollback"]
  bp08["BP-08 Decision forum sitting"]
  bp09["BP-09 Position, authority and RACI assignment"]
  bp10["BP-10 Tranche review and continuation decision"]
  bp11["BP-11 Benefits baseline, transition and realisation"]
  bp12["BP-12 Measurement, coach and kata improvement loop"]
  bp13["BP-13 Tool governance and broker invocation"]
  bp14["BP-14 Knowledge query, lesson and memory promotion"]
  bp15["BP-15 Strategy and brand set authoring and approval"]
  bp16["BP-16 Campaign, content, publication and lead qualification"]
  bp17["BP-17 Incident, runbook and postmortem response"]
  bp18["BP-18 Agent task execution through MCP"]
  bp19["BP-19 Data architecture and ownership governance"]
  end
  br01 -->|assignment| bp01
  br01 -->|assignment| bp10
  br02 -->|assignment| bp11
  br02 -->|assignment| bp10
  br02 -->|assignment| bp01
  br03 -->|assignment| bp01
  br03 -->|assignment| bp04
  br03 -->|assignment| bp10
  br04 -->|assignment| bp02
  br04 -->|assignment| bp03
  br04 -->|assignment| bp04
  br04 -->|assignment| bp15
  br04 -->|assignment| bp19
  br05 -->|assignment| bp02
  br06 -->|assignment| bp12
  br07 -->|assignment| bp05
  br08 -->|assignment| bp12
  br09 -->|assignment| bp12
  br10 -->|assignment| bp17
  br10 -->|assignment| bp07
  br11 -->|assignment| bp06
  br12 -->|assignment| bp09
  br12 -->|assignment| bp08
  br13 -->|assignment| bp09
  br14 -->|assignment| bp03
  br14 -->|assignment| bp06
  br15 -->|assignment| bp08
  br16 -->|assignment| bp03
  br16 -->|assignment| bp08
  br17 -->|assignment| bp03
  br17 -->|assignment| bp08
  br18 -->|assignment| bp11
  br19 -->|assignment| bp19
  br20 -->|assignment| bp13
  br21 -->|assignment| bp14
  br22 -->|assignment| bp18
  br23 -->|assignment| bp07
  br24 -->|assignment| bp07
  br25 -->|assignment| bp02
  br25 -->|assignment| bp15
  br26 -->|assignment| bp15
  br26 -->|assignment| bp16
  br27 -->|assignment| bp16
  br28 -->|assignment| bp16
  br29 -->|assignment| bp16
  br30 -->|assignment| bp16
  br31 -->|assignment| bp01
  br31 -->|assignment| bp10
  br32 -->|assignment| bp01
  br32 -->|assignment| bp10
  br33 -->|assignment| bp05
  br34 -->|assignment| bp03
  br35 -->|assignment| bp17
  br36 -->|assignment| bp02
  br37 -->|assignment| bp01
  br37 -->|assignment| bp02
  br38 -->|assignment| bp01
  br38 -->|assignment| bp10
```

### **(h) Business services → consumer actors (serving)** (`BUSINESS-ARCHITECTURE.md` §6). Arrows are `service -[serving]-> actor` (provider -> consumer). BS-17 serves the external agent platform (R-E01), an external system not modelled as a business actor, so no serving edge is drawn for it.



```mermaid
flowchart LR
  subgraph Businessservices["Business services"]
  bs01["BS-01 Portfolio and programme management"]
  bs02["BS-02 Enterprise architecture design (ADM)"]
  bs03["BS-03 Project delivery"]
  bs04["BS-04 Work-package completion"]
  bs05["BS-05 Decision forums"]
  bs06["BS-06 Accountability assignment (RACI)"]
  bs07["BS-07 Measurement and improvement"]
  bs08["BS-08 Tool governance"]
  bs09["BS-09 Software delivery and operations"]
  bs10["BS-10 Marketing"]
  bs12["BS-12 Content production"]
  bs13["BS-13 Content analysis"]
  bs14["BS-14 Website review and redesign"]
  bs15["BS-15 Web presence"]
  bs16["BS-16 Knowledge and memory"]
  bs17["BS-17 Agent integration"]
  bs18["BS-18 Strategy and motivation modelling"]
  bs19["BS-19 Architecture governance and compliance"]
  bs20["BS-20 Capability-based planning"]
  bs21["BS-21 Benefits realisation management"]
  bs22["BS-22 Data architecture and ownership"]
  end
  subgraph Consumers["Consumers"]
  ba01["BA-01 Tenant nonagentic"]
  ba02["BA-02 Tenant AHTAPol"]
  ba03["BA-03 Tenant w2v"]
  ba04["BA-04 Programme owner (the owner)"]
  ba05["BA-05 Sponsoring group"]
  ba06["BA-06 Programme Board"]
  ba07["BA-07 Architecture Board"]
  ba08["BA-08 Programme office / PMO and governance seats"]
  ba09["BA-09 Delivery teams and agent sessions"]
  ba10["BA-10 Operations / on-call"]
  ba11["BA-11 Marketing/sales staff and product-application audiences"]
  end
  bs01 -->|serving| ba04
  bs01 -->|serving| ba05
  bs01 -->|serving| ba08
  bs02 -->|serving| ba07
  bs02 -->|serving| ba08
  bs03 -->|serving| ba08
  bs03 -->|serving| ba09
  bs04 -->|serving| ba09
  bs05 -->|serving| ba06
  bs05 -->|serving| ba07
  bs05 -->|serving| ba08
  bs06 -->|serving| ba08
  bs07 -->|serving| ba08
  bs07 -->|serving| ba09
  bs08 -->|serving| ba08
  bs08 -->|serving| ba09
  bs09 -->|serving| ba09
  bs09 -->|serving| ba10
  bs10 -->|serving| ba11
  bs12 -->|serving| ba11
  bs13 -->|serving| ba11
  bs14 -->|serving| ba11
  bs15 -->|serving| ba11
  bs16 -->|serving| ba08
  bs16 -->|serving| ba09
  bs18 -->|serving| ba07
  bs18 -->|serving| ba08
  bs19 -->|serving| ba07
  bs19 -->|serving| ba08
  bs20 -->|serving| ba04
  bs20 -->|serving| ba05
  bs20 -->|serving| ba08
  bs21 -->|serving| ba04
  bs21 -->|serving| ba05
  bs21 -->|serving| ba08
  bs22 -->|serving| ba07
  bs22 -->|serving| ba08
```

---

**Related files.** Profile-legal model and bindings: `docs/architecture/conveyor-strategy/` (manifest, `models/business_hld.archimate.json`, `artefacts/business_capability_map.json`; four unbound draft views listed in the project README). Check: `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`. Motivation/Strategy model and existing 6 viewpoints: `05-model/conveyor-target.archimate.json`, `05-model/VIEWPOINTS.md`.


---

# ===== FILE: 05-model/README.md =====

# DRAFT — conveyor target Motivation & Strategy ArchiMate model and viewpoints

**Status:** DRAFT machine-readable input to delivery unit **C-U9** ("Publish programme
Motivation/Strategy model core", Wave 2). It is **not a published artefact**: no `content_hash`, no
`model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no database row. The owner signed all
package decisions on 2026-12-19 (decision date and adoption date 2026-12-19; `../DECISION-REGISTER.md`);
this directory stays an offline draft until C-U9 picks it up and publishes the programme model.

## Files

| File | What it is |
|---|---|
| `conveyor-target.archimate.json` | DRAFT ArchiMate 3.2 model (`model-artefacts/v1`, `language="archimate"`, `language_version="3.2"`, `phase_code="a"`): 143 elements, 141 relationships, 4 `archimate_view` objects |
| `check_model.py` | Offline stdlib Python checker (`python3 05-model/check_model.py`; exit 0 = PASS, exit 1 = errors). Optional path argument; default is `conveyor-target.archimate.json` beside the script |
| `VIEWPOINTS.md` | 6 Mermaid viewpoints with legend and source lines: (a) Motivation overview, (b) Strategy capability map by the 7 domains, (c) value streams and stages, (d) outcome/benefit chain GO/OUT, (e) roadmap waves 1–4, (f) TOGAF ADM governance cycle with GAPs |
| `README.md` | This scope, verification, non-goals, gaps and provenance statement |

**Phase B business model companion (separate source of record):** `docs/architecture/conveyor-strategy/` (manifest, `models/business_hld.archimate.json`, one artefact binding `business_capability_map` plus four unbound draft views, README) and the Mermaid viewpoints in `BUSINESS-VIEWPOINTS.md`. It is checked by `scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY` and `05-model/check_business_model.py`.

## Scope and model contents

One DRAFT Motivation + Strategy graph for the **conveyor programme**, using only the
`conveyor-archimate-3.2-v1` profile (`crates/domain/src/profile/archimate.rs`: 30 element kinds,
11 relationship kinds). No new element kind, no new table, no second store.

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
| Outcomes | `out-04`, `out-05`, `out-07`, `out-10` | `outcome` | 4 | labels from the documented chains only (see OUT gaps below) |

Every element also carries `meta.key` (its stable key), `meta.id` (the canonical uppercase ID) and
documentation. Capability elements carry `meta.domain` (one of the 7 L1 default domain codes) and
`meta.domain_label`; the capability trace columns of `00-decisions/02-capability-catalogue-decision.md`
§3b are stored as `meta.value_streams`, `meta.stages`, `meta.goals`, `meta.principles`,
`meta.outcomes` (no ArchiMate edge is invented for them). C-11 is absent from every list and from
the model.

**Relationships (141) — only profile kinds and only edges supported by a source line:**

| Kind | Count | Pairs / source |
|---|---|---|
| `influence` | 36 | drivers/assessments → goals per analysis §4 chains 1–4 (`dr-02→go-04`, `dr-07→go-01`, `dr-04→go-06`, `dr-04→go-05`, `dr-05→go-08`, `as-08→go-04`, `as-04→go-08`); principles → goals from chains + `00-decisions/01-principles-authoritative.md` §2b derivation mapped to `principle -[influence]-> goal` as `03-data-architecture-evolution.md` §3.1 and the P0 model use |
| `realization` | 55 | requirement → principle (chains + analysis §3.6 evidence crosswalked by `01-...` §4a, 11 edges); requirement → goal (`rq-13→go-08`, chain 4); outcome → goal (`out-05→go-05`, `out-07→go-08`, `out-10→go-06`); value_stream → outcome (`vs-01→out-04`, `vs-02→out-10`, `vs-03→out-07`); course_of_action → goal (4); capability → course_of_action (7); capability → requirement (26) |
| `serving` | 25 | capability → value_stream, from `00-decisions/02-...` §3b VS/stage trace rows and the chains (mapping never uses `serves`) |
| `composition` | 14 | value_stream → its stages (`vs-01→st-01..04`, `vs-02→st-05..08`, `vs-03→st-09..14`) |
| `flow` | 11 | stage → next stage within each value stream (`st-01→02→03→04`, `st-05→06→07→08`, `st-09→10→11→12→13→14`) |

Every relationship carries `meta.source` naming the document and section (or chain) that supports it.
Source groups: `00-decisions/01-principles-authoritative.md` §§2a, 2b, 4a; `00-decisions/02-capability-catalogue-decision.md` §§3, 3a, 3b; `00-decisions/03-data-architecture-evolution.md` §3.1; `01-prior/02-strategy-motivation-analysis.md` §3.1–§3.11 and §4 chains 1–4.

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

**Views (4 `archimate_view` objects, each `meta.viewpoint` + `meta.metamodel="ArchiMate 3.2"`):**

| View | Objects | Connections | Viewpoint |
|---|---|---|---|
| `view-motivation-overview` | 84 (all Motivation + stakeholders + constraints) | 51 | Motivation |
| `view-strategy-capability-map` | 61 (21 capabilities, 3 VS, 7 COA, 12 goals, 4 outcomes, 14 resources) | 42 | Strategy |
| `view-value-stream-stages` | 21 (3 VS, 14 stages, 4 outcomes) | 28 | Value Stream |
| `view-principles-requirements` | 46 (20 principles, 14 requirements, 12 goals) | 41 | Motivation |

Every view object references an existing element; every connection references an existing
relationship and both endpoints are placed in that view (checked).

## What `check_model.py` verifies — and what it does not

Run from the package directory:

```sh
python3 05-model/check_model.py
```

It parses the 30 element kinds + layers and the 11 relationship kinds + rules from
`crates/domain/src/profile/archimate.rs` when the repo file is present (exact 30/11 fallback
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
- the **SameLayer** rule (both endpoints in the same layer) for `composition`, `aggregation`,
  `specialization`, `association`;
- views: 3–4 `archimate_view` objects with `meta.viewpoint` and `meta.metamodel="ArchiMate 3.2"`;
  bounded objects with unique positions; connections exist and both endpoints are placed.

**Explicit scope line printed by the checker:** "Scope: profile + reference legality only; not
ArchiMate certification, render, hash, DB or publish."

**Explicit non-goals:** no rendering/SVG/PNG/PDF, no `content_hash` or graph hash, no database row,
no `models.publish` / `architecture.artifacts_*` call, no HTTP/MCP call, no ArchiMate 3.2
certification, no full metamodel conformance. The repo profile is deliberately permissive: only
the four structural kinds have a layer rule; the 30×11×30 standard relationship table, direction
rules and semantic viewpoint conformance are **not** enforced. Green means "profile + reference
legality only", never "ArchiMate conformance certified".

## Unresolved gaps (carried forward, not invented away)

1. **OUT catalogue missing.** The inventory (`01-prior/02-strategy-motivation-analysis.md` §3) has
   **no outcome table**; `00-decisions/03-...` §3.1 writes `outcome OUT-xx (including OUT-04, OUT-07,
   OUT-10)` without enumerating the catalogue. Only four OUT ids carry a label in the documented
   chain diagrams (§4): **OUT-04** (O3 every decision auditable), **OUT-05** (O5 conveyor runs
   itself), **OUT-07** (O8 marketing and sales run on governed runs), **OUT-10** (O11
   configuration changes measured). These four are modelled as `out-04`, `out-05`, `out-07`,
   `out-10` and marked `meta.catalogue_status="label from documented chain only; OUT catalogue
   absent from inventory"`. All other OUT ids (OUT-01…OUT-03, OUT-06, OUT-08, OUT-09, OUT-11…)
   are **undefined and excluded**; the full OUT catalogue must be authored/reconciled before C-U9
   publishes (and the inventory wording for OUT-04/05/07/10 must be confirmed). **Owner decision
   2026-12-19:** author the full OUT catalogue from sources now before C-U9 publishes; four labels
   confirmed; undefined ids stay explicit GAP.
2. **OUT-04 → GO-01 vs GO-04 conflict.** Chain 1 realizes `OUT-04` to `GO-01`; chain 3
   realizes `OUT-04` to `GO-04`; `00-decisions/02-capability-catalogue-decision.md` §3b (C-21) marks
   the conflict unresolved and assigns reconciliation to CU7. **Both conflicting edges are
   omitted** from the model; only `vs-01 -[realization]-> out-04` is present. **Owner decision
   2026-12-19:** keep both edges — `OUT-04 → GO-01` and `OUT-04 → GO-04`; `out-04` carries no goal
   edge in this file until the follow-up unit re-authors the model.
3. **Disconnected element families / elements** (present as elements, no relationship edge because
   the sources state no specific pair; the pinned edge *kind* alone is not an edge):
   - **Stakeholders SH-01…SH-08 (8)** — no stakeholder edge in the sources;
   - **Constraints CON-01…CON-08 (8)** — `requirement` with `meta.type="constraint"`, no edges;
   - **Resources RES-01…RES-14 (14)** — the pinned edge `resource -[assignment]-> capability` exists
     as a kind, but neither the inventory nor the decision docs give a RES→C mapping line, so **no
     assignment edge is invented**; resources are unconnected until a mapping is authored;
   - **Courses of action COA-03, COA-04, COA-05, COA-07 (4)** — no explicit realization/realized-by
     line in the chains (COA-01, COA-02, COA-06 are connected);
   - **Drivers DR-01, DR-03, DR-06, DR-08, DR-09, DR-10 (6)** and **Assessments AS-01, AS-02,
     AS-03, AS-05, AS-06, AS-07 (6)** — no explicit influence line in the sources;
   - **Goals GO-09 (1)** — appears in the `d02 §3b` capability meta trace (`meta.goals`) but has no
     relationship edge;
   - **Requirements RQ-04 and RQ-11 (2)** — no principle/realization line in the chains or evidence
     crosswalk;
   - **OUT-04** — no goal edge (conflict above);
   - Every capability (21 active) is connected via `serving`; every principle (20), value stream
     (3), stage (14), goal except GO-09 (11), requirement except RQ-04/RQ-11 (12), outcome (4) have
     at least one relationship edge.
   - **Owner decision 2026-12-19:** source-grounded follow-up pass — author edges only from stated
     sources; no invented edges; the rest stays GAP.
4. **Business layer moved to a separate Phase B draft (this file stays Motivation/Strategy).**
   The package's inventory in *this* model still defines only Motivation (7 kinds) and Strategy
   (4 kinds) elements; no Business-layer element is added here. The Phase B Business-layer draft is
   in `../BUSINESS-ARCHITECTURE.md` and `docs/architecture/conveyor-strategy/` (162-element model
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
   chain — deck slides 5–6). **Owner decisions 2026-12-19:** Board charter, Design Board, the six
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
   Balanced Scorecard, Enterprise Continuum + industry templates) adopted; rp-05/rp-07 uncited
   principles remain a follow-up. `OUT-04`, OUT catalogue and disconnected-family follow-ups as
   items 1–3 above.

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
  8. `crates/domain/src/profile/archimate.rs` (profile 30 kinds / 11 relationships, parsed by the checker) and `docs/architecture/p0/models/preliminary_psa.archimate.json` (JSON shape).
- **Baseline noted in the package:** `origin/main` `719bff5352` (2026-12-19); docs originally
  measured at `d1e3b86951`. No file outside `05-model/` was edited by this authoring task.
- **Verification:** `python3 05-model/check_model.py` exits 0; see its printed PASS summary for
  counts. The checker verifies profile + reference legality only, not certification, render, hash,
  DB or publish.


---

# ===== FILE: 05-model/VIEWPOINTS.md =====

# DRAFT — Viewpoints and Mermaid diagrams (conveyor target architecture)

**Status:** DRAFT input to C-U9 (not a published artefact; no content_hash). These diagrams mirror
the relationships in `conveyor-target.archimate.json` (143 elements, 141 relationships) and the
canonical unit set in `../INDEX.md`. Mermaid node ids drop the hyphen from the canonical id
(`AP-01` -> `ap01`, `C-01` -> `c01`, `VS-01` -> `vs01`, `ST-01` -> `st01`, `COA-01` -> `coa01`,
`GO-01` -> `go01`, `OUT-04` -> `out04`, `P-U1` -> `PU1`); every label starts with the canonical id.

**Global legend (all diagrams).**

- `-->|influence|` = Motivation influence in the model direction `source -> target` (driver/assessment/principle -> goal).
- `-->|realization|` = Motivation/Strategy realization in the model direction `source -> target` (requirement -> principle, outcome -> goal, capability -> requirement, capability -> course_of_action, course_of_action -> goal, value_stream -> outcome).
- `-->|serving|` = Strategy serving in the model direction `capability -> value_stream`.
- `-->|composition|` = Strategy composition in the model direction `value_stream -> stage` (a stage is a `value_stream` element with `meta.key='st-xx'`).
- `-->|flow|` = Strategy flow between stages in the documented sequence.
- Dashed red nodes (`gap`) are **annotations only — not elements and not edges**; no ArchiMate relation is implied.
- No Business-layer elements (business actor/role/process/function/service/object) are drawn: the package defines none. See `README.md` gap list.

---

## (a) Motivation overview

**Source:** `conveyor-target.archimate.json` Motivation elements and relationships; `00-decisions/01-principles-authoritative.md` §2a/§2b; `00-decisions/03-data-architecture-evolution.md` §3.1; `01-prior/02-strategy-motivation-analysis.md` §3–§4 (chains 1–4, crosswalk §4a).

**Legend:** purple = Motivation elements; `influence` and `realization` arrows follow the model direction. The derivation edges `AP -> GO` are from `00-decisions/01-principles-authoritative.md` §2b (mapped to `principle -[influence]-> goal` as the P0 model uses); requirement/principle and goal edges from chains are marked in each relationship's `meta.source` in the JSON. SH-01..SH-08, CON-01..CON-08, RQ-04 and RQ-11 have no relationship edge in the model (gap box).

```mermaid
flowchart TB
  classDef mot fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  subgraph DRV["Drivers (4 of 10 connected)"]
    dr02["DR-02 Programme judged on realized benefits"]:::mot
    dr04["DR-04 CMMI-5 measurement-driven improvement by design"]:::mot
    dr05["DR-05 Duplicated marketing/sales/growth apps"]:::mot
    dr07["DR-07 Durable handoff, decision and claim row"]:::mot
  end
  subgraph ASM["Assessments (2 of 8 connected)"]
    as04["AS-04 Distrusted apps; baselines unmeasured"]:::mot
    as08["AS-08 Benefit measurement state (2026-12-16)"]:::mot
  end
  subgraph PRN["Principles AP-01..AP-20 (all 20 connected via derivation/influence)"]
    ap01["AP-01 Decision ladder"]:::mot
    ap02["AP-02 Card, action and evidence"]:::mot
    ap03["AP-03 Independent approval (dual control)"]:::mot
    ap04["AP-04 Measurement before adoption"]:::mot
    ap05["AP-05 Meta-jobs are ordinary jobs"]:::mot
    ap06["AP-06 Builds itself under its own gates"]:::mot
    ap07["AP-07 Fail closed on missing configuration"]:::mot
    ap08["AP-08 Model calls ledgered and budgeted"]:::mot
    ap09["AP-09 No speculative aggregates"]:::mot
    ap10["AP-10 Tenant configuration over code"]:::mot
    ap11["AP-11 One record per fact; one model, store, registry"]:::mot
    ap12["AP-12 Every mutation is an action"]:::mot
    ap13["AP-13 Structural tenant isolation"]:::mot
    ap14["AP-14 Publication is a decision"]:::mot
    ap15["AP-15 Versioned, attributable, reversible outputs"]:::mot
    ap16["AP-16 Programme truth is computed"]:::mot
    ap17["AP-17 Gates refuse"]:::mot
    ap18["AP-18 Typed dependencies, explicit gates"]:::mot
    ap19["AP-19 Secrets never leave their boundary"]:::mot
    ap20["AP-20 One deployable service per concept"]:::mot
  end
  subgraph REQ["Requirements RQ-01..RQ-14 (12 connected; RQ-04 and RQ-11 unconnected)"]
    rq01["RQ-01 Delivery-item standard (D69)"]:::mot
    rq02["RQ-02 Typed ADM artefacts and phase gates (D63)"]:::mot
    rq03["RQ-03 Benefit profile six field groups"]:::mot
    rq05["RQ-05 Decision ladder enforcement"]:::mot
    rq06["RQ-06 Dual control on gates"]:::mot
    rq07["RQ-07 Fail closed on missing configuration"]:::mot
    rq08["RQ-08 Every model call ledgered and budgeted"]:::mot
    rq09["RQ-09 Measured configuration change"]:::mot
    rq10["RQ-10 Tenant policy rows over code"]:::mot
    rq12["RQ-12 Strategy claim evidence and person approval (M8)"]:::mot
    rq13["RQ-13 Campaign is a regular MSP programme"]:::mot
    rq14["RQ-14 Tenant isolation structural"]:::mot
  end
  subgraph GOAL["Goals GO-01..GO-12 (GO-09 isolated: meta trace only)"]
    go01["GO-01 Auditable decisions (B1)"]:::mot
    go02["GO-02 One model, one store; jobs not code paths"]:::mot
    go03["GO-03 Governed delivery-item completion"]:::mot
    go04["GO-04 Benefits realised against frozen baselines"]:::mot
    go05["GO-05 Self-development under own gates (B3)"]:::mot
    go06["GO-06 CMMI-5 loop standing (B11)"]:::mot
    go07["GO-07 Tool estate governed through one broker (B2)"]:::mot
    go08["GO-08 Pull-based marketing and sales on governed runs (B8)"]:::mot
    go09["GO-09 Strategy-to-completed-work-package outcome chain"]:::mot
    go10["GO-10 Public, reviewable design record (B4)"]:::mot
    go11["GO-11 Tenant-owned model, three surfaces, agent platform MCP-only"]:::mot
    go12["GO-12 Predictable delivery (B6)"]:::mot
  end
  subgraph OUT["Outcomes (labels from chain diagrams only)"]
    out04["OUT-04 Every decision auditable (O3)"]:::mot
    out05["OUT-05 Conveyor runs itself (O5)"]:::mot
    out07["OUT-07 Marketing and sales run on governed runs (O8)"]:::mot
    out10["OUT-10 Configuration changes measured (O11)"]:::mot
  end
  subgraph GAPS["Unconnected Motivation elements in the model (no relationship edge)"]
    sh["SH-01..SH-08 stakeholders (8)"]:::gap
    con["CON-01..CON-08 constraints (8 requirement meta.type=constraint)"]:::gap
    rqiso["RQ-04 Requirements Catalog types; RQ-11 Three interaction surfaces"]:::gap
    goiso["GO-09 (meta trace only; no relationship edge)"]:::gap
  end

  dr02 -->|influence| go04
  dr07 -->|influence| go01
  dr04 -->|influence| go06
  dr04 -->|influence| go05
  dr05 -->|influence| go08
  as08 -->|influence| go04
  as04 -->|influence| go08

  ap01 -->|influence| go01
  ap02 -->|influence| go01
  ap02 -->|influence| go03
  ap03 -->|influence| go01
  ap03 -->|influence| go05
  ap03 -->|influence| go08
  ap04 -->|influence| go04
  ap04 -->|influence| go06
  ap05 -->|influence| go02
  ap05 -->|influence| go07
  ap06 -->|influence| go04
  ap06 -->|influence| go05
  ap07 -->|influence| go01
  ap08 -->|influence| go01
  ap08 -->|influence| go06
  ap09 -->|influence| go07
  ap09 -->|influence| go12
  ap10 -->|influence| go01
  ap11 -->|influence| go02
  ap12 -->|influence| go01
  ap12 -->|influence| go02
  ap13 -->|influence| go11
  ap14 -->|influence| go01
  ap15 -->|influence| go01
  ap16 -->|influence| go12
  ap17 -->|influence| go01
  ap18 -->|influence| go12
  ap19 -->|influence| go10
  ap20 -->|influence| go07

  rq01 -->|realization| ap02
  rq02 -->|realization| ap06
  rq03 -->|realization| ap04
  rq05 -->|realization| ap01
  rq06 -->|realization| ap03
  rq07 -->|realization| ap07
  rq08 -->|realization| ap08
  rq09 -->|realization| ap04
  rq10 -->|realization| ap10
  rq12 -->|realization| ap03
  rq14 -->|realization| ap13
  rq13 -->|realization| go08

  out05 -->|realization| go05
  out07 -->|realization| go08
  out10 -->|realization| go06
```

---

## (b) Strategy capability map grouped by the 7 domains

**Source:** `conveyor-target.archimate.json` capabilities `c-01..c-10, c-12..c-22` with `meta.domain` from `00-decisions/02-capability-catalogue-decision.md` §3 (L1 -> L2 map, §3a, §3b); serving edges from §3b and `01-prior/02-strategy-motivation-analysis.md` §4 chains.

**Legend:** each subgraph is one of the 7 L1 default domains (`capability_domain` codes; tenant-editable defaults). `serving` arrows point capability -> value_stream in the model direction. C-11 (Sales, `market_content`) is DEFERRED and excluded (22 defined / 21 active). Goals, stages and AP citations from §3b are stored as `meta` on each capability (not drawn as edges here); capability -> course_of_action edges are shown in diagram (d).

```mermaid
flowchart LR
  classDef cap fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef vs fill:#e2f0d9,stroke:#3b7a2a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  subgraph D1["strategy_architecture - Strategy & architecture"]
    c18["C-18 Strategy and motivation modelling"]:::cap
    c02["C-02 Enterprise architecture design (ADM)"]:::cap
    c19["C-19 Architecture governance and compliance"]:::cap
    c20["C-20 Capability-based planning"]:::cap
  end
  subgraph D2["programme_benefits - Programme & benefits"]
    c01["C-01 Portfolio and programme management"]:::cap
    c21["C-21 Benefits realisation management"]:::cap
  end
  subgraph D3["organisation_governance - Organisation & governance"]
    c05["C-05 Decision forums"]:::cap
    c06["C-06 Accountability assignment (RACI)"]:::cap
  end
  subgraph D4["delivery_operations - Delivery & operations"]
    c03["C-03 Project delivery"]:::cap
    c04["C-04 Work-package completion"]:::cap
    c09["C-09 Software delivery and operations"]:::cap
  end
  subgraph D5["market_content - Market & content (C-11 Sales DEFERRED, excluded)"]
    c10["C-10 Marketing"]:::cap
    c12["C-12 Content production"]:::cap
    c13["C-13 Content analysis"]:::cap
    c14["C-14 Website review and redesign"]:::cap
    c15["C-15 Web presence"]:::cap
  end
  subgraph D6["measurement_data - Measurement & data"]
    c07["C-07 Measurement and improvement"]:::cap
    c16["C-16 Knowledge and memory"]:::cap
    c22["C-22 Data architecture and ownership"]:::cap
  end
  subgraph D7["platform_tools - Platform & tools"]
    c08["C-08 Tool governance"]:::cap
    c17["C-17 Agent integration"]:::cap
  end
  subgraph VSS["Value streams"]
    vs01["VS-01 Concept-to-realized-benefit"]:::vs
    vs02["VS-02 Telemetry-to-configuration improvement"]:::vs
    vs03["VS-03 Brief-to-published campaign/site"]:::vs
  end
  gapc11["GAP: C-11 Sales is DEFERRED, not active until M3 opens; excluded from the model"]:::gap

  c01 -->|serving| vs01
  c02 -->|serving| vs01
  c03 -->|serving| vs01
  c04 -->|serving| vs01
  c05 -->|serving| vs01
  c06 -->|serving| vs01
  c07 -->|serving| vs02
  c08 -->|serving| vs01
  c09 -->|serving| vs01
  c09 -->|serving| vs02
  c10 -->|serving| vs03
  c12 -->|serving| vs03
  c13 -->|serving| vs03
  c14 -->|serving| vs03
  c15 -->|serving| vs03
  c16 -->|serving| vs01
  c16 -->|serving| vs02
  c17 -->|serving| vs01
  c18 -->|serving| vs01
  c18 -->|serving| vs03
  c19 -->|serving| vs01
  c20 -->|serving| vs01
  c21 -->|serving| vs01
  c22 -->|serving| vs01
  c22 -->|serving| vs02
```

---

## (c) Value streams VS-01..VS-03 composed of stages ST-01..ST-14

**Source:** `conveyor-target.archimate.json` value_stream/stage elements and composition/flow/realization edges; `00-decisions/03-data-architecture-evolution.md` §3.1; `01-prior/02-strategy-motivation-analysis.md` §3.10.

**Legend:** `composition` arrows point value_stream -> stage; `flow` arrows point stage -> next stage in the documented sequence; `realization` arrows point value_stream -> outcome. ST-01..ST-14 are `value_stream` elements with `meta.key='st-xx'` and `meta.type='stage'` (a stage is not an ArchiMate kind). ST-14 (Sales) is deferred until M3 opens.

```mermaid
flowchart LR
  classDef vs fill:#e2f0d9,stroke:#3b7a2a,color:#111
  classDef st fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef out fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  subgraph VS1["VS-01 Concept-to-realized-benefit"]
    vs01["VS-01 Concept-to-realized-benefit"]:::vs
    st01["ST-01 Strategy"]:::st
    st02["ST-02 Tactical architecture"]:::st
    st03["ST-03 Project execution"]:::st
    st04["ST-04 Work-package completion"]:::st
  end
  subgraph VS2["VS-02 Telemetry-to-configuration improvement (CMMI-5 loop)"]
    vs02["VS-02 Telemetry-to-configuration improvement"]:::vs
    st05["ST-05 Detect/escalate"]:::st
    st06["ST-06 Diagnose (coach/kata)"]:::st
    st07["ST-07 Change"]:::st
    st08["ST-08 Measure & adopt"]:::st
  end
  subgraph VS3["VS-03 Brief-to-published campaign/site"]
    vs03["VS-03 Brief-to-published campaign/site"]:::vs
    st09["ST-09 Strategy + brand set"]:::st
    st10["ST-10 Prospecting/reconnaissance"]:::st
    st11["ST-11 Content plan & production"]:::st
    st12["ST-12 Placement & demand"]:::st
    st13["ST-13 Lead qualification & handover"]:::st
    st14["ST-14 Sales (deferred, M3)"]:::st
  end
  subgraph OUTS["Outcomes"]
    out04["OUT-04 Every decision auditable (O3)"]:::out
    out10["OUT-10 Configuration changes measured (O11)"]:::out
    out07["OUT-07 Marketing and sales run on governed runs (O8)"]:::out
    out05["OUT-05 Conveyor runs itself (O5) - no value_stream realization edge"]:::gap
  end

  vs01 -->|composition| st01
  vs01 -->|composition| st02
  vs01 -->|composition| st03
  vs01 -->|composition| st04
  st01 -->|flow| st02
  st02 -->|flow| st03
  st03 -->|flow| st04

  vs02 -->|composition| st05
  vs02 -->|composition| st06
  vs02 -->|composition| st07
  vs02 -->|composition| st08
  st05 -->|flow| st06
  st06 -->|flow| st07
  st07 -->|flow| st08

  vs03 -->|composition| st09
  vs03 -->|composition| st10
  vs03 -->|composition| st11
  vs03 -->|composition| st12
  vs03 -->|composition| st13
  vs03 -->|composition| st14
  st09 -->|flow| st10
  st10 -->|flow| st11
  st11 -->|flow| st12
  st12 -->|flow| st13
  st13 -->|flow| st14

  vs01 -->|realization| out04
  vs02 -->|realization| out10
  vs03 -->|realization| out07
```

---

## (d) Outcome / benefit chain GO / OUT from the documented chains

**Source:** `conveyor-target.archimate.json` realization edges among capabilities, courses of action, value streams, outcomes and goals; `01-prior/02-strategy-motivation-analysis.md` §4 chains 1–4; `00-decisions/02-capability-catalogue-decision.md` §3b (C-21).

**Legend:** `realization` arrows follow the model direction (`capability -> course_of_action`, `course_of_action -> goal`, `value_stream -> outcome`, `outcome -> goal`). GAP boxes are annotations only. **OUT-04 -> GO-01 (chain 1) and OUT-04 -> GO-04 (chain 3) conflict: both edges are omitted**; resolve in C-U7. Chain 4's diagram labels "RQ-14" with RQ-12's M8 definition; the model translates that edge to RQ-12 by definition match (documented in README). COA-03/04/05/07 and GO-09 have no realization edge in the model.

```mermaid
flowchart TB
  classDef strat fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef mot fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  subgraph CAPS["Capabilities realizing courses of action"]
    c01["C-01 Portfolio and programme management"]:::strat
    c07["C-07 Measurement and improvement"]:::strat
    c10["C-10 Marketing"]:::strat
    c12["C-12 Content production"]:::strat
    c13["C-13 Content analysis"]:::strat
    c14["C-14 Website review and redesign"]:::strat
    c15["C-15 Web presence"]:::strat
  end
  subgraph COAS["Courses of action"]
    coa01["COA-01 Strategy-first closure (M8)"]:::strat
    coa02["COA-02 Pull demand generation (Wave D)"]:::strat
    coa06["COA-06 Run the CMMI-5 measurement loop standing"]:::strat
  end
  subgraph VSS["Value streams"]
    vs01["VS-01 Concept-to-realized-benefit"]:::strat
    vs02["VS-02 Telemetry-to-configuration improvement"]:::strat
    vs03["VS-03 Brief-to-published campaign/site"]:::strat
  end
  subgraph OUTS["Outcomes (Motivation; labels from chain diagrams only)"]
    out04["OUT-04 Every decision auditable (O3)"]:::mot
    out05["OUT-05 Conveyor runs itself (O5)"]:::mot
    out07["OUT-07 Marketing and sales run on governed runs (O8)"]:::mot
    out10["OUT-10 Configuration changes measured (O11)"]:::mot
  end
  subgraph GOALS["Goals GO-01..GO-12"]
    go01["GO-01 Auditable decisions (B1)"]:::mot
    go04["GO-04 Benefits realised against frozen baselines"]:::mot
    go05["GO-05 Self-development under own gates (B3)"]:::mot
    go06["GO-06 CMMI-5 loop standing (B11)"]:::mot
    go08["GO-08 Pull-based marketing and sales on governed runs (B8)"]:::mot
    go09["GO-09 Strategy-to-completed-work-package chain (meta trace only)"]:::mot
    go10["GO-10 Public, reviewable design record (B4)"]:::mot
    go11["GO-11 Tenant-owned model, three surfaces, MCP-only agent platform"]:::mot
    go12["GO-12 Predictable delivery (B6)"]:::mot
  end
  subgraph GAPS["GAP annotations (not ArchiMate elements or edges)"]
    gapout04["GAP: OUT-04 -> GO-01 (chain 1) vs OUT-04 -> GO-04 (chain 3) conflict unresolved; both edges omitted (C-21, reconcile C-U7)"]:::gap
    gapcoa["GAP: COA-03, COA-04, COA-05, COA-07 have no realization edge in the model (no explicit chain line)"]:::gap
    gapgo09["GAP: GO-09 has no relationship edge (only capability meta traces in d02 §3b)"]:::gap
  end

  c01 -->|realization| coa01
  c07 -->|realization| coa06
  c10 -->|realization| coa02
  c12 -->|realization| coa02
  c13 -->|realization| coa02
  c14 -->|realization| coa02
  c15 -->|realization| coa02

  coa01 -->|realization| go04
  coa01 -->|realization| go08
  coa02 -->|realization| go08
  coa06 -->|realization| go06

  vs01 -->|realization| out04
  vs02 -->|realization| out10
  vs03 -->|realization| out07

  out05 -->|realization| go05
  out07 -->|realization| go08
  out10 -->|realization| go06
```

---

## (e) Roadmap / plateau waves 1–4 (canonical units)

**Source:** `../INDEX.md` § "Canonical delivery units (from readiness review §1 + MF-4 C-U9; full detail in the decision docs and 06-final-review-readiness.md)"; `../00-decisions/06-final-review-readiness.md` §1 (waves, dependency table).

**Legend:** subgraph = wave; arrow `prerequisite --> dependent` = the "Depends on" relation in the INDEX table (not an ArchiMate relationship). Wave 1 = P-U1 · C-U1 · C-U2 · C-U3 (owner sign-off signed 2026-12-19); Wave 2 = C-U0, P-U2, C-U9, C-U4; Wave 3 = C-U5, C-U7, C-U8, P-U3; Wave 4 = C-U6, DU4. PT-1/PT-2 are governed programme work, not delivery units. DU4 also requires C-U1/C-U4 shipped and one release.

```mermaid
flowchart TB
  classDef w1 fill:#e2f0d9,stroke:#3b7a2a,color:#111
  classDef w2 fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef w3 fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef w4 fill:#e6f0f7,stroke:#2a5d7a,color:#111
  classDef pt fill:#f2f2f2,stroke:#666,stroke-dasharray:4 3,color:#111

  subgraph W1["Wave 1 (owner sign-off signed 2026-12-19, readiness §3)"]
    PU1["P-U1 Publish PF-1 v5 AP-01..AP-20, snapshot, SPEC §3 projection, receipt"]:::w1
    CU1["C-U1 0227 domain vocabulary 9 to 7 + create-only 21 active capabilities seed + capabilities.portfolio"]:::w1
    CU2["C-U2 trace_link END_TYPES 10 to 18 (code only)"]:::w1
    CU3["C-U3 Model-backed ADM artefacts + staleness gate + Board subject_kind=model"]:::w1
  end
  subgraph W2["Wave 2"]
    CU0["C-U0 Capability reconciliation docs, SPEC §8.2/D79, map re-point"]:::w2
    PU2["P-U2 AP-## namespace/ID migration + check-principles.py lint"]:::w2
    CU9["C-U9 Publish programme Motivation/Strategy model core (COA/VS/ST/21 active capabilities/Motivation spine/AP-01..20)"]:::w2
    CU4["C-U4 0226 join anchors + strategy/campaign fields + strict campaign.create + campaign.get/list"]:::w2
  end
  subgraph W3["Wave 3"]
    CU5["C-U5 benefits.trace read incl. benefit_link text-ref resolution"]:::w3
    CU7["C-U7 strategy-architect skill + viewpoints + allowlist tests"]:::w3
    CU8["C-U8 Console Motivation & Strategy tab + benefit rail + Playwright"]:::w3
    PU3["P-U3 Derivation/realization refresh, phase-gate refusal, evidence truth"]:::w3
  end
  subgraph W4["Wave 4"]
    CU6["C-U6 Bind published model to campaigns/benefits/strategy sets + live authoring + mirror + binding-completeness check"]:::w4
    DU4["DU4 Contract migration 0228 drop business_capability (after one release)"]:::w4
  end
  subgraph PT["Parallel-track programme work (not delivery units)"]
    PT1["PT-1 Benefit baselines BL-01..BL-05"]:::pt
    PT2["PT-2 Close 100 live contracts without compliance review"]:::pt
  end

  PU1 --> CU0
  PU1 --> PU2
  PU1 --> CU9
  PU1 --> CU6
  CU0 --> PU2
  PU2 --> PU3
  CU1 --> CU9
  CU2 --> CU9
  CU3 --> CU9
  CU1 --> CU4
  CU2 --> CU4
  CU9 --> CU4
  CU2 --> CU5
  CU4 --> CU5
  CU2 --> CU7
  CU4 --> CU7
  CU5 --> CU7
  CU3 --> CU8
  CU4 --> CU8
  CU5 --> CU8
  CU9 --> CU6
  CU5 --> CU6
  CU7 --> CU6
  CU4 --> CU6
  CU2 --> CU6
  CU3 --> CU6
  CU1 --> CU6
  CU0 --> DU4
  CU1 --> DU4
  CU4 --> DU4
```

---

## (f) TOGAF ADM governance cycle mapped to package sections and phases

**Source:** `00-decisions/02-capability-catalogue-decision.md` §4B (ADM cycle facilitation table + capability-based planning chain) and §3 (7 domains, 21 active capabilities); `00-decisions/03-data-architecture-evolution.md` §3–§4; `00-decisions/01-principles-authoritative.md`; `01-prior/03-app-capability-analysis.md` §3 (repo tables/actions); source decks `03-sources/01-deck-togaf-adm-non-agentic.md` slides 11, 13, 14–16, 19–23 and `03-sources/02-deck-adm-applied-architecture-capability.md` slides 5–6, 11, 13; `01-prior/02-strategy-motivation-analysis.md` §5 (G-07).

**Legend:** arrows are **ADM phase progression** (Preliminary -> A -> B -> C -> D -> E -> F -> G -> H -> A on change) and `---` touching Requirements management is a continuous touchpoint annotation, not ArchiMate relationships; each phase node lists the facilitating capabilities (canonical C-IDs) and package artefacts/units. Red dashed nodes are GAPs. Requirements management (continuous) is a side lane, not a phase. GAPs: Board charter; compliance categories/waiver cycle; contract chain; maturity/skills baseline; Phase D/E thin facilitation.

```mermaid
flowchart LR
  classDef phase fill:#e6f0f7,stroke:#2a5d7a,color:#111
  classDef gov fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  PRE["Preliminary<br/>C-19, C-02, C-18, C-06, C-22<br/>adm_profile, artifact_type, governance_body, principles_catalog AP-01..20, derivation/realization<br/>d01; d02 section 4B; P0 model; P-U1"]:::phase
  A["A Architecture Vision<br/>C-18, C-20, C-21<br/>stakeholder_map, driver_goal_objective, requirements_catalog, solution_concept, SoAW<br/>d02 section 4B; C-U9, C-U3"]:::phase
  B["B Business Architecture<br/>C-20, C-18, C-02<br/>business_capability_map (22 defined / 21 active), VS-01..03 + ST-01..14<br/>d02 section 3/4B; C-U1, C-U9"]:::phase
  C["C Data Architecture<br/>C-22, C-02<br/>data_entities / data-entities.json, check-data-architecture.py<br/>d03 section 3-4; C-U1"]:::phase
  D["D Technology Architecture<br/>C-02, C-08<br/>technology_standards; phase D advance BUILT<br/>GAP: thin facilitation (see gapPhaseDE)"]:::phase
  E["E Opportunities & Solutions<br/>C-20, C-21, C-02<br/>gap_analysis, candidate_solutions, project_context_diagram, benefits_diagram, solution_concept<br/>GAP: thin facilitation (see gapPhaseDE)"]:::phase
  F["F Migration Planning<br/>C-20, C-01, C-02<br/>implementation_migration_plan, business_capability_map, delivery_contract (after F), plateau-plan.md<br/>C-U6"]:::phase
  G["G Implementation Governance<br/>C-19, C-03, C-09<br/>compliance_review per delivery project, waiver owner+date, design gate pm.route_gate<br/>GAP: 100 of 151 live contracts have no compliance review (G-07)"]:::phase
  H["H Architecture Change Management<br/>C-19, C-07, C-04<br/>project_register_item(kind=change) or kata, request_for_architecture, end-of-tranche review<br/>d02 section 4B"]:::phase
  RM["Requirements management (continuous)<br/>C-18, C-19<br/>governed_asset requirement; types condition / constraint / assumption / delta<br/>AP-01..AP-20; RQ-01..RQ-14"]:::gov
  SIGNOFF["Owner sign-off checklist<br/>readiness review section 3 (17 rows); d01/d02/d03 decisions<br/>P-U1, C-U1 ... C-U6 waves"]:::gov
  gapBoard["GAP: Board charter<br/>organisational role and updated charter undefined (deck slide 11); SH-03 claims charter + decision limits, not documented in the package"]:::gap
  gapCompliance["GAP: compliance categories + waiver cycle<br/>six levels exist in architecture_compliance_review and waivers_* actions; formal review process, waiver approval and ongoing waiver management to define (deck slide 13); G-07 coverage gap"]:::gap
  gapContract["GAP: contract chain<br/>SAW (A) to Delivery contract (after F) to Business usage agreement / Statement of Intent (at completion) to Request for Architecture Work (H) not wired as a documented chain; architecture_contract has 4 kinds (deck slides 14-16; 03-app-capability-analysis section 3)"]:::gap
  gapMaturity["GAP: maturity / skills baseline<br/>9 maturity dimensions and 7 skill categories tables + actions built, but AS-06 is CLAIMED and P0 baseline documents only proposed; no measured baseline (deck slides 19-23)"]:::gap
  gapPhaseDE["GAP: Phase D and E<br/>D is only C-02 + C-08 technology_standards; E is only C-20 + C-21 + C-02 artefacts; no dedicated capability/unit/artefact chain (deck slides 5-6 frame C/D as architecture tooling and E as organisational change)"]:::gap

  PRE --> A
  A --> B
  B --> C
  C --> D
  D --> E
  E --> F
  F --> G
  G --> H
  H -->|"change request / next ADM iteration"| A
  RM --- PRE
  RM --- A
  RM --- B
  RM --- C
  RM --- D
  RM --- E
  RM --- F
  RM --- G
  RM --- H
```
