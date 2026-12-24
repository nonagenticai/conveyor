# DRAFT — Viewpoints and Mermaid diagrams (conveyor target architecture)

**Status:** DRAFT input to C-U9 (not a published artefact; no content_hash). Sections (a)–(f)
mirror the relationships in `conveyor-target.archimate.json` (143 elements, 270 relationships) and
the canonical unit set in `../INDEX.md`; section (g) mirrors the Table C strategy artefacts in
`STRATEGY-ARTEFACTS.md` and is a non-model template; section (h) mirrors the Goal/Objective/Service
view in `KPI-HEATMAP-VIEW.md` §3 and is a non-model derivation (the model is 143 elements, 270

**Update 2026-12-22 (session 19):** authored edges were added to `conveyor-target.archimate.json` (24 COA realization, 11 stakeholder `influence`, 8 constraint `influence`, 3 requirement edges; `GO-09` now has edges). The GAP annotations in the diagrams below record the 2026-12-21 state of the #3116/#3121/#3119 passes and are kept as history; `TRACEABILITY.md` carries the session-19 resolution.
relationships, 4 views after the 2026-12-22 session-19 edge pass and the RES-03/RES-07 assignment completion). Mermaid node ids drop the hyphen from the canonical id
(`AP-01` -> `ap01`, `C-01` -> `c01`, `VS-01` -> `vs01`, `ST-01` -> `st01`, `COA-01` -> `coa01`,
`GO-01` -> `go01`, `OUT-04` -> `out04`, `P-U1` -> `PU1`); every label starts with the canonical id.

**Global legend (all diagrams).**

- `-->|influence|` = Motivation influence in the model direction `source -> target` (driver/assessment/principle -> goal).
- `-->|realization|` = Motivation/Strategy realization in the model direction `source -> target` (requirement -> principle, outcome -> goal, capability -> requirement, capability -> course_of_action, course_of_action -> goal, value_stream -> outcome).
- `-->|serving|` = Strategy serving in the model direction `capability -> value_stream`.
- `-->|assignment|` = Strategy resource assignment in the model direction `resource -> capability` (78 edges from `capability-model.md` §4 via `01-prior/02` §3.8; not drawn in the diagrams below).
- `-->|composition|` = Strategy composition in the model direction `value_stream -> stage` (a stage is a `value_stream` element with `meta.key='st-xx'`).
- `-->|flow|` = Strategy flow between stages in the documented sequence.
- In (h), `-->|via C-NN|` = the derived Goal/Objective/Service view link `business_service -> goal` through the stated `business_service -[realization]-> capability` (`BUSINESS-ARCHITECTURE.md` §6; 21 realization edges) and capability `meta.goals` (`00-decisions/02` §3b); no new ArchiMate relationship is added.
- Dashed red nodes (`gap`) are **annotations only — not elements and not edges**; no ArchiMate relation is implied.
- No Business-layer elements (business actor/role/process/function/service/object) are drawn: the package defines none. See `README.md` gap list.

---

## (a) Motivation overview

**Source:** `conveyor-target.archimate.json` Motivation elements and relationships; `00-decisions/01-principles-authoritative.md` §2a/§2b; `00-decisions/03-data-architecture-evolution.md` §3.1; `01-prior/02-strategy-motivation-analysis.md` §3–§4 (chains 1–4, crosswalk §4a).

**Legend:** purple = Motivation elements; `influence` and `realization` arrows follow the model direction. The derivation edges `AP -> GO` are from `00-decisions/01-principles-authoritative.md` §2b (mapped to `principle -[influence]-> goal` as the P0 model uses); requirement/principle and goal edges from chains are marked in each relationship's `meta.source` in the JSON. SH-01..SH-08, CON-01..CON-08, RQ-04, RQ-11 and GO-09 had no relationship edge at the 2026-12-21 state (gap box); the source-grounded pass (#3119) added `DR-02 -> GO-01`, `AS-03 -> GO-01` and `DR-08 -> GO-11` from the P0 model and the structural tenant-isolation derivation cell. **Update 2026-12-22 (session 19):** the authored edges of `ADM-PHASES.md` §2.3/§4.2/§4.3 were added (SH-01..SH-08, CON-01..CON-08, RQ-04, RQ-11, GO-09, COA-03/04/05/07 now have edges).

