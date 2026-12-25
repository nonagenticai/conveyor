# merqi — programme pack index

Status: active (M0 registration, issue #1513; envelope registration, issue #2450; studio roadmap
and M8 registration, issue #2779) · Seed basis measured against `main@cb09be41de`, 2026-12-15:
72 projects in the seed, D1–D10 on main with D11 in flight on #1749, and SPEC_V2 D80–D86 stating
the wider envelope. M0 is active with its definition set published; M1 is closed/delivered;
M2 is **paused** in tranche 14 by ADR 0037 (2026-12-15), not closed. Measured 2026-12-17 (roadmap
standing queue) and in the repository at HEAD: the M5A–M5C units are delivered (acceptance
receipt pending), M4 marketing surfaces and the M3 sales local build-out are present (M3 remains
a seed row deferred under ruling 26, its closure deferred to tranche 15).

This pack registers and defines the **merqi consolidation increment** of the `conveyor-buildout`
programme: the marketing and sales capability, including the w2v production toolset it depends on,
delivered inside conveyor. The four source repositories — the sales application, the marketing
application, the growth application and the open-source Twenty CRM — are **read-only inputs** (D4);
conveyor takes no runtime dependency on them, and the old applications are left untouched.

It exists so the next sessions can analyse the existing applications and define the target
architecture under the same standards as the buildout — MSP, TOGAF ADM, SAFe, BDD, ArchiMate 3.2,
UML 2.5.1, BPMN 2.0 — before any work package or delivery issue is created.

## Reading order

1. `M0-programme-registration.md` — the plan of record and the gate.
2. `M0/mandate.md` and `M0/programme-brief.md` — why, what, boundaries, options.
3. `M0/projects-dossier.md` — the project list and the registration staging.
4. `M0/governance.md` — roles, decision ladder, the session doctrine and the evidence rule.
5. `M0/session-playbook.md` — **start here to work**: the start gate, the first-unit recipe, one
   card per project and the registration procedure.
6. `M0/decisions/DECISION-REGISTER.md` — D1–D10 on main, with D1/D3 amended in part, D2 amended in
   part by D8 and D7 amended in part by D10; D11 is in flight on the #1749 lane and lands with its
   PR. Then the ten decision records, `M0/owner-vision-coverage.md` and
   `M0/autonomy-governance-coverage.md`.
7. `M0/reuse-and-dependency-map.md` and `M0/as-is-evidence-register.md` — what exists and how it is
   known.
8. `M0/analysis-plan.md` — how the next sessions audit the existing applications.
9. `M0/briefs/M1…M4`, `M5A…M5C`, `M6…M7` — one brief per candidate project.
10. [V2 roadmap](V2-ROADMAP.md) — the merqi v2 studio roadmap: vision and rulings 25–36, the
    merqi.nl motion → conveyor home map, waves A–E, the definition of usable for strategy and
    marketing, and the standing queue.
11. [M8 strategy capability](M8/strategy-capability.md) — the M8 brief and design: the strategy +
    brand set as governed conveyor documents and actions, evidence citation, person approval and
    the two subjects conveyor → commonpractice.

## Files

| File | Category | Purpose |
|---|---|---|
| `M0-programme-registration.md` | programme-definition | Plan of record; objective, baseline, definition set, tranche plan, acceptance |
| `M0/mandate.md` | mandate | MSP mandate: drivers, objectives, boundaries, success |
| `M0/programme-brief.md` | programme-brief | Vision, benefit candidates, cost/unknowns, options, timing |
| `M0/blueprint-delta.md` | blueprint | The to-be capability in conveyor and the two client surfaces |
| `M0/projects-dossier.md` | projects-dossier | Project list, outputs, dependencies, registration staging |
| `M0/governance.md` | governance | Roles, decision ladder, separation of duties, session doctrine |
| `M0/session-playbook.md` | governance | Start gate, first-unit recipe, project cards M1–M4, M5A–M5C, M6–M7, registration and closure |
| `M0/decisions/DECISION-REGISTER.md` | decision | D1–D10 on main, with D1/D3 amended in part, D2 amended in part by D8 and D7 amended in part by D10; D11 in flight on #1749; authority and change control |
| `M0/decisions/D1-gemba-marketing-sales-placement.md` | decision | Campaigns are MSP programmes; the room placement is amended in part by D5 |
| `M0/decisions/D2-w2v-scope.md` | decision | w2v tools available; orchestrator procedures converted to database-resident conveyor procedures/knowledge; amended in part by D8 |
| `M0/decisions/D3-twenty-and-growth.md` | decision | What Twenty and growth offer; amended by D4 — default no |
| `M0/decisions/D4-fresh-build-posture.md` | decision | The four repositories are inputs, not platforms; no runtime dependency; old apps untouched |
| `M0/decisions/D5-marketing-sales-operating-model.md` | decision | Work plus role presets; typed lead card with linked contact/company cards; existing Portfolio & plan destinations only |
| `M0/decisions/D6-design-first-delivery.md` | decision | M1 first; one full capability design; fresh-agent validation; owner implementation decision |
| `M0/decisions/D7-content-capability-scope.md` | decision | V1 creation (text/documents, stills, audio, website) and analysis (QC, performance, research); documents only; amended in part by D10 — video/render is in v1 (tenant-registered external provider; `produce.render` in M5V, #1749) |
| `M0/decisions/D8-three-content-projects.md` | decision | M5 becomes M5A content creation, M5B content analysis and M5C website review/redesign |
| `M0/decisions/D9-autonomous-content-and-budget.md` | decision | Autonomous content with audit; per-programme spend budget; crossing it needs a person |
| `M0/decisions/D10-m5t-content-tool-estate.md` | decision | M5T is a delivery project now: content tool estate, registry, platform exposure and licences; D6 superseded in part for M5T only |
| `M5T/tool-estate-spec.md` | architecture-design | The M5T tool-estate spec: service vocabulary and resolution, the tool catalogue, the registry, platform exposure and video |
| `M0/decisions/D11-video-editing-studio.md` | decision | M5V is a delivery project: the multi-track NLE in the conveyor web app on the existing media executor and the M5T service registry |
| `M5V/video-editor-design.md` | architecture-design | The M5V video-editor design: timeline document, media bin, preview, AI proposals, partial re-render and collaboration |
| `M6/disposition-register.md` | architecture-analysis | The M6 Twenty and growth per-surface disposition register (reuse, rewrite, drop); signatures pending |
| `M0/owner-vision-coverage.md` | gap-analysis | Strategy/marketing/sales/content/growth/CRM mapped to primitives, projects and clients |
| `M0/autonomy-governance-coverage.md` | gap-analysis | Growth's autonomy surface and RACI per agent/area measured against conveyor's primitives |
| `M0/reuse-and-dependency-map.md` | reuse-map | Reuse sources and external dependencies, each with its analysis question |
| `M0/stakeholders.md` | stakeholder-profiles | Concerns, influence, support level |
| `M0/as-is-evidence-register.md` | architecture-analysis | Measured facts, sources, unverified items, distrust register |
| `M0/analysis-plan.md` | inception-analysis | The M1 audit method, taxonomy and acceptance |
| `M0/briefs/M1-as-is-analysis.md` … `M7-cutover-decommission.md` | project-brief | One P0 §4 brief per candidate project |
| `M0/briefs/M5T-content-tool-estate.md` | project-brief | The M5T content tool estate brief (D10): tools, registry, platform exposure, video boundary |
| `M0/briefs/M5V-video-editing-studio.md` | project-brief | The M5V video editing studio brief (D11): the multi-track NLE, its boundary and reuse sources |
| `V2-ROADMAP.md` | programme-plan | The merqi v2 studio roadmap on the existing rows: vision, rulings 25–36, motion → conveyor home map, waves A–E, definition of usable for strategy and marketing, standing queue |
| `M8/strategy-capability.md` | project-brief | The M8 strategy + brand capability brief and design: governed strategy + brand documents, evidence citation, person approval, subjects conveyor → commonpractice |

## Programme increment

One programme of record remains `conveyor-buildout`. The increment is a new project class with
track `merqi`:

- **Registered:** `M0` — this registration and definition pack, issue #1513, tranche 14 (seed
  status `active`; definition set published); `M1` — the as-is audit, issue #2079, tranche 14,
  closed/delivered; `M2` — the full capability design, issue #2104, tranche 14, design published
  and **paused** by ADR 0037 (2026-12-15) pending M0's gate, not closed.
- **Registered; units delivered (acceptance receipts pending):** `M5T` — content tool estate,
  issue #1725, tranche 15 (D10; #2441 connections chunk open); `M5V` — video editing studio,
  issue #1749, tranche 15 (D11); `M5A`, `M5B` and `M5C` — content creation, analysis and website
  review/redesign.
- **Registered and shipped (PR #2849 MERGED):** `M8` — strategy capability (the strategy + brand
  set), its own merqi project row registered by issue #2779; its plan is
  [M8/strategy-capability.md](M8/strategy-capability.md) and the roadmap is
  [V2-ROADMAP.md](V2-ROADMAP.md).
- **Registered; delivered/local build-out:** `M4` marketing (campaign/lead, qualification and
  handover, demand sequences and discovery surfaces, live-pending) and `M3` sales (seed row
  deferred under ruling 26, closure deferred to tranche 15; sales-pipeline and
  proposals/pricing/contracts families built locally, live-pending).
- **Registered, not started:** `M6` growth/Twenty (tranche 15, paused; reopens only on a
  measured M1 case) and `M7` cutover/retirement (tranche 16).
- **Beside the increment:** `W1` — web presence (`docs/plans/web-presence.md`) carries website
  content authoring and publication into the shared harness (D82); `C1` — measurement and
  improvement (`docs/plans/maturity/C1-measurement-and-improvement.md`) carries the CMMI-5 loop
  (D85–D86).
- **All 71 seed rows are registered:** every merqi project in the 2026-12-16 snapshot baseline
  (M0–M7, M5A–M5C, M5T, M5V, M8) is a `seed/programme.json` row since #2450 (2026-12-13); no
  project in this increment remains a dossier candidate awaiting a seed row. Each has an open unit
  where it is non-built, satisfying the design-pack gate's "no non-built project without an open
  unit" rule (`docs/design/scripts/check-coverage.cjs`). Later seed additions (CODING-DRILL,
  WEBSITE-PROSPECTS, CONTENT) are registered rows too.
