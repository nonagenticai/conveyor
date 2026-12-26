---
document: benefits/benefits-map-2026-12-26
version: 1
status: current
category: benefits-map
programme: conveyor buildout
owner: BCM
reviewer: SRO
review_date: 2027-01-15
---

# Benefits map — re-linked to real outputs (2026-12-26)

Phase A, unit A2. This is the re-linked benefits map: each of the 12 profiles in
`seed/programme-definition.json` (plus the live `B-LOOP` and the live `B8-LIVE-GEMBA` collision
record) linked to a real output of a traced project, with the baseline recorded and its
`measured_at` compared to the transition's `enacted_at`. The machine-checked source is
`docs/plans/architecture/a2-trace-matrix.json` `benefits` and `outputs`; the checker
(`python3 -I scripts/check-architecture-trace.py --check`) refuses a benefit with no resolved
real output and refuses a baseline measured after its transition.

**Output forms.** `wbs:<uuid>` is a recorded WBS deliverable or work_package node from the
2026-12-25 design-pack snapshot (`msp.json` `wbs_nodes`) — the accepted deliverable is used when
two share a title (A2-F-07). `<KEY>:<category>` is a declared output category of the project in
`seed/programme.json` (`meta.expected_outputs` + `meta.closure_outputs`); the six benefit
projects with no WBS deliverable yet (M3, M4, W1, M5A, C1, A1) link to these declared outputs
(A2-F-20).

