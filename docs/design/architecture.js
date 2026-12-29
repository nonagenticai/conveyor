/* System architecture — ArchiMate 3.2 high-level views, pre-rendered Mermaid low-level
   diagrams and the UI-destination map for SPEC_V2. Local design study only: every
   record is a fixture, no backend is called, and each V2 element is a proposal. */
"use strict";
window.ArchitecturePack = (function () {
  let api = null;
  const state = { tab: "High level" };
  const TABS = [
    "High level",
    "Capability envelope",
    "Runtime",
    "Data & knowledge",
    "Improvement & delivery",
    "Model record",
    "UI map",
  ];
  const E = (value) =>
    String(value).replace(
      /[&<>"']/g,
      (ch) =>
        ({
          "&": "&amp;",
          "<": "&lt;",
          ">": "&gt;",
          '"': "&quot;",
          "'": "&#39;",
        })[ch],
    );
  const badge = (label, tone = "") =>
    api ? api.badge(label, tone) : `<span class="badge ${tone}">${E(label)}</span>`;
  const button = (label, data, cls = "", symbol = "") =>
    api ? api.btn(label, "navigate", data, cls, symbol) : label;

  /* ---------------------------------------------------------------- Mermaid sources */
  const SOURCES = {
    "data-full-scope": `%% Full-scope data landscape - docs/plans/architecture/data-architecture-review.md sections 2-3
%% v1 = store in the record catalogue (422 tables, 13 contexts, 332 migrations);
%% ext = external store or surface outside the record catalogue (measured 2026-12-15);
%% the join between systems is a typed action or a pinned reference, never a cross-database join.
%% Every node is declared; every edge endpoint is a declared node id.
flowchart TB
  subgraph RECORD["Record DB — 422 tables · 13 contexts · 332 migrations (v1)"]
    R_SPINE["spine (46)<br/>tenant · app_user · approval · decision<br/>event · audit_event · action_invocation · schedule"]:::v1
    R_DELIVERY["delivery (58)<br/>portfolio · programme · tranche · project · wbs<br/>baselines · registers · development_* · record_*"]:::v1
    R_WORK["work (88) · organisation (21)<br/>board · card · run · process · position · meeting"]:::v1
    R_ARCH["architecture (39) · knowledge (99)<br/>artefacts · contracts · models · governed_asset<br/>document · procedure · authoring"]:::v1
    R_INFRA["inference (29) · benefits (6)<br/>prompt · tool · toolkit · tool_call · runner_*<br/>capability · benefit_*"]:::v1
    R_INSTR["eval (12) · benchmark (4) · kata (7)<br/>operations (10) · licensing (3)"]:::v1
  end

  subgraph EXTSTORE["External service stores (ext) — 4 services · 24 migration files · 88 tables"]
    E_RESEARCH["research — 10 tables<br/>media · discovery"]:::ext
    E_LIC["licensing — 22 tables<br/>apps · bundles · licences · tokens"]:::ext
    E_ROUTER["inference-router — 9 tables<br/>policy · replay · inference_call ledger"]:::ext
    E_SCI["scientific — 47 tables<br/>reviews · corpus · screening · evidence"]:::ext
  end

  STRATA["strata (ext)<br/>packs · stores · leaves · document chunks · embeddings<br/>pinned by capability_knowledge · knowledge_pack_ref<br/>document.external_ref · work_package_memory"]:::ext

  MINIO["MinIO (ext) — bucket conveyor-documents<br/>tenant/&lt;tenant_id&gt;/… · SSE · sha256<br/>document.object_key + content_hash<br/>runner_artefact.object_key + sha256"]:::ext

  subgraph SERVED["Served record and design pack (v1)"]
    SNAP["record_snapshot · record_state · record_refresh<br/>version · source_sha · json (newest two kept)"]:::v1
    RPAGE["record_page<br/>version · path · content bytea · sha256"]:::v1
    OUTPAGE["published outputs and design pack<br/>output-&lt;document-id&gt;.html · standards pages<br/>provenance hash = document.content_hash"]:::v1
  end

  subgraph EXEC["Execution surfaces (ext)"]
    GH["GitHub repositories · issues · PRs · CI runs<br/>pinned: repository · development_step evidence<br/>card.meta.issue · issue_ref"]:::ext
    K8S["Kubernetes jobs and namespaces<br/>pinned: runner_run · tool_binding.meta.namespace"]:::ext
    FLEET["coding fleet · tool backends<br/>pinned: tool_call · tool_id · toolkit_version"]:::ext
  end

  R_SPINE -->|"typed actions (no cross-DB join)"| E_RESEARCH
  R_SPINE -->|"licence sync client"| E_LIC
  R_SPINE -->|"completions.create / inference.chat"| E_ROUTER
  R_WORK -->|"scientific_stats.* / scientific_formal.*"| E_SCI
  R_ARCH -->|"knowledge.query · ingest.* (pinned packs)"| STRATA
  R_WORK -->|"memory.consolidate · memory.recall"| STRATA
  R_ARCH -->|"document bytes (tenant prefix, hash)"| MINIO
  R_INFRA -->|"runner_artefact bytes"| MINIO
  R_DELIVERY -->|"worker writes snapshot + pages (one tx)"| SNAP
  SNAP -->|"page bytes at snapshot version"| RPAGE
  R_ARCH -->|"render output-&lt;id&gt;.html from document row"| OUTPAGE
  RPAGE -->|"standards pages served"| OUTPAGE
  R_DELIVERY -->|"pinned reference"| GH
  R_INFRA -->|"runner_run · tool_binding"| K8S
  R_INFRA -->|"tool_call via broker"| FLEET

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "data-lineage-chain": `%% End-to-end data lineage chain - docs/plans/architecture/data-architecture-review.md DA-R02 and DA-R09
%% Solid edges are recorded today (FK, stored id/hash/version/ref) and can be joined by hand;
%% dashed edges are the named missing links the lineage read model must close or report.
%% v1 = record object that exists at main (measured 2026-12-15); ext = external store/surface.
%% Every node is declared; every edge endpoint is a declared node id.
flowchart LR
  SRC["source / intake (ext)<br/>document · URL · SOP · RDF · conversation<br/>tool response · model response"]:::ext
  ACT["action_invocation<br/>actor · action · input_hash · outcome · trace_id"]:::v1
  RUN["run · run_step · decision · approval<br/>approval_decision · card_ledger"]:::v1
  LEDGER["ledgers<br/>tool_call · inference_call · knowledge_retrieval<br/>eval_trace · audit_event · gate_refusal"]:::v1
  REC["record rows<br/>typed FKs + loose refs (run_id, trace_id, …)"]:::v1
  EV["event (outbox) · revision · trace_link"]:::v1
  DOC["document<br/>id · content_hash · object_key · external_ref"]:::v1
  OBJ["MinIO object (ext)<br/>sha256 verified on read"]:::ext
  STRATA["strata pack / store / document (ext)<br/>pins: capability_knowledge · knowledge_pack_ref"]:::ext
  SNAP["record_snapshot<br/>version · source_sha · json"]:::v1
  RPAGE["record_page<br/>version · path docs/standards/&lt;id&gt;.html · sha256"]:::v1
  OUT["output-&lt;document-id&gt;.html<br/>provenance hash = document.content_hash"]:::v1
  TRACE["trace_links.view (bounded)<br/>requirement/run → card → run → step<br/>→ artefact → tool_call; capped"]:::v1

  SRC -->|"action call"| ACT
  ACT -->|"invocation recorded"| LEDGER
  RUN -->|"run/step refs"| ACT
  RUN -->|"run_id / step_id (loose)"| LEDGER
  LEDGER -->|"FK where typed (tool_call, decision)"| REC
  ACT -->|"audit_event, event"| EV
  REC -->|"mutations bump record_state"| SNAP
  REC -->|"FK / id"| DOC
  DOC -->|"content_hash + object_key"| OBJ
  REC -->|"pins"| STRATA
  SNAP -->|"pages inserted in the same tx"| RPAGE
  DOC -->|"id in filename + provenance hash"| OUT
  RPAGE -->|"standards pages"| OUT
  REC -->|"trace_link edges"| TRACE

  RPAGE -.->|"missing: no document_id, no snapshot FK, no per-page source_sha"| DOC
  OUT -.->|"missing: no recorded row-level source edge"| REC
  LEDGER -.->|"missing: loose run_id/trace_id, no FK"| RUN
  ACT -.->|"missing: input body not retained (input_hash only)"| SRC
  STRATA -.->|"missing: leaf_ids fetched live, never persisted"| REC
  SNAP -.->|"missing: source_sha is a git commit, not source rows"| REC

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "data-master-metadata": `%% Data master and metadata layers - docs/plans/architecture/data-architecture-review.md, data-maturity-roadmap.md
%% v1 = exists at main (measured 2026-12-15); v2 = proposed by the roadmap (no row or action yet);
%% ext = external store outside the record catalogue; the join is a pinned reference, never a copy.
%% Every node is declared; every edge endpoint is a declared node id.
flowchart TB
  subgraph META["Metadata layers — today to target"]
    PHYS["Physical schema<br/>migrations/*.sql · 332 files<br/>tables · foreign keys · RLS · lifecycle columns"]:::v1
    CAT["Table catalogue<br/>data-entities.json v2 · 422 tables<br/>13 contexts · 13 global allowlist"]:::v1
    DICT["Column dictionary (H0, proposed)<br/>column · type · nullable · default<br/>business definition · glossary term"]:::v2
    GLOSS["Business glossary (H0, proposed)<br/>term · definition · owner · steward"]:::v2
    ANNOT["Governance annotations (H1, proposed)<br/>owner · steward · classification<br/>retention class · quality rule"]:::v2
    LIN["Lineage graph (H1, proposed)<br/>recorded edges from ledgers and refs<br/>declared edges from the models"]:::v2
    MAT["Data maturity read model (H3, proposed)<br/>dimensions and levels computed from rows"]:::v2
  end

  PHYS -->|"replay + drift gate (check-data-architecture.py)"| CAT
  CAT -->|"extend schema data-entities/v2"| DICT
  DICT --> GLOSS
  CAT -->|"annotate every table and column"| ANNOT
  DICT --> LIN
  PHYS -.->|"declared schema lineage"| LIN
  ANNOT --> MAT
  LIN --> MAT

  subgraph MASTER["Master entities — systems of record in the record DB"]
    M_TENANT["tenant · slug<br/>the scoping root"]:::v1
    M_USER["app_user · global identity<br/>scoped by membership"]:::v1
    M_ORG["industry · department · position<br/>job_catalogue · job_release"]:::v1
    M_PROJ["portfolio · programme · project<br/>natural keys: key / slug"]:::v1
    M_CAP["capability · job_binding<br/>release_hash pinned"]:::v1
    M_TOOL["tool · toolkit<br/>versioned, pinned"]:::v1
    M_DOC["document · content hash<br/>bytes in MinIO"]:::v1
    REG["Master entity register (H2, proposed)<br/>canonical key · system of record · owner"]:::v2
    XWALK["Identity crosswalk (H2, proposed)<br/>record ref <-> external id<br/>strata pack / leaf · router model<br/>licence · repository / issue"]:::v2
    EXT["External stores (ext)<br/>strata · inference router · licensing<br/>GitHub / CI · cluster"]:::ext
  end

  M_TENANT --> REG
  M_USER --> REG
  M_ORG --> REG
  M_PROJ --> REG
  M_CAP --> REG
  M_TOOL --> REG
  M_DOC --> REG
  REG --> XWALK
  XWALK -->|"pinned reference, never a copy"| EXT

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "data-maturity-roadmap": `%% Data maturity roadmap - docs/plans/architecture/data-maturity-roadmap.md
%% Dimensions -> horizons -> units. v1 = unit filed from the roadmap; v2 = later horizon (proposed);
%% ext = the measured as-is. Status is the queue and the coverage record, never this diagram.
%% Every node is declared; every edge endpoint is a declared node id.
flowchart LR
  subgraph DIMS["Maturity dimensions (10) — docs/plans/architecture/data-maturity-roadmap.md section 2"]
    D_ARCH["Data architecture and modelling"]:::v1
    D_META["Metadata management"]:::v1
    D_GOV["Data governance and ownership"]:::v1
    D_LIN["Data lineage and provenance"]:::v1
    D_MDM["Master and reference data"]:::v1
    D_QUAL["Data quality"]:::v1
    D_SEC["Security, tenancy and classification"]:::v1
    D_LIFE["Lifecycle and retention"]:::v1
    D_INT["Integration and dissemination"]:::v1
    D_MEAS["Measurement and improvement"]:::v1
  end

  ASIS["Measured as-is (2026-12-15)<br/>architecture L3 · metadata L2 · lineage L2<br/>governance L1 · master data L1 · quality L1<br/>tenancy L3 (classification absent)<br/>lifecycle L2 · integration L3 · measurement L1"]:::ext

  subgraph H0["H0 — catalogue truth"]
    U1["U1 metadata management<br/>column dictionary · glossary<br/>owner · classification · retention fields<br/>drift gate refuses an undescribed column"]:::v1
  end

  subgraph H1["H1 — policy and provenance"]
    U2["U2 data governance<br/>ownership, classification, quality measures,<br/>retention policy rows and gate"]:::v1
    U3["U3 data lineage<br/>end-to-end lineage read model<br/>and provenance query over ledgers and refs"]:::v1
  end

  subgraph H2["H2 — identity"]
    U4["U4 master data management<br/>master entity register · source-of-truth matrix<br/>cross-system identity crosswalk · no-copy gate"]:::v1
  end

  subgraph H3["H3 — standing measured loop (owner decision)"]
    FOLLOW["Data maturity read model from rows<br/>quality and retention measures · thresholds<br/>data incidents · C1 improvement loop"]:::v2
  end

  ASIS --> H0
  D_ARCH --> U1
  D_META --> U1
  D_GOV --> U2
  D_QUAL --> U2
  D_SEC --> U2
  D_LIFE --> U2
  D_LIN --> U3
  D_MDM --> U4
  D_INT --> FOLLOW
  D_MEAS --> FOLLOW

  H0 --> H1
  U1 --> U2
  U1 -.-> U3
  H1 --> H2
  H2 --> H3

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "plateau-roadmap": `%% Plateau roadmap - docs/plans/architecture/plateau-plan.md sections 2-4
%% Programme plateaus -> tranche plateaus -> seed projects (seed/programme.json meta.tranche).
%% v1 = a delivery plateau, tranche or project with no declared PSA/HLD/SD artefact obligation
%%      (the seed declares none for any project);
%% v2 = a tranche or project whose own plan declares PSA and/or HLD (six projects, six tranches);
%% ext = the as-is and target programme plateaus.
%% Every node is declared; every edge endpoint is a declared node id.
flowchart TB
  PASIS["P-programme-2026<br/>as-is · current-state.md §2–§5"]:::ext
  PW1["P-programme-D1-spine<br/>tranches 0–3"]:::v1
  PW2["P-programme-D2-governance<br/>tranches 4–6"]:::v1
  PW3["P-programme-D3-knowledge<br/>tranches 7–9"]:::v1
  PW4["P-programme-D4-loop<br/>tranches 10–13"]:::v1
  PW5["P-programme-D5-product<br/>tranches 14–15"]:::v1
  PTGT["P-programme-TARGET<br/>tranche 16"]:::ext
  PASIS --> PW1 --> PW2 --> PW3 --> PW4 --> PW5 --> PTGT

  subgraph G1["Spine — tranches 0–3"]
    direction TB
    PT00["P-tranche-00"]:::v2
    PT01["P-tranche-01"]:::v1
    PT02["P-tranche-02"]:::v1
    PT03["P-tranche-03"]:::v1
    P_DESIGNPUBLISH["DESIGN-PUBLISH"]:::v1
    P_GEMBAWALK["GEMBA-WALK"]:::v2
    P_P0["P0"]:::v1
    P_PLATFORM["PLATFORM"]:::v1
    P_S00["S00"]:::v1
    P_S01["S01"]:::v1
    P_SPECV2["SPEC-V2"]:::v1
    P_T0["T0"]:::v1
    PT00 --> P_DESIGNPUBLISH
    PT00 --> P_GEMBAWALK
    PT00 --> P_P0
    PT00 --> P_PLATFORM
    PT00 --> P_S00
    PT00 --> P_S01
    PT00 --> P_SPECV2
    PT00 --> P_T0
    P_S02["S02"]:::v1
    P_T1["T1"]:::v1
    P_T11["T11"]:::v1
    PT01 --> P_S02
    PT01 --> P_T1
    PT01 --> P_T11
    P_S03["S03"]:::v1
    P_T2["T2"]:::v1
    PT02 --> P_S03
    PT02 --> P_T2
    P_S04["S04"]:::v1
    P_T13["T13"]:::v1
    P_T3["T3"]:::v1
    PT03 --> P_S04
    PT03 --> P_T13
    PT03 --> P_T3
    PT00 --> PT01
    PT01 --> PT02
    PT02 --> PT03
  end
  PW1 -.-> PT00

  subgraph G2["Governance — tranches 4–6"]
    direction TB
    PT04["P-tranche-04"]:::v2
    PT05["P-tranche-05"]:::v1
    PT06["P-tranche-06"]:::v2
    P_S05["S05"]:::v1
    P_S07["S07"]:::v1
    P_S09["S09"]:::v1
    P_T4["T4"]:::v1
    P_T9["T9"]:::v1
    P_T10["T10"]:::v1
    P_T14["T14"]:::v1
    P_T16["T16"]:::v1
    P_T18["T18"]:::v1
    P_T19["T19"]:::v2
    PT04 --> P_S05
    PT04 --> P_S07
    PT04 --> P_S09
    PT04 --> P_T4
    PT04 --> P_T9
    PT04 --> P_T10
    PT04 --> P_T14
    PT04 --> P_T16
    PT04 --> P_T18
    PT04 --> P_T19
    P_S06["S06"]:::v1
    P_S08["S08"]:::v1
    P_S17["S17"]:::v1
    P_T7["T7"]:::v1
    P_T17["T17"]:::v1
    PT05 --> P_S06
    PT05 --> P_S08
    PT05 --> P_S17
    PT05 --> P_T7
    PT05 --> P_T17
    P_S06a["S06a"]:::v1
    P_S06b["S06b"]:::v1
    P_S10["S10"]:::v1
    P_S11["S11"]:::v1
    P_T19F["T19F"]:::v2
    PT06 --> P_S06a
    PT06 --> P_S06b
    PT06 --> P_S10
    PT06 --> P_S11
    PT06 --> P_T19F
    PT04 --> PT05
    PT05 --> PT06
  end
  PW2 -.-> PT04

  subgraph G3["Knowledge — tranches 7–9"]
    direction TB
    PT07["P-tranche-07"]:::v1
    PT08["P-tranche-08"]:::v1
    PT09["P-tranche-09"]:::v1
    P_S06c["S06c"]:::v1
    P_S15["S15"]:::v1
    P_S16["S16"]:::v1
    PT07 --> P_S06c
    PT07 --> P_S15
    PT07 --> P_S16
    P_S06d["S06d"]:::v1
    P_S13["S13"]:::v1
    P_S19["S19"]:::v1
    PT08 --> P_S06d
    PT08 --> P_S13
    PT08 --> P_S19
    P_S18["S18"]:::v1
    P_S20["S20"]:::v1
    P_S21["S21"]:::v1
    PT09 --> P_S18
    PT09 --> P_S20
    PT09 --> P_S21
    PT07 --> PT08
    PT08 --> PT09
  end
  PW3 -.-> PT07

  subgraph G4["Loop — tranches 10–13"]
    direction TB
    PT10["P-tranche-10"]:::v2
    PT11["P-tranche-11"]:::v1
    PT12["P-tranche-12"]:::v1
    PT13["P-tranche-13"]:::v1
    P_S12["S12"]:::v1
    P_T5["T5"]:::v1
    P_T20["T20"]:::v2
    PT10 --> P_S12
    PT10 --> P_T5
    PT10 --> P_T20
    P_S14["S14"]:::v1
    P_T6["T6"]:::v1
    P_T8["T8"]:::v1
    PT11 --> P_S14
    PT11 --> P_T6
    PT11 --> P_T8
    P_T15["T15"]:::v1
    PT12 --> P_T15
    P_A1["A1"]:::v1
    P_T12["T12"]:::v1
    PT13 --> P_A1
    PT13 --> P_T12
    PT10 --> PT11
    PT11 --> PT12
    PT12 --> PT13
  end
  PW4 -.-> PT10

  subgraph G5["Product — tranches 14–15"]
    direction TB
    PT14["P-tranche-14"]:::v2
    PT15["P-tranche-15"]:::v2
    P_M0["M0"]:::v1
    P_M1["M1"]:::v1
    P_M2["M2"]:::v1
    P_W1["W1"]:::v2
    PT14 --> P_M0
    PT14 --> P_M1
    PT14 --> P_M2
    PT14 --> P_W1
    P_ASSET["ASSET"]:::v1
    P_BLOGPROGRAMME["BLOG-PROGRAMME"]:::v1
    P_C1["C1"]:::v1
    P_C2["C2"]:::v1
    P_M3["M3"]:::v1
    P_M4["M4"]:::v1
    P_M5A["M5A"]:::v1
    P_M5B["M5B"]:::v1
    P_M5C["M5C"]:::v1
    P_M5T["M5T"]:::v2
    P_M5V["M5V"]:::v1
    P_M6["M6"]:::v1
    PT15 --> P_ASSET
    PT15 --> P_BLOGPROGRAMME
    PT15 --> P_C1
    PT15 --> P_C2
    PT15 --> P_M3
    PT15 --> P_M4
    PT15 --> P_M5A
    PT15 --> P_M5B
    PT15 --> P_M5C
    PT15 --> P_M5T
    PT15 --> P_M5V
    PT15 --> P_M6
    PT14 --> PT15
  end
  PW5 -.-> PT14

  subgraph G6["Target — tranche 16"]
    direction TB
    PT16["P-tranche-16"]:::v1
    P_M7["M7"]:::v1
    PT16 --> P_M7
  end
  PTGT -.-> PT16

  PT03 --> PT04
  PT06 --> PT07
  PT09 --> PT10
  PT13 --> PT14
  PT15 --> PT16

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "current-state-domains": `%% Current-state domain map - docs/plans/architecture/current-state.md sections 2-5
%% Four as-is domains: business, application, data, technology.
%% v1 = mechanism measured in the tree; v2 = registered/in-flight, no measured service;
%% ext = external system at the envelope edge. Status is the coverage record, never this diagram.
%% Every edge endpoint is declared in one of the four subgraphs.
flowchart LR
  subgraph BUS["Business domain (as-is)"]
    B_ORG["Positions<br/>3 industries · 14 departments · 61 jobs<br/>(21 active / 40 draft)"]:::v1
    B_OM["BS-01…BS-09<br/>portfolio · architecture · delivery<br/>work package · forums · RACI<br/>improvement · tools · software delivery"]:::v1
    B_CONTENT["BS-12…BS-15<br/>content production · analysis<br/>website review · web presence"]:::v1
    B_KNOW["BS-16/17<br/>knowledge and memory<br/>agent integration"]:::v1
    B_ABSENT["BS-10 Marketing · BS-11 Sales<br/>families exist (campaign · lead · sales)<br/>M3/M4 measure 0 · C-11 opened with M3"]:::v2
  end

  subgraph APP["Application domain (as-is)"]
    A_SERVER["apps/server<br/>serve | migrate | worker | admin"]:::v1
    A_WEB["apps/web<br/>Leptos operator UI"]:::v1
    A_WALK["apps/walk<br/>Gemba Walk client"]:::v1
    A_MEDIA["apps/media<br/>media tool backend"]:::v1
    A_SVC["apps/billing-shim · apps/host-agent<br/>apps/inference-router · apps/licenses<br/>apps/research · apps/scientific"]:::v1
    A_ACT["crates/actions<br/>ActionSpec registry<br/>1548 actions / 224 families"]:::v1
    A_DOM["crates/domain + crates/store<br/>executor contract · organisation"]:::v1
    A_BUS["crates/bus<br/>Redis outbox relay"]:::v1
    A_WF["crates/workflow<br/>V1 DAG engine (retained)"]:::v1
  end

  subgraph DATA["Data domain (as-is)"]
    D_ORG["Organisation spine<br/>industry · department<br/>job_catalogue · job_release · job_binding"]:::v1
    D_WORK["Work hierarchy<br/>portfolio · programme · project · wbs_node<br/>card · run · approval · approval_policy"]:::v1
    D_GOV["Governance and ADM<br/>architecture_artifact(+entry/link)<br/>artifact_type · adm_profile · contract<br/>compliance review · waiver · governance_body"]:::v1
    D_POS["Positions and authority<br/>position · position_authority<br/>position_delegation · raci_assignment"]:::v1
    D_DEC["Decision ledger<br/>decision · decision_option · decision_policy<br/>decision_policy_refinement · laya_inference_config"]:::v2
    D_PROC["Procedure and capability<br/>procedure · procedure_step<br/>capability"]:::v1
    D_FORUM["Decision forums<br/>meeting_type · meeting · meeting_agenda_item<br/>meeting_attendance · meeting_position"]:::v1
    D_BEN["Programme and benefits<br/>programme_tranche · programme_cadence<br/>benefit_profile · benefit_link · benefit_transition"]:::v2
    D_TOOL["Tool estate<br/>tool · toolkit · tool_binding · tool_call"]:::v1
    D_DOC["Documents and bytes<br/>document + one MinIO object"]:::v1
    D_LEDGER["Ledgers and instruments<br/>inference_call · action_invocation · event<br/>audit_event · lesson · eval* · benchmark*"]:::v1
  end

  subgraph TECH["Technology domain (as-is)"]
    T_PG["PostgreSQL 19<br/>only system of record"]:::ext
    T_REDIS["Redis<br/>event bus (nudge)"]:::ext
    T_MINIO["MinIO<br/>tenant-prefixed objects"]:::ext
    T_ROUTER["inference-router<br/>L2 generation"]:::ext
    T_LAYA["laya<br/>System-1 choice/score"]:::ext
    T_STRATA["strata_rag / strata_ingest<br/>knowledge bytes and embeddings"]:::ext
    T_KC["Keycloak<br/>identity"]:::ext
    T_K8S["Kubernetes cluster<br/>workload; ops via toolkit"]:::ext
    T_BILL["licenses / billing_service<br/>entitlement and metering"]:::ext
    T_TOOLS["Coding fleet and tool backends<br/>repo, tests, media, AHTAPol"]:::ext
    T_AGENT["Agent platform<br/>MCP consumer (external)"]:::ext
    T_HARNESS["Shared website harness<br/>external hosting"]:::ext
  end

  B_ORG --> A_SERVER
  B_OM --> A_SERVER
  B_CONTENT --> A_SERVER
  B_CONTENT -.-> A_MEDIA
  B_KNOW --> A_SERVER
  B_ABSENT -.-> A_SERVER

  A_WEB --> A_SERVER
  A_WALK --> A_SERVER
  A_MEDIA --> A_SERVER
  A_SVC --> A_SERVER
  A_SERVER --> A_ACT
  A_SERVER --> A_DOM
  A_SERVER --> A_BUS
  A_SERVER -.-> A_WF

  A_SERVER --> D_ORG
  A_SERVER --> D_WORK
  A_SERVER --> D_GOV
  A_SERVER --> D_POS
  A_SERVER --> D_DEC
  A_SERVER --> D_PROC
  A_SERVER --> D_FORUM
  A_SERVER --> D_BEN
  A_SERVER --> D_TOOL
  A_SERVER --> D_DOC
  A_SERVER --> D_LEDGER

  D_ORG --> T_PG
  D_WORK --> T_PG
  D_GOV --> T_PG
  D_POS --> T_PG
  D_DEC --> T_PG
  D_PROC --> T_PG
  D_FORUM --> T_PG
  D_BEN --> T_PG
  D_TOOL --> T_PG
  D_LEDGER --> T_PG
  D_DOC --> T_MINIO

  A_BUS --> T_REDIS
  A_SERVER --> T_ROUTER
  A_SERVER --> T_LAYA
  A_SERVER --> T_STRATA
  A_SERVER --> T_KC
  A_SERVER --> T_BILL
  A_SERVER --> T_TOOLS
  A_SERVER --> T_K8S
  A_SERVER --> T_MINIO
  A_MEDIA --> T_TOOLS
  A_MEDIA --> T_MINIO
  T_AGENT --> A_SERVER
  A_SERVER -.-> T_HARNESS

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "current-state-data": `%% Current-state data model - entities and aggregates as named in docs/SPEC_V2.md
%% Sources: section 4.1, 4.4, 5.1, 5.5, 6.8, 7, 8.1-8.3, 9.1, 10.3, 11.8.
%% No table is invented here; the four computed views (chain_of_command, position_queue,
%% working_set, team_queue) are not drawn because section 10.3 makes them computed, never stored.
%% v1 = table measured in coverage.json; v2 = specified, no measured table count;
%% ext = bytes owned outside Postgres. Every edge endpoint is declared.
flowchart TB
  subgraph ORG["Organisation spine (SPEC 4.1, 4.4, 10.3)"]
    INDUSTRY["industry"]:::v1
    DEPARTMENT["department"]:::v1
    JOB_CATALOGUE["job_catalogue"]:::v1
    JOB_RELEASE["job_release"]:::v1
    JOB_BINDING["job_binding"]:::v1
  end

  subgraph WORK["Work hierarchy (SPEC 5.1, 5.5, 10.3)"]
    PORTFOLIO["portfolio"]:::v1
    PROGRAMME["programme"]:::v1
    PROJECT["project"]:::v1
    WBS_NODE["wbs_node"]:::v1
    CARD["card"]:::v1
    RUN["run"]:::v1
    APPROVAL["approval"]:::v1
    APPROVAL_POLICY["approval_policy"]:::v1
    PROJECT_BASELINE["project_baseline"]:::v1
    REGISTER_ITEM["project_register_item"]:::v1
    PROJECT_DEP["project_dependency"]:::v2
  end

  subgraph GOV["Governance and ADM (SPEC 8.1, 10.3)"]
    GOV_BODY["governance_body"]:::v1
    ADM_PROFILE["adm_profile"]:::v1
    ARTIFACT_TYPE["artifact_type"]:::v1
    ARCH_ARTIFACT["architecture_artifact"]:::v1
    ARCH_ENTRY["architecture_artifact_entry"]:::v1
    ARCH_LINK["architecture_artifact_link"]:::v1
    ARCH_CONTRACT["architecture_contract"]:::v1
    ARCH_REVIEW["architecture_compliance_review"]:::v1
    ARCH_WAIVER["architecture_waiver"]:::v1
    ARCH_MATURITY["architecture_maturity"]:::v1
    ARCH_SKILLS["architecture_skill_assessment"]:::v1
  end

  subgraph FORUM["Decision forums (SPEC 6.8, 10.3)"]
    MEETING_TYPE["meeting_type"]:::v1
    MEETING["meeting"]:::v1
    AGENDA_ITEM["meeting_agenda_item"]:::v1
    ATTENDANCE["meeting_attendance"]:::v1
    POSITION_STANCE["meeting_position"]:::v1
  end

  subgraph POS["Positions and authority (SPEC 4.7, 10.3)"]
    POSITION["position"]:::v1
    POS_AUTH["position_authority"]:::v1
    POS_DELEG["position_delegation"]:::v1
    RACI["raci_assignment"]:::v1
    COLLAB["collaboration_request"]:::v1
    MSG_THREAD["message_thread"]:::v1
  end

  subgraph DEC["Decision ledger (SPEC 7, 10.3)"]
    DECISION["decision"]:::v2
    DEC_OPTION["decision_option"]:::v2
    DEC_POLICY["decision_policy"]:::v2
    DEC_REFINE["decision_policy_refinement"]:::v2
    LAYA_CONFIG["laya_inference_config"]:::v2
  end

  subgraph PROC["Procedure and capability (SPEC 5.6, 10.3)"]
    CAPABILITY["capability"]:::v1
    PROCEDURE["procedure"]:::v1
    PROCEDURE_STEP["procedure_step"]:::v1
  end

  subgraph BEN["Programme and benefits (SPEC 8.2-8.3, 10.3)"]
    TRANCHE["programme_tranche"]:::v2
    CADENCE["programme_cadence"]:::v2
    PROG_BASELINE["programme_baseline"]:::v2
    BEN_PROFILE["benefit_profile"]:::v2
    BEN_LINK["benefit_link"]:::v2
    BEN_TRANSITION["benefit_transition"]:::v2
    STAKEHOLDER["stakeholder_profile"]:::v2
  end

  subgraph TEL["Tool estate (SPEC 11.8)"]
    TOOL["tool"]:::v1
    TOOLKIT["toolkit"]:::v1
    TOOL_BINDING["tool_binding"]:::v1
    TOOL_CALL["tool_call"]:::v1
  end

  subgraph BYTES["Documents and bytes (SPEC 10.1, 11.10)"]
    DOCUMENT["document"]:::v1
    MINIO_OBJ["MinIO object<br/>tenant-prefixed key"]:::ext
  end

  subgraph INSTR["Ledgers and instruments (SPEC 0.1, 10.1, 10.3)"]
    INFERENCE_CALL["inference_call"]:::v1
    ACTION_INVOCATION["action_invocation"]:::v1
    EVENT["event"]:::v1
    AUDIT_EVENT["audit_event"]:::v1
    LESSON["lesson"]:::v1
    EVAL_BENCH["eval* · benchmark*"]:::v1
  end

  INDUSTRY --> DEPARTMENT
  DEPARTMENT --> JOB_CATALOGUE
  JOB_CATALOGUE --> JOB_RELEASE
  JOB_CATALOGUE --> JOB_BINDING
  JOB_RELEASE --> JOB_BINDING
  JOB_BINDING --> CAPABILITY
  JOB_BINDING --> PROCEDURE
  JOB_BINDING --> CARD

  PORTFOLIO --> PROGRAMME
  PORTFOLIO --> PROJECT
  PROGRAMME --> PROJECT
  PROJECT --> WBS_NODE
  WBS_NODE --> CARD
  CARD --> RUN
  CARD --> APPROVAL
  APPROVAL_POLICY --> APPROVAL
  PROJECT --> PROJECT_BASELINE
  PROJECT --> REGISTER_ITEM
  PROJECT --> PROJECT_DEP
  PROGRAMME --> TRANCHE
  PROGRAMME --> CADENCE
  PROGRAMME --> PROG_BASELINE
  REGISTER_ITEM --> BEN_PROFILE
  BEN_PROFILE --> BEN_LINK
  BEN_PROFILE --> BEN_TRANSITION
  PROJECT --> STAKEHOLDER

  GOV_BODY --> MEETING_TYPE
  GOV_BODY --> ARCH_MATURITY
  GOV_BODY --> ARCH_SKILLS
  MEETING_TYPE --> MEETING
  MEETING --> AGENDA_ITEM
  MEETING --> ATTENDANCE
  MEETING --> CARD
  AGENDA_ITEM --> POSITION_STANCE
  AGENDA_ITEM --> APPROVAL
  ADM_PROFILE --> ARTIFACT_TYPE
  ARTIFACT_TYPE --> ARCH_ARTIFACT
  ARCH_ARTIFACT --> ARCH_ENTRY
  ARCH_ARTIFACT --> ARCH_LINK
  ARCH_ARTIFACT --> ARCH_CONTRACT
  ARCH_ARTIFACT --> DOCUMENT
  ARCH_CONTRACT --> ARCH_REVIEW
  ARCH_CONTRACT --> PROJECT
  ARCH_REVIEW --> ARCH_WAIVER

  POSITION --> POS_AUTH
  POSITION --> POS_DELEG
  POSITION --> RACI
  POSITION --> COLLAB
  POSITION --> MSG_THREAD
  POS_AUTH --> DEC_POLICY
  RACI --> DEC_POLICY
  ATTENDANCE --> POSITION

  DEC_POLICY --> DEC_REFINE
  DEC_REFINE --> LAYA_CONFIG
  DEC_POLICY --> DEC_OPTION
  DEC_OPTION --> DECISION
  DEC_POLICY --> DECISION
  DECISION --> RUN

  CAPABILITY --> PROCEDURE
  PROCEDURE --> PROCEDURE_STEP

  TOOLKIT --> TOOL
  TOOLKIT --> TOOL_BINDING
  TOOL --> TOOL_CALL
  TOOL_BINDING --> TOOL_CALL
  TOOL_CALL --> RUN

  TRANCHE --> APPROVAL
  DOCUMENT --> MINIO_OBJ

  RUN --> ACTION_INVOCATION
  RUN --> INFERENCE_CALL
  RUN --> EVAL_BENCH
  ACTION_INVOCATION --> EVENT
  EVENT --> AUDIT_EVENT
  LESSON --> EVENT
  CARD --> DOCUMENT

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "future-state-domains": `%% Future-state domain map - docs/plans/architecture/future-state.md sections 2-5
%% Four target domains: business, application, data, technology.
%% v1 = continues an as-is element (current-state.md sections 2-5); v2 = target element that closes
%% an as-is gap or is a new target service; ext = external system at the envelope edge.
%% Status is the coverage record, never this diagram. Every edge endpoint is declared in a subgraph.
flowchart LR
  subgraph BUS["Business domain (target)"]
    B_OM["BS-01…BS-09 (C-01…C-09)<br/>portfolio · architecture · delivery<br/>work package · forums · RACI<br/>improvement · tools · software delivery"]:::v1
    B_CONTENT["BS-12…BS-15 (C-12…C-15)<br/>content production · analysis<br/>website review · web presence"]:::v1
    B_KNOW["BS-16/17 (C-16/C-17)<br/>knowledge and memory<br/>agent integration"]:::v1
    B_MS["BS-10 Marketing · BS-11 Sales<br/>target: AS-31/AS-33 typed-card service<br/>(closes G-01)"]:::v2
    B_SEAT["Target accountability<br/>R-H01–R-H12 · accountable seat R-H12<br/>per capability (P2-04 remedy)"]:::v2
  end

  subgraph APP["Application domain (target)"]
    A_SERVER["apps/server — one binary :8930<br/>action registry · domain · broker<br/>instruments · one run path"]:::v1
    A_WEB["apps/web — Leptos operator UI"]:::v1
    A_WALK["apps/walk — Gemba Walk client"]:::v1
    A_EXEC["executors<br/>procedure | internal_agent<br/>extensible executor_kind"]:::v1
    A_LAD["decision ladder L0–L3<br/>L1 laya · L2 generation · L3 human"]:::v1
    A_MS["AS-31 Marketing campaign/lead<br/>AS-33 Sales lead-to-order<br/>typed-card target contract"]:::v2
    A_MCP["/mcp — task-level projects.execute<br/>agent platform is an MCP consumer"]:::v1
    A_MEDIA["apps/media — media tool backend<br/>application component, TS-08 beneath"]:::v1
  end

  subgraph DATA["Data domain (target)"]
    D_ORG["Organisation spine<br/>industry · department<br/>job_catalogue · job_release · job_binding"]:::v1
    D_WORK["Work hierarchy<br/>portfolio · programme · project · wbs_node<br/>card · run · approval · approval_policy"]:::v1
    D_GOV["Governance and ADM<br/>architecture_artifact(+entry/link)<br/>artifact_type · adm_profile · contract<br/>compliance review · waiver · governance_body"]:::v1
    D_POS["Positions and authority<br/>position · position_authority<br/>position_delegation · raci_assignment"]:::v1
    D_DEC["Decision ledger<br/>decision · decision_option · decision_policy<br/>decision_policy_refinement · laya_inference_config"]:::v1
    D_PROC["Procedure and capability<br/>procedure · procedure_step<br/>capability"]:::v1
    D_FORUM["Decision forums<br/>meeting_type · meeting · meeting_agenda_item<br/>meeting_attendance · meeting_position"]:::v1
    D_BEN["Programme and benefits<br/>programme_tranche · programme_cadence<br/>benefit_profile · benefit_link · benefit_transition"]:::v1
    D_TOOL["Tool estate<br/>tool · toolkit · tool_binding · tool_call"]:::v1
    D_DOC["Documents and bytes<br/>document + one MinIO object"]:::v1
    D_LEDGER["Ledgers and instruments<br/>inference_call · action_invocation · event<br/>audit_event · lesson · eval* · benchmark*"]:::v1
  end

  subgraph TECH["Technology domain (target)"]
    T_PG["PostgreSQL 19<br/>only system of record (TS-01)"]:::ext
    T_REDIS["Redis<br/>event bus, a nudge (TS-03)"]:::ext
    T_MINIO["MinIO<br/>tenant-prefixed objects (TS-02)"]:::ext
    T_ROUTER["inference-router<br/>L2 generation (TS-04)"]:::ext
    T_LAYA["laya<br/>System-1 L1 rung (TS-05)"]:::ext
    T_STRATA["strata_rag / strata_ingest<br/>knowledge bytes and embeddings (TS-06)"]:::ext
    T_KC["Keycloak<br/>identity (TS-07)"]:::ext
    T_K8S["Kubernetes cluster<br/>workload and ops (TS-08)"]:::ext
    T_BILL["licenses / billing_service<br/>entitlement and metering (TS-09)"]:::ext
    T_TOOLS["Coding fleet and tool backends<br/>repo, tests, media, AHTAPol"]:::ext
    T_AGENT["Agent platform<br/>MCP consumer (external)"]:::ext
    T_HARNESS["Shared website harness<br/>external hosting"]:::ext
  end

  B_SEAT -.-> B_OM
  B_OM --> A_SERVER
  B_CONTENT --> A_SERVER
  B_CONTENT --> A_MEDIA
  B_KNOW --> A_SERVER
  B_MS --> A_MS
  A_MS --> A_SERVER
  A_MS --> D_WORK

  A_WEB --> A_SERVER
  A_WALK --> A_SERVER
  T_AGENT --> A_MCP
  A_MCP --> A_SERVER
  A_SERVER --> A_EXEC
  A_EXEC --> A_LAD
  A_SERVER --> A_MEDIA

  A_SERVER --> D_ORG
  A_SERVER --> D_WORK
  A_SERVER --> D_GOV
  A_SERVER --> D_POS
  A_SERVER --> D_DEC
  A_SERVER --> D_PROC
  A_SERVER --> D_FORUM
  A_SERVER --> D_BEN
  A_SERVER --> D_TOOL
  A_SERVER --> D_DOC
  A_SERVER --> D_LEDGER

  D_ORG --> T_PG
  D_WORK --> T_PG
  D_GOV --> T_PG
  D_POS --> T_PG
  D_DEC --> T_PG
  D_PROC --> T_PG
  D_FORUM --> T_PG
  D_BEN --> T_PG
  D_TOOL --> T_PG
  D_LEDGER --> T_PG
  D_DOC --> T_MINIO

  A_SERVER --> T_REDIS
  A_SERVER --> T_ROUTER
  A_SERVER --> T_LAYA
  A_SERVER --> T_STRATA
  A_SERVER --> T_KC
  A_SERVER --> T_BILL
  A_SERVER --> T_K8S
  A_SERVER --> T_TOOLS
  A_SERVER --> T_MINIO
  A_MEDIA --> T_TOOLS
  A_MEDIA --> T_MINIO
  A_MCP --> T_KC
  A_SERVER -.-> T_HARNESS

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "future-state-transition": `%% Future-state transition - docs/plans/architecture/future-state.md sections 6-7
%% As-is gaps (current-state.md section 6) -> the gap-closing project -> the target domain.
%% v1 = as-is element or an already-registered work package; v2 = a project that closes a gap or a
%% target-only step; ext = the target domain. Every edge endpoint is declared in a subgraph.
flowchart LR
  subgraph CUR["As-is gaps — current-state.md §6"]
    G01["G-01 C-10/C-11 delivery unproven"]:::v1
    G02["G-02 C-07 loop not standing"]:::v1
    G03["G-03 T12 loop unproven"]:::v1
    G04["G-04 zero-measured rows"]:::v1
    G05["G-05 two process vocabularies"]:::v1
    G06["G-06 component retention to measure"]:::v1
    G07["G-07 tables without served family"]:::v1
    G08["G-08 proposed aggregates unmeasured"]:::v1
    G09["G-09 ops.host_* absent"]:::v1
    G10["G-10 bucket lifecycle unowned"]:::v1
    G11["G-11 website harness external"]:::v1
    G12["G-12 backends owned outside"]:::v1
    G13["G-13 proof-thin (50/82)"]:::v1
  end

  subgraph V2["Tranches 0–13 — V2 capability"]
    P_T0["T0 model and contracts<br/>tranche 0"]:::v1
    P_P0["P0 coverage instrument<br/>tranche 0 + every review"]:::v1
    P_T1["T1 plan spine<br/>tranche 1"]:::v1
    P_T7["T7 operations<br/>tranche 5"]:::v1
    P_T9["T9 ADM capability<br/>tranche 4"]:::v1
    P_T10["T10 cadence and tranches<br/>tranche 4"]:::v1
    P_T13["T13 tool platform<br/>tranche 3"]:::v1
    P_T14["T14 estate toolkits<br/>tranche 4"]:::v1
    P_T19["T19 / T19F forums<br/>tranche 4 / 6"]:::v1
    P_T20["T20 RACI and charts<br/>tranche 10"]:::v1
    P_T12["T12 one-organisation loop<br/>tranche 13"]:::v1
    P_T18["T18 real V2 UI<br/>tranche 4"]:::v1
  end

  subgraph T14["Tranche 14 — definition increment"]
    M0["M0 definition"]:::v1
    M1["M1 as-is audit"]:::v1
    M2["M2 target design"]:::v1
    W1["W1 web presence"]:::v1
  end

  subgraph T15["Tranche 15 — services and loop"]
    M3["M3 sales (AS-33)"]:::v1
    M4["M4 marketing (AS-31)"]:::v2
    M5A["M5A content creation"]:::v1
    M5B["M5B content analysis"]:::v1
    M5C["M5C website review"]:::v1
    M5T["M5T tool estate and licences"]:::v2
    M5V["M5V video studio"]:::v1
    C1["C1 CMMI-5 loop"]:::v2
    C2["C2 data governance"]:::v2
    BLOG["BLOG-PROGRAMME"]:::v1
    ASSET["ASSET register"]:::v1
  end

  subgraph T16["Tranche 16 — retirement"]
    M7["M7 w2v retirement"]:::v2
  end

  subgraph TGT["Target architecture"]
    TGT_B["Business services<br/>BS-01…BS-17"]:::ext
    TGT_A["Application services<br/>AS-01…AS-44<br/>one binary · one run path"]:::ext
    TGT_D["Data aggregates<br/>SPEC_V2 §10.3 · no new table"]:::ext
    TGT_T["Cross-cutting technology<br/>Postgres · Redis · Keycloak · K8s<br/>MinIO · router · laya · strata · licences"]:::ext
  end

  UNA["No delivering project named<br/>(future-state.md §6)"]:::v1

  G01 --> M3
  G01 --> M4
  G02 --> C1
  G03 --> P_T12
  G04 --> P_P0
  G05 --> P_T0
  G06 --> P_T13
  G06 -.-> UNA
  G07 --> P_P0
  G08 --> P_T1
  G08 --> P_T9
  G08 --> P_T19
  G09 --> P_T7
  G10 --> P_T13
  G10 -.-> UNA
  G11 --> W1
  G12 --> P_T13
  G12 --> P_T14
  G13 -.-> UNA

  M0 -.-> M1
  M0 -.-> M2
  M0 -.-> M5T
  M1 -.-> M5A
  M2 -.-> M3
  M2 -.-> M4
  M2 -.-> M5A
  M3 --> M7
  M4 --> M7
  M5A --> M7
  M5B --> M7
  M5C --> M7

  M3 --> TGT_B
  M4 --> TGT_B
  C1 --> TGT_B
  C2 --> TGT_B
  P_T12 --> TGT_B
  P_T10 --> TGT_B
  P_T20 --> TGT_B
  W1 --> TGT_B
  P_P0 --> TGT_D
  P_T1 --> TGT_D
  P_T9 --> TGT_D
  P_T19 --> TGT_D
  P_T0 --> TGT_A
  P_T13 --> TGT_A
  P_T18 --> TGT_A
  M5A --> TGT_A
  M5B --> TGT_A
  M5C --> TGT_A
  M5V --> TGT_A
  P_T7 --> TGT_T
  P_T13 --> TGT_T
  P_T14 --> TGT_T
  M5T --> TGT_T
  M7 --> TGT_T

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "capability-resource-map": `%% Capability → resource map — docs/plans/architecture/capability-model.md §2–§4;
%% catalogue C-01…C-24 and seven L1 default domains from
%% docs/conveyor-strategy-architecture-2026-12-19/00-decisions/02-capability-catalogue-decision.md §3.
%% Layers are subgraphs; an edge runs capability → enabling resource. Solid = realization/access;
%% dotted = assignment or serving (human seats, technology nodes, external systems).
%% Palette matches docs/design/architecture/diagrams/context.mmd:
%%   v1 = mechanism present in the live framework, v2 = registered / in-flight target, ext = external.
%% Status is the coverage record, never this diagram (SPEC_V2 §0.2, §0.7).
%% C-18…C-24 are projected in capability-model.md §2; their resource realisation is not mapped yet
%% (capability-model.md §4 covers the base envelope C-01…C-17).
flowchart LR
  subgraph STR["Strategy — capability catalogue C-01…C-24 in seven L1 default domains (tenant-editable)"]
    subgraph D_SA["strategy_architecture"]
      C18["C-18 Strategy and motivation modelling"]:::v2
      C02["C-02 Enterprise architecture design (ADM)"]:::v2
      C19["C-19 Architecture governance and compliance"]:::v2
      C20["C-20 Capability-based planning"]:::v2
    end
    subgraph D_PB["programme_benefits"]
      C01["C-01 Portfolio and programme management"]:::v2
      C21["C-21 Benefits realisation management"]:::v2
    end
    subgraph D_OG["organisation_governance"]
      C05["C-05 Decision forums"]:::v2
      C06["C-06 Accountability assignment (RACI)"]:::v2
      C24["C-24 HR staffing"]:::v2
    end
    subgraph D_DO["delivery_operations"]
      C03["C-03 Project delivery"]:::v2
      C04["C-04 Work-package completion"]:::v2
      C09["C-09 Software delivery"]:::v2
    end
    subgraph D_MC["market_content"]
      C10["C-10 Marketing"]:::v2
      C11["C-11 Sales"]:::v2
      C12["C-12 Content production"]:::v2
      C13["C-13 Content analysis"]:::v2
      C14["C-14 Website review and redesign"]:::v2
      C15["C-15 Web presence"]:::v2
    end
    subgraph D_MD["measurement_data"]
      C07["C-07 Measurement and improvement"]:::v2
      C16["C-16 Knowledge and memory"]:::v2
      C22["C-22 Data architecture and ownership"]:::v2
      C23["C-23 Research"]:::v2
    end
    subgraph D_PT["platform_tools"]
      C08["C-08 Tool governance"]:::v2
      C17["C-17 Agent integration"]:::v2
    end
  end

  subgraph BUS["Business — human seats and jobs"]
    H_SRO["R-H01/02/03<br/>SRO · BCM · programme manager"]:::v1
    H_ARCH["R-H04/05<br/>programme architect · PMO · quality"]:::v1
    H_PM["R-H06<br/>project manager · PM job"]:::v1
    H_COACH["R-H07/08<br/>kanban coach · kata owner"]:::v1
    H_OPS["R-H09<br/>operations / SRE"]:::v1
    H_SEAT["R-H10/11/12<br/>implementer · tenant · accountable seat"]:::v1
  end

  subgraph APP["Application — components (one binary, no new port)"]
    A01["R-A01 apps/server"]:::v1
    A02["R-A02 apps/web"]:::v2
    A03["R-A03 apps/walk"]:::v2
    A04["R-A04 apps/media"]:::v2
    A05["R-A05 crates/actions"]:::v1
    A06["R-A06 crates/bus"]:::v1
  end

  subgraph DATA["Application — data objects"]
    D_ORG["R-D01/02<br/>organisation spine · job_binding"]:::v1
    D_WORK["R-D03/04<br/>work rows · project/programme rows"]:::v1
    D_BEN["R-D05<br/>benefit rows"]:::v1
    D_GOV["R-D06<br/>governance · meeting rows"]:::v1
    D_POS["R-D07<br/>position · authority · RACI"]:::v1
    D_DEC["R-D08/09<br/>decision · procedure/capability"]:::v1
    D_DOC["R-D10<br/>document + bytes"]:::v1
    D_TOOL["R-D11/12<br/>tool estate · lesson"]:::v1
  end

  subgraph TECH["Technology — nodes and services"]
    T01["R-T01 PostgreSQL 19"]:::ext
    T02["R-T02 MinIO"]:::ext
    T03["R-T03 Redis bus"]:::ext
    T04["R-T04 inference-router"]:::ext
    T05["R-T05 laya"]:::ext
    T06["R-T06 strata"]:::ext
    T07["R-T07 Keycloak"]:::ext
    T08["R-T08 Kubernetes"]:::ext
    T09["R-T09 licenses / billing_service"]:::ext
  end

  subgraph EXT["External systems"]
    E01["R-E01 agent platform (MCP consumer)"]:::ext
    E02["R-E02 shared website harness"]:::ext
    E03["R-E03 coding fleet · tool backends"]:::ext
    E04["R-E04 fleet reference input"]:::ext
    E05["R-E05 product applications"]:::ext
  end

  C01 --> A01
  C01 --> A05
  C01 --> D_BEN
  C01 --> D_WORK
  C01 -.-> H_SRO
  C01 -.-> T01
  C01 -.-> T09
  C02 --> A01
  C02 --> A05
  C02 --> D_GOV
  C02 -.-> H_ARCH
  C02 -.-> T01
  C02 -.-> T02
  C03 --> A01
  C03 --> D_WORK
  C03 -.-> H_PM
  C03 -.-> T01
  C04 --> A01
  C04 --> D_WORK
  C04 --> D_DEC
  C04 -.-> A02
  C04 -.-> A03
  C04 -.-> H_SEAT
  C04 -.-> T03
  C05 --> A01
  C05 --> D_GOV
  C05 --> D_WORK
  C05 -.-> A02
  C05 -.-> H_SEAT
  C05 -.-> T01
  C06 --> A01
  C06 --> D_POS
  C06 -.-> A02
  C06 -.-> H_SEAT
  C06 -.-> T01
  C07 --> A01
  C07 --> D_DEC
  C07 --> D_TOOL
  C07 -.-> H_COACH
  C07 -.-> T09
  C08 --> A01
  C08 --> D_TOOL
  C08 -.-> E03
  C08 -.-> T01
  C08 -.-> T02
  C09 --> A01
  C09 --> D_WORK
  C09 -.-> E03
  C09 -.-> T08
  C10 --> A01
  C10 --> A04
  C10 --> D_DOC
  C10 -.-> E02
  C10 -.-> E05
  C10 -.-> T04
  C11 --> A01
  C11 --> D_WORK
  C11 -.-> E01
  C11 -.-> E05
  C11 -.-> T01
  C12 --> A01
  C12 --> A04
  C12 --> D_DOC
  C12 -.-> E05
  C12 -.-> T02
  C12 -.-> T04
  C13 --> A01
  C13 --> A04
  C13 --> D_DOC
  C13 -.-> T04
  C13 -.-> T06
  C14 --> A01
  C14 --> A02
  C14 --> D_DOC
  C14 -.-> E02
  C14 -.-> T04
  C15 --> A01
  C15 --> D_DOC
  C15 -.-> E02
  C15 -.-> E05
  C15 -.-> T02
  C16 --> A01
  C16 --> D_TOOL
  C16 -.-> H_COACH
  C16 -.-> T06
  C17 --> A01
  C17 --> D_ORG
  C17 --> D_WORK
  C17 -.-> E01
  C17 -.-> T07
  E04 -.-> C10
  E04 -.-> C12
  E04 -.-> C15

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "layered-services": `%% Layered service map — docs/plans/architecture/capability-model.md §5
%% Business service → application service → technology service. Each application service names the
%% action family that exposes it (docs/design/data/actions.json, SPEC_V2 §10.4). A service with no
%% action family is marked "ABSENT — gap"; at HEAD every listed service has a family.
%% Palette follows docs/design/architecture/diagrams/context.mmd; gap is the only added style.
%% Status is the coverage record, never this diagram (SPEC_V2 §0.2, §0.7).
flowchart TB
  subgraph BS["Business services (SPEC_V2 §0.2, §8.1)"]
    BS01["BS-01 Portfolio and programme"]:::v2
    BS02["BS-02 Architecture management"]:::v2
    BS03["BS-03 Project delivery"]:::v2
    BS04["BS-04 Work-package completion"]:::v2
    BS05["BS-05 Decision forums"]:::v2
    BS06["BS-06 Accountability / RACI"]:::v2
    BS07["BS-07 Measurement and improvement"]:::v2
    BS08["BS-08 Tool governance"]:::v2
    BS09["BS-09 Software delivery"]:::v2
    BS10["BS-10 Marketing"]:::v2
    BS11["BS-11 Sales"]:::v2
    BS12["BS-12 Content production"]:::v2
    BS13["BS-13 Content analysis"]:::v2
    BS14["BS-14 Website review and redesign"]:::v2
    BS15["BS-15 Web presence"]:::v2
    BS16["BS-16 Knowledge and memory"]:::v2
    BS17["BS-17 Agent integration"]:::v2
  end

  subgraph AS["Application services (one binary, action registry)"]
    AS01["AS-01 Portfolio<br/>portfolios.* · portfolio.in_flight"]:::v2
    AS02["AS-02 Programme / tranche<br/>programmes.* · tranches.*"]:::v2
    AS03["AS-03 WBS / baseline / register<br/>wbs.* · baselines.* · registers.*"]:::v2
    AS04["AS-04 Benefits<br/>benefits.*"]:::v2
    AS05["AS-05 Capability register<br/>capabilities.* · business_capabilities.*"]:::v2
    AS06["AS-06 Architecture repository / ADM<br/>architecture.*"]:::v2
    AS07["AS-07 Models / elements / views<br/>models.* · model_elements.*"]:::v2
    AS08["AS-08 Project lifecycle / PM<br/>projects.* · pm.*"]:::v2
    AS09["AS-09 Delivery project record<br/>development_projects.*"]:::v2
    AS10["AS-10 Board / card<br/>cards.* · boards.*"]:::v2
    AS11["AS-11 Run<br/>runs.*"]:::v2
    AS12["AS-12 Approval<br/>approvals.* · approval_policies.*"]:::v2
    AS13["AS-13 Proof / evidence<br/>proofs.*"]:::v2
    AS14["AS-14 Meeting<br/>meetings.*"]:::v2
    AS15["AS-15 Architecture Board sitting<br/>architecture.board_*"]:::v2
    AS16["AS-16 Position / authority<br/>positions.* · authority.*"]:::v2
    AS17["AS-17 RACI<br/>raci.*"]:::v2
    AS18["AS-18 Collaboration / messaging<br/>collaboration.* · messages.*"]:::v2
    AS19["AS-19 Queues<br/>queues.*"]:::v2
    AS20["AS-20 Metrics / metering<br/>metrics.* · billing.*"]:::v2
    AS21["AS-21 Eval / benchmark<br/>evals.* · eval_* · benchmark_*"]:::v2
    AS22["AS-22 Coach<br/>coach.*"]:::v2
    AS23["AS-23 Kata<br/>kata.*"]:::v2
    AS24["AS-24 Lessons<br/>lessons.* · programme_lessons.*"]:::v2
    AS25["AS-25 Tool estate / broker<br/>tools.* · toolkits.* · tool_bindings.*"]:::v2
    AS26["AS-26 Tool authoring<br/>tool_authoring.*"]:::v2
    AS27["AS-27 Credentials / endpoints<br/>secrets.* · service_endpoint.*"]:::v2
    AS28["AS-28 Procedures / asset authoring<br/>procedures.* · authoring.*"]:::v2
    AS29["AS-29 Development execution<br/>dev.*"]:::v2
    AS30["AS-30 Operations<br/>ops.*"]:::v2
    AS31["AS-31 Marketing campaign / lead<br/>campaign.* · lead.*"]:::v2
    AS32["AS-32 Blog<br/>blog.*"]:::v2
    AS33["AS-33 Sales lead-to-order<br/>sales.*"]:::v2
    AS34["AS-34 Production<br/>produce.*"]:::v2
    AS35["AS-35 Media / studio<br/>media.* · studio.*"]:::v2
    AS36["AS-36 Documents<br/>documents.*"]:::v2
    AS37["AS-37 Decks / sheets / music<br/>decks.* · sheets.* · music.* · speech.*"]:::v2
    AS38["AS-38 Analysis<br/>analyse.*"]:::v2
    AS39["AS-39 Web design / scrape<br/>webdesign.* · webscraper.*"]:::v2
    AS40["AS-40 Publication seam<br/>publish.start · publish.status"]:::v2
    AS41["AS-41 Knowledge query<br/>knowledge.query · retrieval.query"]:::v2
    AS42["AS-42 Memory<br/>memory.*"]:::v2
    AS43["AS-43 MCP task surface<br/>projects.execute"]:::v2
    AS44["AS-44 Channels / agent capability<br/>channels.* · capability_agents.*"]:::v2
  end

  subgraph TS["Technology services (SPEC_V2 §10.1, §10.6)"]
    T01["TS-01 Application database<br/>PostgreSQL 19"]:::ext
    T02["TS-02 Object storage<br/>MinIO"]:::ext
    T03["TS-03 Event bus<br/>Redis"]:::ext
    T04["TS-04 Text generation<br/>inference-router"]:::ext
    T05["TS-05 System-1 choice/score<br/>laya"]:::ext
    T06["TS-06 Domain knowledge<br/>strata"]:::ext
    T07["TS-07 Identity<br/>Keycloak"]:::ext
    T08["TS-08 Workload / operations<br/>Kubernetes"]:::ext
    T09["TS-09 Entitlement / metering<br/>licenses · billing_service"]:::ext
  end

  BS01 --> AS01
  BS01 --> AS02
  BS01 --> AS03
  BS01 --> AS04
  BS01 --> AS05
  BS02 --> AS06
  BS02 --> AS07
  BS03 --> AS08
  BS03 --> AS09
  BS04 --> AS10
  BS04 --> AS11
  BS04 --> AS12
  BS04 --> AS13
  BS05 --> AS14
  BS05 --> AS15
  BS06 --> AS16
  BS06 --> AS17
  BS06 --> AS18
  BS06 --> AS19
  BS07 --> AS20
  BS07 --> AS21
  BS07 --> AS22
  BS07 --> AS23
  BS07 --> AS24
  BS08 --> AS25
  BS08 --> AS26
  BS08 --> AS27
  BS08 --> AS28
  BS09 --> AS29
  BS09 --> AS30
  BS10 --> AS31
  BS10 --> AS32
  BS11 --> AS33
  BS12 --> AS34
  BS12 --> AS35
  BS12 --> AS36
  BS12 --> AS37
  BS13 --> AS38
  BS14 --> AS39
  BS15 --> AS40
  BS16 --> AS41
  BS16 --> AS42
  BS17 --> AS43
  BS17 --> AS44

  AS01 --> T01
  AS02 --> T01
  AS03 --> T01
  AS04 --> T01
  AS05 --> T01
  AS06 --> T01
  AS06 --> T02
  AS07 --> T01
  AS07 --> T02
  AS08 --> T01
  AS09 --> T01
  AS10 --> T01
  AS10 --> T03
  AS11 --> T01
  AS11 --> T03
  AS12 --> T01
  AS13 --> T01
  AS13 --> T02
  AS14 --> T01
  AS15 --> T01
  AS16 --> T01
  AS17 --> T01
  AS18 --> T01
  AS19 --> T01
  AS20 --> T01
  AS20 --> T09
  AS21 --> T01
  AS21 --> T04
  AS21 --> T05
  AS22 --> T01
  AS23 --> T01
  AS24 --> T01
  AS25 --> T01
  AS25 --> T08
  AS26 --> T01
  AS27 --> T01
  AS27 --> T07
  AS28 --> T01
  AS28 --> T02
  AS29 --> T01
  AS29 --> T08
  AS30 --> T01
  AS30 --> T08
  AS32 --> T01
  AS32 --> T02
  AS32 --> T04
  AS34 --> T04
  AS35 --> T02
  AS36 --> T01
  AS36 --> T02
  AS37 --> T02
  AS38 --> T04
  AS38 --> T06
  AS39 --> T04
  AS40 --> T02
  AS41 --> T04
  AS41 --> T06
  AS42 --> T01
  AS42 --> T06
  AS43 --> T01
  AS43 --> T07
  AS44 --> T01
  AS44 --> T07

  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24
  classDef gap fill:#fdf0ee,stroke:#c98b7f,stroke-dasharray:4 3,color:#1f2a24`,
    "capability-envelope": `%% Capability envelope — surfaces, outcome chain, capability catalogue and programme delivery areas.
%% Sources: SPEC_V2 §0.1–§0.2, D80–D86; capability-model.md §2; decision 02 §3 (seven L1 domains,
%% C-01…C-24).
flowchart LR
  subgraph SURF["Three interaction surfaces"]
    WEB["Leptos web UI - apps/web"]:::v2
    WALK["Bevy Gemba Walk - apps/walk"]:::v2
    MCP["MCP - /mcp"]:::v2
  end
  subgraph CHAIN["One outcome chain"]
    STR["Strategy - mandate, portfolio, benefits, tranches"]:::v1
    TAC["Tactical - blueprint, ADM, contracts, RACI"]:::v1
    EXE["Operational project execution - charter, WBS, gates"]:::v1
    WP["Work-package completion - story, card, run, proof"]:::v1
  end
  subgraph DOMAIN["Seven L1 capability domains — seeded per-tenant platform defaults (C-01…C-24)"]
    D_SA["strategy_architecture<br/>C-18 · C-02 · C-19 · C-20"]:::v2
    D_PB["programme_benefits<br/>C-01 · C-21"]:::v2
    D_OG["organisation_governance<br/>C-05 · C-06 · C-24"]:::v2
    D_DO["delivery_operations<br/>C-03 · C-04 · C-09"]:::v2
    D_MC["market_content<br/>C-10…C-15"]:::v2
    D_MD["measurement_data<br/>C-07 · C-16 · C-22 · C-23"]:::v2
    D_PT["platform_tools<br/>C-08 · C-17"]:::v2
  end
  subgraph AREA["Five programme delivery areas — SPEC_V2 §0.2 project groupings (not capability domains)"]
    ORG["Organisational management"]:::v1
    SOFT["Software delivery"]:::v2
    MKT["Marketing and sales M1-M7"]:::v2
    CONT["Content, web and media M5A-M5C, W1"]:::v2
    MEAS["Measurement and improvement C1, C2"]:::v2
  end
  subgraph PROD["Product applications"]
    CV["conveyor itself"]:::ext
    MQ["merqi.nl"]:::ext
    RMT["raisemytickets.com"]:::ext
    W2V["w2v media estate"]:::ext
  end
  subgraph LOOP["CMMI-5 loop"]
    BASE["Baseline - run, eval, benchmark"]:::v2
    CAUSE["Causal analysis - kata, coach, decision"]:::v2
    CHANGE["Configuration change - versioned rows"]:::v2
    ADOPT["Adoption - a person decides"]:::v2
  end
  WEB --> STR
  WALK --> STR
  MCP --> STR
  STR --> TAC --> EXE --> WP
  WP --> ORG
  WP --> SOFT
  WP --> MKT
  WP --> CONT
  WP --> MEAS
  ORG --> CV
  MKT --> MQ
  MKT --> RMT
  CONT --> W2V
  BASE --> CAUSE --> CHANGE --> ADOPT
  ADOPT -. changes the configuration .-> WP
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "programme-capability-map": `%% Programme capability map — docs/plans/architecture/programme-architecture.md §4
%% Five capability domains (SPEC_V2 §0.2) mapped to their project keys, beside the four-layer
%% outcome chain (SPEC_V2 §0.1). Status is the coverage record (docs/design/data/coverage.json), not
%% this diagram: v1 = mechanism present in the live framework, v2 = registered / in-flight target.
flowchart TB
  subgraph CHAIN["Outcome chain — SPEC_V2 §0.1"]
    EC1["Strategy<br/>mandate · portfolio · programme · benefits · tranches"]:::v1
    EC2["Tactical programme and architecture<br/>blueprint · ADM · contracts · compliance"]:::v1
    EC3["Operational project execution<br/>charter · WBS · baseline · gates · closure"]:::v1
    EC4["Work-package completion<br/>story · scenarios · DoR/DoD · card · run · evidence"]:::v1
    EC1 --> EC2 --> EC3 --> EC4
  end
  subgraph DOM["Five capability domains — SPEC_V2 §0.2"]
    D1["Organisational management<br/>the model: positions, releases, bindings, ladder, forums, RACI"]:::v2
    D2["Software delivery<br/>development projects, coding estate, tool authoring, BYO"]:::v2
    D3["Marketing and sales<br/>pull-based campaigns, leads as cards, sales procedures"]:::v2
    D4["Content, web and media<br/>text, documents, stills, audio, website content, analysis"]:::v2
    D5["Measurement and improvement<br/>evals, benchmarks, metering, the CMMI-5 loop"]:::v2
  end
  subgraph PRJ["Project keys"]
    P1["T0 · T1 · T2 · T3 · T4 · T7 · T8 · T9 · T10 · T11 · T12 · T19 · T19F · T20"]:::v2
    P2["T6 · T13 · T14 · T15 · T16 · T17"]:::v2
    P3["M0 (definition) · M1 · M2 · M3 · M4"]:::v2
    P4["M5A · M5B · M5C · W1 · BLOG-PROGRAMME · ASSET"]:::v2
    P5["T11 · S17 · S18 · S19 · S20 · S21 · C1 · C2"]:::v2
  end
  NOTE["Each domain delivers project keys that staff one or more layers of the chain<br/>SPEC_V2 §0.1, §2.1"]:::v1
  D1 --> P1
  D2 --> P2
  D3 --> P3
  D4 --> P4
  D5 --> P5
  P1 -.-> NOTE
  P2 -.-> NOTE
  P3 -.-> NOTE
  P4 -.-> NOTE
  P5 -.-> NOTE
  NOTE -.-> EC1
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "outcome-chain": `%% Outcome chain — docs/plans/architecture/programme-architecture.md §4.1, §9
%% The four layers, the rows each carries (SPEC_V2 §0.1), and the feedback edge from the CMMI-5
%% loop (§0.5, D85–D86). One record and one gate set span the chain; a layer never invents a second
%% store for the layer above it.
flowchart TB
  subgraph CHAIN["Outcome chain — one record, one gate set (SPEC_V2 §0.1)"]
    S["Strategy<br/>rows: programme · portfolio · benefit_profile · programme_tranche (§8.3)"]:::v1
    T["Tactical programme and architecture<br/>rows: architecture_artifact · architecture_contract · governance_body (§8.1)"]:::v1
    O["Operational project execution<br/>rows: project · wbs_node · project_baseline · meetings and approvals (§5, §8.2)"]:::v1
    W["Operational work-package completion<br/>rows: card · run · approval · action_invocation · event (§5.8, §7)"]:::v1
    S -->|"sets objectives, baselines, gates"| T
    T -->|"governs the delivery"| O
    O -->|"assigns work packages"| W
  end
  C5["CMMI-5 loop<br/>process-performance baseline → causal analysis on measured deviation →<br/>versioned configuration change → adoption decision (D85–D86)"]:::v2
  CFG["Configuration<br/>roles · jobs · processes · procedures · prompts · tools (D85)"]:::v1
  W -->|"runs · evidence · measurements"| C5
  C5 -.->|"feedback: changes the configuration that produced the work (§0.1, §0.5)"| CFG
  CFG -.-> S
  CFG -.-> T
  CFG -.-> O
  CFG -.-> W
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    context: `flowchart LR
  subgraph CH["Channels"]
    W["Web studio"]:::v1
    T["Telegram"]:::v1
    M["MCP / agent front end"]:::v1
  end
  subgraph CV["Conveyor - one binary - :8930"]
    API["API - ActionSpec registry"]:::v1
    DOM["Domain - work + governance"]:::v1
    WF["Workflow - durable queue"]:::v1
    EXE["Executors - procedure / internal_agent"]:::v1
    LAD["Decision ladder L0-L3"]:::v2
    KM["Knowledge and memory"]:::v1
    BRK["Tool broker"]:::v2
    INS["Instruments - evals, benchmarks, hillclimb"]:::v1
    MET["Metering read models"]:::v1
  end
  subgraph BK["Backends"]
    LAYA["laya - System-1"]:::ext
    ROUTER["inference-router - L2"]:::ext
    STRATA["strata_ingest / strata_rag"]:::ext
    TOOLS["coding, ops, w2v and AHTAPol toolkits"]:::ext
    MINIO["MinIO"]:::ext
    BILL["billing_service / licenses"]:::ext
    KC["Keycloak"]:::ext
  end
  W --> API
  T --> API
  M --> API
  API --> DOM
  DOM --> WF
  WF --> EXE
  EXE --> LAD
  EXE --> KM
  EXE --> ROUTER
  EXE --> BRK
  BRK --> TOOLS
  KM --> STRATA
  MET --> BILL
  API --> KC
  DOM --> MINIO
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ext fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    "run-sequence": `sequenceDiagram
  autonumber
  actor P as Person or channel
  participant API as API
  participant WF as Workflow
  participant B as Job binding
  participant PC as Prompt compiler
  participant KM as Knowledge and memory
  participant L as Laya (L1)
  participant R as inference-router (L2)
  participant BR as Tool broker
  participant G as Approval gate
  participant EV as Evidence
  alt explicit runs.create
    P->>API: start a run for a card
  else cards.assign — the handoff (S21 step 9)
    P->>API: hand off a card: the binding and what the receiver must know
    API->>KM: the note becomes one hot memory row, same transaction
    API-->>P: 409 card_has_live_run when the card already has a live root run
  end
  API->>B: inherit the card's job_binding_id (or refuse a conflict)
  API->>WF: enqueue the run
  WF->>B: check the pinned release_hash
  alt retired binding, stale pin or unknown kind
    B-->>WF: 409 job_binding_stale / unknown_executor_kind
    WF-->>P: refused before any model call
  else pinned release
    WF->>PC: compile the step with its declaration (action, action_text, resolved input, outputs, gate)
    PC->>KM: knowledge pins, the run's prior steps, then the card's hot rows and one digest
    KM-->>PC: selected sources, their ids and prompt_sha256
    Note over PC,KM: the Request is one document, rendered after the current step and passed<br/>unchanged to laya — prior steps render with whole bodies, a measured refusal over budget
    opt procedure executor
      PC-->>WF: PDDL action
      WF->>BR: tools.call when the step names a tool
      BR-->>WF: status, data, checks, next
    end
    opt internal_agent executor
      PC-->>R: generation over the compiled envelope
      R-->>WF: unattached draft artefact
      WF->>L: gate.precheck over the draft, with the same request document as case input
      L-->>WF: answer and confidence
      alt accepted and the policy declares on_accept=apply
        WF->>WF: apply the draft to its card through the one apply_draft_tx gate
      else accepted and parked (the default)
        Note over WF: run succeeds, the draft stays unattached
      end
    end
    opt gate requires approval
      WF->>G: park the run (waiting_approval) and request the gate
      G-->>P: pending approval naming the draft
      P->>G: approve or reject
      alt approved
        G->>WF: record the L3 decision and enqueue run.resume
        WF->>WF: apply the draft, no second model call
      else rejected or expired
        G->>WF: cancel the run, draft unattached
      end
    end
    WF->>KM: one attempt hot row, in the terminal transaction (root card runs)
    WF->>EV: run, step, tool_call and inference_call rows
    WF-->>P: terminal result
  end`,
    "broker-sequence": `sequenceDiagram
  autonumber
  participant EX as Executor
  participant BR as tools.call broker
  participant REG as Binding and pinned version
  participant SEC as Sealed credential store
  participant BE as Destination alias
  participant LED as tool_call ledger
  EX->>BR: service.operation and input
  BR->>REG: resolve the binding and version
  alt missing binding or version
    REG-->>BR: 409 tool_not_ready
    BR-->>EX: refused before the network call
  end
  BR->>BR: check the effect ceiling and spend budget
  alt effect or budget breach
    BR-->>EX: 403 tool_effect_forbidden or 429 tool_budget_exceeded
  end
  BR->>BR: validate the closed input schema
  alt invalid input
    BR-->>EX: 422 tool_input_invalid
  end
  BR->>SEC: resolve the credential by alias
  SEC-->>BR: credential never reaches the prompt or ledger
  BR->>BE: call the registered destination alias
  BE-->>BR: raw result
  BR->>BR: normalise and redact into status, data, checks, next
  BR->>LED: one tool_call row and one tool.called event
  LED-->>BR: recorded
  BR-->>EX: normalised envelope`,
    "run-state": `stateDiagram-v2
  [*] --> queued
  queued --> running: lease
  running --> waiting_approval: gate
  waiting_approval --> running: approved
  waiting_approval --> failed: refused
  running --> succeeded: evidence
  running --> failed: error or refusal
  running --> cancelled: cancel
  succeeded --> [*]
  failed --> [*]
  cancelled --> [*]
  note right of running: one live run per card (uq_run_live); a retry is an attempt`,
    "decision-ladder": `flowchart TD
  L0["L0 - Rule: deterministic Rust"]:::rule
  P["decision_policy and the authored option set"]:::row
  F{"fire_when holds?"}:::rule
  S["not fired: no call, no decision, the step proceeds"]:::row
  C["the case: model, state, typed questions"]
  K["ladder.precheck - POST /v1/systemone, no transaction held"]:::laya
  U["outage: no recorded call, the caller applies fail_policy"]:::rule
  V[("the engine's record: request_hash, 2xx, response")]:::row
  L1["L1 - Laya: calibrated choice, score or noul"]:::laya
  L2["L2 - Generation: LLM text, code, plans"]:::gen
  L3["L3 - Human: approval, override, irreversible action"]:::human
  R0[("row and action_invocation")]:::row
  R1[("decision row: answer, confidence, call id, case sha256")]:::row
  R2[("inference_call and draft artefact")]:::row
  R3[("approval and approval_decision")]:::row
  L0 --> R0
  P --> F
  F -->|no| S
  F -->|yes| C
  C --> K
  K -.->|no completed call| U
  K --> V
  V --> L1
  L1 --> R1
  L2 --> R2
  L3 --> R3
  R2 -. no path to a state transition .-> X["Refused by the type system"]:::refused
  L1 --> L3
  R1 --> L3
  classDef rule fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef laya fill:#f4f1f8,stroke:#b9acce,color:#1f2a24
  classDef gen fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef human fill:#f7f4ea,stroke:#b9a77a,color:#1f2a24
  classDef row fill:#ffffff,stroke:#a9b8b0,color:#1f2a24
  classDef refused fill:#fdf1ee,stroke:#c98b7b,color:#1f2a24`,
    "er-organisation-work": `erDiagram
  TENANT ||--o{ INDUSTRY : has
  INDUSTRY ||--o{ DEPARTMENT : orders
  DEPARTMENT ||--o{ JOB_CATALOGUE : places
  JOB_CATALOGUE ||--o{ JOB_RELEASE : publishes
  JOB_RELEASE ||--o{ JOB_BINDING : pinned_by
  TENANT ||--o{ ORGANISATION_LAYER : owns
  INDUSTRY ||--o{ ORGANISATION_LAYER : layers
  DEPARTMENT ||--o{ ORGANISATION_LAYER : layers
  JOB_CATALOGUE ||--o{ ORGANISATION_LAYER : layers
  JOB_RELEASE ||--o{ ORGANISATION_LAYER : resolves
  TENANT ||--o{ PROGRAMME : owns
  PROGRAMME ||--o{ PROJECT : groups
  PROJECT ||--o{ WBS_NODE : plans
  WBS_NODE ||--o{ CARD : contains
  CARD ||--o{ RUN : executes
  RUN ||--o{ RUN_STEP : has
  CARD ||--o{ APPROVAL : gates
  JOB_BINDING ||--o{ CARD : assigned_to
  JOB_BINDING ||--o{ RUN : used_by`,
    "er-execution-decisions": `erDiagram
  RUN ||--o{ RUN_STEP : has
  RUN ||--o{ INFERENCE_CALL : ledgers
  RUN ||--o{ TOOL_CALL : ledgers
  RUN ||--o{ DECISION : records
  DECISION }o--|| DECISION_POLICY : follows
  DECISION }o--|| DECISION_OPTION : selects
  DECISION_POLICY ||--o{ DECISION_POLICY_REFINEMENT : refined_by
  DECISION_POLICY_REFINEMENT }o--|| LAYA_INFERENCE_CONFIG : pins
  CARD ||--o{ APPROVAL : gates
  APPROVAL ||--o{ APPROVAL_DECISION : records
  RUN ||--o{ GOVERNED_ASSET : produces
  GOVERNED_ASSET ||--o{ TRACE_LINK : traced_by`,
    "er-knowledge-tools": `erDiagram
  CAPABILITY ||--o{ PROCEDURE : realises
  PROCEDURE ||--o{ PROCEDURE_STEP : orders
  PROCEDURE }o--|| KNOWLEDGE_PACK : pins
  PROCEDURE_STEP }o--o{ KNOWLEDGE_PACK : reads
  CAPABILITY }o--o{ KNOWLEDGE_PACK : pinned
  CARD ||--o{ MEMORY_HOT : writes
  CARD ||--o{ MEMORY_DIGEST : consolidates
  LESSON }o--o{ EVIDENCE : needs
  JOB_BINDING }o--o{ TOOL_BINDING : grants
  TOOLKIT ||--o{ TOOL : versions
  TOOL_BINDING }o--|| TOOLKIT : pins
  TOOL_CALL }o--|| TOOL : invokes`,
    "knowledge-pipeline": `flowchart LR
  S1["SOP - PDF, URL, document"]:::src
  S2["RDF / OWL / Turtle"]:::src
  S3["BPMN / Visio / draw.io"]:::src
  S4["Chat or document brief"]:::src
  ING["Intake - governed_asset"]:::v1
  CONV["Conversion job"]:::v2
  PROC["Procedure draft - PDDL steps"]:::v2
  PACK["Knowledge pack draft - strata_rag"]:::v1
  REV["Review gate - a person"]:::v2
  PUB["Published release - pinned"]:::v2
  RUN["Run - readiness check"]:::v1
  BLOCK["409 release_not_ready"]:::bad
  S1 --> ING
  S2 --> ING
  S3 --> ING
  S4 --> ING
  ING --> CONV
  CONV --> PROC
  CONV --> PACK
  PROC --> REV
  PACK --> REV
  REV --> PUB
  PUB --> RUN
  RUN --> BLOCK
  classDef src fill:#f4f1f8,stroke:#b9acce,color:#1f2a24
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef bad fill:#fdf1ee,stroke:#c98b7b,color:#1f2a24`,
    "memory-lifecycle": `stateDiagram-v2
  state "Hot rows - card" as Hot
  state "Cold digest - one per card" as Digest
  state "Lesson candidate" as Cand
  state "Reviewed lesson" as Reviewed
  state "Promoted knowledge" as Promoted
  [*] --> Hot: observation, claim or verdict
  Hot --> Hot: successor - original retained
  Hot --> Digest: consolidate
  Digest --> Digest: rebuild - dry-run preview
  Hot --> Cand: propose lesson
  Cand --> Reviewed: person and at least two evidence refs
  Cand --> Rejected: one ref or unsupported
  Reviewed --> Promoted: source or pack release
  Promoted --> [*]
  Rejected --> [*]
  note right of Hot: hot wins on conflict; rows are not rebuildable
  note right of Digest: the digest is rebuildable; omissions stay visible`,
    "improvement-loop": `flowchart LR
  A["Alert, failed run, eval delta or prompt finding"]:::src
  C["Coach card - one interruption, closed remedy set"]:::v2
  K["Kata - six Gets, instrument and threshold"]:::v2
  D["Development project or procedure, prompt, knowledge or job change"]:::v2
  M["Measurement - held-out eval, benchmark or run outcome"]:::v1
  AD["Adoption gate - person, dual control"]:::v2
  P["Production - new procedure, job or binding version"]:::v2
  L["Monitoring and lesson"]:::v1
  X["Unmeasurable kata is not opened"]:::bad
  A --> C
  C --> K
  K --> D
  D --> M
  M --> AD
  AD --> P
  P --> L
  K -. refused .-> X
  classDef src fill:#f4f1f8,stroke:#b9acce,color:#1f2a24
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef bad fill:#fdf1ee,stroke:#c98b7b,color:#1f2a24`,
    "slice-dag": `flowchart LR
  T0["T0 - Model and contracts"]:::slice
  T1["T1 - Plan spine"]:::slice
  T2["T2 - Decision ladder"]:::slice
  T3["T3 - PM job"]:::slice
  T4["T4 - Coach"]:::slice
  T5["T5 - Kata"]:::slice
  T6["T6 - Development"]:::slice
  T7["T7 - Operations"]:::slice
  T8["T8 - Organisational memory"]:::slice
  T9["T9 - TOGAF profile"]:::slice
  T10["T10 - SAFe cadence"]:::slice
  T11["T11 - Metrics and metering"]:::slice
  T12["T12 - One organisation loop"]:::final
  T13["T13 - Tool platform"]:::slice
  T14["T14 - Estate toolkits"]:::slice
  T15["T15 - Tool authoring and BYO"]:::slice
  T16["T16 - SOP, RDF and process ingestion"]:::slice
  T17["T17 - Tenant asset authoring"]:::slice
  T0 --> T1
  T1 --> T2
  T2 --> T3
  T3 --> T4
  T2 --> T5
  T5 --> T6
  T2 --> T13
  T13 --> T14
  T13 --> T15
  T6 --> T15
  T2 --> T16
  T13 --> T16
  T16 --> T17
  T3 --> T17
  T1 --> T9
  T1 --> T10
  T3 --> T9
  T3 --> T10
  T5 --> T8
  T13 --> T6
  T13 --> T7
  T4 --> T7
  T11 --> T12
  T3 --> T12
  T7 --> T12
  T17 --> T12
  classDef slice fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef final fill:#f7f4ea,stroke:#b9a77a,color:#1f2a24`,
    "ui-map": `flowchart LR
  subgraph ARCH["SPEC_V2 architecture"]
    ORG["Organisation spine"]:::v2
    PLAN["Portfolio, programme and plan"]:::v2
    ADM["Architecture capability (TOGAF ADM)"]:::v2
    RUN["Execution, run and gate"]:::v1
    DEC["Decision ladder"]:::v2
    KM["Knowledge and memory"]:::v1
    TOOL["Tool estate and broker"]:::v2
    IMP["Improve, coach and kata"]:::v2
    OPS["Operations"]:::v2
    MET["Metering and instruments"]:::v1
    AUTH["Identity, licences and channels"]:::v1
  end
  subgraph UI["Studio destinations"]
    U1["Programme control and Projects"]:::ui
    U2["Portfolio, Programme definition and Plan and WBS"]:::ui
    U3["Execution room, Runs and Decision inbox"]:::ui
    U4["Organisation, Jobs and Agents"]:::ui
    U5["Knowledge design, Sources and Memory"]:::ui
    U6["Tools, Procedures and Authoring"]:::ui
    U7["Improve, Evals, Benchmarks and Hillclimb"]:::ui
    U8["Operations and Assurance"]:::ui
    U9["Metering and Usage and audit"]:::ui
    U10["Requirements, Principles, Models and Types"]:::ui
    U11["Architecture capability"]:::ui
  end
  ORG --> U4
  ORG --> U10
  PLAN --> U1
  PLAN --> U2
  ADM --> U11
  ADM --> U10
  RUN --> U3
  DEC --> U3
  KM --> U5
  TOOL --> U6
  IMP --> U7
  OPS --> U8
  MET --> U9
  AUTH --> U10
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#ffffff,stroke:#8aa596,stroke-dasharray:5 3,color:#1f2a24
  classDef ui fill:#f4f1f8,stroke:#b9acce,color:#1f2a24`,
    // BEGIN GENERATED: er-canonical (scripts/check-data-architecture.py --write)
    "er-canonical": `%% BEGIN GENERATED: er-canonical (scripts/check-data-architecture.py --write)
erDiagram
    app_user {}
    approval {}
    approval_decision {}
    architecture_artifact {}
    artifact_type {}
    benefit_profile {}
    board {}
    card {}
    decision {}
    development_project {}
    document {}
    kata {}
    kata_revert {}
    list {}
    membership {}
    model {}
    procedure {}
    process {}
    process_step {}
    programme {}
    programme_tranche {}
    project {}
    project_register_item {}
    run {}
    tenant {}
    tool {}
    tool_call {}
    wbs_node {}
    app_user ||--o{ approval : "references"
    card ||--o{ approval : "references"
    project ||--o{ approval : "references"
    run ||--o{ approval : "references"
    app_user ||--o{ approval_decision : "references"
    approval ||--o{ approval_decision : "references"
    app_user ||--o{ architecture_artifact : "references"
    artifact_type ||--o{ architecture_artifact : "references"
    document ||--o{ architecture_artifact : "references"
    project ||--o{ architecture_artifact : "references"
    tenant ||--o{ architecture_artifact : "references"
    tenant ||--o{ artifact_type : "references"
    programme ||--o{ benefit_profile : "references"
    project ||--o{ benefit_profile : "references"
    project_register_item ||--o{ benefit_profile : "references"
    tenant ||--o{ benefit_profile : "references"
    project ||--o{ board : "references"
    app_user ||--o{ card : "references"
    board ||--o{ card : "references"
    list ||--o{ card : "references"
    wbs_node ||--o{ card : "references"
    approval ||--o{ decision : "references"
    card ||--o{ decision : "references"
    project ||--o{ decision : "references"
    run ||--o{ decision : "references"
    tenant ||--o{ decision : "references"
    app_user ||--o{ development_project : "references"
    project ||--o{ development_project : "references"
    tenant ||--o{ development_project : "references"
    app_user ||--o{ document : "references"
    card ||--o{ document : "references"
    project ||--o{ document : "references"
    procedure ||--o{ kata : "references"
    project ||--o{ kata : "references"
    tenant ||--o{ kata : "references"
    kata ||--o{ kata_revert : "references"
    procedure ||--o{ kata_revert : "references"
    board ||--o{ list : "references"
    app_user ||--o{ membership : "references"
    tenant ||--o{ membership : "references"
    programme ||--o{ model : "references"
    project ||--o{ model : "references"
    approval ||--o{ procedure : "references"
    app_user ||--o{ process : "references"
    approval ||--o{ process : "references"
    procedure ||--o{ process_step : "references"
    process ||--o{ process_step : "references"
    tool ||--o{ process_step : "references"
    app_user ||--o{ programme : "references"
    approval ||--o{ programme_tranche : "references"
    programme ||--o{ programme_tranche : "references"
    tenant ||--o{ programme_tranche : "references"
    app_user ||--o{ project : "references"
    programme ||--o{ project : "references"
    programme_tranche ||--o{ project : "references"
    programme ||--o{ project_register_item : "references"
    project ||--o{ project_register_item : "references"
    tenant ||--o{ project_register_item : "references"
    app_user ||--o{ run : "references"
    card ||--o{ run : "references"
    process ||--o{ run : "references"
    process_step ||--o{ run : "references"
    project ||--o{ run : "references"
    tenant ||--o{ tool : "references"
    card ||--o{ tool_call : "references"
    run ||--o{ tool_call : "references"
    tenant ||--o{ tool_call : "references"
    tool ||--o{ tool_call : "references"
    card ||--o{ wbs_node : "references"
    project ||--o{ wbs_node : "references"
    tenant ||--o{ wbs_node : "references"
%% END GENERATED: er-canonical`,
    // END GENERATED: er-canonical
    "uml-model": `classDiagram
  class Project {
    +uuid id
    +string key
    +string status
    +string phase_code
    +string programme_stage
  }
  class Card {
    +uuid id
    +string title
    +string lane
    +string status
  }
  class Run {
    +uuid id
    +string state
    +string binding_hash
  }
  class ArtifactType {
    +string key
    +string artifact_kind
    +string phase_code
    +string plateau
  }
  class ArchitectureArtifact {
    +uuid id
    +uuid artifact_type_id
    +uuid document_id
    +json meta
  }
  class BenefitProfile {
    +string reference
    +string baseline
    +string target
    +string measurement_method
  }
  class RegisterItem {
    +string kind
    +string title
    +string severity
    +string status
  }
  class Position {
    +uuid id
    +uuid parent_id
    +uuid holder_user_id
  }
  Project "1" --> "*" Card : holds
  Card "1" --> "*" Run : executes
  Project "1" --> "*" ArchitectureArtifact : records
  ArtifactType "1" --> "*" ArchitectureArtifact : types
  Project "1" --> "*" BenefitProfile : owns
  Project "1" --> "*" RegisterItem : registers
  Project "1" --> "*" Position : seats`,
    "bpmn-delivery": `flowchart LR
  W["A unit of work is requested"]:::v1 --> B["Issue the unit brief"]:::v1
  B --> R{"Definition of ready met?"}:::gate
  R -- no --> RV["Revise the brief"]:::v1
  RV --> B
  R -- yes --> C["Run the four claim checks"]:::v1
  C --> K{"Already claimed?"}:::gate
  K -- yes --> J["Join the existing branch and PR"]:::v1
  K -- no --> P["Push the signed claim"]:::v1
  P --> I["Implement in the issue worktree"]:::v1
  J --> I
  I --> G["Run the local gate"]:::v1
  G --> GG{"Local gate green?"}:::gate
  GG -- no --> F["Fix locally"]:::v1
  F --> G
  GG -- yes --> PR["Open the one non-draft PR"]:::v1
  PR --> CI["CI runs the PR gate"]:::v1
  CI --> CIG{"CI green?"}:::gate
  CIG -- no --> FB["Fix on the same branch"]:::v1
  FB --> CI
  CIG -- yes --> MQ["Enqueue the merge"]:::v1
  MQ --> ML{"Merge landed?"}:::gate
  ML -- no --> H["Record the blocker and hand off"]:::human
  ML -- yes --> D["Deploy the merge"]:::v1
  D --> DV{"Deployment valid?"}:::gate
  DV -- no --> DR["Refuse the deployment and restore"]:::refused
  DV -- yes --> LA["Prove the live acceptance"]:::v1
  LA --> LAP{"Live acceptance passed?"}:::gate
  LAP -- no --> RB["Roll back to the previous revision"]:::refused
  LAP -- yes --> END(["Unit closed"]):::v2
  classDef v1 fill:#eef3ef,stroke:#8aa596,color:#1f2a24
  classDef v2 fill:#f4f1f8,stroke:#b9acce,color:#1f2a24
  classDef gate fill:#f7f4ea,stroke:#b9a77a,color:#1f2a24
  classDef human fill:#ffffff,stroke:#b9a77a,stroke-dasharray:5 3,color:#1f2a24
  classDef refused fill:#fdf1ee,stroke:#c98b7b,color:#1f2a24`,
  };

  const DIAGRAMS = {
    "data-full-scope": {
      title: "Full-scope data landscape — record, external stores, objects and served record",
      spec: "data review §2–§3",
      caption:
        "Every store the conveyor reads or writes: the 422-table record catalogue in 13 contexts (333 migration files; 409 force-RLS tables; 13 globally allowlisted), the four external service stores (24 migration files, 88 tables), strata, MinIO, the served record snapshot/pages and the execution references. The join between systems is a typed action or a pinned reference, never a cross-database join.",
    },
    "data-lineage-chain": {
      title: "Data lineage chain — what is recorded today and what is missing",
      spec: "data review §3.5, DA-R02, DA-R09",
      caption:
        "Solid edges are recorded (FK, stored id, hash, version or ref) and can be joined by hand today; dashed edges are the named missing links the lineage read model must close or report: record page to document, output page to source rows, loose ledger refs, fetched-not-persisted leaf ids.",
    },
    "data-master-metadata": {
      title: "Master data and metadata layers — today to target",
      spec: "data roadmap §3–§4",
      caption:
        "The metadata layers from the physical migrations to the table catalogue (today) and the column dictionary, glossary, governance annotations, lineage graph and maturity read model (H0–H3, proposed). The master entities keep their system of record in the record DB; cross-system identity is a pinned crosswalk, never a copy.",
    },
    "data-maturity-roadmap": {
      title: "Data maturity roadmap — dimensions, as-is and the four horizons",
      spec: "data roadmap §2–§3",
      caption:
        "The ten data-management dimensions map to four horizons: H0 metadata catalogue truth, H1 governance and lineage, H2 master data and identity, H3 the standing measured loop. Status is the queue and the coverage record, never this diagram.",
    },
    context: {
      title: "Component and context",
      spec: "§10.1, §10.6",
      caption:
        "One binary on :8930. Channels call the API; the API, domain and workflow stay internal; every backend is reached through a typed rung (router, strata, broker) — never by an ad-hoc call.",
    },
    "capability-resource-map": {
      title: "Capability → resource map — what enables each capability",
      spec: "§0.2, §10.1, §10.3",
      caption:
        "Each business capability is realized by a set of resources: application components, technology services, data objects and seats. The model is the input to the service catalogue; a capability with no realizing resource is a gap.",
    },
    "layered-services": {
      title: "Layered services — business, application and technology",
      spec: "§0.2, §10.4",
      caption:
        "A business service is delivered by an application service exposed through one action family, which is served by technology services. A service with no action family is marked ABSENT; it is a design target, not a claim.",
    },
    "current-state-domains": {
      title: "Current state — business, application, data and technology (as-is)",
      spec: "§0, §10.1, §10.3",
      caption:
        "The measured as-is baseline: what exists today in each TOGAF domain and the gaps between them. Every element cites the code, the seed or the spec section that carries it.",
    },
    "current-state-data": {
      title: "Current state — the data domain",
      spec: "§10.3, §10.4",
      caption:
        "The aggregates and stores the record actually carries, their owners and their boundaries. A data object with no owner is an as-is gap, not a plan.",
    },
    "future-state-domains": {
      title: "Future state — business, application, data and technology (target)",
      spec: "§0, §8.1, §12",
      caption:
        "The target architecture: each element either continues an as-is element or closes an as-is gap through a named project. The layers stay separable so the service catalogue can be derived from them.",
    },
    "future-state-transition": {
      title: "Transition — current to target by tranche",
      spec: "§12, §8.3",
      caption:
        "The Implementation and Migration view: which tranche closes which gap, through which project, and the evidence that proves closure.",
    },
    "plateau-roadmap": {
      title: "Plateau roadmap — programme, tranche and project plateaus",
      spec: "§8.1, §12, D63",
      caption:
        "A plateau is a stable, baselined architecture description; a transition moves between plateaus. The programme has seven plateaus, every tranche one, and a project reaches PSA/HLD/SD where its plan declares them.",
    },
    "programme-capability-map": {
      title: "Programme capability map — domains, projects and the outcome chain",
      spec: "§0.2, D80",
      caption:
        "Five capability domains, each carried by registered projects, feeding one outcome chain. A capability is in scope only as a project with a plan and an owner; the coverage record states whether it is built.",
    },
    "outcome-chain": {
      title: "Outcome chain — strategy to work package, and the improvement feedback",
      spec: "§0.1, D86",
      caption:
        "Four layers over one record: strategy sets objectives, tactical management binds them to architecture and contracts, project execution gates them, work packages complete with proof. The CMMI-5 loop changes the configuration that produced the work.",
    },
    "capability-envelope": {
      title: "Capability envelope — outcome chain, surfaces and the improvement loop",
      spec: "§0, D80–D86",
      caption:
        "One framework carries strategy → tactical → operational execution → work-package completion for its product applications. Three surfaces reach it; the CMMI-5 loop changes the configuration that produced the work. The product applications are consumers, never a second runtime.",
    },
    "run-sequence": {
      title: "Run execution — binding, compile, decide, gate",
      spec: "§4.4, §4.5, §7.7",
      caption:
        "A retired binding, a stale pin or an unknown executor kind refuses before any model call. The internal agent receives the four sources compiled into one envelope; the release grant ∩ the tenant binding bounds the tools offered; its output is an unattached draft, and a gate is the only route to a transition.",
    },
    "broker-sequence": {
      title: "Tool broker — one call path",
      spec: "§11.3, §11.4",
      caption:
        "Resolve, check effect and spend, validate the closed schema, inject the sealed credential, call the registered alias, normalise and redact, record one tool_call. Every refusal happens before or instead of a backend call.",
    },
    "run-state": {
      title: "Run state machine",
      spec: "§5.1, §6.6",
      caption:
        "One live run per card; a retry is an attempt on the same run where the state machine permits, otherwise a new run linked to the previous one.",
    },
    "decision-ladder": {
      title: "Decision ladder — rule, laya, generation, human",
      spec: "§7.1–§7.4, D30",
      caption:
        "The hard rule: L2 has no path to a state transition. Generated text is a draft artefact; applying it is an action whose gate is L1 or L3.",
    },
    "er-organisation-work": {
      title: "Organisation and work spine",
      spec: "§4.1–§4.5, §5.1, §10.3",
      caption:
        "The job release is immutable and pinned by a binding; the binding is tenant-scoped. The portfolio is a computed read model, never a row.",
      tall: true,
    },
    "er-execution-decisions": {
      title: "Execution, decisions and evidence",
      spec: "§7.1–§7.5, §10.3",
      caption:
        "Every run records the binding, the decisions it made, the calls it made and the assets it produced. A decision pins the policy, refinement and laya config versions it used.",
      tall: true,
    },
    "er-knowledge-tools": {
      title: "Knowledge, memory and the tool estate",
      spec: "§7.6, §11.1, §11.8, §10.3",
      caption:
        "Procedural knowledge (the procedure's steps) and domain knowledge (packs) are pinned per job. Hot memory lives in the conveyor; one digest per card lives in strata_rag. Tools are versioned and bound; every call is ledgered.",
      tall: true,
    },
    "er-canonical": {
      title: "Canonical data model",
      spec: "§8.1, Phase C",
      caption:
        "The record's backbone: tenancy, the delivery hierarchy, work and execution, the architecture record, governance, benefits and the tool ledger. Generated from docs/design/architecture/data-entities.json — the 422-table catalogue in 13 contexts is its source, never a hand-drawn sketch.",
      tall: true,
    },
    "knowledge-pipeline": {
      title: "Knowledge pipeline — source to pinned release",
      spec: "§5.6, §5.7, D47, D53",
      caption:
        "SOPs, RDF/OWL/Turtle, process documents and chat are untrusted input. Conversion drafts PDDL steps, and an ontology becomes a strata knowledge-pack import, behind a human review gate; an unreviewed source never binds.",
    },
    "memory-lifecycle": {
      title: "Memory and lesson lifecycle",
      spec: "§7.6, D36",
      caption:
        "Hot rows win on conflict and are not rebuildable; the cold digest is rebuildable with a dry-run preview. A lesson needs a person and at least two independent evidence references before it can become a knowledge source.",
    },
    "improvement-loop": {
      title: "One improvement loop",
      spec: "§9.4, D34",
      caption:
        "Alert, failed run, eval delta, prompt finding or coach escalation → coach → kata → development or configuration change → held-out measurement → adoption → production → lesson. Not four loops.",
    },
    "slice-dag": {
      title: "Delivery slices T0–T17",
      spec: "§12",
      caption:
        "T0–T3 plus T13 are the first three months: the organisation spine, the decision ladder and the tool spine. Everything else is a job that uses them.",
    },
    "ui-map": {
      title: "Architecture → studio destinations",
      spec: "§10.5, STUDIO-SPEC destination map",
      caption:
        "Each destination is a view over one or more aggregates; retained V1 surfaces carry a V1 SURFACE ribbon that names and links their V2 successor, V2 previews never claim a write path, and each page's ribbon states its source. The table below maps every sidebar destination and retained V1 surface.",
      tall: true,
    },
    "uml-model": {
      title: "UML — the record's class spine",
      spec: "§8.1, D63; UML 2.5.1",
      caption:
        "The record's classes and the multiplicities the migrations define: a project holds cards, a card executes runs, an artifact type types an architecture artifact, and a project owns benefits, registers and positions. A class model is a study figure; the typed UML row is the use-case artefact, because the standard carries no class type key yet (#2014).",
    },
    "bpmn-delivery": {
      title: "BPMN — the delivery-unit lifecycle",
      spec: "§5.6, §5.7; docs/plans/03-DELIVERY.md",
      caption:
        "The one process every unit follows: a ready brief, the four claim checks, one branch and one PR, the local gate then CI, the merge, the deploy and the live acceptance — with the handoff, the refused deploy and the rollback as named ends, never silently missing. Rendered from the published process_flow, not re-authored.",
    },
  };

  /* ---------------------------------------------------------------- UI map fixtures */
  const UI_ROWS = [
    ["Programme control", "overview", "Portfolio read model · programme cadence", "§5.1, §8.2", "R"],
    ["Capability scope", "scope", "The envelope: the outcome chain · the three surfaces · product applications · the capability domains with measured status · the CMMI-5 loop", "§0, D80–D86", "design study"],
    ["Portfolio", "portfolio", "Computed portfolio · programme shared config · dependencies · WSJF · metering", "§5.1, §5.5, §8.2, D49", "P"],
    ["Delivery", "delivery", "delivery unit · step · gate · closure · project_baseline · card/run evidence · programme_health · observed gantt", "§5.1–§5.8, §10.5.9, §12, D69", "R + P"],
    ["Risk", "risk", "risk register rows (kind = risk) · inherent and residual probability × impact scoring · mitigation plan · response_category · linked WBS mitigation work packages (risks.dashboard)", "§5.1, §5.5, §8.2, #2965", "R + P"],
    ["Governance", "governance", "governance & compliance dashboard: boards and board decisions · approvals · policies and review dates · waivers · compliance exceptions · obligations and controls · assessments · findings and CAPA · commitments calendar", "§5.1, §8.1, §8.4, #2983", "R + P"],
    ["Programme definition", "programme", "Mandate · brief · business case · benefit_profile · benefit_link · programme_tranche · benefit_transition", "§8.3, D62", "P"],
    ["Architecture capability", "adm", "architecture_artifact (catalog | matrix | diagram) · artifact_type · adm_profile · architecture_contract · compliance review · waiver · governance_body · maturity · skills", "§8.1, D63", "P"],
    ["Projects", "projects", "Project · WBS node · work package (card)", "§5.1–§5.5", "R"],
    ["Outputs", "outputs", "Output register · unit · category · publish flag · public page", "§10.5, docs/design", "R"],
    ["Contribute", "contribute", "GitHub issue registry · ready units · claim protocol · feedback", "§10.5, 03-DELIVERY", "R"],
    ["Plan & WBS", "plan", "wbs_node · project_baseline · register · change control", "§5.3–§5.5", "P"],
    ["Validation", "validation", "Measured coverage · tranche · units · gap list · the gate", "§12, coverage.json", "R"],
    ["Proofs", "proofs", "Proof catalogue · certificate (theorem, verdict, link grade, trust, subject, spec) · named gaps · lake-verified extractions", "§8, proofs.*", "R + P"],
    ["Execution room", "execution", "Run · prompt compiler · tool panel · explain context", "§7.7, §10.5", "R + P"],
    ["Meetings", "meetings", "meeting_type · meeting · agenda item · attendance · position · approval_decision (participant) · minutes", "§6.8, D66, T19", "P"],
    ["Decision inbox", "decisions", "Approval · gate · dual control · decided_by_kind", "§5.4", "R"],
    ["Run history", "runs", "Run · step · attempt · two executor kinds", "§4.5, §5.1", "R"],
    ["Organisation", "organisation", "Authority matrix · approval policies · decision ladder · laya config", "§6, §7, D50", "P"],
    ["Jobs", "jobs", "job_catalogue · job_release · job_binding", "§4.1–§4.5, D38", "P"],
    ["Agents", "agents", "capability_agent · internal_agent executor", "§4.5, D46", "R + P"],
    ["Tools", "toolkits", "tool · toolkit · tool_binding · tool_call · broker", "§11.1–§11.9, D41", "P"],
    ["Project types", "types", "Project type template · gates · WBS kinds", "§5.2", "R + P"],
    ["Procedures", "procedures", "capability · procedure · step · SOP · knowledge pack · publish", "§5.6, D47, D53", "P"],
    ["Capabilities", "capabilities", "Capability · procedure binding", "§7.6", "R"],
    ["Authoring", "authoring", "Tenant asset intake · drafts · review · publish", "§5.7, D55", "P"],
    ["Assurance & baselines", "assurance", "Trace chain · ADM phases · baseline · closure", "§8", "R"],
    ["Flow & constraints", "constraints", "TOC study — optional, not the V2 method", "§8 note", "L"],
    ["Requirements", "requirements", "governed_asset · trace_link", "§8.4", "R"],
    ["Principles", "principles", "governed_asset · architecture principles", "§8.1", "R"],
    ["Architecture & UML", "models", "ArchiMate/UML model study", "§8.1, §10.5", "R"],
    ["System architecture", "architecture", "This page: ArchiMate views, Mermaid design, UI map", "§3–§11", "design study"],
    ["Documents", "documents", "Tracked spec · plans · evidence · decisions rendered as HTML", "§10.5, docs/", "R"],
    ["Standards", "standards", "MSP · TOGAF · SAFe · PMP artefact record · every published artefact page", "§10.5, docs/standards/", "R"],
    ["Knowledge design", "knowledge-design", "Effective configuration · inheritance · review queue", "§7.6, workbench", "R + P"],
    ["Sources & retrieval", "knowledge", "Source transformation · seven states · packs · retrieval", "§7.6, workbench", "R + P"],
    ["Memory explorer", "memory", "Hot/cold memory · record taxonomy · lessons", "§7.6, workbench", "R + P"],
    ["Improve", "improve", "Coach · kata six Gets · lessons · adoption", "§6.2–§6.3, §9.4", "P"],
    ["Evaluation studio", "evals", "Eval cases, runs, report, sign-off, climb", "§7.5, S17–S21", "R"],
    ["Hillclimb lab", "hillclimb", "Eval hillclimb", "§7.5, S20", "R"],
    ["Benchmark harness", "benchmarks", "Benchmark suite, run and comparison", "§7.5, S18", "R"],
    ["Inference & prompt audit", "usage", "Inference ledger · prompt audit", "§7.5, S21", "R"],
    ["Metering", "metering", "Roll-ups · attribution · C0–C5 · billing reconciliation", "§7.5, D52", "P"],
    ["Operations", "operations", "Incidents · runbooks · postmortems · andon", "§6.5, §9.2", "P"],
    ["Agent job types", "jobtypes", "Historical 92-entry catalogue (reference)", "—", "L"],
    ["Coding action catalogue", "tools", "367 coding operations — reference for the toolkit", "§11.3", "L"],
  ];
  const ADMIN_ROWS = [
    ["Providers & credentials", "settings/providers", "secrets.list/create/rotate/delete · write-only values · credential profiles", "§11.10, tenant administration"],
    ["Integrations", "settings/integrations", "channels.bind/unbind · MCP · Telegram · Keycloak · schedules · webhooks", "§10.2, tenant administration"],
    ["Licences & billing", "settings/licences", "licences.get · billing document · service × user matrix preview", "§7.5, D52, tenant administration"],
    ["Model tiers", "measure/model-tiers", "default/small/medium/high · provider, model, write-only key · posture", "tenant administration, future"],
  ];

  /* ---------------------------------------------------------------- ArchiMate views */
  const VIEWS = [
    {
      id: "org",
      title: "Organisation and work — motivation and business layers",
      spec: "§3–§7",
      width: 1240,
      height: 920,
      bands: [
        { x: 20, y: 16, w: 1200, h: 118, label: "MOTIVATION", cls: "motivation" },
        { x: 20, y: 150, w: 1200, h: 750, label: "BUSINESS", cls: "business" },
      ],
      elements: [
        { id: "principles", kind: "constraint", name: "Principles AP-01…AP-33", sub: "one record per fact · evidence before adoption", x: 40, y: 36, w: 330, h: 78, status: "V2" },
        { id: "outcome", kind: "outcome", name: "Auditable organisation", sub: "every decision, handoff and claim is a row", x: 410, y: 36, w: 340, h: 78, status: "V2" },
        { id: "rigour", kind: "requirement", name: "Executable rigour", sub: "TOGAF · SAFe · PMP as rows and gates", x: 790, y: 36, w: 400, h: 78, status: "V2" },
        { id: "tenant", kind: "business_actor", name: "Tenant admin", sub: "provisions, reviews, licences", x: 40, y: 182, w: 210, h: 56, status: "V1" },
        { id: "human", kind: "business_actor", name: "Human approver", sub: "the L3 gate", x: 40, y: 250, w: 210, h: 56, status: "V1" },
        { id: "pm", kind: "business_role", name: "PM", sub: "charter · WBS · baseline · close", x: 40, y: 332, w: 210, h: 56, status: "V2" },
        { id: "coach", kind: "business_role", name: "Kanban coach", sub: "one interruption, closed remedies", x: 40, y: 400, w: 210, h: 56, status: "V2" },
        { id: "kata", kind: "business_role", name: "Kata facilitator", sub: "six Gets · measured change", x: 40, y: 468, w: 210, h: 56, status: "V2" },
        { id: "delivery", kind: "business_role", name: "Delivery job", sub: "deliver, verify, release", x: 40, y: 536, w: 210, h: 56, status: "V2" },
        { id: "opsjob", kind: "business_role", name: "Operations job", sub: "detect, mitigate, postmortem", x: 40, y: 604, w: 210, h: 56, status: "V2" },
        { id: "reviewer", kind: "business_role", name: "Reviewer job", sub: "independent review", x: 40, y: 672, w: 210, h: 56, status: "V2" },
        { id: "project", kind: "business_process", name: "Project lifecycle", sub: "request → charter → WBS → gate → close", x: 310, y: 182, w: 300, h: 64, status: "V2" },
        { id: "executionLoop", kind: "business_process", name: "Execution loop", sub: "card → run → step → evidence", x: 310, y: 270, w: 300, h: 64, status: "V1" },
        { id: "improvement", kind: "business_process", name: "Improvement loop", sub: "coach → kata → develop → adopt", x: 310, y: 358, w: 300, h: 64, status: "V2" },
        { id: "opsloop", kind: "business_process", name: "Operations loop", sub: "detect → triage → mitigate → resolve", x: 310, y: 446, w: 300, h: 64, status: "V2" },
        { id: "gates", kind: "business_process", name: "Governance gates", sub: "approval · dual control · evidence", x: 310, y: 534, w: 300, h: 64, status: "V2" },
        { id: "portfolioService", kind: "business_service", name: "Portfolio & plan", sub: "in-flight set · WSJF · cadence", x: 670, y: 182, w: 250, h: 64, status: "V2" },
        { id: "workService", kind: "business_service", name: "Work execution", sub: "one card, one owner, one run", x: 670, y: 270, w: 250, h: 64, status: "V1" },
        { id: "measureService", kind: "business_service", name: "Measurement", sub: "evals · benchmarks · metering", x: 670, y: 358, w: 250, h: 64, status: "V1" },
        { id: "governanceService", kind: "business_service", name: "Governance", sub: "policies · authority · trace links", x: 670, y: 446, w: 250, h: 64, status: "V2" },
        { id: "jobRelease", kind: "business_object", name: "Job release", sub: "immutable · content hash", x: 980, y: 182, w: 240, h: 58, status: "V2" },
        { id: "jobBinding", kind: "business_object", name: "Job binding", sub: "tenant-scoped · pins release_hash", x: 980, y: 726, w: 240, h: 58, status: "V2" },
        { id: "card", kind: "business_object", name: "Card / work package", sub: "one assignment, one owner", x: 980, y: 250, w: 240, h: 58, status: "V1" },
        { id: "approval", kind: "business_object", name: "Approval", sub: "one human decision primitive", x: 980, y: 318, w: 240, h: 58, status: "V1" },
        { id: "run", kind: "business_object", name: "Run / step", sub: "one attempt, pinned binding", x: 980, y: 386, w: 240, h: 58, status: "V1" },
        { id: "evidence", kind: "business_object", name: "Evidence / artefact", sub: "traceable to the run", x: 980, y: 454, w: 240, h: 58, status: "V1" },
        { id: "memory", kind: "business_object", name: "Memory hot / digest", sub: "observations, claims, verdicts", x: 980, y: 522, w: 240, h: 58, status: "V1" },
        { id: "pack", kind: "business_object", name: "Knowledge pack", sub: "pinned key@version", x: 980, y: 590, w: 240, h: 58, status: "V1" },
        { id: "lesson", kind: "business_object", name: "Lesson", sub: "proposed → reviewed → promoted", x: 980, y: 658, w: 240, h: 58, status: "V2" },
      ],
      relations: [
        { from: "pm", to: "project", kind: "assignment" },
        { from: "coach", to: "improvement", kind: "assignment" },
        { from: "kata", to: "improvement", kind: "assignment" },
        { from: "delivery", to: "executionLoop", kind: "assignment" },
        { from: "opsjob", to: "opsloop", kind: "assignment" },
        { from: "reviewer", to: "gates", kind: "assignment" },
        { from: "human", to: "gates", kind: "assignment" },
        { from: "project", to: "portfolioService", kind: "realization" },
        { from: "executionLoop", to: "workService", kind: "realization" },
        { from: "improvement", to: "measureService", kind: "realization" },
        { from: "opsloop", to: "governanceService", kind: "realization" },
        { from: "gates", to: "governanceService", kind: "realization" },
        { from: "project", to: "jobRelease", kind: "access" },
        { from: "jobRelease", to: "jobBinding", kind: "realization" },
        { from: "jobBinding", to: "card", kind: "assignment" },
        { from: "executionLoop", to: "card", kind: "access" },
        { from: "executionLoop", to: "run", kind: "access" },
        { from: "gates", to: "approval", kind: "access" },
        { from: "measureService", to: "evidence", kind: "access" },
        { from: "executionLoop", to: "memory", kind: "access" },
        { from: "improvement", to: "lesson", kind: "access" },
        { from: "executionLoop", to: "pack", kind: "access" },
        { from: "workService", to: "outcome", kind: "realization" },
        { from: "principles", to: "project", kind: "influence" },
        { from: "principles", to: "executionLoop", kind: "influence" },
        { from: "rigour", to: "portfolioService", kind: "influence" },
      ],
    },
    {
      id: "app",
      title: "Platform and integrations — application layer",
      spec: "§10.1–§10.2, §11.7",
      width: 1240,
      height: 760,
      bands: [
        { x: 20, y: 16, w: 220, h: 728, label: "CHANNELS", cls: "application" },
        { x: 260, y: 16, w: 560, h: 728, label: "APPLICATION — CONVEYOR", cls: "application" },
        { x: 840, y: 16, w: 380, h: 728, label: "APPLICATION SERVICES — BACKENDS", cls: "application" },
      ],
      elements: [
        { id: "web", kind: "application_component", name: "Web studio", sub: "cards, runs, gates", x: 40, y: 66, w: 180, h: 58, status: "V1" },
        { id: "telegram", kind: "application_component", name: "Telegram", sub: "channel, not an executor", x: 40, y: 142, w: 180, h: 58, status: "V1" },
        { id: "mcp", kind: "application_component", name: "MCP / agent", sub: "front end, own autonomy", x: 40, y: 218, w: 180, h: 58, status: "V1" },
        { id: "agentNote", kind: "constraint", name: "Agent = channel", sub: "no reverse call; no executor", x: 40, y: 320, w: 180, h: 64, status: "V2" },
        { id: "api", kind: "application_component", name: "API · ActionSpec", sub: "HTTP · MCP · OpenAPI from one declaration", x: 280, y: 66, w: 240, h: 58, status: "V1" },
        { id: "domain", kind: "application_component", name: "Domain", sub: "work + governance state machines", x: 280, y: 142, w: 240, h: 58, status: "V1" },
        { id: "workflow", kind: "application_component", name: "Workflow", sub: "durable queue · leases · attempts", x: 280, y: 218, w: 240, h: 58, status: "V1" },
        { id: "executors", kind: "application_component", name: "Executors", sub: "procedure / internal_agent", x: 280, y: 294, w: 240, h: 58, status: "V1" },
        { id: "auth", kind: "application_component", name: "Auth · licences", sub: "tenant · role · entitlement", x: 280, y: 370, w: 240, h: 58, status: "V1" },
        { id: "metering", kind: "application_component", name: "Metering", sub: "read-time derivation from ledgers", x: 280, y: 446, w: 240, h: 58, status: "V1" },
        { id: "ladder", kind: "application_component", name: "Decision ladder", sub: "L0 rule · L1 laya · L2 gen · L3 human", x: 540, y: 66, w: 240, h: 58, status: "V2" },
        { id: "knowledge", kind: "application_component", name: "Knowledge & memory", sub: "pins · hot rows · digest", x: 540, y: 142, w: 240, h: 58, status: "V1" },
        { id: "broker", kind: "application_component", name: "Tool broker", sub: "one call path · effect ceilings", x: 540, y: 218, w: 240, h: 58, status: "V2" },
        { id: "instruments", kind: "application_component", name: "Instruments", sub: "evals · benchmarks · hillclimb", x: 540, y: 294, w: 240, h: 58, status: "V1" },
        { id: "storage", kind: "application_component", name: "Storage adapter", sub: "MinIO · tenant prefix", x: 540, y: 370, w: 240, h: 58, status: "V1" },
        { id: "events", kind: "application_component", name: "Events · audit", sub: "one event per action", x: 540, y: 446, w: 240, h: 58, status: "V1" },
        { id: "laya", kind: "application_service", name: "laya", sub: "System-1 · /v1/systemone", x: 860, y: 66, w: 160, h: 58, status: "V2" },
        { id: "router", kind: "application_service", name: "inference-router", sub: "L2 generation · ledger", x: 860, y: 138, w: 160, h: 58, status: "V1" },
        { id: "strata", kind: "application_service", name: "strata_ingest / strata_rag", sub: "pinned-leaf retrieval", x: 860, y: 210, w: 160, h: 58, status: "V1" },
        { id: "toolkits", kind: "application_service", name: "Toolkits", sub: "coding · ops · w2v · AHTAPol", x: 860, y: 282, w: 160, h: 58, status: "V2" },
        { id: "minio", kind: "application_service", name: "MinIO", sub: "tenant-separated bytes", x: 860, y: 354, w: 160, h: 58, status: "V1" },
        { id: "billing", kind: "application_service", name: "billing_service / licenses", sub: "charging + entitlement", x: 860, y: 426, w: 160, h: 58, status: "V1" },
        { id: "keycloak", kind: "application_service", name: "Keycloak", sub: "identity", x: 860, y: 498, w: 160, h: 58, status: "V1" },
      ],
      relations: [
        { from: "web", to: "api", kind: "serving" },
        { from: "telegram", to: "api", kind: "serving" },
        { from: "mcp", to: "api", kind: "serving" },
        { from: "api", to: "domain", kind: "serving" },
        { from: "domain", to: "workflow", kind: "serving" },
        { from: "workflow", to: "executors", kind: "serving" },
        { from: "executors", to: "ladder", kind: "serving" },
        { from: "executors", to: "knowledge", kind: "access" },
        { from: "executors", to: "router", kind: "serving" },
        { from: "executors", to: "broker", kind: "serving" },
        { from: "broker", to: "toolkits", kind: "serving" },
        { from: "knowledge", to: "strata", kind: "flow" },
        { from: "api", to: "auth", kind: "serving" },
        { from: "auth", to: "keycloak", kind: "flow" },
        { from: "metering", to: "billing", kind: "flow" },
        { from: "domain", to: "storage", kind: "serving" },
        { from: "storage", to: "minio", kind: "flow" },
        { from: "instruments", to: "metering", kind: "flow" },
        { from: "executors", to: "events", kind: "flow" },
        { from: "ladder", to: "laya", kind: "flow" },
      ],
    },
    {
      id: "tech",
      title: "Deployment — technology layer",
      spec: "§10.6, D57, D58",
      width: 1240,
      height: 760,
      bands: [
        { x: 20, y: 16, w: 1200, h: 136, label: "EDGE", cls: "technology" },
        { x: 20, y: 168, w: 1200, h: 356, label: "KUBERNETES — STRATO", cls: "technology" },
        { x: 20, y: 540, w: 1200, h: 200, label: "DATA AND EXTERNAL SERVICES", cls: "technology" },
      ],
      elements: [
        { id: "ingress", kind: "technology_node", name: "Istio ingress", sub: "conveyor.nonagentic.ai", x: 60, y: 44, w: 260, h: 76, status: "V1" },
        { id: "tls", kind: "technology_node", name: "TLS · DNS", sub: "cert-manager · Cloudflare", x: 360, y: 44, w: 220, h: 76, status: "V1" },
        { id: "kc", kind: "technology_node", name: "Keycloak", sub: "OIDC · tenant realm", x: 620, y: 44, w: 220, h: 76, status: "V1" },
        { id: "service", kind: "technology_node", name: "conveyor Service :8930", sub: "one port, no sidecar", x: 60, y: 210, w: 260, h: 76, status: "V1" },
        { id: "pods", kind: "technology_node", name: "conveyor pods · 3", sub: "one binary · liveness/readiness", x: 380, y: 210, w: 280, h: 76, status: "V1" },
        { id: "artifact", kind: "artifact", name: "image · sha-<sha>", sub: "promoted to :latest", x: 720, y: 210, w: 300, h: 76, status: "V1" },
        { id: "flux", kind: "technology_node", name: "Flux + registry", sub: "image digest → deployment", x: 60, y: 342, w: 240, h: 70, status: "V1" },
        { id: "postgres", kind: "system_software", name: "Postgres 19", sub: "primary · 83+ tables", x: 380, y: 342, w: 240, h: 70, status: "V1" },
        { id: "minio", kind: "system_software", name: "MinIO", sub: "tenant/<id>/ prefix · SSE", x: 700, y: 342, w: 260, h: 70, status: "V1" },
        { id: "constraint", kind: "constraint", name: "No Redis · no new port · no external executor", sub: "the tool broker is in-process", x: 60, y: 448, w: 320, h: 64, status: "V1" },
        { id: "laya", kind: "technology_node", name: "laya on pgx :9210", sub: "System-1 bridge", x: 60, y: 576, w: 240, h: 64, status: "V2" },
        { id: "router", kind: "technology_node", name: "inference-router", sub: "L2 models", x: 330, y: 576, w: 220, h: 64, status: "V1" },
        { id: "strata", kind: "technology_node", name: "strata_ingest / strata_rag", sub: "knowledge bytes and retrieval", x: 580, y: 576, w: 280, h: 64, status: "V1" },
        { id: "tools", kind: "technology_node", name: "coding · ops · w2v · AHTAPol", sub: "registered destination aliases", x: 890, y: 576, w: 310, h: 64, status: "V2" },
      ],
      relations: [
        { from: "ingress", to: "service", kind: "serving" },
        { from: "tls", to: "ingress", kind: "serving" },
        { from: "kc", to: "pods", kind: "flow" },
        { from: "service", to: "pods", kind: "serving" },
        { from: "artifact", to: "pods", kind: "assignment" },
        { from: "flux", to: "pods", kind: "assignment" },
        { from: "pods", to: "postgres", kind: "access" },
        { from: "pods", to: "minio", kind: "access" },
        { from: "pods", to: "laya", kind: "serving" },
        { from: "pods", to: "router", kind: "serving" },
        { from: "pods", to: "strata", kind: "serving" },
        { from: "pods", to: "tools", kind: "serving" },
      ],
    },
  ];

  /* ---------------------------------------------------------------- helpers */
  const lines = (text, max) => {
    const words = String(text).split(/\s+/);
    const out = [];
    let line = "";
    for (const word of words) {
      const next = (line ? line + " " : "") + word;
      if (next.length <= max || !line) line = next;
      else {
        out.push(line);
        line = word;
      }
    }
    if (line) out.push(line);
    return out.slice(0, 3);
  };

  const layerClass = (kind) => {
    if (["constraint", "outcome", "requirement", "principle"].includes(kind)) return "motivation";
    if (kind.startsWith("business")) return "business";
    if (kind === "technology_node" || kind === "system_software" || kind === "artifact") return "technology";
    return "application";
  };

  const glyph = (kind, x, y) => {
    const s = 'class="arch-glyph"';
    switch (kind) {
      case "business_actor":
        return `<circle ${s} cx="${x + 11}" cy="${y + 9}" r="4"/><path ${s} d="M${x + 11} ${y + 13}v8M${x + 11} ${y + 16}h-6M${x + 11} ${y + 16}h6M${x + 11} ${y + 21}l-4 5M${x + 11} ${y + 21}l4 5"/>`;
      case "business_role":
        return `<rect ${s} x="${x + 5}" y="${y + 4}" width="12" height="14" rx="6"/><circle ${s} cx="${x + 11}" cy="${y + 9}" r="3"/>`;
      case "business_process":
        return `<rect ${s} x="${x + 4}" y="${y + 5}" width="14" height="14" rx="4"/><path ${s} d="M${x + 7} ${y + 12}h8m-3 -4 4 4-4 4"/>`;
      case "business_service":
        return `<rect ${s} x="${x + 4}" y="${y + 5}" width="14" height="14" rx="7"/><path ${s} d="M${x + 8} ${y + 12}h6"/>`;
      case "business_object":
        return `<rect ${s} x="${x + 4}" y="${y + 5}" width="14" height="14"/><path ${s} d="M${x + 4} ${y + 9}h14"/>`;
      case "application_component":
        return `<rect ${s} x="${x + 4}" y="${y + 4}" width="14" height="16" rx="2"/><path ${s} d="M${x + 7} ${y + 7}v10M${x + 10} ${y + 7}v10"/>`;
      case "technology_node":
        return `<path ${s} d="M${x + 5} ${y + 7}l4 -3h11v15h-15zM${x + 5} ${y + 7}h11M${x + 16} ${y + 7}v15"/>`;
      case "system_software":
        return `<rect ${s} x="${x + 4}" y="${y + 4}" width="16" height="16" rx="2"/><path ${s} d="M${x + 7} ${y + 9}h10M${x + 7} ${y + 13}h10M${x + 7} ${y + 17}h10"/>`;
      case "artifact":
        return `<path ${s} d="M${x + 5} ${y + 4}h9l4 4v13H${x + 5}zM${x + 14} ${y + 4}v4h4"/>`;
      case "constraint":
        return `<rect ${s} x="${x + 4}" y="${y + 4}" width="16" height="16" rx="2"/><path ${s} d="M${x + 9} ${y + 16}c-4 -5 1 -9 4 -6"/>`;
      case "outcome":
        return `<rect ${s} x="${x + 4}" y="${y + 5}" width="16" height="14" rx="7"/><path ${s} d="M${x + 8} ${y + 12}h7m-3 -3v6"/>`;
      case "requirement":
        return `<path ${s} d="M${x + 5} ${y + 6}h14v13H${x + 5}zM${x + 8} ${y + 10}h8M${x + 8} ${y + 13}h8M${x + 8} ${y + 16}h5"/>`;
      case "application_service":
        return `<rect ${s} x="${x + 4}" y="${y + 5}" width="16" height="14" rx="7"/><path ${s} d="M${x + 8} ${y + 12}h8m-3 -3 3 3-3 3"/>`;
      default:
        return `<rect ${s} x="${x + 4}" y="${y + 4}" width="16" height="16"/>`;
    }
  };

  const shape = (kind, e) => {
    const { x, y, w, h } = e;
    switch (kind) {
      case "business_actor":
      case "business_role":
      case "business_object":
      case "application_component":
      case "system_software":
      case "artifact":
        return `<rect class="arch-shape" x="${x}" y="${y}" width="${w}" height="${h}" rx="3"/>`;
      case "business_process":
      case "business_service":
      case "application_service":
      case "outcome":
        return `<rect class="arch-shape" x="${x}" y="${y}" width="${w}" height="${h}" rx="16"/>`;
      case "technology_node":
        return `<rect class="arch-shape" x="${x}" y="${y}" width="${w}" height="${h}" rx="3"/><path class="arch-shape-top" d="M${x} ${y + 9}h${w}M${x + 9} ${y}v${h}"/>`;
      case "constraint":
        return `<rect class="arch-shape arch-dashed" x="${x}" y="${y}" width="${w}" height="${h}" rx="3"/>`;
      case "requirement":
        return `<rect class="arch-shape" x="${x}" y="${y}" width="${w}" height="${h}" rx="3"/>`;
      default:
        return `<rect class="arch-shape" x="${x}" y="${y}" width="${w}" height="${h}" rx="3"/>`;
    }
  };

  const statusChip = (e) => {
    if (!e.status || e.status === "—") return "";
    const w = e.status === "V1" ? 20 : 22;
    const x = e.x + e.w - w - 6;
    const y = e.y + 6;
    return `<rect class="arch-status-chip ${e.status === "V1" ? "v1" : "v2"}" x="${x}" y="${y}" width="${w}" height="12" rx="2"/><text class="arch-status-text" x="${x + w / 2}" y="${y + 9}">${E(e.status)}</text>`;
  };

  const anchor = (a, b) => {
    const ax = a.x + a.w / 2;
    const ay = a.y + a.h / 2;
    const bx = b.x + b.w / 2;
    const by = b.y + b.h / 2;
    if (Math.abs(bx - ax) >= Math.abs(by - ay)) {
      return bx > ax
        ? [a.x + a.w, ay, b.x, by, "h"]
        : [a.x, ay, b.x + b.w, by, "h"];
    }
    return by > ay
      ? [ax, a.y + a.h, bx, b.y, "v"]
      : [ax, a.y, bx, b.y + b.h, "v"];
  };

  const relationPath = (a, b) => {
    const [x1, y1, x2, y2, dir] = anchor(a, b);
    if (dir === "h") {
      const mid = (x1 + x2) / 2;
      return `M${x1} ${y1} H${mid} V${y2} H${x2}`;
    }
    const mid = (y1 + y2) / 2;
    return `M${x1} ${y1} V${mid} H${x2} V${y2}`;
  };

  const REL = {
    assignment: { marker: "circle", dash: false },
    realization: { marker: "triangle", dash: true },
    serving: { marker: "open", dash: false },
    access: { marker: "open", dash: true },
    influence: { marker: "open", dash: true },
    flow: { marker: "arrow", dash: true },
  };

  const archSvg = (view) => {
    const byId = Object.fromEntries(view.elements.map((e) => [e.id, e]));
    const marker = (name) => `arch-${view.id}-${name}`;
    return `<svg class="arch-svg" viewBox="0 0 ${view.width} ${view.height}" role="img" aria-labelledby="arch-${view.id}-title arch-${view.id}-desc" xmlns="http://www.w3.org/2000/svg">
      <title id="arch-${view.id}-title">${E(view.title)}</title>
      <desc id="arch-${view.id}-desc">ArchiMate 3.2 view: ${E(view.title)}. ${E(view.spec)}.</desc>
      <defs>
        <marker id="${marker("arrow")}" markerWidth="9" markerHeight="9" refX="8" refY="4.5" orient="auto"><path class="arch-marker-fill" d="M0 0 L9 4.5 L0 9 z"/></marker>
        <marker id="${marker("open")}" markerWidth="10" markerHeight="10" refX="9" refY="5" orient="auto"><path class="arch-marker-open" d="M0 0 L10 5 L0 10"/></marker>
        <marker id="${marker("triangle")}" markerWidth="10" markerHeight="10" refX="9" refY="5" orient="auto"><path class="arch-marker-triangle" d="M0 0 L10 5 L0 10 z"/></marker>
        <marker id="${marker("circle")}" markerWidth="7" markerHeight="7" refX="3.5" refY="3.5" orient="auto"><circle class="arch-marker-fill" cx="3.5" cy="3.5" r="3"/></marker>
      </defs>
      ${view.bands
        .map(
          (b) =>
            `<rect class="arch-band arch-band-${b.cls}" x="${b.x}" y="${b.y}" width="${b.w}" height="${b.h}"/><text class="arch-band-label" x="${b.x + 12}" y="${b.y + 20}">${E(b.label)}</text>`,
        )
        .join("")}
      ${view.relations
        .map((r) => {
          const a = byId[r.from];
          const b = byId[r.to];
          if (!a || !b) return "";
          const rel = REL[r.kind] || REL.serving;
          const markerId = marker(rel.marker);
          return `<path class="arch-rel arch-rel-${r.kind}" d="${relationPath(a, b)}" ${rel.dash ? 'stroke-dasharray="5 4"' : ""} marker-start="${
            r.kind === "assignment" ? `url(#${markerId})` : ""
          }" marker-end="url(#${markerId})"><title>${E(r.kind)}</title></path>`;
        })
        .join("")}
      ${view.elements
        .map((e) => {
          const nameLines = lines(e.name, Math.max(10, Math.floor(e.w / 8)));
          const subLines = e.sub ? lines(e.sub, Math.max(12, Math.floor(e.w / 6.4))) : [];
          return `<g class="arch-el arch-${e.kind} arch-layer-${layerClass(e.kind)}" data-status="${E(e.status || "")}" data-kind="${E(e.kind)}"><title>${E(e.name)} — ${E(e.kind.replaceAll("_", " "))}${e.status ? " — " + E(e.status) : ""}</title>${shape(
            e.kind,
            e,
          )}${glyph(e.kind, e.x + 8, e.y + 8)}${statusChip(e)}${nameLines
            .map(
              (line, i) =>
                `<text class="arch-name" x="${e.x + 34}" y="${e.y + 24 + i * 13}">${E(line)}</text>`,
            )
            .join("")}${subLines
            .slice(0, 2)
            .map(
              (line, i) =>
                `<text class="arch-sub" x="${e.x + 34}" y="${e.y + 24 + nameLines.length * 13 + i * 11}">${E(line)}</text>`,
            )
            .join("")}</g>`;
        })
        .join("")}
    </svg>`;
  };

  const mini = (kind) => {
    const e = { x: 4, y: 6, w: 46, h: 24 };
    return `<svg class="arch-mini" viewBox="0 0 54 36" aria-hidden="true">${shape(kind, e)}${glyph(kind, 8, 8)}</svg>`;
  };

  const archLegend = () => {
    const kinds = [
      ["business_actor", "Business actor"],
      ["business_role", "Business role"],
      ["business_process", "Business process"],
      ["business_service", "Business service"],
      ["business_object", "Business object"],
      ["application_component", "Application component"],
      ["technology_node", "Technology node"],
      ["system_software", "System software"],
    ];
    return `<div class="arch-legend">
      <div class="arch-legend-row"><span class="arch-legend-head">LAYERS</span><span class="arch-swatch motivation"></span>Motivation<span class="arch-swatch business"></span>Business<span class="arch-swatch application"></span>Application<span class="arch-swatch technology"></span>Technology</div>
      <div class="arch-legend-row"><span class="arch-legend-head">ELEMENTS</span>${kinds
        .map(([kind, label]) => `<span class="arch-legend-item">${mini(kind)}${E(label)}</span>`)
        .join("")}</div>
      <div class="arch-legend-row"><span class="arch-legend-head">RELATIONS</span><span class="arch-legend-item"><svg class="arch-mini" viewBox="0 0 54 20" aria-hidden="true"><path class="arch-rel arch-rel-assignment" d="M4 10 H50"/></svg>assignment</span><span class="arch-legend-item"><svg class="arch-mini" viewBox="0 0 54 20" aria-hidden="true"><path class="arch-rel arch-rel-realization" d="M4 10 H50" stroke-dasharray="5 4"/></svg>realization</span><span class="arch-legend-item"><svg class="arch-mini" viewBox="0 0 54 20" aria-hidden="true"><path class="arch-rel arch-rel-serving" d="M4 10 H50"/></svg>serving</span><span class="arch-legend-item"><svg class="arch-mini" viewBox="0 0 54 20" aria-hidden="true"><path class="arch-rel arch-rel-access" d="M4 10 H50" stroke-dasharray="5 4"/></svg>access / influence</span><span class="arch-legend-item"><svg class="arch-mini" viewBox="0 0 54 20" aria-hidden="true"><path class="arch-rel arch-rel-flow" d="M4 10 H50" stroke-dasharray="5 4"/></svg>flow</span></div>
      <div class="arch-legend-row"><span class="arch-legend-head">STATUS</span><span class="arch-chip v1">V1</span>implemented in the Rust app<span class="arch-chip v2">V2</span>SPEC_V2 destination — proposed or delivered by the coverage record</div>
    </div>`;
  };

  /* ---------------------------------------------------------------- page blocks */
  const panel = (title, spec, body) =>
    `<section class="e-panel"><div class="e-panel-head"><h2>${E(title)}</h2><span class="mono muted">${E(spec)}</span></div><div class="v2-panel-body">${body}</div></section>`;

  const figure = (key) => {
    const d = DIAGRAMS[key];
    if (!d) return "";
    const src = SOURCES[key] || "";
    return `<figure class="arch-figure${d.tall ? " arch-tall" : ""}" data-diagram="${E(key)}">
      <div class="arch-frame"><img class="arch-light" src="architecture/diagrams/${E(key)}.light.svg" alt="${E(d.title)}"><img class="arch-dark" src="architecture/diagrams/${E(key)}.dark.svg" alt="${E(d.title)}"></div>
      <figcaption><strong>${E(d.title)}</strong><span class="mono">${E(d.spec)}</span><span>${E(d.caption)}</span></figcaption>
      <details class="arch-source"><summary>Mermaid source · pre-rendered to SVG at authoring time</summary><pre>${E(src)}</pre></details>
    </figure>`;
  };

  const archFigure = (view) => `<figure class="arch-figure arch-archimate" data-view="${E(view.id)}">
      <div class="arch-frame">${archSvg(view)}</div>
      <figcaption><strong>${E(view.title)}</strong><span class="mono">${E(view.spec)}</span></figcaption>
    </figure>`;

  const tabbar = () =>
    `<div class="tabs e-tabs arch-tabs" role="tablist">${TABS.map(
      (t) =>
        `<button type="button" class="btn e-tab ${t === state.tab ? "selected" : ""}" data-arch-tab="${E(t)}" role="tab" aria-pressed="${t === state.tab}">${E(t)}</button>`,
    ).join("")}</div>`;

  const statusBadge = (status) => {
    const tone =
      status === "R" ? "green" : status === "P" || status === "R + P" ? "amber" : status === "L" ? "purple" : "";
    return badge(status, tone);
  };

  const uiTable = (rows, admin = false) =>
    `<div class="e-table-scroll"><table class="e-table arch-ui-table"><thead><tr><th>Studio destination</th><th>Page id</th><th>Architecture element(s)</th><th>SPEC_V2</th>${admin ? "" : "<th>Status</th>"}</tr></thead><tbody>${rows
      .map(
        (r) =>
          `<tr ${admin ? `data-admin-surface="${E(r[1])}"` : `data-ui-page="${E(r[1])}"`}><td>${admin ? `<strong>${E(r[0])}</strong>` : button(r[0], `data-page="${E(r[1])}"`, "small")}</td><td class="mono">${E(r[1])}</td><td>${E(r[2])}</td><td class="mono">${E(r[3])}</td>${admin ? "" : `<td>${statusBadge(r[4])}</td>`}</tr>`,
      )
      .join("")}</tbody></table></div>`;

  const highLevel = () =>
    `<div class="arch-stack">
      ${panel(
        "How to read this page",
        "STUDIO-SPEC · three-way status",
        `<div class="arch-grid-4">
          <div class="arch-note"><strong>Job</strong><span>A configured position: charter, capability, procedure, inference, knowledge, tools, limits and gates.</span><span class="mono">§4</span></div>
          <div class="arch-note"><strong>Card</strong><span>The work package: one assignment, one owner, one state.</span><span class="mono">§5</span></div>
          <div class="arch-note"><strong>Approval</strong><span>The one human-escalation primitive; a question is an approval.</span><span class="mono">§5.4</span></div>
          <div class="arch-note"><strong>Run</strong><span>One attempt through an executor, pinned to a binding and a release hash.</span><span class="mono">§4.5</span></div>
        </div>
        <p class="arch-prose">Everything else is a view or an instrument. The diagrams use ArchiMate 3.2 shapes; <span class="arch-chip v1">V1</span> elements are implemented in the Rust app, <span class="arch-chip v2">V2</span> elements are SPEC_V2 destinations — proposed where the coverage record has not delivered them and live where the app route exists — and the legacy study surfaces are labelled in the UI map. Each caption names the SPEC_V2 section it draws.</p>`,
      )}
      ${panel("Organisation and work — motivation and business", "§3–§7", archFigure(VIEWS[0]))}
      ${panel("Platform and integrations — application", "§10.1–§10.2, §11.7", archFigure(VIEWS[1]))}
      ${panel("Deployment — technology", "§10.6, D57, D58", archFigure(VIEWS[2]))}
      ${panel("ArchiMate notation", "ArchiMate 3.2", archLegend())}
    </div>`;

  // The seven artefact families of the record, on one surface. Read from the embedded
  // snapshot (`data/snapshot.js`), so the page stays a static study: a family with no live row
  // is named, never rendered as a blank panel, and a pack-less checkout shows the named absence.
  const modelRecord = () => {
    const S = (typeof window !== "undefined" && window.CONVEYOR_SNAPSHOT) || null;
    const A = (S && S.architecture) || {};
    const projects = (S && S.programme && S.programme.projects) || [];
    const spec = projects.find((p) => p && p.key === "SPEC-V2");
    const projectId = spec ? spec.id : null;
    const typeById = {};
    (A.standard || []).forEach((t) => {
      typeById[t.id] = t;
    });
    const keyOf = (a) => (typeById[a.artifact_type_id] || {}).key || "";
    const artifacts = (A.artifacts || []).filter((a) => projectId && a.project_id === projectId);
    const docs = ((S && S.artefacts && S.artefacts.documents) || []).filter(
      (d) => projectId && d.project_id === projectId,
    );
    // The snapshot writes every document row with kind "document"; the record's own kind is the
    // category (user-stories, project-wbs, project-registers, …). Read the category first and keep
    // kind as the fallback, or three families are named absent while the pack carries them.
    const kindOf = (d) => d.category || d.kind;
    const msp = (S && S.msp) || {};
    const benefits = msp.benefit_profiles || [];
    const risks = (msp.register_items || []).filter((r) => r && r.kind === "risk");
    const publishedDocIds = new Set(
      ((S && S.artefacts && S.artefacts.documents) || []).map((d) => d.id),
    );
    const artLink = (a) => {
      const id = a.document_id || (a.meta && a.meta.document_id);
      const label = a.title || (typeById[a.artifact_type_id] || {}).name || a.id;
      return id && publishedDocIds.has(id)
        ? `<a href="docs/output-${E(id)}.html" target="_blank" rel="noopener">${E(label)}</a>`
        : `${E(label)} <span class="muted">(no render)</span>`;
    };
    const docLink = (d) =>
      `<a href="docs/output-${E(d.id)}.html" target="_blank" rel="noopener">${E(d.title || d.kind || d.id)}</a>`;
    const UML_KEYS = ["business_use_case", "application_use_case", "class_diagram", "sequence_diagram"];
    const archimate = artifacts.filter(
      (a) => a.artifact_kind === "diagram" && !UML_KEYS.includes(keyOf(a)) && keyOf(a) !== "process_flow",
    );
    const uml = artifacts.filter((a) => UML_KEYS.includes(keyOf(a)));
    const bpmn = artifacts.filter((a) => keyOf(a) === "process_flow");
    const bdd = docs.filter((d) =>
      ["user-stories", "acceptance-criteria", "definition-of-ready", "definition-of-done"].includes(
        kindOf(d),
      ),
    );
    const projectDocs = docs.filter((d) =>
      ["project-brief", "project-wbs", "project-baseline", "project-registers", "change-control"].includes(
        kindOf(d),
      ),
    );
    const benefitRenders = artifacts.filter((a) => keyOf(a) === "benefits_diagram");
    const familyRow = (name, what, items, empty) => {
      const body = items.length
        ? items.map((item) => `<li>${item}</li>`).join("")
        : `<li class="muted">${E(empty)}</li>`;
      return `<tr><td><strong>${E(name)}</strong><small class="muted">${E(what)}</small></td><td><span class="mono">${items.length}</span></td><td><ul class="arch-record-list">${body}</ul></td></tr>`;
    };
    if (!S) {
      return `<div class="arch-stack">${panel(
        "Model record",
        "SPEC-V2 · seven families",
        `<p class="arch-prose">The published pack is not embedded on this checkout, so the live rows cannot be listed. The committed design figures below still render.</p>`,
      )}${panel("UML — the record's class spine", "UML 2.5.1", figure("uml-model"))}${panel(
        "BPMN — the delivery-unit lifecycle",
        "§5.6, 03-DELIVERY",
        figure("bpmn-delivery"),
      )}</div>`;
    }
    const rows = [
      familyRow(
        "ArchiMate",
        "solution concept, capability map, benefits, context",
        archimate.map(artLink),
        "no ArchiMate row on this project in the pack",
      ),
      familyRow("UML", "business and application use cases", uml.map(artLink), "no UML row recorded yet"),
      familyRow("BPMN", "process_flow", bpmn.map(artLink), "no process_flow row"),
      familyRow("BDD", "user stories, acceptance, DoR, DoD", bdd.map(docLink), "no BDD document row"),
      familyRow(
        "Benefit",
        "benefit profiles and the benefits diagram",
        benefits
          .slice(0, 6)
          .map((b) => `${E(b.reference || b.id)} <span class="muted">${E(b.status || "")}</span>`)
          .concat(benefitRenders.map(artLink)),
        "no benefit profile in the pack",
      ),
      familyRow(
        "Project",
        "brief, WBS, baseline, registers",
        projectDocs.map(docLink),
        "no project document row",
      ),
      familyRow(
        "Risk",
        `register items (${risks.length} risk rows programme-wide)`,
        docs.filter((d) => kindOf(d) === "project-registers").map(docLink),
        "no project-registers document row",
      ),
    ].join("");
    return `<div class="arch-stack">
      ${panel(
        "SPEC-V2 — the seven-family record",
        `project ${E(spec ? spec.key : "SPEC-V2")} · ${E((A.generated_at || "").slice(0, 10) || "pack date unknown")}`,
        `<p class="arch-prose">One row per artefact family. Each item links to its public page on the record; a family with no row is named, so a phase gate cannot point at a family the record never modelled. The BDD, benefit, project and risk rows are the record's own documents, not a second library.</p>
        <div class="e-table-scroll"><table class="e-table arch-record"><thead><tr><th>Family</th><th>Rows</th><th>Artefacts and public pages</th></tr></thead><tbody>${rows}</tbody></table></div>`,
      )}
      ${panel("UML — the record's class spine", "UML 2.5.1 (#2014 for a class type key)", figure("uml-model"))}
      ${panel("BPMN — the delivery-unit lifecycle", "§5.6, 03-DELIVERY", figure("bpmn-delivery"))}
    </div>`;
  };

  const envelope = () =>
    `<div class="arch-stack">
      ${panel("Capability envelope — outcome chain, surfaces and the improvement loop", "§0, D80–D86", figure("capability-envelope"))}
      ${panel("Programme capability map — domains, projects and the outcome chain", "§0.2, D80", figure("programme-capability-map"))}
      ${panel("Outcome chain — strategy to work package, and the feedback", "§0.1, D86", figure("outcome-chain"))}
      ${panel("Capability → resource map — what enables each capability", "§0.2, §10.1, §10.3", figure("capability-resource-map"))}
      ${panel("Layered services — business, application and technology", "§0.2, §10.4", figure("layered-services"))}
      ${panel("Current state — business, application, data and technology", "§0, §10.1, §10.3", figure("current-state-domains"))}
      ${panel("Current state — the data domain", "§10.3, §10.4", figure("current-state-data"))}
      ${panel("Future state — business, application, data and technology", "§0, §8.1, §12", figure("future-state-domains"))}
      ${panel("Transition — current to target by tranche", "§12, §8.3", figure("future-state-transition"))}
      ${panel("Plateau roadmap — programme, tranche and project plateaus", "§8.1, §12, D63", figure("plateau-roadmap"))}
    </div>`;

  const runtime = () =>
    `<div class="arch-stack">
      ${panel("Component and context", "§10.1, §10.6", figure("context"))}
      ${panel("Run execution", "§4.4, §4.5, §7.7", figure("run-sequence"))}
      ${panel("Tool broker", "§11.3, §11.4", figure("broker-sequence"))}
      <div class="arch-two">${panel("Run state machine", "§5.1, §6.6", figure("run-state"))}${panel("Decision ladder", "§7.1–§7.4, D30", figure("decision-ladder"))}</div>
      ${panel(
        "Hard invariants",
        "§3, AP-01…AP-10",
        `<div class="arch-grid-3">
          <div class="arch-note"><strong>No work without a card</strong><span>No transition without an action; no completion without evidence.</span></div>
          <div class="arch-note"><strong>L2 has no transition path</strong><span>A generated output is a draft artefact; applying it is a gated action.</span></div>
          <div class="arch-note"><strong>Fail closed on missing configuration</strong><span>An unresolved binding, pack, prompt source or tool refuses before the first model call or action.</span></div>
        </div>`,
      )}
    </div>`;

  const dataKnowledge = () =>
    `<div class="arch-stack">
      ${panel("Organisation and work spine", "§4.1–§4.5, §5.1, §10.3", figure("er-organisation-work"))}
      ${panel("Execution, decisions and evidence", "§7.1–§7.5, §10.3", figure("er-execution-decisions"))}
      ${panel("Knowledge, memory and tools", "§7.6, §11.1, §11.8", figure("er-knowledge-tools"))}
      ${panel("Canonical data model", "§8.1, Phase C", figure("er-canonical"))}
      ${panel("Knowledge pipeline", "§5.6, §5.7, D47, D53", figure("knowledge-pipeline"))}
      ${panel("Memory and lesson lifecycle", "§7.6, D36", figure("memory-lifecycle"))}
      ${panel("Full-scope data landscape", "data review §2–§3", figure("data-full-scope"))}
      ${panel("Data lineage chain — recorded and missing links", "data review §3.5, DA-R02, DA-R09", figure("data-lineage-chain"))}
      ${panel("Master data and metadata layers", "data roadmap §3–§4", figure("data-master-metadata"))}
      ${panel("Data maturity roadmap — dimensions and horizons", "data roadmap §2–§3", figure("data-maturity-roadmap"))}
      ${panel(
        "New versus reused",
        "§10.3",
        `<div class="arch-matrix"><div><span class="mono">NEW IN V2</span><p>industry · department · job_catalogue · job_release · job_binding · wbs_node · project_baseline · project_register_item · project_dependency · programme_cadence · decision · decision_option · decision_policy · decision_policy_refinement · laya_inference_config · lesson · tool · toolkit · tool_binding · tool_call</p></div><div><span class="mono">REUSED FROM V1</span><p>tenant · programme (extended) · project · card · run · run_step · approval · governed_asset (extended) · trace_link · event · job · audit_event · inference_call · eval* · benchmark* · procedure / procedure_step (extended) · secret</p></div></div>`,
      )}
    </div>`;

  const improvement = () =>
    `<div class="arch-stack">
      ${panel("One improvement loop", "§9.4, D34", figure("improvement-loop"))}
      ${panel("Delivery slices T0–T17", "§12", figure("slice-dag"))}
      ${panel(
        "Executable rigour — rows and gates, not documents",
        "§8, D32",
        `<div class="e-table-scroll"><table class="e-table"><thead><tr><th>Framework</th><th>V2 implementation</th><th>Gate / evidence</th><th>Destination</th></tr></thead><tbody>
          <tr><td><strong>TOGAF ADM</strong></td><td>Architecture project type; phases A–H as WBS nodes; contracts as governed assets</td><td>Per-phase contract gate; delivery refuses without its contract</td><td>Assurance &amp; baselines · Requirements</td></tr>
          <tr><td><strong>SAFe</strong></td><td>Portfolio (computed) · programme/ART · PI planning · backlog · system demo · inspect &amp; adapt</td><td>No demo, no credit; PI plan approved by a person</td><td>Portfolio · Plan &amp; WBS</td></tr>
          <tr><td><strong>PMP</strong></td><td>Charter · WBS · baseline · one six-kind register · change control · closure</td><td>Change impact and rationale; closure evidence</td><td>Projects · Plan &amp; WBS</td></tr>
          <tr><td><strong>Kata</strong></td><td>Six Gets; named instrument and success threshold</td><td>Adoption gate; training-only gain reverted</td><td>Improve</td></tr>
        </tbody></table></div>
        <p class="arch-prose">No TOGAF certification, no SAFe compliance badge, no PMP certification. The claim is that the artefacts and gates the organisation uses are rows, the process runs, and the evidence is traceable.</p>`,
      )}
    </div>`;

  const uiMap = () =>
    `<div class="arch-stack">
      ${panel("Architecture → studio destinations", "§10.5, STUDIO-SPEC destination map", figure("ui-map"))}
      ${panel(
        "Every sidebar destination",
        `${UI_ROWS.length} rows · R = V1-implemented surface · P = V2-proposed destination · R + P = both · L = legacy study · design study = static study page. Status is the SPEC_V2 position, not the page's data source; each page's ribbon states its source (LIVE, published snapshot, V2 preview or study fixture).`,
        `${uiTable(UI_ROWS)}<p class="arch-prose">The row for a destination names the aggregates and rows it views; a V2 preview never claims a write path. The <span class="mono">architecture</span> row is this page itself.</p>`,
      )}
      ${panel(
        "Tenant administration — app surfaces",
        "S12 app screens · not mockup destinations",
        `${uiTable(ADMIN_ROWS, true)}<p class="arch-prose">Providers and credentials are write-only; a missing token is a refusal, never a fallback. Licences are entitlement; metering is usage. The model-tier form mirrors the fr vocabulary and is a labelled preview.</p>`,
      )}
      ${panel(
        "How the UI was derived",
        "STUDIO-SPEC · V1 / V2 / legacy",
        `<div class="arch-grid-3">
          <div class="arch-note"><strong>V1 · implemented</strong><span>Projects, cards, runs, approvals, procedures, knowledge/memory, evals, benchmarks, hillclimb, prompt audit, ledger, secrets, channels, licences and billing.</span></div>
          <div class="arch-note"><strong>V2 destinations</strong><span>Organisation spine, plan spine, decision ladder, PM/coach/kata/development/operations jobs, the tool estate, metering, authoring and the knowledge workbench — delivered where the coverage record measures them and proposed where it does not.</span></div>
          <div class="arch-note"><strong>L · legacy study</strong><span>The historical job catalogue, the coding action catalogue and the TOC study. Retained and labelled; never presented as the live model.</span></div>
        </div>`,
      )}
    </div>`;

  const page = (studioApi) => {
    api = studioApi;
    const body =
      state.tab === "High level"
        ? highLevel()
        : state.tab === "Capability envelope"
          ? envelope()
          : state.tab === "Runtime"
            ? runtime()
          : state.tab === "Data & knowledge"
            ? dataKnowledge()
            : state.tab === "Improvement & delivery"
              ? improvement()
              : state.tab === "Model record"
                ? modelRecord()
                : uiMap();
    return `<div class="page enterprise arch-page">${api.header(
      "System architecture",
      "ArchiMate 3.2 high-level views and Mermaid low-level design of SPEC_V2 — and how every studio destination maps onto it.",
      `${button("Portfolio", 'data-page="portfolio"', "", "layers")}${button("Jobs", 'data-page="jobs"', "", "board")}<button type="button" class="btn" data-arch-tab="UI map">${api.icon("model")}UI map</button>`,
      "GOVERN & DESIGN / ARCHITECTURE",
    )}<div class="v2-ribbon" role="note"><strong>V2 · PROPOSED</strong><span>ArchiMate 3.2 + Mermaid design study. V1 elements are solid; V2 aggregates are dashed — proposed or delivered as the coverage record measures. The Mermaid SVGs are pre-rendered locally; the page makes no external request.</span><span class="v2-src">SPEC_V2 · local design fixture</span></div>${tabbar()}${body}</div>`;
  };

  document.addEventListener("click", (event) => {
    const el = event.target.closest("[data-arch-tab]");
    if (!el || !api) return;
    const next = el.getAttribute("data-arch-tab");
    if (TABS.includes(next)) {
      state.tab = next;
      api.render();
    }
  });

  return {
    page,
    sources: SOURCES,
    views: VIEWS,
    uiRows: UI_ROWS,
    adminRows: ADMIN_ROWS,
    select(tab) {
      if (TABS.includes(tab)) state.tab = tab;
    },
  };
})();
