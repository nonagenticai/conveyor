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
| Data architecture: one `models.*` Motivation/Strategy graph; typed rows authoritative and bound by `trace_link` (trace meta column added by owner decision R-17 via `0233_trace_link_meta.sql`; `END_TYPES` 19 incl. `architecture_contract`); `architecture_artifact` as ADM deliverable layer; landed on the lane: C-U1 `0288_capability_domain_vocabulary.sql`, C-U2 `0233_trace_link_meta.sql`; C-U4 join anchors proposed, renumbered at pickup (not landed); DU4 drop `business_capability` not landed; no new tables | `03 §1`, `§3`, `§4`; `DECISION-REGISTER.md` R-17; `migrations/0288_capability_domain_vocabulary.sql`; `migrations/0233_trace_link_meta.sql` |
| 14 canonical delivery units in waves 1–4; parallel programme tracks `PT-1`/`PT-2` | `UNITS.md`; `06 §1`; `04 §9 MF-4` |

| Out of scope / excluded | Source |
|---|---|
| No new per-kind Motivation/Strategy tables; no second capability or value-stream store; no `architecture_artifact_entry` trace end (D-8; the trace meta column is added by owner decision R-17 via `0233_trace_link_meta.sql`); no FK rewrite of `benefit_link` text columns; **no new tables at all** | `03 §1`; `DECISION-REGISTER.md` R-17 |
| Profile expansion: owner decision 2026-12-22 lifted the 2026-12-19 deferral — the profile now carries **all 61 ArchiMate 3.2 element kinds** (including `plateau` and `implementation_event` from Table B #7, the physical layer, `constraint`, `meaning`, `value`, `junction`) and the **registry relationship matrix** (11,443 allowed triples; ruleset version 2). `constraint` stays a `requirement` tagged `meta.type='constraint'` in the package model; each stage `ST-xx` is a `value_stream` element with `meta.key='st-xx'` (there is no `stage` kind, no `restricts` kind); `outcome` stays Motivation | `03 §3.1`, `02 §3d`, `04 §6` |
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

**GAP (from `01-prior/02` §4; findings-method Trace-chain gap 4):** `SH-01…SH-08` carry zero graph edges in all four prior trace chains; the skill pin `stakeholder -[influence]-> goal` is not yet applied. No `stakeholder_map` edges are planned in C-U9/C-U6. Recorded as a GAP row in `TRACEABILITY.md`; not filled here. **Status after #3157:** `05-model/ADM-PHASES.md` §4.2 authors the `stakeholder_map` matrix content (8 entries). **Status after session 19 (2026-12-22):** eleven `stakeholder -[influence]-> goal` edges were authored into the DRAFT model from the concern→view framing and the goal definitions (`ADM-A-GAP-02` closed; `TRACEABILITY.md` GAP-11 resolution 2026-12-22).

## 3. Baseline architecture (as-is) `[S]`

**Tool and record today (`02 §2`, `03 §2`, verified at `origin/main` `719bff5352`):** the profile `conveyor-archimate-3.2-v1` admits all 61 ArchiMate 3.2 element kinds and 11 relationship kinds with the registry relationship matrix at head (`crates/domain/src/profile/archimate.rs`; the 29-kind deferral lifted by owner decision 2026-12-22); `models.*` has 7 FORCE-RLS tables and `models.publish` freezes a graph to a `revision` with `content_hash`; `architecture_artifact` is the deliverable layer with 44 `architecture.*` actions; the P0 model `docs/architecture/p0/models/preliminary_psa.archimate.json` carries 10 principle elements `p1…p10` citing a stale row id (`01 §7` item 3; `03 §2`).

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
| Preliminary — establishment | `01` AP-01…AP-20, §2–§4; `02 §3` C-18/C-19/C-02, `§4B` Preliminary; `06 §1` waves; `05-model/ADM-PHASES.md` §8 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): tailored `adm_profile` content (`conveyor-software-delivery` v3 cited), 34-term terminology register (`TERM-01…TERM-34`), architecture capability project plan (5 ARCH projects, 11 milestones, 28 work packages, 6 roles, 2 capabilities) | Authored (#3157; 2026-12-22) — tailored `adm_profile` content cites the live adopted profile `conveyor-software-delivery` v3 from the read-only 2026-12-10 `profile_get` receipt (phase set preliminary–h, four contract kinds, artifact_requirements for a/b/c/d/preliminary) with no new profile row claimed; the 34-term terminology register and the architecture capability project plan are prepared package content (no seeded `artifact_type` key for a terminology register and no live row/approval claimed; `ADM-P-GAP-01…03` closed). Session 30 (2026-12-25) closed `ADM-P-GAP-04` (terminology_register approved), `ADM-P-GAP-05` (project_plan approved) and `ADM-P-GAP-07` (principle_derivation and principle_realization approved); `ADM-P-GAP-06` stays open live-pending (`architecture.profile_tailor` targets the adopted immutable profile; the 64-row standard read-back was done live) |
| Architecture Board | `02 §3` C-19; `02 §7` O-6 Board `subject_kind='model'`; `01 §3` approval actors; C-U3 | Partial — mechanics; owner decided 2026-12-19 to adopt Board charter, Design Board and decision limits in C-19/C-02/C-U3 (P-BA-06) |
| Architecture compliance & waivers | `02 §3b` C-19, G-07; `01 §3` waiver owner/review date; `06 §3` row 3 | Partial — owner decided 2026-12-19 to adopt the six compliance categories and the waiver/PDCA cycle in C-19/C-02 (P-BA-06) |
| Architecture contracts | `02 §4B` names `statement_of_architecture_work` and `delivery_contract` per phase | Partial — owner decided 2026-12-19 to adopt the full four-contract chain in C-19/C-02/C-U3 (P-BA-06) |
| Architecture maturity model | prior AS-06 (`01-prior/02 §3.3`) names 9 maturity dimensions (0–5) | DECIDED 2026-12-19 — adopt the 9-dimension maturity model under Preliminary (follow-up; deconflict AS-06) |
| Architecture Skills Framework | prior AS-06 names 7 skill categories; `02 §3` C-U7 `strategy-architect` skill; O-8 | DECIDED 2026-12-19 — adopt the 7-category Skills Framework under Preliminary (follow-up) |
| Phase A — Architecture Vision | this `ARCHITECTURE-VISION.md`; `02 §4B` (stakeholder_map, driver_goal_objective, requirements_catalog, solution_concept, SoAW); `01-prior/02 §3` inventory; `05-model/ADM-PHASES.md` §4 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157) | Authored (#3157) — Statement of Architecture Work prepared (prepared, live-pending approval — approval is an owner/Board act, not claimed); `stakeholder_map` populated (8 entries, 11 authored `influence` edges to goals, §4.2), `requirements_catalog` populated (RQ-01…RQ-14 typed, CON-01…CON-08 typed `constraint`, 8 constraint edges, §4.3), `driver_goal_objective` (12 entries, §4.5) and `solution_concept` (8 entries, §4.6) authored 2026-12-22 (session 19; `ADM-A-GAP-02…05, 07` closed); session 30 (2026-12-25) closed `ADM-A-GAP-01` (Statement of Architecture Work live v2) and `ADM-A-GAP-06` (4 Phase A artefact rows approved) |
| Phase B — Business Architecture | `02 §3` C-01…C-22, `§3b` VS/stages; C-U9; `BUSINESS-ARCHITECTURE.md` (decided 2026-12-19) + `docs/architecture/conveyor-strategy/` | DECIDED 2026-12-19 — actors/roles/services/functions/processes/objects, capability×stage matrix, RACI and 5 model views adopted (`P-BA-01…P-BA-08`); extend C-U9/C-U6; KPI set, Board charter, compliance/waiver cycle, contract chain, RCDA and Business Model Canvas adopted as follow-ups; session 30 (2026-12-25) approved the 4 Phase B artefact rows, the CONVEYOR-STRATEGY model validated but `models.publish` refused 422 (329,083 bytes over the 262,144-byte cap; cap raised locally to 512 KiB), and the Business-layer model publish and Board decision stay open live-pending (`ADM-B-GAP-04`; `ADM-B-GAP-02` optional notation not authored) |
| Phase C — Data Architecture | `03` §2 as-is, §3 target, §4 migrations, §5 contents, §6 phases, §7 units; `04 §6`; `docs/design/architecture/data-architecture.md` §3–§12; `05-model/ADM-PHASES.md` §9 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): prepared `conceptual_data` (10 entries `CD-01…CD-10`), `logical_data` (12 entries `LD-01…LD-12`) and `data_dissemination` (10 entries `DD-01…DD-10`) views under the seeded c/hld diagram types; measured committed-HEAD state (2026-12-25 session-31 tree: 419 tables, 13 contexts, 5262 columns, 28 core entities, 1999 glossary terms, 1121 FK relationships on 381 entities, 325 committed migration files ending `0330_sales_acceptance_invoice_bridge.sql`) | Authored (#3157; 2026-12-22) — conceptual, logical and dissemination views prepared as package content (draft, live-pending; no live artefact row or approval claimed); `ADM-C-GAP-01…04` closed, `ADM-C-GAP-06` closed locally 2026-12-23 by the organisation-context conceptual description in `data-architecture.md` §3.11; session 30 (2026-12-25) closed `ADM-C-GAP-05` (3 Phase C artefact rows approved) and approved the `data_entity_catalog` artefact row; `ADM-C-GAP-07` stays open live-pending for the open data-architecture review findings `DA-R01…DA-R10` / C2 units |
| Phase D — Technology Architecture | `02 §4B` one row (`technology_standards`); C-02/C-08; `05-model/ADM-PHASES.md` §1 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): 18-item technology baseline, 12-item technology target, populated `technology_standards` catalogue (20 entries), `technology_portfolio` catalog (30 entries), `application_technology_matrix` (17 cells) and `system_technology_matrix` (13 cells), and the `CONVEYOR-TECHNOLOGY` model (`docs/architecture/conveyor-technology/`, 37 elements / 17 relationships / 3 views) | Authored (#3157; session 19 2026-12-22) — technology baseline, technology target, `technology_standards` catalogue, the `technology_portfolio` catalog, the two matrices and the three Phase D views (`platform_decomposition`, `processing`, `environments_locations`) prepared as package content (draft, live-pending); the six Phase D `artifact_type` rows are seeded by migration 0285 (2026-12-22; `ADM-D-GAP-01/02` closed); the Technology-layer model is the `CONVEYOR-TECHNOLOGY` project (2026-12-22; `ADM-D-GAP-03` closed); session 30 (2026-12-25) closed `ADM-D-GAP-04` (7 Phase D artefact rows approved; `CONVEYOR-TECHNOLOGY` model published, content_hash `f2eb045224e4599e543c808445c9c84f9bea9f7590d5b8b05f52f51c18883031`) |
| Phase E — Opportunities & Solutions | `02 §4B`; G-01…G-12 `01-prior/02 §5`; COA-01…COA-07 `01-prior/02 §3.11`; prior COA-N1…N6; `05-model/ADM-PHASES.md` §2 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): one COA reconciliation, populated `gap_analysis` (G-01…G-12) and `candidate_solutions` (COA-01…COA-07) | Authored (#3157; session 19 2026-12-22) — 6 prior COA-N rows CLOSED (disposition: not a course of action, related canonical COA named), gap analysis and candidate solutions populated; COA-03/04/05/07 realization edges authored (24 `realization` edges, model 143/270/4); `project_context_diagram` (14 entries) and `benefits_diagram` (14 entries) authored; `ADM-E-GAP-01…08` closed; session 30 (2026-12-25) closed `ADM-E-GAP-09` (4 Phase E artefact rows approved) |
| Phase F — Migration Planning | `03 §6` phases 0–4; `03 §7` DU units; `UNITS.md`; `06 §1`; `05-model/ADM-PHASES.md` §6 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): prepared `implementation_migration_plan` catalogue (26 entries: evolution phases 0–4, waves 1–4, measured migration files, programme/tranche/project plateaus) and measured migration ledger | Authored (#3157; session 20 2026-12-22) — prepared implementation and migration plan content for the seeded type `implementation_migration_plan` (catalog/f/hld, mandatory); highest committed migration `0330_sales_acceptance_invoice_bridge.sql` (migrate.rs pin 330); `ADM-F-GAP-01/02` closed; session 30 (2026-12-25) approved the `implementation_migration_plan` artefact row; typed plateau rows and the Phase-F `delivery_contract` (`ADM-F-GAP-03/04`, contract body authored in the prepared live-act pack, 2026-12-25 session 31) stay open live-pending |
| Phase G — Implementation Governance | `02 §4B` compliance review, waiver, `pm.route_gate`; C-U3 staleness; P-U3; `05-model/ADM-PHASES.md` §7 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): prepared `compliance_review` catalogue (13 entries: six compliance levels, review/waiver/PDCA review calendar, Phase-G gate refusals, adopted governance baseline, prepared #3185 acts, contract chain) | Authored (#3157; session 20 2026-12-22) — prepared implementation governance content citing `COMPLIANCE_LEVELS`, the `migrations/0054_architecture.sql` review/waiver tables, the `0280`/`0283` PDCA review calendar, the gate refusals (`architecture_soi_missing`, `architecture_review_missing`, `architecture_artifact_model_stale`), `governance-baseline.md` status adopted and the read-only 2026-12-22 PT-2 measurement (100 of 153 live contracts without a compliance review); `ADM-G-GAP-01…04` closed; session 30 (2026-12-25) approved the `compliance_review` catalogue artefact row; live G-07 coverage, live Design Board/waiver/SoI proofs and live reviews/waivers stay open live-pending (`ADM-G-GAP-05…07`) |
| Phase H — Architecture Change Management | `02 §4B` (`project_register_item(kind='change')` or kata, `request_for_architecture`, end-of-tranche review); `05-model/ADM-PHASES.md` §3 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): 7 change triggers, change unit CHG-01 with `architecture_change_request`/`architecture_requirement`, prepared `request_for_architecture` contract | Authored (#3157; session 19 2026-12-22) — change triggers, change unit/artefacts, Request for Architecture Work and the nine-block Lean Canvas (7 blocks sourced, 2 GAP) prepared; `ADM-H-GAP-03` closed; session 30 (2026-12-25) closed `ADM-H-GAP-04` (architecture_change_request and architecture_requirement approved) and the Request for Architecture Work is live v2; `ADM-H-GAP-01` (live baseline_id) and `ADM-H-GAP-02` (Design Board owner placeholders) stay open live-pending |
| Requirements management (continuous) | `02 §4B` (`governed_asset(kind='requirement')`, `requirements.*`, types condition/constraint/assumption/delta); prior RQ-01…14, CON-01…08; `05-model/ADM-PHASES.md` §4.3 and `05-model/ADM-PHASE-ARTEFACTS.json` (#3157): populated `requirements_catalog` (RQ-01…RQ-14, CON-01…CON-08) | Authored (#3157; session 19 2026-12-22) — requirements catalogue content populated; constraints typed `constraint`; every RQ typed from its definition with a `type_basis`; 8 constraint edges and the `RQ-04`, `RQ-11`, `RQ-12` edges authored (`ADM-A-GAP-03/04/05` closed) — see `TRACEABILITY.md` |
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
| Standards cosplay / profile expansion | `01 §6`; `02 §7` | Profile-scoped claim (61 kinds / 11 relationships with the registry matrix since the 2026-12-22 decision); constraints = requirement tagged `constraint` in the package model; stages = `value_stream` elements; no `stage` element kind or `restricts` relationship kind invented; owner decided 2026-12-19 (Table B #7) to extend the profile with the `plateau` kind and transition/Implementation & Migration elements, and 2026-12-22 to lift the 29-kind deferral and transcribe the registry matrix; §8.6 wording stands |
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

**Decisions recorded.** `DECISION-REGISTER.md` carries the **17 canonical owner decisions** as register rows `R-01…R-17` (a new register ID, not an owner numbering) and the eight Phase B positions `P-BA-01…P-BA-08`. **All 17 are signed by the owner on 2026-12-19; decision date and adoption date are 2026-12-19** (`DECISION-REGISTER.md` §1a, §2a, §2b, §3). Deviations and directions recorded: `DP-1…DP-13` folded into v5 now (R-02); no waiver — commitment to refactor from written reports that become GitHub issues (R-03); full catalogue adoption with a GitHub issue (R-04); SAFe value stream (project) and ArchiMate value stream (enterprise/domain, BMC-linked) as distinct concepts (R-05); TOGAF capability-based planning operating model (R-06); no seed import — the database is the truth (R-12, R-14); drop and refactor `business_capability` (R-15); add the trace meta column (R-17); Business layer adopted by extending C-U9/C-U6 (P-BA-01); 3 `artifact_type` rows via DB/migration (P-BA-08); Table B #2/#3/#6/#7 and Table C adopted; OUT catalogue authored now; OUT-04 keeps both goal edges; disconnected families get a source-grounded follow-up pass. Two non-blocking prior decisions — the profile stays permissive and content provenance is deferred — were recorded as "answered/deferred — not blocking", with the `plateau` profile extension noted (Table B #7); the owner's 2026-12-22 decision supersedes the permissive stance: all 61 element kinds and the registry relationship matrix are adopted (ruleset version 2).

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
