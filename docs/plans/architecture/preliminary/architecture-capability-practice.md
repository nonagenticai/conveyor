---
document: architecture/preliminary/architecture-capability-practice
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: T9, P0
rationale: the Preliminary-phase architecture-capability practice — the operating model and ways of working, the maturity-stage development plan and scope, the stakeholder power/interest grid, the skills radar, the communication plan, the seven architecture areas, the business/IT domains map, the enterprise constraints register, the templates-by-maturity guidance and the reuse policy (A1–A10), authored from the owner-supplied TOGAF decks and BizzDesign articles recorded in docs/evidence/architecture-buildout/source-decks-2026-12-26/.
---

# Architecture capability practice — operating model, stage plan and supporting artefacts

**Status: draft for Board review (2026-12-26).** This page authors the ten capability-practice
artefacts that were absent from the package when the owner-supplied sources were re-checked on
2026-12-26 (A1–A10 in
`docs/evidence/architecture-buildout/source-decks-2026-12-26/gap-register.json`). Every
statement is grounded in a named deck slide, a named source article record, or an existing
repository file. Where the source deck leaves a cell blank or the repository holds no owner
input (dates, targets, cost/importance weights, interview notes), the item is recorded as a
**GAP** and is not invented. This page claims no live row, approval, adoption or owner
signature.

Source records: `docs/evidence/architecture-buildout/source-decks-2026-12-26/source-manifest.json`
(deck and article hashes) and `slide-index.json`; the committed transcripts and article digest
remain `docs/conveyor-strategy-architecture-2026-12-19/03-sources/01-deck-togaf-adm-non-agentic.md`,
`02-deck-adm-applied-architecture-capability.md` and `03-articles-digest.md`; the owner
dispositions remain `docs/conveyor-strategy-architecture-2026-12-19/03-sources/06-framework-application.md`.
Reuse map: `docs/plans/architecture-buildout/TOGAF-ARCHIMATE-GAP-INVENTORY.md`.

## A1 — Architecture practice operating model and ways of working

**Grounding:** D1/D2 slides 6, 33–35 and 59 (architecture in the organisation; enterprise,
domain and solution architecture; architecture methods). **Reused:** the six bound roles and
capability split in `docs/plans/architecture/architecture-roles-and-capabilities.md` (five
architecture capability agents active, session-32 evidence
`docs/evidence/architecture-buildout/session-32-live-acts-2026-12-26/s32-arch-role-agents.json`);
the RCDA decision cycle and runway practice in
`docs/plans/architecture/preliminary/rcda-practice.md`; the governance baseline in
`docs/plans/architecture/preliminary/governance-baseline.md`; and the 14 published
`PR-ARCH-01…14` procedures recorded in
`docs/evidence/architecture-buildout/session-32-live-acts-2026-12-26/s32-procedures.json`.

| Practice layer | Owns / decides | Consumes / hands to | Method (source) | Forum / review point |
|---|---|---|---|---|
| Enterprise architecture (`enterprise_architect`, `strategic_architect`) | Enterprise target architecture, principles, capability model, roadmap and plateaus | Domain and solution architectures; Board; programme | TOGAF ADM Preliminary–H; capability-based planning (D1 S28, S37; R-06) | Architecture Board (`governance-baseline.md`); phase gates |
| Domain architecture (`domain_architect`) | Bounded domain baseline/target, domain artefacts and views | Enterprise architecture; solution architects; delivery | Domain baseline/target and viewpoints (D1 S33–S36) | Board / domain review; conformance audit |
| Solution architecture (`solution_architect`, `programme_architect`) | Solution concept, delivery contract, runways and just-in-time decisions | Delivery teams; architecture runway; programme | RCDA decision cycle and architecture runway (`rcda-practice.md`) | Design Board-forum path and contract gates (`governance-baseline.md` §5) |
| Delivery (projects, agents) | Implements against the contract and standards | Architecture artefacts and evidence back to the domain/enterprise | Delivery contract; Phase-G compliance review | Contract review and compliance review |