```mermaid
flowchart TB
  classDef mot fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  subgraph DRV["Drivers (5 of 10 connected)"]
    dr02["DR-02 Programme judged on realized benefits"]:::mot
    dr04["DR-04 CMMI-5 measurement-driven improvement by design"]:::mot
    dr05["DR-05 Duplicated marketing/sales/growth apps"]:::mot
    dr07["DR-07 Durable handoff, decision and claim row"]:::mot
    dr08["DR-08 Multi-tenant and product-application scale"]:::mot
  end
  subgraph ASM["Assessments (3 of 8 connected)"]
    as03["AS-03 The record is the programme\u2019s evidence"]:::mot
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
  subgraph OUT["Outcomes (confirmed OUT catalogue — OUT-CATALOGUE.md)"]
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
  dr02 -->|influence| go01
  dr07 -->|influence| go01
  dr04 -->|influence| go06
  dr04 -->|influence| go05
  dr05 -->|influence| go08
  dr08 -->|influence| go11
  as08 -->|influence| go04
  as04 -->|influence| go08
  as03 -->|influence| go01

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

  out04 -->|realization| go01
  out04 -->|realization| go04
  out05 -->|realization| go05
  out07 -->|realization| go08
  out10 -->|realization| go06
```

---

## (b) Strategy capability map grouped by the 7 domains

**Source:** `conveyor-target.archimate.json` capabilities `c-01..c-10, c-12..c-22` with `meta.domain` from `00-decisions/02-capability-catalogue-decision.md` §3 (L1 -> L2 map, §3a, §3b); serving edges from §3b and `01-prior/02-strategy-motivation-analysis.md` §4 chains.

**Legend:** each subgraph is one of the 7 L1 default domains (`capability_domain` codes; tenant-editable defaults). `serving` arrows point capability -> value_stream in the model direction. C-11 (Sales, `market_content`) is DEFERRED and excluded (22 defined / 21 active). Goals, stages and AP citations from §3b are stored as `meta` on each capability (not drawn as edges here); capability -> course_of_action edges are shown in diagram (d). Resource -> capability `assignment` edges (78, RES-01..RES-10 and RES-14) are in the model; sources `docs/plans/architecture/capability-model.md` §4 via `01-prior/02` §3.8, not drawn here.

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

**Legend:** `realization` arrows follow the model direction (`capability -> course_of_action`, `course_of_action -> goal`, `value_stream -> outcome`, `outcome -> goal`). GAP boxes are annotations only. **Both OUT-04 edges are kept per the owner decision (GAP-08, 2026-12-19): `OUT-04 -> GO-01` (chain 1) and `OUT-04 -> GO-04` (chain 3)**. Chain 4's diagram labels "RQ-14" with RQ-12's M8 definition; the model translates that edge to RQ-12 by definition match (documented in README). COA-03/04/05/07 and GO-09 have no realization edge in the model.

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
  subgraph OUTS["Outcomes (Motivation; confirmed OUT catalogue — OUT-CATALOGUE.md)"]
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

  out04 -->|realization| go01
  out04 -->|realization| go04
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

---

## (g) Table C strategy artefacts — horizons, canvas, workshop sequence, continuum

**Source:** `STRATEGY-ARTEFACTS.md` §1–§4 (owner decision 2026-12-19, Table C: `DECISION-REGISTER.md` §2b; `03-sources/06-framework-application.md` Table C; deck 1/2 slides 52–56; articles §3–§7). **Not a model view:** no ArchiMate element or relationship is added to `conveyor-target.archimate.json` (143 elements at authoring; 143 elements, 270 relationships, 4 views after the 2026-12-22 edge passes). Dashed red nodes are GAP annotations, not elements or edges. Canvas cells, SWOT/BSC slots and unsourced fields stay GAP (`TC-GAP-01…TC-GAP-09`).

