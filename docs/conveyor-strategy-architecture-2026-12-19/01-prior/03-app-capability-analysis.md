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
