---
document: merqi/M0-projects-dossier
version: 1
status: draft
project: M0
category: projects-dossier
owner: programme-manager
reviewer: SRO
review_date: 2027-01-15
---

# Projects dossier — merqi consolidation increment

## 1. The projects

| Key | Project | Tranche | Depends on | Output | Registration |
|---|---|---|---|---|---|
| M0 | Programme registration & definition | 14 | — | This pack; M0 seed row; tranche plan 14–16 | registered (issue #1513); seed status `active`, definition set published (`measured_status=built`) |
| M1 | As-is capability audit | 14 | M0 | Evidenced capability inventory + disposition register (keep/refactor/drop/reuse) for the sales, marketing and growth applications, the CRM and the w2v stack — read-only inputs (D4); measured baselines | registered; closed/delivered (issue #2079) |
| M2 | Full capability design | 14 | M0, M1 | The one architecture contract and typed ArchiMate/UML/BPMN artefacts: every flow, action family, aggregate/table, procedure, tool, schema and licence gate; the client-surface reuse map; the input-only confirmation; the fresh-agent validation | registered (issue #2104); design published; **paused** in tranche 14 by ADR 0037 (2026-12-15), not closed |
| M5T | Content tool estate — content analysis and creation | 15 | M0 | The per-tenant service endpoint registry, the production/analysis tools and the platform exposure and licences, run as a full SAFe project (D10) | registered (issue #1725) |
| M3 | Sales capability in conveyor (Rust) | 15 | M2, M5A | The agentic sales pipeline as conveyor actions, procedures, typed lead cards and documents | registered; first unit open |
| M4 | Marketing capability in conveyor (Rust) | 15 | M2, M5A | The pull-based marketing engine on analysis, scraping, inference and runs | registered; first unit open |
| M5A | Content creation — text, stills, audio | 15 | M2 | `produce.still`, the text/asset phases, the audio path, the converted production procedures and the per-programme budget | registered; unit in flight |
| M5B | Content analysis — QC, performance, research | 15 | M2 | `produce.qc`, `analyse.*`/`webscraper.*` wiring, the analysis procedures and their documents | registered; unit in flight |
| M5C | Website review and redesign | 15 | M2 | The review report and the redesign specification/mockup as documents; no live site change | registered; unit in flight |
| M5V | Video editing studio — the multi-track NLE | 15 | M5T | The multi-track NLE and its documents | registered (issue #1749) |
| M6 | Native CRM cards and the confirmed autonomy-governance gap | 15 | M1, M2 | The native card model carries the used CRM facts; a confirmed governance gap is closed or dispositioned; no Twenty/growth runtime; retires if no gap | registered; paused (reopens only on a measured M1 case) |
| M7 | w2v service retirement | 16 | M5A, M5B, M5C | The remaining v1 w2v services retired with parity evidence; video/render retirement deferred until the capability exists (D10); the old applications untouched (D4) | registered; draft in tranche 16 |

**Registration.** All 71 seed projects are registered rows in `seed/programme.json` (M8 added by #2779) (2026-12-13,
#2450); every project in this increment — M0–M7 and M5A–M5C, M5T, M5V — is registered and no
dossier candidate remains awaiting a seed row. M0 (issue #1513) is active with its definition set
published; M1 (issue #2079) is closed/delivered; M2 (issue #2104) has its design published and is
**paused** in tranche 14 pending M0's gate per ADR 0037 (2026-12-15), not closed. M5T (issue
#1725) registers under D10's authorisation; M5V (issue #1749) under D11. The design-pack gate
(`docs/design/scripts/check-coverage.cjs`) refuses a non-built project with no open unit, and every
non-built registered project carries its open unit.

## 2. Outputs per project

Each project produces the standard delivery set in `seed/output-standard.json` for the
`merqi-proposed`/`merqi-built` classes: project brief, inception analysis, architecture design and
artefacts, statement of architecture work, delivery contract, compliance review, WBS, baseline,
registers, change control, user stories, acceptance criteria, DoR and DoD — with evidence and a
closure review. The M0 class (`merqi-definition`) carries the definition set described in the
plan of record. M5T carries the `merqi-proposed` set from its first unit, including the ADR
register; the full artefact map is in D10's plan.

## 3. Resource requirements

Unmeasured. The known shape: Rust delivery in the conveyor workspace (M3, M4, M5A–M5C), the native
card model and any confirmed governance gap (M6), analysis and architecture sessions (M1–M2), and
release/operations time (M7). M1 measures the surface counts; M2 estimates the delivery; the
tranche-14 review re-baselines the dossier. There is no growth refactor, CRM fork, data migration or
decommission of the old applications.

## 4. Interdependencies

- M1 feeds M2's current-state analysis and the benefit baselines; the four repositories are
  read-only inputs.
- M2's design and the owner's implementation decision gate M3, M4, M5A–M5C and M6: no delivery
  project starts without a live architecture contract (D6). M5T is the explicit exception: D10
  (2026-12-06) supersedes D6 in part for the tool estate only and authorises its definition/SAFe
  unit now; the M5A–M5C content builds remain gated.
- M5T delivers the production/analysis tools, the per-tenant service endpoint registry and the
  platform exposure and licences; M5A–M5C, M3 and M4 consume them. Video is tenant-registered
  through an external provider (D10); no local video service exists.
- M5A's production flow builds on M5T; its actions gate the marketing/sales flows that publish
  assets (M3/M4); M5B's analysis feeds the marketing decisions and M5C's review/redesign feeds the
  marketing site work.
- M6 takes only a confirmed autonomy-governance gap; if none is confirmed it retires and its card
  work stays in M3/M4.
- M7 waits for M5A–M5C and the retirement parity evidence; video/render retirement is deferred until
  the capability exists (D10), and it does not touch the old applications.

## 5. Risks affecting delivery

| Risk | Affects | Response |
|---|---|---|
| Old surfaces are duplicated or broken | M1, M3, M4 | disposition register with signed drops; no parity claim |
| The old apps stay in service and drift | the programme | input-only posture (D4); no dependency; flows measured on their own |
| The autonomy surface is assumed, not measured | M2, M6 | the coverage note records covered/partial/absent; design only a confirmed gap |
| Production gap is underestimated | M5A, M5B, M4 | the blueprint manifest already exists; the gap is `produce.still`, `produce.qc` and the unresolved phases, split across M5A/M5B |
| Video/render is assumed in scope | M5T, M5A, M7 | render is deferred (`produce.render` to M5V #1749 under CR-M5T-004); D10 puts video in v1 through a tenant-registered external provider, and the live leg stays blocked until one is designated |
| Platform exposure and licences are assumed | M5T, M5A–M5C | `/tts/` and `/asr/` forward rules and the conveyor-tenant licence are M5T prerequisites; their absence is recorded, never worked around |
| Autonomous spend runs away | M5A–M5C | D9 gives each programme a budget; the server refuses or routes to a person before the spend |
| Licensing/metering inherited wrongly | M2–M4 | gates designed in the contract, not copied from policy defaults |
| Tranche-14 review pauses the increment | all | the dossier is the evidence; the owner decides continue/pause/stop |