```mermaid
flowchart LR
  classDef stage fill:#e6f0f7,stroke:#2a5d7a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  IN["Inputs: Ambition, Vision, Public policy, Market"]:::stage
  W1["Workshop 1: Three horizons, Business Model Canvas, Power grid"]:::stage
  W2["Workshop 2: Business Model Canvas, Target operating model, Business blueprint"]:::stage
  W3["Workshop 3: Adaptive architecture, Value stream map, Capability map"]:::stage
  IN --> W1
  W1 --> W2
  W2 --> W3

  subgraph CANVAS["Business Model Canvas by horizon — 3 canvases x 9 blocks"]
    H1["H1 Improvements to the current situation"]:::stage
    H2["H2 Renewal and new business"]:::stage
    H3["H3 Innovation and future developments"]:::stage
  end
  W1 --> CANVAS
  W2 --> CANVAS

  SWOT["SWOT template: 4 slots [T] — conveyor content GAP"]:::gap
  BSC["Balanced Scorecard template: 4 perspectives [T] — targets GAP"]:::gap
  CONT["Enterprise Continuum: ABB / SBB / deployed solutions — 3 approaches; deployed-solution approach GAP"]:::gap
  TPL["Industry capability templates: BIAN, Business Architecture Guild — reference only; mapping GAP"]:::gap

  CANVAS --- CONT
  SWOT --- BSC
  CONT --- TPL
```
---

## (h) Goal/Objective/Service view — goals `GO-01…GO-12` served by the 21 active business services

**Source:** `KPI-HEATMAP-VIEW.md` §3 (owner decision 2026-12-19, `P-BA-05`);
`conveyor-target.archimate.json` goals `GO-01…GO-12` (`01-prior/02` §3.4) and capability
`meta.goals`; `docs/architecture/conveyor-strategy/models/business_hld.archimate.json`
business services `BS-01…BS-22` and 21 `business_service -[realization]-> capability` edges
(`BUSINESS-ARCHITECTURE.md` §6); deck 1/2 slide 49 objective. **Not a model view:** no
ArchiMate element, relationship or view is added to either model (the Motivation/Strategy
model stays 143 elements, 270 relationships, 4 views; the Phase B model stays at least 164 elements,
318 relationships, 5 views). Arrows are the derived view link `service -> goal` through the
stated `business_service -[realization]-> capability` and capability `meta.goals` trace — the
view states no direct `business_service -> goal` edge in any source, and none is invented.
`BS-11` Sales is deferred and excluded; the service metric per goal is GAP (`KPI-GAP-07`); a
live model-backed view is GAP (`KPI-GAP-08`).

