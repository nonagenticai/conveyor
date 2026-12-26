---
document: merqi/M0-owner-vision-coverage
version: 1
status: draft
project: M0
category: gap-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# Owner-vision coverage — the merqi capability map

The owner's vision is that a tenant's strategy-, marketing-, sales-, content-creation- and
content-analysis work runs in the conveyor fabric: campaigns are programmes, their work is projects
and work packages, the procedures and knowledge already exist in the database, and agents do the
work. This document maps each element of that vision to the conveyor primitive it rides on, the
project that delivers it, and the client surface. It exists so M2 and M6 do not invent scope and so
a session can see what is in, what is honestly gated, and what is out.

## Baseline

- Conveyor already has the operating primitives: portfolio programmes and projects, WBS, boards and
  cards, runs and procedures, approvals, documents, knowledge, memory, agents and tools
  (`M0/reuse-and-dependency-map.md` §1).
- The w2v production layer is partly absorbed: `analyse.*`, `media.*`, `produce.script`,
  `produce.speech`, `decks.render`, `youtube.*` and the blueprint manifest with sixteen blueprints
  are measured on main; `produce.still` and `produce.qc` are absent, and `produce.render` is absent
  and deferred to M5V (#1749) under CR-M5T-004 (D10). D10 (2026-12-06) authorises M5T to build this tool estate now; the state
  above is the pre-M5T baseline.
- The old sales, marketing and growth applications and the Twenty fork live outside conveyor; every
  claim about their behaviour starts `unverified` (`M0/as-is-evidence-register.md`).
- The Gemba Walk names Marketing and Sales as fixed staff roles and the Go-To-Market room on
  Strategic 2; neither department has a room or route, and the GTM room renders the honest gate.
  D5 (2026-12-04) settles that no Marketing/Sales rooms will be added: role presets and the existing
  Portfolio & plan destinations carry the work (`docs/design/GEMBA-WALK-SPEC.md` §3, §4.1).
- The organisation model has no Marketing/Sales departments, jobs or positions and this increment
  adds none (D5). The card model has a type and board-scoped custom fields, but no per-type field
  schema and no contact/company entity (`M0/autonomy-governance-coverage.md` §2).
- Twenty and growth are inputs, not platforms (D4); the growth autonomy surface is partly covered
  and partly absent as stated (`M0/autonomy-governance-coverage.md`).
- No benefit baseline is measured yet (`M0/programme-brief.md` §2).

## Target

Legend: **in** — delivered by this increment; **gate** — honest not-yet-live gate; **out** — not
this increment.

| Vision element | Target capability | Conveyor primitive | Project | Client surface |
|---|---|---|---|---|
| Strategy (BMC, Operating Model, GTM) | strategy artefacts and reads | locally built source (WP-IGC): `strategy.artefact_set|get|list` over the seven strategic categories, `strategy.icp_set|get|list`, `strategy.persona_set`, `strategy.segment_set`, `strategy.icp_match`, migration 0259; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25 | M8 (WP-IGC local build-out) | GTM room on Strategic 2; deployed rendering live-pending |
| Marketing | target discovery and enrichment, campaigns, multi-channel engagement, lead scoring, handover | campaign = programme; projects, work packages, typed cards; runs and procedures; `analyse.*`, `webscraper.*`, inference | M2 design, M4 build, M5A tools | `apps/web`; existing Portfolio & plan destinations; no walk room (D5) |
| Sales | lead intake, demo, pricing, proposal, contract, onboarding | lead = typed card + linked contact/company cards; sales procedure; approvals and documents; campaign programme | M2 design, M3 build | `apps/web`; existing Portfolio & plan destinations; no walk room (D5) |
| Content creation | text/documents, still images, audio/voice and video as governed production | project or work package under a campaign programme; procedure; the M5T tool estate (`produce.*`, `media.*`, `decks.*`; video through the tenant's external provider; `produce.render` in M5V, #1749); documents hold the artefacts | M5T tools; M5A build; M5V edits/renders video; M3/M4 consume | `apps/web`; existing destinations per M2 |
| Content analysis | production QC, campaign performance, audience/market research | project or work package; run; `produce.qc`, `analyse.*`, `webscraper.*`; documents hold the findings | M5T tools; M5B build; M4 consumes | `apps/web`; existing destinations per M2 |
| Website review and redesign | review report and redesign specification/mockup as documents | project or work package; run; website-family blueprints; `analyse.site`/`analyse.app`; documents hold the deliverables | M5T tools; M5C; M4 consumes | `apps/web`; existing destinations per M2 |
| Growth (autonomy governance) | approval queue and lifecycle; capability matrix; policy history; effective autonomy | `approvals.*`, authority layers, RACI, policies; the queue and area accountability are covered, the matrix/history/effective-autonomy gaps are M2 design (`M0/autonomy-governance-coverage.md`) | M2 gap design; M6 only on a measured M1 case (D4) | `apps/web` `/approvals`, `/organisation`; no Twenty host |
| CRM | the CRM facts actually used (contacts, companies, opportunities, activities, timeline) | native typed cards + linked contact/company cards + documents; no external CRM | M2 design, M3/M4 build; M6 only on evidence (D4) | `apps/web` board/portfolio; no Twenty workbench |
| Programme/project/work package | campaigns and delivery run as MSP/SAFe | `programmes.*`, projects, WBS, boards/cards | existing; used by M3, M4, M6, M7 and the content projects | `apps/web`; walk Portfolio & plan |
| Processes and procedures | campaign and production procedures | `procedures.*`, runs, knowledge | existing; M5A–M5C convert the orchestrator's procedures | `apps/web`; walk |
| Agents | agents do the work under governance | `agents.*`, `tools.*`, runs, approvals | existing | `apps/web`; walk |

The walk contract rules apply unchanged: manifest-driven actions, `actions.describe` schemas, route
parity and the §13 completeness gate; the Leptos app remains the accessible product path.

## Gaps and work packages

| Gap | What is missing | Closed by | Evidence of closure |
|---|---|---|---|
| G1 | Marketing capability in conveyor | M4 (design M2, tools M5A) | M4 acceptance; destinations live |
| G2 | Sales capability in conveyor | M3 (design M2) | M3 acceptance; lead-to-contract flow |
| G3 | Content tools: `produce.still`, `produce.qc`, the unresolved text/asset/audio phases and video access | M5T (tool estate and registry); M5A, M5B build | M5T's green tool registry and empty `unresolved.json`; M5A.1/M5A.2, M5B.1/M5B.2; `produce.render` is an explicit gate (D7); video is tenant-registered through an external provider (D10) |
| G4 | w2v orchestrator procedures not converted to DB-resident procedures/knowledge | M1 inventory, M2 design, M5A–M5C conversion | M5A.4/M5B.5/M5C.4; no hardcoded procedure |
| G5 | Typed lead card and links | a per-type field schema or board custom fields, a typed card-to-card relation, a card-type authoring path, and a contact/company representation; today the type is seed-only and links are one same-board parent or a generic `trace_link` | M2 design, M3 build | M2 contract names the card type, fields, links and board template; M3 acceptance proves a lead-to-proposal flow |
| G6 | Autonomy-governance gaps | the capability × autonomy matrix, policy-value history, effective-autonomy read and agent RACI linkage are partial or absent (`M0/autonomy-governance-coverage.md`) | M1 usage evidence, M2 design; M6 only if confirmed (D4) | each gap is closed or dispositioned in the M2 contract; M6 retires if none is confirmed |
| G7 | Benefit baselines unmeasured | M1 | M1.4 baselines with method and source |
| G8 | Strategy rooms and reads | locally built source — WP-IGC closes the local read gap in source: `strategy.artefact_set|get|list` over the seven strategic categories and `strategy.icp_set|get|list`, `strategy.persona_set`, `strategy.segment_set` and `strategy.icp_match`, migration 0259, store `crates/store/src/icp.rs` and `crates/store/src/strategy_artefact.rs`, tests and offline harness; merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending | locally built source (WP-IGC, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; live-pending); deployed rendering and live reads are not claimed |
| G9 | Campaign client surfaces | no new walk rooms (D5); the existing Portfolio & plan destinations must be mapped to the campaign/lead/pipeline work | M2 | client-surface reuse map; every capability screen has an existing destination |
| G10 | Website review and redesign capability | the website-family tools and procedures, their evidence sources and the document deliverables | M5T (tools in the first delivery); M5C (documents) | M5T's website-family actions green; M5C.1 review report; M5C.2 redesign specification; no live change |

Each gap maps to one owning project; a work package claimed against a gap must be a unit of that
project, not a new parallel effort. A closed gap is recorded with its acceptance evidence, never by
assertion. D10 (2026-12-06) moves the content tool estate into M5T: the tools, the per-tenant
service endpoint registry and the platform exposure are built in the first delivery; M5A–M5C stay
gated by M2 and the owner's implementation decision.

## Links

- `docs/plans/merqi/M0/blueprint-delta.md`
- `docs/plans/merqi/M0/projects-dossier.md`
- `docs/plans/merqi/M0/decisions/DECISION-REGISTER.md`
- `docs/design/GEMBA-WALK-SPEC.md` §3, §4.1, §13, §14, §15
