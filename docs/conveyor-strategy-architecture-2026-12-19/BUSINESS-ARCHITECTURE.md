# Business Architecture — conveyor (TOGAF Phase B)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3100 ·
**Status:** **DECIDED — owner, 2026-12-19.** The owner signed the 17 canonical decisions and
decided the Phase B positions (`P-BA-01…P-BA-08`) on 2026-12-19 (decision date and adoption date
2026-12-19; `DECISION-REGISTER.md` §1a, §2a, §2b). The Business-layer content, its catalogues and
matrices are adopted as the Phase B baseline. BA1.1–BA1.2 (catalogues, capability × stage matrix,
new roles BR-39/BR-40 and the 21-capability RACI) **landed locally in WP-8 (#3111, C-U9 session)**;
the 2026-12-27 owner decisions (C-11 opened with M3, C-23
Research, C-24 HR staffing) extended the model and this page to 24 active capabilities with new
roles BR-41…BR-43 and the 24-capability RACI (2026-12-28). BA1.3 — the C-U6/model-binding/DB half — **landed locally in WP-14 (#3164)**: migration 0282
creates the DB `artifact_type` rows and 5 view bindings are declared. **Live read-back 2026-12-29
(live build `5271e6eaa0`, main `8098254717`):** the CONVEYOR-STRATEGY Business-layer model
`01a2ab48-538a-7352-9853-81191838d917` is synced to the committed graph
(`docs/architecture/conveyor-strategy/models/business_hld.archimate.json`, 173 elements / 336
relationships / 5 views, 24 active capabilities) and **published** — model version 8, head_revision
4, published_revision_id `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes. The Architecture
Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` approved the published revision (subject_kind
model, decided by rule via delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`, actor
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`), and the validation run
`01a2c1d3-44d5-780f-b3c9-a054e94890e1` is `ok` with findings `[]` and the same content_hash; the
2026-12-26 seq 1 revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab` (and the seq 2/3 revisions with
their approvals) is superseded. The live `raci_assignment` rows are **not** written — the RACI
baseline stays live-pending (§3.3). This page is not an ArchiMate certification or full TOGAF
conformance claim.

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

**Reading companion.** The profile-legal ArchiMate 3.2 Phase B model and its five bound views are
in the conveyor-tool project `docs/architecture/conveyor-strategy/` (manifest, model, five view
bindings; checked offline by `scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`; the
model is published — live read-back 2026-12-29, revision seq 4). Mermaid
viewpoints mirrored from that model are in `05-model/BUSINESS-VIEWPOINTS.md`. The Motivation +
Strategy model is unchanged in `05-model/conveyor-target.archimate.json`. The Phase B baseline
RACI (24 active capabilities + new programme roles BR-39…BR-43) is machine-checkable in
`docs/architecture/programme/models/business_layer_raci.json` (`business-layer-raci/v1`,
prepared locally in WP-8, live-pending).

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
| Canonical capabilities `C-01…C-24` in 7 domains (24 active; `C-11` opened with M3 on 2026-12-27, `C-23` Research, `C-24` HR staffing) | `02 §3`, `§3a`, `§3b`; `docs/plans/architecture/capability-model.md` §2; `docs/plans/architecture/owner-decisions-2026-12-27.md` |
| Value streams `VS-01…VS-03`, stages `ST-01…ST-14`, capability × stage matrix | `prior §3.10`; `02 §3b`; `03 §3.1` |
| Business services `BS-01…BS-24` (24 active), functions `BF-nn`, processes `BP-nn`, objects `BO-nn` | `service-catalogue §2–§4`; `capability-model §5`; `SPEC V2 §8.1`, `§8.3`, `§10.3`; repo tables/actions |
| Interactions, contracts, measures; Phase B deliverable coverage; gaps and `P-BA` positions | `SPEC V2 §8.1`, `§8.3`; `deck 1 slide 4`, `slide 41`, `slide 42`, `slide 58`; `articles §3`, `§6`; `03-sources/06-framework-application.md` |

| Out of scope / excluded | Source |
|---|---|
| No active capability or service is deferred: `C-11` Sales / `BS-11` Sales opened with M3 on 2026-12-27 (`DEC-M3-DEFERRAL`); `C-23` Research / `BS-23` and `C-24` HR staffing / `BS-24` were added 2026-12-27 (OD-34, OD-36) | `docs/plans/architecture/owner-decisions-2026-12-27.md`; `docs/plans/architecture/capability-model.md` §2 |
| Stage `ST-14` Sales is served by `C-11` (VS-03 ST-13–ST-14) and stays in the model for composition/flow continuity; no active business process realizes it yet (M3's design/requirements session is pending) | `prior §3.10`; `02 §3b`; `DEC-M3-DEFERRAL` |
| No new element kind; the profile stays `conveyor-archimate-3.2-v1` (30 kinds / 11 relationships). `business_event`, `business_interaction`, `product`, `contract`, `representation` are deferred profile kinds and are not used; events are expressed by `triggering`/`flow` between existing elements | `crates/domain/src/profile/archimate.rs`; `archimate-modeller` skill |
| No new table, second store or runtime; no change to `003/0009/0054/0144/0187/0200/0208` schemas; business objects are described over the existing tables | `03 §1`, `§3`; `SPEC V2 §10.3` |
| No live `models.*` / `architecture.artifacts_*` create, validate-as-live, render or approval is performed by this page; the live Business-layer model publish (revision seq 4, content_hash `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`), its Architecture Board decision and validation run are recorded from the 2026-12-29 live read-back (§14) | `03 §1`; `archimate-modeller` skill transport rules |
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
`meta.source`; no unsourced assignment is drawn. The WP-8 BA1.2 programme roles BR-39 and BR-40
are model elements (`br-39`, `br-40`), catalogue entries in §3.2 and RACI seats in §3.3; their
only edges are the source-stated assignment role→process (BR-39 → BP-14, BR-40 → BP-19) and
business service→role serving edges (BS-16 → BR-39, BS-22 → BR-40); no actor→role edge is drawn
because the §3.1 assignment facts name none. Model (BA1.1): 173 elements / 336 relationships /
5 views, 43 business roles; the model-binding/DB half landed locally in BA1.3, WP-14 #3164.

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
| **BR-39** T8 knowledge job seat | Pins knowledge packs, queries domain knowledge and maintains memory records under the knowledge owner (BR-21) | `02 §3a` C-16; §3.3 C-16; `future-state §2.2` BS-16 (S15/T8/T16); new in WP-8 BA1.2 (2026-12-21) |
| **BR-40** C2 data-architecture owner seat | Holds the C2 data-architecture delivery seat for the data entity catalogue, ownership, classification, retention, lineage and quality rules with the data owner/steward (BR-19) | `02 §3a` C-22; §3.3 C-22; §4 C-22; §6 BS-22; §9 BO-18; new in WP-8 BA1.2 (2026-12-21) |
| **BR-41** M3 sales accountable seat | Holds the M3 sales delivery seat for the governed typed sales card and the sales procedure (C-11), opened with M3 on 2026-12-27 | `docs/plans/architecture/capability-model.md` §2 C-11; §3.3 C-11; §6 BS-11; `docs/plans/architecture/owner-decisions-2026-12-27.md` DEC-M3-DEFERRAL; new 2026-12-28 |
| **BR-42** Research lead | Leads the research capability: protocol, corpus, evidence, appraisal, synthesis and publication (C-23) | `docs/plans/architecture/capability-model.md` §2 C-23; §3.3 C-23; §6 BS-23; `docs/plans/architecture/owner-decisions-2026-12-27.md` OD-34; new 2026-12-28 |
| **BR-43** HR desk owner | Owns the staffing case under the HR desk authority boundary, from role research to approved hire and seat binding (C-24) | `docs/plans/architecture/capability-model.md` §2 C-24; §3.3 C-24; §6 BS-24; `docs/plans/architecture/owner-decisions-2026-12-27.md` OD-36; new 2026-12-28 |

**New programme roles (WP-8 BA1.2, 2026-12-21; extended 2026-12-28).** Named source seats that
lacked a BR id are added from the owner-role column: **BR-39** T8 knowledge job seat (`02 §3a`
C-16; `future-state §2.2` BS-16) and **BR-40** C2 data-architecture owner seat (`02 §3a` C-22),
landed in WP-8 BA1.2; and **BR-41** M3 sales accountable seat (C-11, `DEC-M3-DEFERRAL`),
**BR-42** Research lead (C-23, OD-34) and **BR-43** HR desk owner (C-24, OD-36) from
`docs/plans/architecture/capability-model.md` §2 and the 2026-12-27 owner decisions. They are
model elements (`br-39`…`br-43`), catalogue entries and RACI seats; the model carries 173 elements
/ 336 relationships / 5 views with 43 business roles, and the model-binding/DB half landed
locally in BA1.3 (WP-14 #3164).

**Role naming/source GAPS.** `seed/organisation.json` has 56 jobs (16 active, 40 draft; software
37, HTA 9, media 10), while older `current-state §2.1` measured 50 jobs / 5 active; there is no
`programme_architect` or `pmo_lead` seed job key; `kata owner` (capability-model §3.4) vs `kata_facilitator` (seed; SPEC §6.3 calls the role kata);
`media_producer` has a role agent but no disposition entry; `sro`, `bcm`, `sponsoring_group`,
`board` are governance-only with no executor; `benefits_manager` job vs `bcm` role split duties.
These are recorded, not resolved.

### 3.3 RACI accountability matrix `[DECIDED 2026-12-19]`

**Reading rule.** No input seeds a live `raci_assignment` row per capability, and an owner role in
`02 §3a` is **not** a RACI `A` cell (`SPEC V2 §4.7`; `02 §3d` business accountability is
`capability.meta.owner_role`). The matrix below is the **assigned Phase B baseline RACI**, landed
locally in WP-8 (#3111 BA1.2, C-U9 session) and machine-checkable in
`docs/architecture/programme/models/business_layer_raci.json` (`business-layer-raci/v1`, the same
24 rows and BR ids). The `A` seat follows the target accountable seat in `future-state §2.2` for
C-01…C-17 (which applies P2-04…P2-08 as target accountability; the edit to `capability-model.md`
is the Board's); where the target names a group (`C-01`) one `A` is chosen and its basis recorded
in the JSON, and where the target is `accountable seat (R-H12)` the `A` seat is BR-12 with the
specific owner-role seat as `R`. For C-18…C-22 and C-23/C-24 the `A` seat is assigned from the owner-role
column with its basis recorded in the JSON. Every active row has exactly one `A`, ≥1 `R` with
`R ≠ A` (`SPEC V2 §4.7`; no D77 sole-holder exception is needed or assigned), and `C`/`I` seats
where grounded in the sources. **Live `raci_assignment` rows are NOT written or claimed —
live-pending** (no database row, approval or authority row is written here).

**Owner decision (2026-12-19, P-BA-04).** Adopt the RACI matrix and assign the seats now: derive
and create new roles and RACI as part of the business architecture of the conveyor development
programme — fill the R/C/I cells and the C-18…C-22 target accountable seats from the existing
owner roles and new roles where needed. **Assigned locally in WP-8 (#3111 BA1.2, C-U9 session,
2026-12-21):** the RACI rows and new roles BR-39/BR-40 in §3.2 are part of the Phase B baseline,
prepared-only; live `raci_assignment` rows remain live-pending.

| Capability | Owner role (`02 §3a`) | Accountable seat `A` `[T, not live]` | R | C / I |
|---|---|---|---|---|
| C-01 | SRO, BCM, programme manager | BR-01 SRO | BR-03 programme manager | C: BR-02 BCM; I: BR-31 Sponsoring Group seat, BR-32 Programme Board seat |
| C-02 | programme architect; Board chair | BR-04 programme architect | BR-05 PMO lead, BR-25 Strategy architect, BR-36 Solution architect, BR-37 Business analyst | C: BR-16 Architecture Board chair, BR-17 Architecture Board member |
| C-03 | project manager; PM job | BR-07 project manager | BR-33 PM job | C: BR-14 Independent approver |
| C-04 | bound job; implementer seat | BR-11 Implementer / bound job | BR-24 Development job | C: BR-14 Independent approver |
| C-05 | meeting chair; `governance_body` | BR-12 Accountable seat (RACI A) | BR-15 Meeting chair | C: BR-16 Architecture Board chair, BR-17 Architecture Board member |
| C-06 | accountable seat (RACI `A`); position holder | BR-12 Accountable seat (RACI A) | BR-13 Position holder / tenant seat holder | C: BR-07 Project manager |
| C-07 | quality manager; kata owner | BR-06 Quality manager | BR-08 Kanban coach, BR-09 Kata owner | C: BR-10 Operations / on-call engineer |
| C-08 | toolkit owner per service | BR-12 Accountable seat (RACI A) | BR-20 Toolkit owner (per service) | — |
| C-09 | development job; release gate | BR-23 Release manager / release gate | BR-10 Operations / on-call engineer, BR-24 Development job | C: BR-35 Incident commander |
| C-10 | M4 accountable seat | BR-12 Accountable seat (RACI A) | BR-26 M4 marketing accountable seat | C: BR-25 Strategy architect; I: BR-27 Content production seats |
| C-12 | M5A/M5T/M5V/ASSET seat | BR-12 Accountable seat (RACI A) | BR-27 Content production seats | C: BR-26 M4 marketing accountable seat |
| C-13 | M5B seat | BR-12 Accountable seat (RACI A) | BR-28 Content analysis seat | C: BR-26 M4 marketing accountable seat |
| C-14 | M5C seat | BR-12 Accountable seat (RACI A) | BR-29 Website review seat | C: BR-30 Web presence seat |
| C-15 | W1 seat | BR-12 Accountable seat (RACI A) | BR-30 Web presence seat | — |
| C-16 | knowledge owner; T8 job | BR-12 Accountable seat (RACI A) | BR-21 Knowledge owner, BR-39 T8 knowledge job seat | C: BR-09 Kata owner |
| C-17 | A1/channel owner | BR-12 Accountable seat (RACI A) | BR-22 Channel owner / A1 seat | — |
| C-18 | programme architect (lead); strategy-architect; Board approves | BR-04 programme architect | BR-25 Strategy architect | C: BR-16 Architecture Board chair, BR-17 Architecture Board member |
| C-19 | Architecture Board; programme architect staffs; independent approver | BR-16 Architecture Board chair | BR-04 programme architect | C: BR-14 Independent approver, BR-17 Architecture Board member, BR-34 Asset owner (waiver accepting owner) |
| C-20 | programme manager + programme architect; SRO/BCM; Board | BR-03 programme manager | BR-04 programme architect | C: BR-01 SRO, BR-02 BCM, BR-16 Architecture Board chair |
| C-21 | BCM owns; SRO accepts realisation | BR-02 BCM | BR-18 Benefit owner | C: BR-01 SRO |
| C-22 | data owner/steward; C2 owner; programme architect | BR-19 Data owner / steward | BR-04 programme architect, BR-40 C2 data-architecture owner seat | — |
| C-11 | accountable seat (R-H12); sales role | BR-12 Accountable seat (RACI A) | BR-41 M3 sales accountable seat | C: BR-26 M4 marketing accountable seat |
| C-23 | accountable seat (R-H12); research lead | BR-12 Accountable seat (RACI A) | BR-42 Research lead | C: BR-21 Knowledge owner |
| C-24 | accountable seat (R-H12); HR desk owner | BR-12 Accountable seat (RACI A) | BR-43 HR desk owner | C: BR-13 Position holder / tenant seat holder |

**C-11 opened with M3 (2026-12-27).** `C-11` (Sales) opened with M3 on 2026-12-27
(`DEC-M3-DEFERRAL`; `docs/plans/architecture/owner-decisions-2026-12-27.md`) and is an active
capability with its own RACI row; `BS-11` Sales is active with it. `C-23` Research (OD-34) and
`C-24` HR staffing (OD-36) were added by the same owner decisions; no active capability is
deferred.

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

The canonical catalogue is `C-01…C-24` defined in 7 L1 domains; **all 24 are active** (`C-01…C-24`):
`C-11` Sales opened with M3 on 2026-12-27 (`DEC-M3-DEFERRAL`), `C-23` Research (OD-34) and `C-24`
HR staffing (OD-36) were added 2026-12-27 (`docs/plans/architecture/owner-decisions-2026-12-27.md`;
`docs/plans/architecture/capability-model.md` §2). Full definitions, maturity and delivery units are
in `02 §3a` (C-01…C-22) and `capability-model.md` §2 (C-01…C-24); this table is the
business-architecture crosswalk to `BS-nn`/`BF-nn`/`BP-nn` (sections 6–8). Domain codes are per-tenant seeded defaults, tenant-editable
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
| C-11 | `market_content` | Turn a qualified lead into a governed typed sales card and run the sales procedure | accountable seat (R-H12); sales role | BS-11 | BF-11 |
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
| C-23 | `measurement_data` | Run a field-neutral research capability — protocol, corpus, evidence, appraisal, synthesis, publication — as conveyor rows, actions and profiles | accountable seat (R-H12); research lead | BS-23 | BF-12 |
| C-24 | `organisation_governance` | Run a staffing case from role research through candidate review to an approved hire and seat binding under the HR desk authority boundary | accountable seat (R-H12); HR desk owner | BS-24 | BF-07 |

**Status note.** Maturity, built state and delivery units are not restated here; they remain the
`02 §3a`/`§3b` values, `capability-model.md` §2 and the coverage record (`SPEC V2 §0.7`). All 24
capabilities are in the active model, services and views.

---

## 5. Value streams, stages and capability × stage matrix

**Value streams** (`prior §3.10`; `02 §3b`; `03 §3.1`). Each stage `ST-nn` is a `value_stream`
element with `meta.type='stage'` and `meta.key='st-nn'` (no `stage` kind exists); stages compose
their value stream and flow in sequence.

| Value stream | Stages | Outcome (documented chain) | Business processes mapped (section 8) |
|---|---|---|---|
| VS-01 Concept-to-realized-benefit | ST-01 Strategy → ST-02 Tactical architecture → ST-03 Project execution → ST-04 Work-package completion | OUT-04 (every decision auditable) | BP-01, BP-02, BP-03, BP-04, BP-05, BP-06, BP-07, BP-08, BP-09, BP-10, BP-11, BP-13, BP-14, BP-18, BP-19 |
| VS-02 Telemetry-to-configuration improvement (CMMI-5 loop) | ST-05 Detect/escalate → ST-06 Diagnose → ST-07 Change → ST-08 Measure & adopt | OUT-10 (configuration changes measured) | BP-07, BP-12, BP-14, BP-17, BP-19 |
| VS-03 Brief-to-published campaign/site | ST-09 Strategy + brand set → ST-10 Prospecting/reconnaissance → ST-11 Content plan & production → ST-12 Placement & demand → ST-13 Lead qualification & handover → ST-14 Sales | OUT-07 (marketing and sales run on governed runs) | BP-15, BP-16 |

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
| ST-14 | Sales | VS-03 | `prior §3.10`; `02 §3b` |

**Capability × value-stream stage matrix** (closes the `02` enhancement-addendum §B gap "capability↔stage
matrix absent"; derived only from the text trace in `02 §3b` and the A2 trace matrix). `●` =
capability serves that stage; blank = no trace line in the source. All 24 active capabilities carry
a row; `C-11` Sales opened with M3 on 2026-12-27 (`DEC-M3-DEFERRAL`) and serves ST-13–ST-14;
`C-23` Research and `C-24` HR staffing were added 2026-12-27 (OD-34, OD-36).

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
| C-11 | | | | | | | | | | | | | ● | ● |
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
| C-23 | | | | | | ● | | ● | | | | | | |
| C-24 | | | ● | | | | | | | | | | | |

Sources by row: `02 §3b` (C-01…C-22) and `docs/plans/architecture/a2-trace-matrix.json` (C-23,
C-24 objectives); `ST-xx` names `prior §3.10`. `C-11` carries its `02 §3b` trace (VS-03
ST-13–ST-14) now that M3 opened (DEC-M3-DEFERRAL, 2026-12-27); the earlier `02 §4B` claim that a
matrix existed was a GAP (now supplied as PROPOSED from the existing text, not a new trace). The machine-readable copy
is `docs/architecture/programme/models/business_layer_raci.json` (`capability_stage_matrix`, WP-8
BA1.1) and is cross-checked against this table and the model by
`scripts/ci/tests/business_layer_extension.sh BA1.1`.

---

## 6. Business services `BS-nn` (DECIDED catalogue, 2026-12-19)

A business service is what a seat or job invokes to get a capability outcome; it is realized by
application services/actions and never calls a technology service directly (`service-catalogue §1`,
§5 rule B2; `capability-model §5`). The draft `service-catalogue.md` names `BS-01…BS-17` for the
17-capability draft; this section keeps those IDs aligned to the canonical catalogue (`C-01…C-17`
are the same seven-plus-ten capability set in `02 §3a`) and **adds `BS-18…BS-22`** for the five new
canonical capabilities `C-18…C-22`, plus **`BS-23` Research and `BS-24` HR staffing** for the
2026-12-27 owner-decision additions (`C-23` OD-34, `C-24` OD-36). `BS-11` Sales is active since
`C-11` opened with M3 on 2026-12-27 (DEC-M3-DEFERRAL). Status is `exposed`/`partial`/`absent`/`gap` from the cited decision and draft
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
| **BS-11** Sales | C-11 | M3 sales accountable seat | BP-16 / BF-11 | `sales.advance\|approve` (the sales procedure; M3 opened 2026-12-27, its design/requirements session pending per DEC-M3-DEFERRAL) | exposed mechanism; M3 design session pending (`02 §3a`; `docs/plans/architecture/owner-decisions-2026-12-27.md` DEC-M3-DEFERRAL) |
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
| **BS-23** Research | C-23 | accountable seat (R-H12); research lead | BP-14 / BF-12 | `research.*` action family (119 registered actions: analysis, appraisal, citation, corpus, publication) | exposed (`research.*` registered; `docs/plans/research-capability/README.md`) |
| **BS-24** HR staffing | C-24 | accountable seat (R-H12); HR desk owner | BP-09 / BF-07 | no `staffing.*`/`hr.*` action family yet | gap — CLAIMED, not built (GEMBA-WALK; `docs/design/GEMBA-WALK-STAFFING-CONTRACT.md`; OD-36) |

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
| **BP-16** Campaign, content, publication and lead qualification | Turn an approved brief/brand set into published content and qualified leads | Approved strategy set/brand; tenant brief reviewed | `campaign.create` (reviewed brief + published COA element + anchors; **0226/C-U4 NEW, not yet built**) → content plan/production (`produce.*`, media, documents) → content analysis/QC → placement (`publish.*`, `site.publish`) → lead capture/intake → qualify → handover → sales (ST-14; `C-11` active since 2026-12-27) | `campaign.create` strict requires reviewed brief, published COA, programme/project (0226 **NEW, C-U4**); publish gated; lead handover action; sales deferred | M4/M5A/M5B/M5C/M5T/M5V/W1 seats; sales M3 deferred | C-10, C-12, C-13, C-14, C-15 | ST-09–ST-13 (ST-14 deferred) | `campaign`, `lead`, `lead_qualification`, `lead_handover`, `site_publish`, `document`; `campaign.create`, `lead.*`, `produce.*`, `analyse.*`, `webdesign.*`, `publish.*` | `01-prior/03 §1.4`; `0208`, `0212`, `0191`; `prior §3.10`; `02 §3b` |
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
C-07/C-19/C-20 (P-BA-05); no KPI target is invented here. Both are **authored (#3121,
2026-12-21)** in `05-model/KPI-HEATMAP-VIEW.md` §1–§2: the seven slide-49 indicators carry
indicator, frequency, method and target columns with every unsourced value explicit GAP, and the
heat-map cost/importance/maturity criteria and required data are recorded with their gaps
(`KPI-GAP-01…KPI-GAP-08`).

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
| Stakeholder viewpoints and views | Business-layer Mermaid views + model views (published live 2026-12-29); stakeholder-map edges remain GAP | §14; `05-model/BUSINESS-VIEWPOINTS.md`; `docs/architecture/conveyor-strategy/` |
| Architecture framework: adapted TOGAF and RCDA | TOGAF ADM applied (Phase A–H map in `ARCHITECTURE-VISION.md` §8); RCDA **DECIDED 2026-12-19** — adopt under C-02/C-19 | `ARCHITECTURE-VISION.md` §8; `03-sources/06-framework-application.md` |
| RACI accountability matrix | **DECIDED 2026-12-19** — adopt and derive/create new roles and RACI in the conveyor development programme; **assigned 2026-12-21 in WP-8 (#3111 BA1.2, C-U9 session), extended to the 24 active capabilities 2026-12-28:** 24 active capabilities + new roles BR-39…BR-43 in §3.3 and `docs/architecture/programme/models/business_layer_raci.json`; prepared-only, live `raci_assignment` rows live-pending | §3; `docs/architecture/programme/models/business_layer_raci.json` |
| Architecture performance metrics and KPIs | Existing measures named in §10; KPI set **authored** (#3121, 2026-12-21) in `05-model/KPI-HEATMAP-VIEW.md` §1 (targets GAP — no target invented) | §10; `05-model/KPI-HEATMAP-VIEW.md` §1; `03-sources/06-framework-application.md` Table B #8 |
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
| Catalog | Business Capabilities | Covered | §4 `C-01…C-24` |
| Catalog | Value Stream Stages | Covered | §5 `ST-01…ST-14` |
| Catalog | Driver/Goal/Objective | Covered in the package | `ARCHITECTURE-VISION.md` §2, §4; `05-model/conveyor-target.archimate.json` |
| Catalog | Contract/Measure | Partial — KPI set **authored** (#3121, 2026-12-21) in `05-model/KPI-HEATMAP-VIEW.md` §1 (frequency/method/target GAP — no target invented) | §10; `05-model/KPI-HEATMAP-VIEW.md` §1 |
| Matrix | Business Interaction | Partial | process↔actor interactions in §8/§14 views; no separate interaction kind |
| Matrix | Actor/Role | Covered (decided 2026-12-19) | §3; model view `view-actor-role-process` |
| Matrix | Value Stream/Capability | Covered | §5 capability × stage matrix |
| Matrix | Strategy/Capability | Covered in the package | `TRACEABILITY.md` (a)–(b); target model |
| Matrix | Capability/Organization | Partial (decided 2026-12-19) | owner roles mapped in §4; department-level mapping GAP |
| Diagram | Business Footprint | Covered as model view (published live 2026-12-29); **DECIDED 2026-12-19** — `artifact_type` row via DB/migration (P-BA-08), view bound | `view-business-footprint` in `docs/architecture/conveyor-strategy/`; `BUSINESS-VIEWPOINTS.md` |
| Diagram | Business Service/Information | Partial (decided 2026-12-19) | service→object coupling shown by process access in §8/§9 and `view-business-footprint`; no dedicated service-information view authored |
| Diagram | Functional Decomposition | Covered as model view (published live 2026-12-29); **DECIDED 2026-12-19** — `artifact_type` row via DB/migration (P-BA-08), view bound | `view-functional-decomposition`; §7 |
| Diagram | Product Lifecycle | **GAP** — no lifecycle states for products in sources; not invented | — |
| Diagram | Business Model (Canvas) | **DECIDED 2026-12-19** — adopted (Table C flip); authored as package content (#3116) in `05-model/STRATEGY-ARTEFACTS.md` §1 (cells GAP) | `05-model/STRATEGY-ARTEFACTS.md` §1; `03-sources/06-framework-application.md` Table C |
| Diagram | Business Capability Map | Covered as model view (bound; published live 2026-12-29) | `business_capability_map` binding; §4 |
| Diagram | Value Stream Map | Covered as model view (published live 2026-12-29) | §5; model view `view-value-stream-process` (viewpoint "Value Stream") |
| Diagram | Goal/Objective/Service | **ADOPTED 2026-12-19** (`P-BA-05`); **authored** (#3121, 2026-12-21) as package view `05-model/KPI-HEATMAP-VIEW.md` §3 and `05-model/VIEWPOINTS.md` (h) — 12 goals ↔ 24 active services, 41 derived links; service metric per goal GAP | `05-model/KPI-HEATMAP-VIEW.md` §3; `05-model/VIEWPOINTS.md` (h) |
| Diagram | Business Use Case | **Not adopted** — UML subject (`business_use_case` is a UML key), outside this ArchiMate Phase B | `archimate-modeller` skill |
| Diagram | Organization Decomposition / Organization maps | Partial | §3 actor/role; department structure from `seed/organisation.json` only (as-is measurement `current-state §2.1`) |
| Diagram | Process Flow | Partial — Mermaid process map in §8/§14; no BPMN process flow authored | — |
| Diagram | Event diagrams | **GAP** — `business_event` deferred by the profile | `crates/domain/src/profile/archimate.rs` |

---

## 13. Phase B positions — owner decisions (2026-12-19)

All eight positions were PROPOSED in this draft; the owner decided them on 2026-12-19 (decision
date and adoption date 2026-12-19; `DECISION-REGISTER.md` §2a). Nothing decided in
`00-decisions/01–03` is changed.

| ID | Position | Owner decision (2026-12-19) | Follow-up / affects | Landing status (landed locally; live read-back 2026-12-29) | Source |
|---|---|---|---|---|---|
| **P-BA-01** | Adopt the Business layer in the programme architecture | **DECIDED** — adopt the Business layer; extend C-U9 and C-U6 scopes with Business-layer elements | C-U9, C-U6; model split (recorded under the 256 KiB cap at the time; the cap is now 512 KiB, session 31 2026-12-25) | **BA1.1/BA1.2 landed locally in WP-8 (C-U9 session, #3111):** Business-layer content is extended in the Phase B `docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (173 elements / 336 relationships / 5 views, 43 BR roles incl. `br-39`…`br-43`) + §3–§9 catalogues and §5 matrix; the programme strategy model `docs/architecture/programme/models/programme_strategy.archimate.json` (WP-8, #3151 C-U9) references this Business-layer model via `meta.business_layer.model` and does not absorb the Business layer under the 256 KiB `revision.content` cap. **BA1.3 — the C-U6/model-binding/DB half — landed locally in WP-14 (#3164):** migration 0282 creates the three `artifact_type` rows and the four remaining views are bound (5 bound views); the Business-layer model is published live (live read-back 2026-12-29: revision seq 4 `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; Board decision `01a2c1d3-5330-7088-b654-dd660e51e942`; validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1` ok). | `03-sources/06-framework-application.md` Table B #10; `02` addendum B; §14 |
| **P-BA-02** | Adopt business-service catalogue `BS-01…BS-22` | **DECIDED** — adopt 21 active; `BS-11` deferred with `C-11`; BS-18…BS-22 included | C-18…C-22; service-catalogue draft | **BA1.1/BA1.2 landed locally in WP-8 (C-U9 session, #3111):** §6 catalogue BS-01…BS-22 with 21 active; §3.3 RACI assigns the service seats. **Extended 2026-12-28:** §6 catalogue BS-01…BS-24 with 24 active (BS-01…BS-22 plus BS-23 Research and BS-24 HR staffing), `BS-11` active since `C-11` opened with M3 on 2026-12-27. **BA1.3 (model-binding/DB half) landed locally in WP-14 (#3164):** migration 0282 and 5 bound views; the Business-layer model is published live (revision seq 4, content_hash `d3e0d6e8…28c8`; live read-back 2026-12-29). | `service-catalogue §2`; `02 §3a`; §6 |
| **P-BA-03** | Adopt actor/role/function/process/object catalogues | **DECIDED** — adopt all five catalogues (BA, BR, BF, BP, BO) as baseline; owner-seat names confirmed | C-06, C-19; §3, §7–§9 | **BA1.1/BA1.2 landed locally in WP-8 (C-U9 session, #3111):** §3.1 BA 11, §3.2 BR-01…BR-40 (new programme roles BR-39/BR-40), §7 BF 14, §8 BP 19, §9 BO 21; §3.3 RACI assigned. **Extended 2026-12-28:** BR-41 M3 sales accountable seat, BR-42 Research lead, BR-43 HR desk owner (BR-01…BR-43). **BA1.3 (model-binding/DB half) landed locally in WP-14 (#3164):** migration 0282 and 5 bound views; the Business-layer model is published live (revision seq 4, content_hash `d3e0d6e8…28c8`; live read-back 2026-12-29). | §3–§9 |
| **P-BA-04** | Adopt the RACI matrix and capability × stage matrix | **DECIDED** — adopt both and assign seats now: derive and create new roles and RACI as part of the business architecture of the conveyor development programme (fill R/C/I and C-18…C-22 accountable seats) | C-06, C-20; §3, §5 | **BA1.1/BA1.2 landed locally in WP-8 (C-U9 session, #3111):** §3.3 RACI assigned (one `A`, ≥1 `R` with `R ≠ A`, `C`/`I` where grounded), new roles BR-39/BR-40, machine-checkable `docs/architecture/programme/models/business_layer_raci.json` (`business-layer-raci/v1`: RACI + `capability_stage_matrix` rows matching §5). **Extended 2026-12-28:** §3.3 RACI assigned for all 24 active capabilities, new roles BR-41…BR-43, RACI 24 rows + `capability_stage_matrix` 24 rows matching §5; §5 matrix verified (24 active rows, C-11 row with ST-13–ST-14 marks). Live `raci_assignment` rows are NOT written — **live-pending**. **BA1.3 landed locally in WP-14 (#3164):** migration 0282 and 5 bound views; live `raci_assignment` rows stay live-pending. | `02 §3b`; `SPEC V2 §4.7` |
| **P-BA-05** | KPI/measure set, capability heat-map criteria, Goal/Objective/Service view | **DECIDED** — adopt all three as follow-ups under C-07/C-19/C-20; no invented targets | C-07, C-19, C-20 | Not changed by WP-8 BA1.1–BA1.2; KPI set authored (#3121, 2026-12-21) in `05-model/KPI-HEATMAP-VIEW.md`. | Table B #8/#9; §10 |
| **P-BA-06** | Board charter, compliance categories + waiver cycle, contract chain | **DECIDED** — adopt all in C-19/C-02/C-U3 | C-19; `ARCHITECTURE-VISION.md` §8 | Not changed by WP-8 BA1.1–BA1.2. | Table B #4/#5; `deck 1 slide 11, 13, 14–16` |
| **P-BA-07** | RCDA solution-architecture decision cycle and runway | **DECIDED** — adopt under C-02/C-19; name the unit and procedure map | C-02, C-19 | Not changed by WP-8 BA1.1–BA1.2. | Table B #1; `deck 1 slide 4, 32–35` |
| **P-BA-08** | Publication route, binding ownership, missing Phase B `artifact_type` rows | **DECIDED** — keep the separate Phase B draft; create the 3 `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) via DB/migration, not a seed file; bind the 4 other views; no live publish/hash until C-U9/C-U6 (satisfied: published live 2026-12-29) | C-U9, C-U6; model 256 KiB cap; `artifact_type` standard | **BA1.1/BA1.2 landed locally in WP-8 (C-U9 session, #3111):** catalogues/matrix/RACI prepared; the RACI rows stay live-pending (not claimed). **BA1.3 landed locally in WP-14 (#3164):** the 3 `artifact_type` rows (`business_footprint`, `functional_decomposition`, `value_stream_stages`) are created by DB/migration 0282 and the 4 remaining view bindings (5 views bound total) are declared in the manifest; the Business-layer model is published live (live read-back 2026-12-29: revision seq 4 `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; Board decision `01a2c1d3-5330-7088-b654-dd660e51e942`; validation `01a2c1d3-44d5-780f-b3c9-a054e94890e1` ok). | `03 §3.1`; `archimate-modeller` skill; `crates/store/src/architecture.rs` |

**WP-8 landing (prepared locally, 2026-12-21).** #3111 BA1.1–BA1.2 (C-U9 session) landed locally
in the shared lane: the Business-layer content is extended in the Phase B
`docs/architecture/conveyor-strategy/models/business_hld.archimate.json` (173 elements / 336
relationships / 5 views, 43 business roles incl. `br-39`…`br-43`) with this page's §3–§9
catalogues and §5 matrix; the programme strategy model
`docs/architecture/programme/models/programme_strategy.archimate.json` (WP-8, #3151 C-U9)
references this Business-layer model via `meta.business_layer.model` and does not absorb the
Business layer — the split was recorded under the 256 KiB `revision.content` cap at the time;
the cap was raised to 512 KiB by owner direction 2026-12-25 and the committed programme model
keeps its published `split_reason` (its bytes are the sha256-pinned published mirror); the new
roles BR-39/BR-40, the 21-row
RACI and the `capability_stage_matrix` (extended 2026-12-28 to roles BR-41…BR-43 and the 24-row
RACI and matrix) are recorded in §3.2–§3.3 and
`docs/architecture/programme/models/business_layer_raci.json`. **BA1.3 — the C-U6/model-binding/DB
half — landed locally in WP-14 (#3164):** migration 0282 creates the 3 `artifact_type` rows
(`business_footprint`, `functional_decomposition`, `value_stream_stages`) and the 4 remaining
view bindings (5 views bound total) are declared in `docs/architecture/conveyor-strategy/`.
**Live read-back 2026-12-29 (live build `5271e6eaa0`, main `8098254717`):** the CONVEYOR-STRATEGY
Business-layer model `01a2ab48-538a-7352-9853-81191838d917` is synced to the committed graph and
**published** — model version 8, head_revision 4, published_revision_id
`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; the Architecture
Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` approved the published revision (decided by
rule via delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b`), and the validation run
`01a2c1d3-44d5-780f-b3c9-a054e94890e1` is `ok` with findings `[]` and the same content_hash. The
earlier 2026-12-26 seq 1 revision `01a2b446-d9ff-7bfc-9eeb-dd134c967eab` is superseded. No live
`raci_assignment` row is written or claimed — the RACI baseline stays live-pending (§3.3).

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

**Remaining carried gaps.** Benefit baselines mostly
unmeasured (G-06); 100 of 151 live contracts lack a compliance review (G-07); BA1.1–BA1.2 landed
locally in WP-8 (#3111, C-U9 session) and BA1.3 landed locally in WP-14 (#3164) — migration
0282 and 5 bound views — and the Business-layer model is published (live read-back 2026-12-29:
revision seq 4 `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
`d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes; Board decision
`01a2c1d3-5330-7088-b654-dd660e51e942`); live `raci_assignment` rows are live-pending (no live
`C-01…C-24` capability rows, 13 BR roles lack a live position and 10 A/R seat pairs share one
holder — `dual_control_same_holder`); department-level
capability→organisation mapping, Product Lifecycle, Event/Product kinds and Business Use Case
remain GAP/not adopted.

## 14. Phase B model, views and verification

**Source of record.** `docs/architecture/conveyor-strategy/` — `manifest.json`,
`models/business_hld.archimate.json`, five artefact bindings (`business_capability_map`,
`business_footprint`, `functional_decomposition`, `actor_role_process`, `value_stream_stages`),
`README.md` (conveyor-tool layout read by `scripts/model-artefacts.py`).

- **Model:** ArchiMate 3.2 `phase_code: b`, `plateau: hld`; **173 elements** — 24 active
  capabilities `c-01…c-24` (Strategy reference slice; `c-11` opened with M3 on 2026-12-27, `c-23`
  Research, `c-24` HR staffing), 3 value streams
  `vs-01…vs-03`, 14 stages `st-01…st-14`, 11 business actors `ba-01…ba-11`, 43 business roles
  `br-01…br-43` (BA1.1 adds `br-39` T8 knowledge job seat and `br-40` C2 data-architecture owner
  seat with assignment edges to BP-14/BP-19 and serving edges from BS-16/BS-22; the 2026-12-28
  extension adds `br-41`…`br-43`; no actor→role
  edge is stated in the sources), 14 business functions `bf-01…bf-14`, 19 business processes
  `bp-01…bp-19`, 24 business services `bs-01…bs-24` (incl. `bs-11`, `bs-23`, `bs-24`), 21 business
  objects `bo-01…bo-21` — and **336 relationships** (`assignment`, `realization`, `serving`,
  `access`, `triggering`, plus the Strategy reference `composition`/`flow`), every one carrying
  `meta.source`. The machine-readable `capability_stage_matrix` and RACI live in
  `docs/architecture/programme/models/business_layer_raci.json`; the model-binding/DB half landed
  locally in BA1.3 (WP-14 #3164): migration 0282 and the five bound views. **Live read-back
  2026-12-29:** the model `01a2ab48-538a-7352-9853-81191838d917` is published as revision seq 4
  (`01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
  `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes, model version 8,
  head_revision 4) with Architecture Board decision `01a2c1d3-5330-7088-b654-dd660e51e942` and
  validation run `01a2c1d3-44d5-780f-b3c9-a054e94890e1` `ok` (findings `[]`); live
  `raci_assignment` rows remain live-pending.
- **Model views (5 `archimate_view` objects):** `view-business-capability-map` (Capability Map),
  `view-business-footprint` (Business Footprint), `view-functional-decomposition` (Functional
  Decomposition), `view-actor-role-process` (Business Footprint), `view-value-stream-process`
  (Value Stream). Five bindings are declared (one per view, `entries_from_view: true`):
  `business_capability_map`, `business_footprint` (two views: the footprint and
  `actor_role_process`), `functional_decomposition` and `value_stream_stages`; the three missing
  Phase B `artifact_type` rows are created by DB/migration 0282 (P-BA-08, owner-decided
  2026-12-19: via DB/migration, not a seed file).
- **Mermaid companion:** `05-model/BUSINESS-VIEWPOINTS.md` — 8 diagrams mirroring the model
  (capability map by 7 domains, service→capability, actor→role, functional decomposition,
  value stream→process, process→object access, role→process, service→consumer).
- **Offline checks:** `python3 scripts/model-artefacts.py --check --project CONVEYOR-STRATEGY`;
  `bash scripts/ci/tests/architecture_sources.sh`;
  `python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_business_model.py`
  (package-local business-family/C-11/meta.source check);
  `python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py`.
- **Not claimed:** no live `models.render`, no `architecture.artifacts_*` row, no
  `model_id`/`view_id`/`graph_hash`/`render_sha256`, no database row, and no live
  `raci_assignment` row is written or claimed (live-pending). The live model publish (revision
  seq 4 `01a2c1d2-ff92-7bcc-a9e6-5470d5983d0b`, content_hash
  `d3e0d6e89c8eb15aeb7c8ee2b429f3df0a78de0473a21022eb8727f4804e28c8`, 365,882 bytes), its
  Architecture Board decision (`01a2c1d3-5330-7088-b654-dd660e51e942`) and validation run
  (`01a2c1d3-44d5-780f-b3c9-a054e94890e1`, `ok`) are recorded from the 2026-12-29 live read-back.
  The Phase B positions are owner-decided 2026-12-19 (`P-BA-01`,
  `P-BA-08`); BA1.1–BA1.2 landed locally in WP-8 (#3111, C-U9 session); BA1.3 landed locally in WP-14
  (#3164): migration 0282 creates the DB `artifact_type` rows and five view bindings are
  declared; profile legality only, not full ArchiMate/TOGAF certification.

**Carried source conflicts (owner direction 2026-12-19).** Campaign/lead service presence,
`W1` acceptance status and `ops.host_*` availability are not resolved as paper edits: the new
architecture will reshape parts of the already-implemented programme and surface issues to be
resolved in the programme; architecture governance becomes part of the governance & compliance
capability developed 2026-12-18, alongside risk management.