```mermaid
flowchart TB
  classDef obj fill:#f6ecd2,stroke:#8a6d1f,color:#111
  classDef goal fill:#eee6f7,stroke:#6a3d9a,color:#111
  classDef svc fill:#e2f0d9,stroke:#3b7a2a,color:#111
  classDef gap fill:#fde8e8,stroke:#b33,stroke-dasharray:4 3,color:#111

  OBJ["Objective (slide 49): Business and IT configurations that support current and future strategies."]:::obj
  subgraph GOALS["Goals GO-01..GO-12 (Motivation)"]
    go01["GO-01 GO-01 Auditable decisions (B1)"]:::goal
    go02["GO-02 GO-02 One model, one store; jobs not code paths (B5, B6)"]:::goal
    go03["GO-03 GO-03 Governed delivery-item completion"]:::goal
    go04["GO-04 GO-04 Benefits realised against frozen baselines"]:::goal
    go05["GO-05 GO-05 Self-development under own gates (B3)"]:::goal
    go06["GO-06 GO-06 CMMI-5 loop standing (B11)"]:::goal
    go07["GO-07 GO-07 Tool estate governed through one broker (B2)"]:::goal
    go08["GO-08 GO-08 Pull-based marketing and sales on governed runs (B8)"]:::goal
    go09["GO-09 GO-09 Strategy-to-completed-work-package outcome chain"]:::goal
    go10["GO-10 GO-10 Public, reviewable design record (B4)"]:::goal
    go11["GO-11 GO-11 Tenant-owned model and three surfaces; agent platform MCP-only (B12)"]:::goal
    go12["GO-12 GO-12 Predictable delivery (B6)"]:::goal
  end
  subgraph SVCS["Business services BS-01..BS-22 (21 active; BS-11 deferred and excluded)"]
    bs01["BS-01 Portfolio and programme management (C-01)"]:::svc
    bs02["BS-02 Enterprise architecture design (ADM) (C-02)"]:::svc
    bs03["BS-03 Project delivery (C-03)"]:::svc
    bs04["BS-04 Work-package completion (C-04)"]:::svc
    bs05["BS-05 Decision forums (C-05)"]:::svc
    bs06["BS-06 Accountability assignment (RACI) (C-06)"]:::svc
    bs07["BS-07 Measurement and improvement (C-07)"]:::svc
    bs08["BS-08 Tool governance (C-08)"]:::svc
    bs09["BS-09 Software delivery and operations (C-09)"]:::svc
    bs10["BS-10 Marketing (C-10)"]:::svc
    bs12["BS-12 Content production (C-12)"]:::svc
    bs13["BS-13 Content analysis (C-13)"]:::svc
    bs14["BS-14 Website review and redesign (C-14)"]:::svc
    bs15["BS-15 Web presence (C-15)"]:::svc
    bs16["BS-16 Knowledge and memory (C-16)"]:::svc
    bs17["BS-17 Agent integration (C-17)"]:::svc
    bs18["BS-18 Strategy and motivation modelling (C-18)"]:::svc
    bs19["BS-19 Architecture governance and compliance (C-19)"]:::svc
    bs20["BS-20 Capability-based planning (C-20)"]:::svc
    bs21["BS-21 Benefits realisation management (C-21)"]:::svc
    bs22["BS-22 Data architecture and ownership (C-22)"]:::svc
  end
  gapbs11["GAP: BS-11 Sales is DEFERRED with C-11; absent from the view"]:::gap

  bs01 -->|via C-01| go09
  bs01 -->|via C-01| go12
  bs02 -->|via C-02| go01
  bs02 -->|via C-02| go09
  bs03 -->|via C-03| go04
  bs03 -->|via C-03| go09
  bs04 -->|via C-04| go01
  bs04 -->|via C-04| go03
  bs05 -->|via C-05| go01
  bs05 -->|via C-05| go09
  bs06 -->|via C-06| go01
  bs06 -->|via C-06| go09
  bs07 -->|via C-07| go05
  bs07 -->|via C-07| go06
  bs08 -->|via C-08| go07
  bs09 -->|via C-09| go03
  bs09 -->|via C-09| go05
  bs10 -->|via C-10| go08
  bs12 -->|via C-12| go08
  bs13 -->|via C-13| go08
  bs14 -->|via C-14| go08
  bs15 -->|via C-15| go08
  bs15 -->|via C-15| go10
  bs16 -->|via C-16| go01
  bs16 -->|via C-16| go06
  bs17 -->|via C-17| go11
  bs17 -->|via C-17| go12
  bs18 -->|via C-18| go01
  bs18 -->|via C-18| go09
  bs19 -->|via C-19| go01
  bs20 -->|via C-20| go04
  bs20 -->|via C-20| go09
  bs21 -->|via C-21| go01
  bs21 -->|via C-21| go04
  bs22 -->|via C-22| go01
  bs22 -->|via C-22| go02
  bs22 -->|via C-22| go12
```

---