**Ways of working.** Architecture is produced in the ADM phases with the repository's typed
artefacts, standards and models; architecture-in-delivery uses the RCDA microcycle and keeps
the architecture runway on the product backlog; non-compliance is named in a compliance review
and either remedied or dispositioned through the owner/Board path (never a silent waiver).
**Live-pending:** the Design Board row (`ADM-H-GAP-02`) and the live waiver/PDCA proof remain
owner/Board acts; the row above is the operating model, not a claim those rows exist.

## A2 — Architecture capability development plan by maturity stage, and project scope by maturity stage

**Grounding:** D1/D2 slides 19–23 and 37 (maturity assessment baseline, Stage 1 and Stage 2
milestones; project scope by maturity stage). **Reused:** the nine-dimension model, the 0–5
scale, the recorded 2026-11-19 baseline and the Stage 1/Stage 2 milestone definitions in
`docs/plans/architecture/preliminary/architecture-maturity-model.md`; the prepared, Board-pending
dated target plan in `docs/evidence/architecture-preliminary/maturity-target-plan-prepared.md`;
and the tranche-17 capability project plan in `docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md`
§8.3 (five ARCH projects, 11 milestones `MS-01…MS-11`, 28 work packages `WP-01…WP-28`).

| Stage | Capability development focus (deck-grounded) | Scope of architecture work (D1/D2 S37) | Repository instrument |
|---|---|---|---|
| Baseline (recorded 2026-11-19, scores 1–3) | Establish the model, baseline and roles; initial practices documented | Enterprise architecture supports strategic decisions; solution architecture supports operational decisions | `architecture_maturity` baseline; `architecture-skills-framework.md` baseline |
| Stage 1 (target) | Architecture process implemented and communicated; the eight other dimensions move one stage | Enterprise architecture owns target architectures and roadmaps; domain and solution architecture support delivery | `maturity-target-plan-prepared.md` (prepared, no live row claimed); `ADM-PHASES.md` §8.3 |
| Stage 2 (next stage in the deck) | Capability defined and managed against Stage 1; measured against targets | Architecture capability is managed as a service to the programme and delivery | `architecture.maturity_plan` (Board-gated; live-pending) |

**GAP:** dated Stage 1/Stage 2 milestones, owners and target scores are the Board's dated target
plan (`maturity-target-plan-prepared.md`, status pending); no date or score is invented here.

## A3 — Stakeholder power/interest grid and analysis record