- **Tranches:** 14 (`M0`, `M1`, `M2` — define and design), 15 (`M3`, `M4`, `M5A`–`M5C`, `M5T`,
  `M5V`, `M6`, `M8` — deliver), 16 (`M7` — w2v retirement).

## The standards, in one line each

| Standard | Skill | Gate |
|---|---|---|
| MSP | `programme-manager`, `pmo-lead`, `business-analyst`, `project-manager`, `benefits-manager` | `tranches.review`; benefit profile completeness; P0 §4/§6/§7 |
| TOGAF ADM | `programme-architect`, `solution-architect` | live `architecture_contract`; Phase-G compliance; waiver |
| SAFe | `programme-manager`, `project-manager` | PI plan and demo evidence inside the tranche |
| BDD | `bdd-delivery`, `issue-create`, `issue-pickup`, `issue-deliver` | `scripts/ci/board.py --contract/--dor` |
| ArchiMate 3.2 / UML 2.5.1 / BPMN 2.0 | the three `*-modeller` skills | `scripts/ci/check-modelling-skills.py --all` |

The full map, including the artefacts and the decision ladder, is `M0/governance.md`.

## Evidence rule

Every statement about existing behaviour is one of:

- **measured** — a repository path or symbol, a command output, a log line, or a row count, with the
  ref it was measured at; or
