---
document_id: "01a2759c-f676-754a-86eb-4dc28bcd91e3"
version: 1
title: "Projects dossier — M0 Programme registration"
project: "M0"
unit: "M0"
category: "projects-dossier"
published_at: "2026-12-14T17:48:28.558312+00:00"
---

# Projects dossier — M0 Programme registration

Source: `docs/plans/merqi/M0/projects-dossier.md` and the live project rows in
`programme.json` (programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`).

## Projects

| Key | Project | Tranche | Depends on | Output | Registers |
|---|---|---|---|---|---|
| M0 | Programme registration and definition | 14 | — | this pack; seed row; tranches 14–16 | now — issue #1513 (live: id `01a249bc-6ac5-7a1d-afc3-1dca46207ebf`, active) |
| M1 | As-is capability audit | 14 | M0 | capability inventory, disposition register, duplication map, measured baselines | first unit |
| M2 | Full capability design | 14 | M0, M1 | one architecture contract and typed ArchiMate/UML/BPMN artefacts; client-surface reuse map; fresh-agent validation | first unit (live: id `01a260f9-567f-7bf9-a803-d62df315f434`, paused, ADM phase A) |
| M5T | Content tool estate | 15 | M0 | per-tenant service endpoint registry, production/analysis tools, platform exposure, licences | now — issue #1725 |
| M3 | Sales capability (Rust) | 15 | M2, M5A | agentic sales pipeline as actions, procedures, typed lead cards, documents | first unit |
| M4 | Marketing capability (Rust) | 15 | M2, M5A | pull-based marketing engine on analysis, scraping, inference, runs | first unit |
| M5A | Content creation — text, stills, audio | 15 | M2 | `produce.still`, text/asset phases, audio path, converted production procedures, budget | first unit |
| M5B | Content analysis — QC, performance, research | 15 | M2 | `produce.qc`, `analyse.*`/`webscraper.*` wiring, analysis procedures and documents | first unit |
| M5C | Website review and redesign | 15 | M2 | review report and redesign specification/mockup as documents; no live change | first unit |
| M5V | Video editing studio — multi-track NLE | 15 | M5T | the NLE and its documents | now — issue #1749 |
| M6 | Native CRM cards and the confirmed governance gap | 15 | M1, M2 | used CRM facts as native typed cards; a confirmed gap closed or dispositioned; no Twenty/growth runtime; retires if no gap | first unit |
| M7 | w2v service retirement | 16 | M5A, M5B, M5C | remaining v1 w2v services retired with parity evidence; render retirement deferred; old applications untouched | first unit |

## Tranches and dependencies

- **Tranche 14 — define:** M0, M1, M2. Entry: the owner authorises the increment and M0 is
  registered. Exit: the definition set is accepted, M1 and M2 publish inception outputs, fresh
  agents validate the design, and the review records continue/pause/stop.
- **Tranche 15 — deliver:** M3, M4, M5A, M5B, M5C, M5T, M5V, M6. Entry: the tranche-14 review
  decides continue and the owner records the implementation decision.
- **Tranche 16 — retire:** M7. Entry: the tranche-15 review decides continue.

The typed chain is M1 → M2 → {M3, M4, M5A, M5B, M5C, M6}; M5T → M5V; {M5A, M5B, M5C} → M7. M5T is
the one documented exception to the D6 design gate: D10 (2026-12-06) authorises its definition/SAFe
unit now, while the content builds remain gated. The live M2 row carries the typed dependency
`{"kind": "needs", "to": "M0"}`; the live tranche 14 reconciliation counts two project rows (one
active, one paused).

## Resources and budget

**Determination: resources are unmeasured.** The dossier §3 marks them unmeasured: M1 measures the
surface counts, M2 estimates delivery, and the tranche-14 review re-baselines the dossier. The known
shape is Rust delivery in the conveyor workspace (M3, M4, M5A–M5C), the native card model and any
confirmed governance gap (M6), analysis/architecture sessions (M1–M2), and release/operations time
(M7). There is no growth refactor, CRM fork, data migration or decommission of the old applications.
Autonomous content spend is bounded per campaign programme by D9 — the server refuses or routes to a
person before crossing the budget — but no monetary figure is recorded for M0.

## Delivery risks

| Risk | Affects | Response |
|---|---|---|
| Old surfaces are duplicated or broken | M1, M3, M4 | disposition register with signed drops; no parity claim |
| Old apps stay in service and drift | the programme | input-only posture (D4); measure the conveyor flow on its own |
| Autonomy surface is assumed, not measured | M2, M6 | coverage note records covered/partial/absent; design only a confirmed gap |
| Production gap underestimated | M5A, M5B, M4 | manifest and 16 blueprints exist; the gap is `produce.still`, `produce.qc` and unresolved phases |
| Video/render assumed in scope | M5T, M5A, M7 | `produce.render` deferred to M5V (#1749, CR-M5T-004); D10 external provider; live leg blocked until designated |
| Platform exposure and licences assumed | M5T, M5A–M5C | `/tts/` and `/asr/` forward rules and the tenant licence are M5T prerequisites, recorded not worked around |
| Autonomous spend runs away | M5A–M5C | D9 per-programme budget; server refuses or routes to a person |
| Tranche-14 review pauses the increment | all | the dossier is the evidence; the owner decides continue/pause/stop |
