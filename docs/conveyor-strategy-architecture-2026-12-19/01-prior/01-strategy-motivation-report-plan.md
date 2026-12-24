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
