---
document: merqi/M0-decisions/decision-register
version: 1
status: draft
project: M0
category: decision
owner: pmo-lead
reviewer: SRO
review_date: 2027-01-15
---

# Decision register — merqi M0

## Context

The M0 pack carried three owner decisions as prose in `00-INDEX.md` and `blueprint-delta.md` §5.
On 2026-12-04 the owner answered two and deferred the third. A second 2026-12-04 interview then
settled the consolidation posture, the Marketing/Sales operating model and the delivery model. A
third 2026-12-04 interview settled the content creation and analysis scope, the three-project split
and the operating control. A 2026-12-12 review of three re-architecture plans then settled the
merqi v2 posture (D12). This register is the single place a session reads their status; the
reasoning lives in the linked decision records.

## Decision

**D1 — Gemba placement: decided 2026-12-04, amended in part by D5.** Marketing and Sales use the
existing tactical (CCO/CMO) and staff (Sales staff/Marketing staff) floors; every campaign is a
regular MSP programme with SAFe projects. D5 withdraws the rooms: campaign work rides the existing
Portfolio & plan destinations and the walk gets no Marketing/Sales rooms. The campaign-as-programme
decision stands. Record: `D1-gemba-marketing-sales-placement.md`.

**D2 — w2v scope: decided 2026-12-04.** w2v analysis and content creation are conveyor projects or
work packages under marketing/sales programmes; only the tools must be available; the
`w2v_orchestrator` procedures are converted to database-resident conveyor procedures and knowledge,
nothing hardcoded. Record: `D2-w2v-scope.md`.

**D3 — Twenty/growth depth: deferred to M6, amended by D4.** Twenty reuse was the working assumption;
D4 makes it default no. M1 supplies the facts and M2 the pricing; M6 decides only if M1 measures a
case, and M6 is re-scoped to native cards plus any confirmed governance gap. Record:
`D3-twenty-and-growth.md`.

**D4 — Fresh-build posture: decided 2026-12-04.** `sales_app`, `marketing`, `growth` and `twenty` are
read-only inputs to M1; conveyor takes no runtime dependency; Twenty/growth default no and reopen
only on measured evidence; the old applications are left untouched operationally. Record:
`D4-fresh-build-posture.md`.

**D5 — Marketing/Sales operating model: decided 2026-12-04.** No departments, jobs, positions or
line management; Marketing/Sales are work plus walk role presets; a lead is a typed card with linked
contact/company cards; proposal/pricing/contract are documents; campaigns ride the existing
Portfolio & plan destinations and no new walk rooms are built. Record:
`D5-marketing-sales-operating-model.md`.

**D6 — Design-first delivery: decided 2026-12-04.** M1 as-is evidence first; then one full capability
design (expanded M2) covering marketing, sales + CRM cards, content creation & analysis and any
confirmed autonomy-governance gap; the design is validated by fresh agents, and the owner decides
implementation afterwards. No implementation before that decision. Record:
`D6-design-first-delivery.md`.

**D7 — Content capability scope: decided 2026-12-04, amended in part by D10.** V1 creation covers
text/documents, still images, audio/voice and website review/redesign; video/render was out of v1
when D7 was decided and is in v1 under D10 (tenant-registered external provider; `produce.render`
deferred to M5V, #1749, CR-M5T-004). V1 analysis covers production QC, campaign performance and
audience/market research. Outputs are conveyor documents only; website work delivers a review
report and redesign specification/mockup, never a live change. Record:
`D7-content-capability-scope.md`.

**D8 — Three content projects: decided 2026-12-04.** M5 is superseded as a delivery key by M5A
content creation, M5B content analysis and M5C website review/redesign; each has its own brief,
acceptance, benefits and registration. D2's tool/procedure decisions stand; only the one-project
split is superseded. Record: `D8-three-content-projects.md`.

**D9 — Autonomous content and the per-programme budget: decided 2026-12-04.** Content generation
is autonomous with the action audit trail as the control; no per-asset approval. Each campaign
programme carries a spend budget, and crossing it requires a person's approval. External publishing
is out of v1. Record: `D9-autonomous-content-and-budget.md`.

**D10 — M5T content tool estate: decided 2026-12-06.** M5T is a delivery project — the content tool
estate — delivered before M5A–M5C, which keep their D8 outcomes and consume it. Video/render is in
v1 and the website review/redesign tools are in the first delivery (D7 superseded in part).
Per-tenant service credentials are a conveyor capability: tenant row → deployment environment →
`unconfigured`, with w2v reference only and no runtime dependency. The owner's 2026-12-06 direction
authorises #1725 and runs the full implementation as a full SAFe project; D6's "no implementation
before M2" is superseded in part for M5T only, and M5A–M5C remain gated by M2 and the owner's
implementation decision. Record: `D10-m5t-content-tool-estate.md`.

**D11 — Video-editing studio: decided 2026-12-07.** M5V exists as a content programme project and
builds a full multi-track video-editing studio in the conveyor web app: the timeline is a revisioned
document, renders run on the existing media executor, generated media uses the tenant's registered
`tts`/`asr`/`image_gen`/`video_gen` services, and AI proposes edits that a human accepts. D7's video
exclusion is superseded for M5V; D2's "no Studio surface" is amended for M5V (a web surface over
registered actions, not a second orchestrator or scheduler). Record: `D11-video-editing-studio.md`.
On 2026-12-30 the owner confirmed that M5V makes videos (`M5V-VIDEO`). No provider is designated yet
for the tenant's `video_gen` service (D10, D11). Record: `docs/plans/architecture/owner-decisions-2026-12-30-m5v-video.md`.

