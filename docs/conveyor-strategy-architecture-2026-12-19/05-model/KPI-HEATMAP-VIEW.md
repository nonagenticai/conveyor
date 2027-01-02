# DRAFT — Architecture KPI set, capability heat-map criteria and Goal/Objective/Service view (#3121)

**Package:** `docs/conveyor-strategy-architecture-2026-12-19/` · **Issue:** #3121 ·
**Status:** **DRAFT package content, authored 2026-12-21** from the owner decisions recorded
2026-12-19 (`DECISION-REGISTER.md` §2a `P-BA-05`; §2b Table B #8/#9; decision date and adoption
date 2026-12-19; `03-sources/06-framework-application.md` Table B #8/#9;
`BUSINESS-ARCHITECTURE.md` §10, §12, §13). This is **not a published `architecture_artifact`**: no
`content_hash`, no `model_id`, no `view_id`, no `graph_hash`, no `render_sha256`, no database row,
no new table, no new migration, no new `artifact_type` row and no live `models.*` /
`architecture.artifacts_*` call. The schema and the profile are unchanged, and neither ArchiMate
model changes: `05-model/conveyor-target.archimate.json` stays 143 elements / 270 relationships /
4 views and `docs/architecture/conveyor-strategy/models/business_hld.archimate.json` stays 173
elements / 336 relationships / 5 views (the 24-capability alignment, owner decisions 2026-12-27).