- **unverified** — recorded as a claim to re-measure, never relied on as fact.

Code existence is not function. Nothing is ported because it exists; a surface that serves no
benefit is dropped, and the drop is recorded and signed. Baselines are measured while the old
practice is still observable, and `unmeasured` is never written as zero.

## Owner decisions

The register is `M0/decisions/DECISION-REGISTER.md`; the records carry the reasoning.

- **D1 — Gemba placement: decided 2026-12-04, amended in part by D5.** Campaigns are regular MSP
  programmes with SAFe projects; the CCO/CMO and staff room placement is withdrawn — the work rides
  the existing Portfolio & plan destinations and no new walk rooms are built.
- **D2 — w2v scope: decided 2026-12-04.** w2v analysis and content creation are conveyor projects or
  work packages under marketing/sales programmes; only the tools must be available; the
  orchestrator's procedures become database-resident conveyor procedures and knowledge.
- **D3 — Twenty/growth depth: amended by D4.** Twenty and growth default to no; M6 reopens only on a
  measured M1 case.
- **D4 — Fresh-build posture: decided 2026-12-04.** The four repositories are read-only inputs;
  conveyor takes no runtime dependency; the old applications are left untouched.
- **D5 — Marketing/Sales operating model: decided 2026-12-04.** Work plus role presets only; a lead
  is a typed card with linked contact/company cards; no departments, jobs or positions; no walk
  rooms.
- **D6 — Design-first delivery: decided 2026-12-04.** M1 evidence first; one full capability design;
  fresh-agent validation; the owner decides implementation afterwards.
- **D7 — Content capability scope: decided 2026-12-04, amended in part by D10.** V1 creation covers
  text/documents, still images, audio/voice and website review/redesign; video/render was out when
  D7 was decided and is in v1 under D10 (tenant-registered external provider; `produce.render` is
  deferred to M5V, #1749, under CR-M5T-004). V1 analysis covers production QC, campaign performance
  and audience/market research. Outputs are documents only.
- **D8 — Three content projects: decided 2026-12-04.** M5 is delivered as M5A content creation,
  M5B content analysis and M5C website review/redesign; D2's tool/procedure decisions stand.
- **D9 — Autonomous content and the per-programme budget: decided 2026-12-04.** Content generation
  is autonomous with audit; each programme carries a spend budget; crossing it needs a person.
- **D10 — M5T content tool estate: decided 2026-12-06.** M5T is a delivery project: the content
  tool estate, the per-tenant service endpoint registry and the platform exposure and licences are
  built now as a full SAFe project; D6 is superseded in part for M5T only; M5A–M5C remain gated by
  M2 and the owner's implementation decision.
- **D11 — M5V video editing studio: decided 2026-12-07.** The multi-track NLE is a delivery project
  in the conveyor web app; the timeline is a revisioned document, AI proposes and a human accepts,
  and every render runs on the existing media executor with tenant-resolved services from the M5T
  registry.