**D12 — merqi v2 posture: decided 2026-12-13 (rulings of 2026-12-12), amending D6, D7 and D9 in
part.** The autonomy console is the first product; one capability definition covers business
meaning, action coverage, executor binding and autonomy; the dial is per capability, overridable per
programme; Python is reference-only (retiring D6's M1-audit gate); conveyor authors and the
`websites` repo renders (amending D7's and D9's no-external-publishing clauses); the book funnel is
the reference campaign in tenant C (`commonpractice`), stays stage 8, and reaches full endpoint
parity before its two services are deleted; websites v1 sections are commerce-first; the cutover is
English-first with a per-locale holdover; v1 outbound keeps the M365 sender behind `email.send`;
Common Practice is one site; the repo is `websites`, CI on in-cluster ARC; coaching uses the
inference-router; the `operations` domain is shown to tenant A. Record:
`D12-merqi-v2-posture.md`.

| ID | Decision | Decided by | Decided | Decision point | Status |
|---|---|---|---|---|---|
| D1 | Gemba Marketing/Sales placement | Owner/SRO | 2026-12-04 | D5 withdraws the rooms; campaign-as-programme stands | decided, amended in part |
| D2 | w2v tools, projects and converted procedures | Owner/SRO | 2026-12-04 | M1 inventory; M2 design; M5A–M5C delivery | decided, amended in part by D8 |
| D3 | Twenty reuse and fork depth | Owner/SRO | — | D4 makes the default no; reopen only on a measured M1 case at M6 | amended |
| D4 | Fresh-build posture: inputs, not platforms | Owner/SRO | 2026-12-04 | M1 source access; M2 native design; M6 re-scope | decided |
| D5 | Marketing/Sales operating model | Owner/SRO | 2026-12-04 | M2 client-surface reuse; M3/M4 build | decided |
| D6 | Design-first delivery and validation | Owner/SRO | 2026-12-04 | M2 full design; fresh-agent verdict; owner implementation decision | decided |
| D7 | Content creation and analysis scope | Owner/SRO | 2026-12-04 | M1 inventory; M2 design; M5A–M5C delivery | decided, amended in part by D10 |
| D8 | Three content projects: M5A, M5B, M5C | Owner/SRO | 2026-12-04 | M2 covers all three; M3/M4 on M5A; M7 on M5A–M5C | decided |
| D9 | Autonomous content, audit and per-programme budget | Owner/SRO | 2026-12-04 | M2 budget design; M5A enforcement | decided |
| D10 | M5T content tool estate | Owner/SRO | 2026-12-06 | M5T delivery; full SAFe project; D6 superseded in part for M5T | decided |
| D11 | Video-editing studio (M5V) | Owner/SRO | 2026-12-07 | M5V inception/design; dedicated multi-agent build; M5A/M5B video deliverables | decided |
| D12 | merqi v2 posture: console first, one capability, conveyor + agent | Owner/SRO | 2026-12-13 | stages 1–3 (capability, dial, console); stages 4–10 consume; D6/D7/D9 amended in part | decided |

**Authority.** Per `M0/governance.md` §2, the owner/SRO decides Gemba placement, the consolidation
posture, the operating model and the implementation gate; the Programme Board approves the
architecture contract; M2 and M6 prepare the evidence but never sign it.

**Status rules.** A record is `decided` only with an owner answer and a date. `Amended` names the
record that changes a direction; the superseded text stays readable. A decided direction changes
only by a new owner decision recorded here; no project may alter it silently — a deviation is a
decision record, not a fork.

## Consequences

- `00-INDEX.md`, `blueprint-delta.md` and the briefs point here instead of restating the decisions
  in several voices.
- D2 constrains M1 and M5A–M5C. D4 removes the Twenty/growth platform dependency and re-scopes
  M6/M7. D5 removes the new rooms and the line-management model, and fixes the typed-card lead
  design. D6 makes the expanded M2 design the gate for every implementation unit. D7 fixes the
  content scope (video/render out), D8 the three-project split and D9 the autonomous operation and
  per-programme budget.
- A session that finds a decided direction unworkable stops and records the reason; it does not
  reinterpret the direction.
- D12 makes the autonomy console the first product and the book campaign its stage-8 proof; D6's
  M1-audit gate is retired, and D7/D9 no longer exclude external publishing.

## Evidence

- Owner answers, 2026-12-04 (D1–D3), recorded in their decision records.
- Owner answers, 2026-12-04 interview (D4–D6), recorded in their decision records.
- Owner answers, 2026-12-04 content interview (D7–D9), recorded in their decision records.
- Owner direction, 2026-12-07 (D11), recorded in its decision record.
- Owner answers, 2026-12-12 (D12, two rounds), recorded in its decision record.
- `M0/governance.md` §2 (the decision ladder) and §6 (change control).
- `M0/blueprint-delta.md` §5 (the undecided list this register replaces).
- `M0/autonomy-governance-coverage.md` (the measured growth/RACI coverage behind D4/D6).
- `00-INDEX.md` (the owner-decision summary, now pointing here).

## Links

- `D1-gemba-marketing-sales-placement.md`
- `D2-w2v-scope.md`
- `D3-twenty-and-growth.md`
- `D4-fresh-build-posture.md`
- `D5-marketing-sales-operating-model.md`
- `D6-design-first-delivery.md`
- `D7-content-capability-scope.md`
- `D8-three-content-projects.md`
- `D9-autonomous-content-and-budget.md`
- `D10-m5t-content-tool-estate.md`
- `D11-video-editing-studio.md`
- `D12-merqi-v2-posture.md`
- `../autonomy-governance-coverage.md`
- `../owner-vision-coverage.md`
- `../governance.md`