## (i) Standard viewpoint catalogue — ArchiMate 3.2 registry (25 viewpoints)

**Source snapshot:** `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json` (ruleset `archimate-3.2/archi-5.10.0`, source sha256 `8f4494b06d92ce480442bff506d8e08ecbe2a71bc62325cef350c12f758f0499`; README report in the same directory). **Authored catalogue:** `### Viewpoints — standard catalogue` in `.claude/skills/archimate-modeller/SKILL.md` (a harness skill outside the docs pack; the linked snapshot and report are the pack's record).

**Counts and relation to the authored diagram keys (update 2026-12-23: 25 mapped, 0 GAP).** The registry carries **25 standard viewpoints**; all 25 are catalogued in the skill with their registry id, name and `allowed_concepts` (the union of allowed concepts is all 61 profile kinds). Every registry viewpoint has `allowed_relationships: []`; that snapshot limitation is unchanged and records no per-viewpoint edge list. All 25 standard viewpoints now map to a seeded conveyor diagram key and no explicit **GAP** remains: the 13 new diagram keys (`organization`, `business_process_cooperation`, `product`, `application_cooperation`, `application_structure`, `application_usage`, `service_realization`, `physical`, `requirements_realization`, `strategy`, `outcome_realization`, `resource`, `layered`) were seeded by migration 0283 (2026-12-23) and carry authored spec-grounded edge rows from the ArchiMate 3.2 specification viewpoint descriptions (Appendix C) and relationship definitions, while ten earlier diagram mappings and two seeded non-diagram mappings (`stakeholder_map` matrix, `driver_goal_objective` catalog) are unchanged and reuse their keys' authored edge rows or the profile-matrix rule. Every authored edge is matrix-legal under the 61-kind profile matrix (`relationship_allowed`); `scripts/ci/tests/archimate_viewpoints.sh` asserts 25 mapped / 0 GAP and rejects a tampered illegal edge. The diagrams (a)–(h) above are unchanged; the catalogue adds no model element, edge or view to `conveyor-target.archimate.json`.

Feature: Standard ArchiMate 3.2 viewpoint catalogue

  As the architecture programme,
  I want every standard ArchiMate 3.2 registry viewpoint catalogued with profile-legal concepts and edges,
  so that an archimate-modeller session can name any standard viewpoint without inventing kinds.

  @verify=ARCHVP.1
  Scenario: The snapshot and the skill name all 25 standard viewpoints
    Given the registry viewpoint snapshot `docs/evidence/architecture-buildout/archimate-viewpoints-2026-12-22/registry-viewpoints.json`
    When `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.1` runs
    Then the snapshot carries 25 viewpoints, `ruleset_id`, `license_notice`, source sha256 and fetch date
    And the archimate-modeller standard catalogue names all 25 standard viewpoint ids and names with their allowed concepts, maps all 25 to seeded keys (0 GAP) and carries 13 authored spec-grounded edge rows

  @verify=ARCHVP.2
  Scenario: Every authored edge cell and standard allowed concept is matrix-legal
    Given the 61-kind profile matrix and the 11 relationship kinds in `crates/domain/src/profile/archimate.rs`
    When `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.2` replays every edge cell in the modelling skills' `### Viewpoints` tables
    Then every edge kind is a profile relationship kind, every endpoint is a profile element kind, every edge is matrix-legal, every standard allowed concept is a profile kind and the 13 authored standard rows are present
    And a tampered copy with one illegal edge or unknown kind fails the checker (fail-closed)

  @verify=ARCHVP.3
  Scenario: The Rust viewpoint tests and the skill text agree
    Given `crates/domain/tests/profile_viewpoints.rs` and the modelling skills
    When `bash scripts/ci/tests/archimate_viewpoints.sh ARCHVP.3` checks the test names, the 25-entry catalogue and stale viewpoint counts
    Then the standard catalogue test and existing viewpoint test names appear in both the test file and the skill text and no stale viewpoint count remains
