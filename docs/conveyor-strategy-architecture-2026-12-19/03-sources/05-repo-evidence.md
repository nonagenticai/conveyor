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