| Ref | Benefit | Project(s) | Real output(s) | Capability | Outcome | Objective | Baseline | Measured before transition |
|---|---|---|---|---|---|---|---|---|
| B1 | Auditable decisions | T18, T2 | `wbs:01a2005c-5973-782b-b582-e8934bde20b8`; `wbs:01a22405-291a-72f4-9829-d62d4702c217` | C-04 | O3 Every decision is auditable | decision ladder (rule -> laya -> generation -> human) | 0.15861 decisions per run at 2026-11-22T20:00:00+00:00 (count approval_decision / count run) | yes (enacted 2026-11-26T00:00:00+00:00) |
| B2 | Less bespoke tooling | T13 | `wbs:01a20277-8d10-702f-a975-4dd6469e7b1d` | C-08 | O4 Every tool is governed | versioned toolkit with a probe, binding and ledger | 18.0 tool_call rows at 2026-11-22T20:00:00+00:00 (count tool_call rows) | yes (enacted 2026-11-26T00:00:00+00:00) |
| B3 | Self-development | T6 | `wbs:01a22ba6-172b-734b-847a-669bf28f86ba` | C-09 | O5 The conveyor develops and operates itself | development projects under gates | 0.0 self-development runs at 2026-11-22T20:00:00+00:00 (T6 development project runs reaching live verification) | yes (enacted 2026-12-06T05:03:49+00:00) |
| B4 | Public collaboration | DESIGN-PUBLISH | `wbs:01a1ff3e-50d7-74e4-bf2c-5e866b75cc86` | C-02 | O6 The public can see and challenge the design | public repository and published outputs | 0.0 outside contributions at 2026-11-22T20:00:00+00:00 (merged PR authors outside the org) | yes (no transition enacted) |
| B5 | One model | T0 | `wbs:01a1ff47-4f70-70cd-add0-59feb9b25955` | C-04 | O1 One model, one store | one store and one action registry | 1.0 model stores at 2026-11-22T20:00:00+00:00 (the ownership matrix's one home) | yes (enacted 2026-11-26T00:00:00+00:00) |
| B6 | Predictable delivery | P0, T1 | `wbs:01a1fbb1-af67-7ef9-b1a4-4ea7cf35f8f7`, `wbs:01a1ff8a-b41e-739d-9398-1a910931746e` | C-01, C-20 | O2 Jobs, not code paths | programme plan and coverage instrument | 28.0 open register/coverage findings at 2026-11-22T20:00:00+00:00 (coverage.json vs seed/programme.json vs the published checklist at the W1 snapshot) | yes (enacted 2026-12-04T06:00:00+00:00) |
| B7 | Deliberated cross-department decisions | T19, T19F, T20 | `wbs:01a22409-6da8-70d9-abd5-9d4681a008a4`; `wbs:01a22872-790a-7458-bb0c-cdcfa4cfff33`; `wbs:01a26f28-ed8e-7c0e-a1d3-5f958eeecd58` | C-05, C-06 | O7 Meetings decide with the affected departments | decision ladder (rule -> laya -> generation -> human) | 0.0 meetings with a position per required department at 2026-11-24T23:59:59+00:00 (count of qualifying meetings before the T19F forum bindings went live; the only meeting at 2026-11-24 was T19's live-gate drill (01a20c8a-33ac-7f2a-b02f-0d2165ef05d5: 1 attendee, 0 positions), so the qualifying count is 0) | yes (enacted 2026-11-26T00:00:00+00:00) |
| B8 | Marketing and sales outcomes for product applications | M3, M4 | `M3:project-brief`, `M3:inception-analysis`, `M3:architecture-design`, `... (18 outputs)`; `M4:project-brief`, `M4:inception-analysis`, `M4:architecture-design`, `... (18 outputs)` | C-10, C-11 | O8 Marketing and sales run on governed runs | product applications acquire and convert customers through the conveyor | unmeasured — not measured - M1 names the stores and measure windows (BL-01 lead response time, BL-02 campaign-to-lead conversion, BL-03 manual touches per closed deal, BL-05 incident rate); no log, row or metered record has been read yet | n/a (unmeasured; no transition) |
| B9 | Website content authored and published through one governed path | W1 | `W1:project-brief`, `W1:inception-analysis`, `W1:architecture-design`, `... (18 outputs)` | C-15 | O9 Website content is authored, reviewed and published through one governed path | governed content publication into the shared website harness | 0.0 page specs published through the governed path at 2026-12-16T00:00:00+00:00 (site.inventory_list and the W1 publish records (site.plan|publish|publish_page) in the live record) | yes (no transition enacted) |
| B10 | Content production (text, stills, audio) usable in campaigns | M5A | `M5A:project-brief`, `M5A:inception-analysis`, `M5A:architecture-design`, `... (18 outputs)` | C-12 | O10 Content production is registered, metered and budgeted | product applications' content is produced through the conveyor's tool estate | 0.0 metered production runs (M1 BL-04) at 2026-12-16T00:00:00+00:00 (run_usage.cost_usd, inference_usage.report and billing.rollup over production runs) | yes (no transition enacted) |
| B11 | Configuration improvement measured before adoption | C1 | `C1:project-brief`, `C1:inception-analysis`, `C1:architecture-design`, `... (18 outputs)` | C-07 | O11 Configuration changes are measured and adopted on evidence | a measured improvement loop over the conveyor's own configuration | 0.0 standing configuration baselines at 2026-12-16T00:00:00+00:00 (C1's standing loop over benchmark_runs, evals, kata measurements and metrics at a pinned metric_threshold version) | yes (no transition enacted) |
| B12 | One governed integration boundary for the agent platform and its product application | A1 | `A1:project-brief`, `A1:evidence`, `A1:inception-analysis`, `... (18 outputs)` | C-17 | O12 The agent platform integrates through one governed boundary | one governed integration boundary between the agent platform and the conveyor | 0.0 recorded wiring report seams at 2026-12-16T00:00:00+00:00 (A1's wiring report and gate (scripts/ci/tests/agent_wiring.sh, the first tool grant and the live drill)) | yes (no transition enacted) |
| B-LOOP | The loop's operational improvement: from a failed deploy to a resolved incident with a promoted lesson | T12 | `wbs:01a22d2b-11b6-70d3-81ed-0582ec03a182` | C-09 | — | — | 10.0 hours at 2026-12-04T18:00:00+00:00 (the T12 plan's pre-transition reading; source docs/plans/T12/evidence.md) | yes (enacted 2026-12-04T18:33:40+00:00) |
| B8-LIVE-GEMBA | Enabling benefit: the Gemba Walk proves the action contract is UI-independent, so a future UI change is a client change and never a backend change. | GEMBA-WALK | `wbs:01a21bf7-a565-7651-9e56-a7e97f517338` | C-04 | — | — | 0.0 destinations with a passing spec at 2026-11-27T00:00:00+00:00 (scripts/build-walk-coverage.py --check and the committed record at 2026-11-27 (git_sha 10e6531): routes_total 56, registered 54, verified 0, routes_absent 2) | yes (enacted 2026-11-29T00:00:00+00:00) |

## B8 collision

The seed `B8` (Marketing and sales outcomes for product applications, M3 and M4) and the live
`B8` (the GEMBA-WALK enabling benefit, project GEMBA-WALK) share a reference. The map keeps both
meanings visibly separate — `B8` is the seed profile (M3/M4, baseline unmeasured) and
`B8-LIVE-GEMBA` is the live profile (`01a21af9-cfcd-73ab-8eff-39cab33f7525`, baseline 0 at
2026-11-27, 59 destinations with a passing spec at the latest reading). The live benefit id
`01a21af9-...` carries the M3/M4 links as well; the trace matrix assigns M3/M4 to the seed `B8`
and flags the re-label for A4 (findings A2-F-04).

## Baselines

Every measured baseline was taken before the transition's `enacted_at`:
B1 2026-11-22 <= 2026-11-26; B2/B5 2026-11-22 <= 2026-11-26; B3 2026-11-22 <= 2026-12-06;
B4 2026-11-22 (no transition enacted); B6 2026-11-22 <= 2026-12-04; B7 2026-11-24 <= 2026-11-26;
B-LOOP 2026-12-04T18:00 <= 2026-12-04T18:33:40; B8-LIVE-GEMBA 2026-11-27 <= 2026-11-29.
B9–B12 are baselined 2026-12-16 with no transition enacted; B8 (seed marketing) is unmeasured
until M1's BL-01…BL-05 stores are read.