**Grounding:** D1/D2 slides 30–31 (stakeholder identification, interest/power mapping,
interviews and concerns) and article 3's Power Grid. **Reused:** the eight stakeholders
`SH-01…SH-08` and their concern→view framing in
`docs/conveyor-strategy-architecture-2026-12-19/ARCHITECTURE-VISION.md` §2; the
`stakeholder_map` matrix and 11 `stakeholder -[influence]-> goal` edges in
`docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §4.2/§4.3 (ADM-A-GAP-02
closed 2026-12-22).

| Quadrant (power ↑ / interest →) | Stakeholders from the recorded inventory | Engagement response |
|---|---|---|
| High power, high interest (manage closely) | SH-01 programme owner/SRO; SH-03 Architecture Board; SH-04 programme governance seats | Sponsor the vision, principles, phase gates and Board decisions; regular review |
| High power, lower interest (keep satisfied) | SH-08 executive and business audiences named as owners of marketing/sales channels | Concise architecture vision and value-stream/capability views; consultation at roadmap points |
| Lower power, high interest (keep informed) | SH-05 delivery teams/agent sessions; SH-07 operations/on-call | Working artefacts, procedures, contracts and review feedback |
| Lower power, lower interest (monitor) | SH-06 tenant operators/client tenants; channel operations | Published record and change notices |

**GAP:** individual interview notes and any revised power/interest placement require the
owner's actual stakeholder interviews; the grid above is the recorded-inventory mapping, not an
interview result.

## A4 — Skills radar and bound-role assessment adoption pack

**Grounding:** D1/D2 slides 24–26 (seven skills categories, detailed assessment, gaps, radar,
development plan). **Reused:** the seven-category framework and role development paths in
`docs/plans/architecture/preliminary/architecture-skills-framework.md`; the 21 bound roles ×
seven categories assessment in
`docs/evidence/architecture-buildout/skills-assessment-2026-12-22/assessment.json`
(114 proposed cells grounded, 33 GAP); and the live capability agents named in session-32
evidence. **Radar view:** the seven axes are General, Business and methods, Architecture,
Programme/project management, General IT, Technical IT, Legal environment; plot the recorded
baseline and proposed target per bound role from the assessment JSON rather than hand-typed
scores.

**GAP:** assessment adoption and any live `architecture_skill_assessment` rows remain
live-pending; 33 cells lack a grounded source and are named as GAP in the assessment JSON.

## A5 — Architecture communication plan

**Grounding:** D1/D2 slide 20 (maturity dimension: architecture process communicated) and
slide 49 (critical success factors include communication); article 4/5 audience viewpoints.
**Reused:** existing artefacts and views, `docs/plans/architecture/preliminary/governance-baseline.md`
and `docs/plans/architecture/preliminary/design-board-charter.md`, and the published documents in
`docs/evidence/architecture-buildout/session-32-live-acts-2026-12-26/README.md`.

| Audience | Artefact / view | Cadence (grounded) | Channel | Feedback / evidence |
|---|---|---|---|---|
| Owner / SRO / Board | Vision, principles, capability model, contract and compliance reviews, roadmap | At phase gates and Board sittings (`governance-baseline.md`) | Board decisions and published documents | Board decision rows and review read-backs |
| Programme and tranche governance | ADM deliverables, trace matrix, tranche reviews, benefit profile status | At tranche boundaries (`programme-architect` / `programme-manager`) | Programme record and published pages | Review outputs and closure records |
| Delivery teams / agent sessions | Contracts, standards, procedures, ADM phase content | At unit claim and hand-off | Repository docs and conveyor workbench | PR gates, checks and DoD evidence |
| Tenant operators / clients | Published catalogue, data architecture, service catalogue | On change (published pack) | Served design pack / conveyor | Read-backs and freshness checks |

**GAP:** no dated communication calendar or named communications owner is supplied by the
decks; the cadence column therefore cites the existing governance cadence only.

## A6 — Enterprise architecture areas target and roadmap register (seven deck areas)

**Grounding:** D1/D2 slide 36 (each area requires a target architecture and a roadmap) and
slide 37 (scope by maturity stage). **Reused:** `docs/plans/architecture/current-state.md`,
`future-state.md`, `programme-architecture.md` (business, data, application, technology
layers) and `capability-model.md`.

| Deck area | Target and roadmap reference | Status |
|---|---|---|
| Business | `programme-architecture.md`; `docs/architecture/conveyor-strategy/` (published business model) | present; domain-level target/roadmap tracked by the programme projects |
| Data | `docs/plans/architecture/data-architecture-review.md`; `docs/plans/merqi/V2-ROADMAP.md` data maturity | present |
| Application | `programme-architecture.md` application layer; `service-catalogue.md` | present |
| Infrastructure / technology | `docs/architecture/conveyor-technology/`; `TOGAF-ARCHIMATE-GAP-INVENTORY.md` | present |
| Integration | service and contract catalogue; architecture runway (RCDA) | **GAP** — no single integration target/roadmap artefact yet |
| Security | architecture governance and compliance capability; security references in the data architecture | **GAP** — no single security-architecture target/roadmap register yet |
| Interaction / channels | customer-facing channels in `capability-model.md` and the strategy model | **GAP** — channel target/roadmap not consolidated as one area artefact |

The three GAP rows are recorded as absent-buildable follow-ups; they are not filled with
unsourced targets.

## A7 — Business and IT domains map

**Grounding:** D1/D2 slide 34 (business domains and shared IT domains). **Reused:**
`docs/plans/architecture/current-state.md` §2 (industries, departments, jobs), the capability
catalogue C-01…C-22 and the business model `docs/architecture/conveyor-strategy/`.

| Layer | Recorded domains / elements | Source |
|---|---|---|
| Business domains | conveyor's own operations, product and programme domains as named in `capability-model.md` | `capability-model.md`; `current-state.md` §2 |
| Shared IT domains | the 13 bounded data contexts and the shared application/technology layers | `data-architecture-review.md`; `programme-architecture.md` |
| Delivery projects | 75–84 live project rows mapped to capabilities in the programme record | `docs/design/data/programme.json`; `a2-trace-matrix.json` |

**GAP:** the deck's illustrative org chart (sales, operations, corporate services, IT domains)
is an example, not conveyor's org; the map above uses conveyor's recorded capabilities and
contexts rather than copying the illustrative chart.

## A8 — Enterprise constraints register (five deck constraints)

**Grounding:** D1/D2 slide 38 (industry choice/market size/audit; collaboration and partnership
structure; target market; distribution/reseller; product/service categories). **Reused
distinction:** `requirements_catalog` CON-01…CON-08 are architecture/delivery constraints in
`docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md` §4.3; the deck's five
enterprise constraints are a separate register.

| # | Deck enterprise constraint | Recorded state |
|---|---|---|
| EC-1 | Industry choice, market size and audit requirements | **GAP** — owner input required; no recorded conveyor value |
| EC-2 | Collaboration and partnership structure | **GAP** — owner input required |
| EC-3 | Target market | **GAP** — owner input required |
| EC-4 | Distribution / reseller channel | **GAP** — owner input required |
| EC-5 | Product / service categories | **GAP** — owner input required |

No value is invented; the register is a structured place to record the owner's answers.

## A9 — Architecture artefact templates per maturity stage with usage guidance

**Grounding:** D1/D2 slide 45 (artefacts, templates, chart of catalogues/matrices/diagrams and
reuse). **Reused:** the 64 seeded `artifact_type` rows and mandatory metadata standard in
`docs/plans/architecture/preliminary/artifact-taxonomy-and-metadata.md`; the 39 seeded diagram
keys; and the 93 output-standard templates in `seed/output-standard.json`.

| Maturity stage | Template selection guidance | Use |
|---|---|---|
| Baseline | Principles catalog, stakeholder map, motivation/strategy model, current-state views; the mandatory metadata fields | Establish the architecture record and vocabulary |
| Stage 1 | Phase A–D core artefacts (business, data, application, technology models), roadmap/plateau and compliance review templates | Run the ADM cycle and Phase-G reviews |
| Stage 2 | Reusable domain and solution templates, standards conformance and benefit/realization packs, templates cited by the published catalogue | Scale reuse and measured capability management |

**Usage rule:** every artefact selection names the seeded `artifact_type`, the mandatory
metadata fields from the metadata standard, and the owning role; an artefact without an
applicable seeded type is recorded as a gap rather than a new invented type.

## A10 — Architecture reuse policy and three-level repository map

**Grounding:** D1/D2 slide 46 (reuse and the three-level repository: enterprise, domain,
solution); article 7 (Enterprise Continuum ABB/SBB/deployed). **Reused:**
`architecture.repository_search`, `architecture_artifact_link`, the committed model
manifests under `docs/architecture/{programme,conveyor-strategy,conveyor-technology,conveyor-plateau}/`,
and the rules for artefact approval/supersession in `governance-baseline.md`.

| Repository level | Contents | Discovery / reuse |
|---|---|---|
| Enterprise repository | Principles, standards, capability model, enterprise target architecture and models, published architecture artefacts | `architecture.repository_search`; committed manifests and catalogue v5 |
| Domain repository | Bounded domain models, views, domain baseline/target artefacts | Model manifests and typed `architecture_artifact` rows |
| Solution repository | Delivery contracts, solution models, runways and project artefacts | Project rows, contracts and `architecture_artifact_link` |
| Reuse rule | Reuse an approved artefact at the level where it is governed; a superseding change is a new version/successor with links, never an edit of an approved row | `architecture.artifacts_supersede`/`approve`/`link`; no silent overwrite |

**GAP:** the external industry template libraries (BIAN, Business Architecture Guild) are
references only; the C-01…C-22 catalogue remains the decided vocabulary (see
`06-framework-application.md` Table C).

## Status summary

| Artefact | Status | Authoritative follow-up |
|---|---|---|
| A1–A10 draft text | drafted in this page for Board review | Board adoption decision; no owner signature claimed |
| Reused live records | recorded in the cited session-30/32 and T9 evidence; not re-created here | live read-backs only |
| Owner-input gaps | EC-1…EC-5, interview notes, dated maturity targets, cost/importance weights, blank strategy cells | owner/Board input; no invention |
