---
document: benefits/realization-plan
version: 1
status: draft
category: realization-plan
programme: conveyor buildout
owner: BCM
reviewer: SRO
review_date: 2027-01-15
---

# Benefits realization plan

The per-benefit transition, the embedding of the new practice, who keeps measuring after the
programme closes, and the owner seat and review for each benefit in `seed/programme-definition.json`
(B1–B12). The method behind each row is in `docs/plans/benefits/BENEFITS-STRATEGY.md`.

## Transition

Baseline status, the transition entry, the readiness check and the post-transition measurement for
each benefit. An unmeasured baseline is reported `unmeasured`, never zero. The measured baselines
below follow `benefits-map-2026-12-26.md`: 11 of 12 seed benefits are measured (B1–B7, B9–B12);
only seed B8 has no measured baseline.

| Benefit | Baseline status | Transition entry | Readiness check | Post-transition measurement |
|---|---|---|---|---|
| B1 Auditable decisions | measured 0.15861 decisions per run at 2026-11-22 (105/662 approval decisions/runs) | when the decision-ladder output is accepted (T2/T18) | a decision row is written per run in the ledger | count decision rows per run |
| B2 Less bespoke tooling | measured 18 tool_call rows at 2026-11-22 | when T13 closes | the tool platform and ledger are live | per-toolkit call counts at the tranche review |
| B3 Self-development | measured 0.0 self-development runs at 2026-11-22 | when T6 closes | one self-development run reaches live verification | the run, CI and deploy records compared with the baseline |
| B4 Public collaboration | measured 0.0 outside contributions at 2026-11-22 | when DESIGN-PUBLISH publishes | outputs are reachable and reviewable | merged outside-contribution authors and reachable outputs |
| B5 One model | measured 1.0 model stores at 2026-11-22 | when T0's gate is accepted | the T0 gate exists and refuses a second store | the gate test and the absorption inventory |
| B6 Predictable delivery | measured 28.0 open register/coverage findings at 2026-11-22 | when P0 publishes the plan spine | seed, coverage and checklist regenerate in CI | the regenerated artefacts agree at the review |
| B7 Deliberated cross-department decisions | measured 0.0 meetings with a position per required department at 2026-11-24 | when T19/T19F close | meeting and position rows are written | read-time aggregates over the meeting and approval rows |
| B8 Marketing and sales outcomes | unmeasured - M1 names BL-01, BL-02, BL-03 and BL-05; no record read (the only seed benefit without a measured baseline) | when M3 and M4 close | M1 baselines measured while the old practice runs; M2 contract live | BL-01, BL-02, BL-03 and BL-05 re-measured |
| B9 Website content governed path | measured 0.0 page specs published through the governed path at 2026-12-16 | when W1 closes | the page-spec/publish instrument exists and the harness accepts a publish | page specs authored, changes versioned and gated, publishes accepted |
| B10 Content production in campaigns | measured 0.0 metered production runs at 2026-12-16 | when M5A closes | registered metered production actions and the per-programme budget are live | BL-04 cost per produced asset re-measured |
| B11 Configuration improvement measured before adoption | measured 0.0 standing configuration baselines at 2026-12-16 | when C1 closes | a standing process-performance baseline exists per subject | before/after adoption pairs from the held-out instrument |
| B12 One governed integration boundary | measured 0.0 recorded wiring report seams at 2026-12-16 | when A1's wiring gate passes | the live wiring check names each bound role and refuses an unserved model or zero authority | integration seams to conveyor (target one `/mcp` boundary) from the wiring report |

## Embedding

The operating-practice changes that turn each capability into an improvement, and the activity that
embeds it:

| Benefit | Operating-practice change | Embedding activity |
|---|---|---|
| B8 | sales and marketing work the conveyor pipeline board | the BCM and the M3/M4 owners introduce the pipeline; the old applications stay input-only (D4) |
| B9 | authors publish through the reviewed, versioned page spec | W1's review gate is the publication path; ad-hoc edits are disallowed |
| B10 | campaign producers author through the converted production procedures | the budget and metered actions are the standing route |
| B11 | configuration changes are adopted against a measurement | a change without an instrument is refused |
| B12 | the agent platform integrates only as an MCP consumer | the wiring gate is the integration route |

The operational owner accepts the new practice at the transition's readiness check; the BCM owns the
communication and records the handover.

## Post-closure measurement

The programme closes only with a named post-closure measurement for each benefit. The operational
areas below continue the same method and source after closure; the BCM hands over at the realization
plan's handover date.

| Benefit | Who continues measurement | Method carried forward |
|---|---|---|
| B8 | sales and marketing operations for the product applications | BL-01, BL-02, BL-03 and BL-05 |
| B9 | web and content operations | page-spec, review and publish records |
| B10 | content production operations | BL-04 cost per produced asset |
| B11 | programme configuration management (`quality_manager`) | the C1 standing loop over the existing instruments |
| B12 | the agent-platform integration owner | the A1 wiring report and gate |

The cadence is the operational area's own review cadence; the plan does not invent a new schedule.
B1–B7 continue on their delivering project's method as recorded in the seed.

## Ownership

The benefit owner seat, the operational owner, and the review at which realization is judged. The
benefit owner is the BCM (`owner_job_key: bcm` in `seed/programme-definition.json`); the SRO accepts
the realization.

| Benefit | Benefit owner seat | Operational owner (attribution) | Review |
|---|---|---|---|
| B8 | BCM | sales and marketing operations | tranche-14/15 review (`review_at` unset in the seed) |
| B9 | BCM | web and content operations | tranche-15 review (`review_at` unset) |
| B10 | BCM | content production operations | tranche-15 review (`review_at` unset) |
| B11 | BCM | programme configuration management | tranche-15 review (`review_at` unset) |
| B12 | BCM | agent-platform integration | tranche-15 review (`review_at` unset) |

B1–B7 keep the owner seat and review recorded against their delivering projects (T0/T2/T13/T18/T19)
and their tranche reviews. The review date is the tranche's `review_at`; the seed records it as
`null` until the review is scheduled, and this plan does not set a date the programme has not.