**Scope boundary.** The KPI set, the heat-map criteria and the Goal/Objective/Service view are
authored as package content under `C-07` Measurement and improvement, `C-19` Architecture
governance and compliance and `C-20` Capability-based planning, as the owner decision `P-BA-05`
directs. The owner rule is **no target is invented**: a frequency, method or target is recorded only
where a cited package source states it, and every absent value stays an explicit **GAP** (issue
#3121 open question 2). The `C-01…C-24` capability vocabulary and the `BS-01…BS-24` business-service
catalogue carry the 24 active capabilities (C-11 opened with M3 on 2026-12-27, C-23 Research,
C-24 HR staffing). The page also does not govern the TOGAF standard's own evolution (The
Open Group Architecture Forum and how TOGAF's own artefacts change): conveyor implements the ADM
and governance for the enterprise's own architecture records only — the absence of a
standard-evolution mechanism is expected scope, not a gap.

**Tags.** **`[S]`** = stated in a cited package source; **`[T]`** = standard framework template
slot, where the package source names the technique only; **`GAP`** = not evidenced in the package
sources (never filled by guesswork).

**Sources.** `03-sources/01-deck-togaf-adm-non-agentic.md` and
`03-sources/02-deck-adm-applied-architecture-capability.md` slide 49 (identical text in both
decks); `03-sources/03-articles-digest.md` §4 and §5; `DECISION-REGISTER.md` §2a (`P-BA-05`) and
§2b; `03-sources/06-framework-application.md` Table B #8/#9; `BUSINESS-ARCHITECTURE.md` §5, §6,
§10, §12, §13; `00-decisions/02-capability-catalogue-decision.md` §3a, §3b;
`00-decisions/03-data-architecture-evolution.md` §3.3; `01-prior/02-strategy-motivation-analysis.md`
§3.4, §5; `05-model/OUT-CATALOGUE.md`; `05-model/STRATEGY-ARTEFACTS.md` §4.3; the two model files
named above and `05-model/README.md`.

**Records (2027-01-02).** The KPIs and the heat-map inputs are records of the capability they
measure: `capability.meta.kpis`, `.maturity`, `.goal_relevance` and `.it_cost`. The delivered records
are in `docs/architecture/programme/models/capability_measures.json`. `capabilities.portfolio` reads them, gives each KPI a status (`not_measured`,
`no_target`, `met` or `missed`) and evaluates cost, strategic importance and maturity per capability.
What has no source is left out, and the product lists it under `missing`. The code is
`crates/domain/src/capability/assessment.rs`.

## 0. Authored artefacts — counts

| Part | Scenario | Authored artefact | Counts |
|---|---|---|---|
| Part 1 | `KPI.1` | Architecture KPI/measure set (§1) | 1 objective; 8 critical success factors; 7 example indicators (`KPI-01…KPI-07`); 5 grounded measures; 0 targets filled (all GAP) |
| Part 2 | `KPI.2` | Capability heat-map criteria (§2) | 3 heat-map criteria (cost, strategic importance, maturity); 7 assessment criteria; 9 required-data items; 5-step method referenced |
| Part 3 | `KPI.3` | Goal/Objective/Service view (§3) | 1 objective statement; 12 goals `GO-01…GO-12`; 24 active business services `BS-01…BS-24`; 41 derived goal↔service links; service metric per goal GAP |

**Remaining gaps:** 8 (`KPI-GAP-01…KPI-GAP-08`, §4). No target, frequency, method, cost, weight
or metric is filled without a source.

---

## 1. Architecture KPI/measure set (Part 1 — `KPI.1`)

**Owner decision.** Table B #8 "Architecture KPI set (D1 S49; D2 S49)": **ADOPTED** — follow-up
under `C-07`/`C-19`/`C-20` (`P-BA-05`; `DECISION-REGISTER.md` §2a, §2b;
`03-sources/06-framework-application.md` Table B #8). **No targets invented in this pack.**

**Source.** Deck 1 slide 49 and deck 2 slide 49 "Architecture performance measures" (both decks
carry the same text); `BUSINESS-ARCHITECTURE.md` §10 "Measures and KPIs";
`00-decisions/02` §3b (per-capability consumer procedure / metric column).

### 1.1 Objective `[S]`

> **Objective:** Business and IT configurations that support current and future strategies.

Verbatim from deck 1 slide 49 and deck 2 slide 49. It is the single architecture objective the
KPI set serves. The package sources define no separate objective ID family: the Driver/Goal/Objective
catalog in this package is the goals `GO-01…GO-12` (§3; `01-prior/02` §3.4), so separate objective
ids stay GAP (`KPI-GAP-07`).

### 1.2 Critical success factors (8) `[S]`

Deck 1/2 slide 49 names eight critical success factors; the slide note cites the ResearchGate
review "A Review of Critical Success Factors of Enterprise Architecture Implementation", which
emphasises planning, governance, management, communication and support as key factors.

| # | Critical success factor (slide 49) | Area |
|---:|---|---|
| 1 | Planning: schedule architecture work and runway | Planning |
| 2 | Governance: apply principles and waiver controls | Governance |
| 3 | Management: identify IT opportunities using ROI | Management |
| 4 | Communication and support across ADM and RCDA | Communication and support |
| 5 | Documentation and reuse of patterns and blocks | Documentation and reuse |
| 6 | Stakeholder participation in the process | Stakeholder participation |
| 7 | Process adoption and continuous improvement | Process adoption |
| 8 | Architect skills aligned with business needs | Architect skills |

### 1.3 Example indicators — KPI register (7) `[S]`

Slide 49 states the required fields: **"For each KPI: indicator, measurement frequency,
measurement method and target."** It supplies the seven example indicator names only; no package
source states a measurement frequency, a measurement method or a target for any of them, so every
such cell is an explicit **GAP** and no value is invented (`DECISION-REGISTER.md` §2a `P-BA-05`;
issue #3121 open question 2). The register carries all four fields for every KPI.

| KPI | Indicator `[S]` | Frequency | Method | Target |
|---|---|---|---|---|
| `KPI-01` | Application compliance with standards | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-02` | Application total cost of ownership | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-03` | Application strategic fit | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-04` | Application value contribution | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-05` | Degree of standardization | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-06` | Functional redundancy | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |
| `KPI-07` | Total number of applications | GAP — no measurement frequency stated | GAP — no measurement method stated | GAP — no target stated in any source |

### 1.4 Grounded measures present today `[S]`

`BUSINESS-ARCHITECTURE.md` §10 names the measures grounded in the package today; `00-decisions/02`
§3b also carries a per-capability consumer procedure / metric column. They are recorded here in
the same four-field register without inventing a frequency or a target.

| Measure | Indicator / reading `[S]` | Frequency | Method (source-stated) | Target | Source |
|---|---|---|---|---|---|
| Benefit-profile measurements | benefit profile six mandatory field groups: identification & purpose; performance/baseline/target/method/value; cost; conditions; uncertainty & dependencies; responsibility & attribution | GAP — no measurement frequency stated | benefit-profile measurement fields (performance, baseline, target, method, value) | GAP — no architecture KPI target invented; per-benefit targets live in `benefit_profile` rows | `BUSINESS-ARCHITECTURE.md` §10; `SPEC V2` §8.3 |
| Coverage/evidence rows | coverage and evidence rows (the coverage record is a gitignored build product checked by `scripts/build-coverage.py --check`) | GAP — no measurement frequency stated | coverage and evidence rows recorded per row | GAP — no target stated in any source | `BUSINESS-ARCHITECTURE.md` §10; `DECISION-REGISTER.md` §1a R-16 |
| Compliance-review coverage | 100 of 151 live delivery contracts lack a compliance review (measured 2026-12-16; G-07) | GAP — no measurement frequency stated | count of live delivery contracts lacking a compliance review over live delivery contracts | GAP — no target stated in any source | `BUSINESS-ARCHITECTURE.md` §10; `01-prior/02` §5 G-07; `00-decisions/02` §3b C-19 |
| Refusal counts | gate refusal counts | GAP — no measurement frequency stated | count of gate refusals (`00-decisions/02` §3b C-19) | GAP — no target stated in any source | `BUSINESS-ARCHITECTURE.md` §10; `00-decisions/02` §3b C-19 |
| Metering/billing rows | metering and billing rows (RES-05, TS-09) | GAP — no measurement frequency stated | metering and billing rows | GAP — no target stated in any source | `BUSINESS-ARCHITECTURE.md` §10, §2 |

### 1.5 Capability frame (`C-07` / `C-19` / `C-20`) `[S]`

The owner adopted the KPI set as a follow-up under `C-07`, `C-19` and `C-20`
(`DECISION-REGISTER.md` §2a `P-BA-05`; `BUSINESS-ARCHITECTURE.md` §13). Each capability's
consumer procedure / metric is named in `00-decisions/02` §3b.

| Capability | Role in the KPI set | Consumer procedure / metric (`00-decisions/02` §3b) |
|---|---|---|
| `C-07` Measurement and improvement | Owns the measurement loop that baselines activity, measures deviation and records the adoption decision (CMMI-5 loop) | `metrics.*`, `evals.*`, `kata.*`, `coach.*`; B11 measurement-before-adoption |
| `C-19` Architecture governance and compliance | Owns governance readings: compliance-review coverage and refusal counts | `architecture.reviews_record`, `architecture.waivers_*`, `board_decide`, `phases_advance`; compliance-review coverage (100 of 151 live contracts lack one — G-07) + refusal counts |
| `C-20` Capability-based planning | Owns the planning-unit readings (capability catalogue, value streams, courses of action) and the capability→project/benefit read | `capabilities.list`, `capabilities.get`, `capability_domains.list`, `value_streams.*`, `portfolio.in_flight`; `capabilities.portfolio` (NEW) |

No target is invented for any KPI; every frequency, method and target cell without a source is an
explicit **GAP** (`KPI-GAP-01`, `KPI-GAP-02`).

---

### 1.6 Recorded KPIs (2027-01-02)

`docs/architecture/programme/models/capability_measures.json` holds `KPI-01…KPI-07` of §1.3 without a method, unit or value, and the grounded measures of
§1.4 as `KPI-08…KPI-12` with a method, a unit and a measured baseline. No KPI has a frequency or a
target yet; both are questions for the owner. The compliance-review coverage went from 51 of 151 live
contracts (2026-12-16) to 79 of 182 (2027-01-02); all 79 live delivery contracts have a review.

## 2. Capability heat-map criteria (Part 2 — `KPI.2`)

**Owner decision.** Table B #9 "Capability heat-map assessment (articles §4, §5)": **ADOPTED** —
follow-up under `C-07`/`C-19`/`C-20` (`P-BA-05`; `DECISION-REGISTER.md` §2a, §2b;
`03-sources/06-framework-application.md` Table B #9). Note: fund cost/importance data; author
criteria in the follow-up unit.

**Source.** `03-sources/03-articles-digest.md` §4 "Relating Capabilities to Strategy and Business
Model" and §5 "Business Capabilities Guide: What They Are and How to Map Them";
`BUSINESS-ARCHITECTURE.md` §4, §5; `00-decisions/02` §3a, §3b;
`00-decisions/03-data-architecture-evolution.md` §3.3; `05-model/STRATEGY-ARTEFACTS.md` §4.3
(five-step method).

### 2.1 Heat-map channels (articles §4) `[S]`

| Channel | Source-stated rule (articles §4) | Required data | Conveyor status today |
|---|---|---|---|
| Fill colour | Total IT cost per capability (dark blue high, light blue low): a roll-up of operational cost of existing systems (run) plus investment in new IT (change), allocated across capabilities according to how much the customer uses those systems | operational cost of existing systems (run); investment in new IT (change); system → capability allocation; customer-usage allocation factor | GAP — no IT run/change cost per capability in any source; existing cost measures are benefit-profile cost groups, metering/billing rows and `B10 BL-04 cost per deliverable` (`00-decisions/02` §3b C-12); the Application and Technology layers are an open gap (`05-model/README.md` gap 4) (`KPI-GAP-03`) |
| Line width | Strategic importance = a weighted average of a capability's relevance against the company's five strategic, long-term goals | the company's strategic long-term goals; a relevance weight per capability and goal; weighted-average method | PARTIAL — goals `GO-01…GO-12` exist and capability→goal traces are stored as `capability.meta.goals` (`00-decisions/02` §3b); the article's five-goal selection and any relevance weights are not in any source — GAP (`KPI-GAP-04`) |
| Use | Used by the company's program portfolio board in IT investment planning | portfolio-board review consumer | GAP — no conveyor heat map or portfolio-board review is authored; this page is package content only (`KPI-GAP-06`) |

### 2.2 Assessment criteria (articles §4, §5) `[S]`

Articles §5: capabilities are assessed using criteria such as **efficiency, priority, complexity,
maturity, strategic importance, and adaptability**. The articles §5 heat-map approach: colour
scores capabilities against a criterion such as maturity or strategic importance; comparing views
finds capabilities critical to a goal with the largest gaps. Suggested approach: (i) ask how
important each capability is to a specific business goal; (ii) compare current maturity with the
required level across people, processes, technology, and information; (iii) assess how readily the
capability adapts to changes in demand, regulation, or customer needs. Airport baggage-delay
example: a maturity gap identifies a concrete issue before investing.

| Criterion | Source-stated definition / approach | Required data | Conveyor status today |
|---|---|---|---|
| Cost | articles §4 fill colour: total IT cost per capability = operational cost of existing systems (run) + investment in new IT (change), allocated by how much the customer uses those systems | run cost per existing system; change investment per new IT; system → capability allocation; customer-usage allocation factor | GAP — no IT cost per capability in any source (`KPI-GAP-03`) |
| Strategic importance | articles §4 line width: weighted average of a capability's relevance against the company's five strategic, long-term goals; articles §5: ask how important each capability is to a specific business goal | goal set; relevance weight per capability and goal; weighted-average method | PARTIAL — goals `GO-01…GO-12` and capability→goal traces exist (`capability.meta.goals`, `00-decisions/02` §3b); no five-goal selection or relevance weights — GAP (`KPI-GAP-04`) |
| Maturity | articles §5: compare current maturity with the required level across people, processes, technology, and information | as-is maturity; required (to-be) level; four-dimension evidence (people, processes, technology, information) | PARTIAL — the to-be level of every capability is recorded (`capability-model.md` §2: 3, 4 or 5); no capability has a measured as-is level, because the as-is column in `00-decisions/02` §3a says what is built and not which level is reached; the four-dimension breakdown is GAP (`KPI-GAP-05`) |
| Efficiency | named in articles §5 (criteria list; step 5: assess capabilities by priority, complexity, and efficiency); no definition stated | assessment data | GAP — no definition or data in any source (`KPI-GAP-05`) |
| Priority | named in articles §5 (criteria list; step 5); no definition stated | assessment data | GAP — no definition or data in any source (`KPI-GAP-05`) |
| Complexity | named in articles §5 (criteria list; step 5); no definition stated | assessment data | GAP — no definition or data in any source (`KPI-GAP-05`) |
| Adaptability | articles §5: assess how readily the capability adapts to changes in demand, regulation, or customer needs | changes in demand, regulation, or customer needs | GAP — approach named only; no data in any source (`KPI-GAP-05`) |

### 2.3 Required data named

| # | Required data item | Required for | Source stating it | Status in conveyor today |
|---:|---|---|---|---|
| 1 | Operational cost of existing systems (run) per system | cost / fill colour | articles §4 | GAP — no IT run cost per capability in any source (`KPI-GAP-03`) |
| 2 | Investment in new IT (change) per system | cost / fill colour | articles §4 | GAP — no change investment per capability in any source (`KPI-GAP-03`) |
| 3 | System → capability allocation and customer-usage allocation factor | cost / fill colour | articles §4 | GAP — Application layer is an open gap; no system-usage allocation exists (`KPI-GAP-03`) |
| 4 | The company's strategic long-term goals (the article's five-goal example) | strategic importance / line width | articles §4 | PARTIAL — goals `GO-01…GO-12` exist (`01-prior/02` §3.4); a five-goal subset for conveyor is not stated in any source — GAP (`KPI-GAP-04`) |
| 5 | Capability → goal relevance weights | strategic importance / line width | articles §4 | GAP — capability→goal trace exists as a list (`capability.meta.goals`, `00-decisions/02` §3b); no relevance weight is stated (`KPI-GAP-04`) |
| 6 | As-is maturity and required (to-be) level per capability | maturity | articles §5; `00-decisions/02` §3a; `00-decisions/03` §3.3 | PARTIAL — the to-be level is recorded for all 24 capabilities; the as-is level is GAP: `docs/plans/architecture/current-state.md` §7 says that it is to measure |
| 7 | Maturity evidence across people, processes, technology, and information | maturity | articles §5 | GAP — not in any source (`KPI-GAP-05`) |
| 8 | Efficiency, priority and complexity assessments | efficiency / priority / complexity | articles §5 (criterion list; step 5) | GAP — criteria named only; no measure or data (`KPI-GAP-05`) |
| 9 | Adaptability inputs — changes in demand, regulation, or customer needs | adaptability | articles §5 | GAP — approach named only; no data (`KPI-GAP-05`) |

### 2.4 Five-step method `[S]`

Articles §5 gives the five-step capability identification method (define the scope; identify
capabilities; organize into levels; validate with business owners; link supporting applications),
authored in `05-model/STRATEGY-ARTEFACTS.md` §4.3 and not duplicated here. Heat-map assessment
applies at steps 3–5: connect applications to capabilities and analyse, with indicators such as
application lifecycle and business criticality supporting portfolio decisions; validate with
business owners; link supporting applications — assess capabilities by priority, complexity and
efficiency, identify projects that create or transform capabilities, and place them on a strategic
roadmap. Articles §5 FAQ describes the heat map as "a visual tool showing relationships between
capabilities and factors such as goals, processes, and organizational structures, highlighting
high- and low-performance areas for resource focus". No heat-map render, colour scale or published
artefact is authored here — GAP (`KPI-GAP-06`). `capabilities.portfolio` gives the value of each
criterion and its share of the highest value, which is the colour depth.

---

## 3. Goal/Objective/Service view (Part 3 — `KPI.3`)

**Owner decision.** `P-BA-05` — adopt the Goal/Objective/Service view as a follow-up under
`C-07`/`C-19`/`C-20` (`DECISION-REGISTER.md` §2a; `BUSINESS-ARCHITECTURE.md` §13).
`BUSINESS-ARCHITECTURE.md` §12 records the TOGAF Phase B Diagram Goal/Objective/Service as
**DECIDED 2026-12-19** — adopt as follow-up; **service metric per goal not yet authored**.

**Source.** `05-model/conveyor-target.archimate.json` goal elements `GO-01…GO-12`
(`01-prior/02` §3.4); `docs/architecture/conveyor-strategy/models/business_hld.archimate.json`
business-service elements `BS-01…BS-24` (24 active) and their 24
`business_service -[realization]-> capability` edges (`BUSINESS-ARCHITECTURE.md` §6; `TRACEABILITY.md`
(h.1)); `00-decisions/02-capability-catalogue-decision.md` §3b capability→goal trace
(`capability.meta.goals`); deck 1/2 slide 49 objective; `05-model/VIEWPOINTS.md` (h).

### 3.1 Objective `[S]`

The objective is the slide 49 statement "Business and IT configurations that support current and
future strategies" (§1.1). No separate Objective ID family is defined in the package sources; the
Driver/Goal/Objective catalog in this package is the goals `GO-01…GO-12` plus drivers, and
separate objective ids stay GAP (`KPI-GAP-07`).

### 3.2 Trace rule — derived only, never an invented edge `[S]`

- **Service → capability:** each active business service `BS-nn` realizes its capability `C-nn`
  (`BUSINESS-ARCHITECTURE.md` §6; the business model carries 24 `realization` edges;
  `TRACEABILITY.md` (h.1)). `C-11` Sales opened with M3 on 2026-12-27 (DEC-M3-DEFERRAL), `C-23`
  Research (OD-34) and `C-24` HR staffing (OD-36) were added 2026-12-27; no capability or service
  is deferred.
- **Capability → goal:** each active capability traces to the goals in `00-decisions/02` §3b
  (`Motivation (GO / OUT)` column, the GO list before the semicolon; stored as
  `capability.meta.goals` on each capability element in both models).
- **View link:** a goal is linked to a service in this view **when the service realizes a
  capability whose `meta.goals` names the goal**. The view states no direct
  `business_service → goal` edge in any source, and none is invented. The view is a derivation over the two stated links.
  It adds no ArchiMate element, relationship or view to either model (`KPI-GAP-08`).

The derivation links all 12 goals and all 24 active services — 41 goal↔service links.

### 3.3 Goal → services matrix `[S]`

| Goal | Goal name (`01-prior/02` §3.4) | Serving business services (via capability) | Capabilities | Service metric per goal |
|---|---|---|---|---|
| `GO-01` | GO-01 Auditable decisions (B1) | `BS-02`, `BS-04`, `BS-05`, `BS-06`, `BS-16`, `BS-18`, `BS-19`, `BS-21`, `BS-22` | `C-02`, `C-04`, `C-05`, `C-06`, `C-16`, `C-18`, `C-19`, `C-21`, `C-22` | GAP — service metric per goal not yet authored |
| `GO-02` | GO-02 One model, one store; jobs not code paths (B5, B6) | `BS-22` | `C-22` | GAP — service metric per goal not yet authored |
| `GO-03` | GO-03 Governed delivery-item completion | `BS-04`, `BS-09`, `BS-23` | `C-04`, `C-09`, `C-23` | GAP — service metric per goal not yet authored |
| `GO-04` | GO-04 Benefits realised against frozen baselines | `BS-03`, `BS-20`, `BS-21` | `C-03`, `C-20`, `C-21` | GAP — service metric per goal not yet authored |
| `GO-05` | GO-05 Self-development under own gates (B3) | `BS-07`, `BS-09` | `C-07`, `C-09` | GAP — service metric per goal not yet authored |
| `GO-06` | GO-06 CMMI-5 loop standing (B11) | `BS-07`, `BS-16` | `C-07`, `C-16` | GAP — service metric per goal not yet authored |
| `GO-07` | GO-07 Tool estate governed through one broker (B2) | `BS-08` | `C-08` | GAP — service metric per goal not yet authored |
| `GO-08` | GO-08 Pull-based marketing and sales on governed runs (B8) | `BS-10`, `BS-11`, `BS-12`, `BS-13`, `BS-14`, `BS-15` | `C-10`, `C-11`, `C-12`, `C-13`, `C-14`, `C-15` | GAP — service metric per goal not yet authored |
| `GO-09` | GO-09 Strategy-to-completed-work-package outcome chain | `BS-01`, `BS-02`, `BS-03`, `BS-05`, `BS-06`, `BS-18`, `BS-20`, `BS-23`, `BS-24` | `C-01`, `C-02`, `C-03`, `C-05`, `C-06`, `C-18`, `C-20`, `C-23`, `C-24` | GAP — service metric per goal not yet authored |
| `GO-10` | GO-10 Public, reviewable design record (B4) | `BS-15` | `C-15` | GAP — service metric per goal not yet authored |
| `GO-11` | GO-11 Tenant-owned model and three surfaces; agent platform MCP-only (B12) | `BS-17` | `C-17` | GAP — service metric per goal not yet authored |
| `GO-12` | GO-12 Predictable delivery (B6) | `BS-01`, `BS-17`, `BS-22` | `C-01`, `C-17`, `C-22` | GAP — service metric per goal not yet authored |

### 3.4 Service → goal matrix `[S]`

| Service | Business service (`BUSINESS-ARCHITECTURE.md` §6) | Capability | Goals served | Source |
|---|---|---|---|---|
| `BS-01` | Portfolio and programme management | `C-01` | `GO-09`, `GO-12` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-02` | Enterprise architecture design (ADM) | `C-02` | `GO-01`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-03` | Project delivery | `C-03` | `GO-04`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-04` | Work-package completion | `C-04` | `GO-01`, `GO-03` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-05` | Decision forums | `C-05` | `GO-01`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-06` | Accountability assignment (RACI) | `C-06` | `GO-01`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-07` | Measurement and improvement | `C-07` | `GO-05`, `GO-06` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-08` | Tool governance | `C-08` | `GO-07` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-09` | Software delivery and operations | `C-09` | `GO-03`, `GO-05` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-10` | Marketing | `C-10` | `GO-08` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-11` | Sales | `C-11` | `GO-08` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-12` | Content production | `C-12` | `GO-08` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-13` | Content analysis | `C-13` | `GO-08` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-14` | Website review and redesign | `C-14` | `GO-08` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-15` | Web presence | `C-15` | `GO-08`, `GO-10` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-16` | Knowledge and memory | `C-16` | `GO-01`, `GO-06` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-17` | Agent integration | `C-17` | `GO-11`, `GO-12` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-18` | Strategy and motivation modelling | `C-18` | `GO-01`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-19` | Architecture governance and compliance | `C-19` | `GO-01` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-20` | Capability-based planning | `C-20` | `GO-04`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-21` | Benefits realisation management | `C-21` | `GO-01`, `GO-04` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-22` | Data architecture and ownership | `C-22` | `GO-01`, `GO-02`, `GO-12` | `BUSINESS-ARCHITECTURE.md` §6; `00-decisions/02` §3b |
| `BS-23` | Research | `C-23` | `GO-03`, `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `docs/plans/architecture/a2-trace-matrix.json` C-23 objectives |
| `BS-24` | HR staffing | `C-24` | `GO-09` | `BUSINESS-ARCHITECTURE.md` §6; `docs/plans/architecture/a2-trace-matrix.json` C-24 objectives |

### 3.5 Boundaries, deferred elements and gaps

- **No deferred capability or service:** `C-11` Sales opened with M3 on 2026-12-27
  (`DECISION-REGISTER.md` DEC-M3-DEFERRAL; `docs/plans/architecture/owner-decisions-2026-12-27.md`);
  `C-23` Research (OD-34) and `C-24` HR staffing (OD-36) were added 2026-12-27;
  `BUSINESS-ARCHITECTURE.md` §6 carries `BS-11` Sales, `BS-23` Research and `BS-24` HR staffing
  active.
- **Coverage:** all 12 goals `GO-01…GO-12` have at least one serving business service and all 24
  active business services serve at least one goal — 41 goal↔service links (§3.3–§3.4).
- **Service metric per goal:** GAP — `BUSINESS-ARCHITECTURE.md` §12 records "service metric per
  goal not yet authored"; no metric is invented (`KPI-GAP-07`).
- **Model boundary:** the Phase B business model carries no `goal` elements and the
  Motivation/Strategy model carries no Business-layer elements (`05-model/README.md` gap 4), so
  the view is package content — no new model element, edge, view, hash or database row
  (`KPI-GAP-08`).

---

## 4. Gap register and verification

| Gap | Artefact | What is missing | Why it stays a gap |
|---|---|---|---|
| KPI-GAP-01 | `KPI.1` | frequency, method and target for the 7 slide-49 example indicators `KPI-01…KPI-07` | slide 49 names the four required fields but supplies the indicator names only; no source states the rest; owner decision: no target invented |
| KPI-GAP-02 | `KPI.1` | frequency and target for the 5 grounded measures present today (each has a measured baseline since 2027-01-02) | `BUSINESS-ARCHITECTURE.md` §10 names the measures only; no source states a measurement frequency or target |
| KPI-GAP-03 | `KPI.2` | cost data: operational cost of existing systems (run), investment in new IT (change), and customer-usage allocation per capability | articles §4 states the roll-up method; conveyor has no IT cost per capability and the Application/Technology layers are an open gap |
| KPI-GAP-04 | `KPI.2` | strategic-importance data: the company's five strategic long-term goals and capability→goal relevance weights | articles §4 describes a weighted average; conveyor has goals `GO-01…GO-12` and capability→goal traces but no five-goal selection or weights |
| KPI-GAP-05 | `KPI.2` | the as-is maturity level of each capability; maturity evidence across people, processes, technology, and information; efficiency, priority, complexity and adaptability assessments | articles §5 names the criteria and approach only; no data exists in any source |
| KPI-GAP-06 | `KPI.2` | a rendered/published heat map and portfolio-board review | the product evaluates the criteria (`capabilities.portfolio`); no screen or picture shows them, and no portfolio board has reviewed them |
| KPI-GAP-07 | `KPI.3` | separate Objective ID family; service metric per goal | no objective inventory outside `GO-01…GO-12`; `BUSINESS-ARCHITECTURE.md` §12 records "service metric per goal not yet authored" |
| KPI-GAP-08 | `KPI.3` | a live model-backed Goal/Objective/Service view (new ArchiMate elements/edges/view) | the Phase B model has no goal elements and the Motivation/Strategy model has no Business-layer elements; the view is a package derivation only — no model or schema change |

**Verification (offline, no network, no database, no cargo compile):**

```sh
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_kpi_heatmap_view.py
python3 docs/conveyor-strategy-architecture-2026-12-19/check_package.py
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_model.py
python3 docs/conveyor-strategy-architecture-2026-12-19/05-model/check_business_model.py
```

`05-model/check_kpi_heatmap_view.py` checks this page's structure, counts, source citations, the
no-invented-target rule, the required-data names, the derived Goal↔Service matrix recomputed from
the two models, and that no legacy principle id appears. The records and their evaluation are tested
in `crates/domain/src/capability/assessment.rs` and `crates/actions/tests/arch_business_content.rs`.
