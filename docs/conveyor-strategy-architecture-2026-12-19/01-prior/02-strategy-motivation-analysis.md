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

- **Two adjacent layers.** ArchiMate 3.2 Motivation (why: Stakeholder, Driver, Assessment, Goal, Outcome, Principle, Requirement, Constraint, Meaning, Value) and Strategy (Resource, Capability, Course of Action, Value Stream). The conveyor profile `conveyor-archimate-3.2-v1` now takes **all 61 of 61** registry concepts across eight layers (including Physical; ruleset version `2`, owner decision 2026-12-22); `constraint`, `meaning` and `value` are Motivation kinds now. When this analysis was written on 2026-12-19 the profile took 30 of its 61 concepts (Strategy 4/4; Motivation 7/10; `constraint`, `meaning`, `value` deferred; `crates/domain/src/profile/archimate.rs:1–14, 79–124` at `d1e3b86951`). `outcome` is a **Motivation** kind (then `archimate.rs:113–116`), not Strategy.
- **11 relationships, one rule: the registry matrix.** `composition, aggregation, assignment, realization, serving, access, influence, triggering, flow, specialization, association`. Every relationship carries `RelationshipRule::Matrix`: legality is the transcribed ArchiMate 3.2 registry matrix (`archimate-3.2/archi-5.10.0`, 671 `(source, relationship)` rows, 11,443 allowed triples) consulted by `relationship_allowed`. On 2026-12-19 the permissive 32-kind profile split the structural four into a layer-scoped rule and the other seven into an any-layer rule (`archimate.rs:150–199` at `d1e3b86951`); owner decision 2026-12-22 lifted that deferral. There is still **no `restricts`** kind; `junction` is now a profile kind; cross-layer `association` is legal only where the matrix allows the cell.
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
| Constraint | requirements typed constraint (at 2026-12-19 no `constraint` kind; `constraint` is a profile kind since 2026-12-22) | consent/suppression checks (code), no constraint element |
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
