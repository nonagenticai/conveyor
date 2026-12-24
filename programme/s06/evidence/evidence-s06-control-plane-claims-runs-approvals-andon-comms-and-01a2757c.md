---
document_id: "01a2757c-4fd8-728c-b604-a121cc5fd8b9"
version: 1
title: "Evidence — S06 Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "S06"
category: "evidence"
published_at: "2026-12-14T17:02:38.992437+00:00"
---

# Evidence — S06 Control Plane (retrospective, 2026-11-27)

## Claim

S06 is the control-plane slice of the conveyor — six tables, 17 actions, 17 events, three SSE topics, Telegram in/out and the andon gauge — and the record claims it built, but at the 2026-11-27 snapshot the project is active with no Phase-G review and no run of the seven gate properties; this rework reconstructs the lifecycle record and records the level non_conformant rather than claiming a pass.

## Evidence

- **Project row:** 01a1d039-0d2a-7007-bcd8-29bb24f36b54, key S06, status active, version 10; meta adm_phase G, plateau delivery, track v1, tranche 5, viability rework, measured_status built, plan_status planned, issues #4 open and #604 closed, expected_outputs [project-brief, evidence], closure_outputs [].
- **Tranche:** tranche 5 (01a1e9e0-fe45-77e0-993a-d571fecc5ec1), state authorised, version 2, authorised at 2026-11-28T21:46:39Z by review 01a2241f-e3dd-7079-b4c6-40cbed252f8b; entry criteria require the tranche-4 review to decide continue.
- **Planning:** PI plan 01a22214-1814-720d-8dc7-f4ea5caef122, PI objectives 01a22214-2be9-72dd-8c21-0738c1dfb44f, cadence 01a22213-eb3e-7446-a435-853a6784c02b, refinement 01a22214-01a1-7e17-b901-c08d4b6964e4 (WSJF 9/13/8/6); the PI approval row is not citable in this snapshot.
- **Publication:** the project's only document is the published evidence page 01a1e687-0674-7371-902f-58c7376b113f, published 2026-11-16T22:42:53Z, titled 'Evidence — S06 Control plane — claims, runs, approvals, andon, comms and notifications'.
- **Plan content:** six tables of §2.6, 17 actions, 17 event types, the SSE topics run:{id}, approval:{id} and tenant, the Telegram reply path and the seven gate properties a–g in §7.
- **Gap in the record:** no charter, Statement of Architecture Work, delivery contract, Phase A–D set, Phase-G review, gate receipt or closure review exists for S06, and issues #4 and #604 remain the honest state of the boundary and the approval test.

## Verification

An independent reader can repeat the record checks through the acceptance instrument `acceptance/programme/S06.toml` and the plan §7 gate: `docker compose up -d db`; `cargo run -p conveyor-server -- migrate`; serve on [redacted-ip]:8930 and never port 8000; run `cargo test -p conveyor-api --test golden_path --test claim_race --test approval_dual --test notifications --test sse_control --test channel_inbound` and `cargo test -p conveyor-server --test run_retry --test approval_expire --test andon --test delivery_retry`; assert `rg -n 'setInterval' crates apps` is empty. The compile/test verdict comes from the repository's GitHub-hosted preflight, not local compilation. This rework's write is checked by `scripts/rework-content-check.py` before `scripts/rework-project.py` runs it.

## Links

- Plan: `docs/plans/slices/S06-control-plane.md`
- Acceptance instrument: `acceptance/programme/S06.toml`
- Project: 01a1d039-0d2a-7007-bcd8-29bb24f36b54
- Tranche 5: 01a1e9e0-fe45-77e0-993a-d571fecc5ec1; authorising review: 01a2241f-e3dd-7079-b4c6-40cbed252f8b
- PI plan: 01a22214-1814-720d-8dc7-f4ea5caef122; refinement: 01a22214-01a1-7e17-b901-c08d4b6964e4
- Published evidence page: 01a1e687-0674-7371-902f-58c7376b113f
- Standing delegation: 01a1fb9f-ac2d-732d-b274-1079be3dd2b3
- Issues: #4 open; #604 closed

## Gap

- No recorded run of the seven gate properties: golden path, dual control, retry, andon, delivery retry, no timers and human versus agent are defined in plan §7 but not evidenced in the snapshot.
- No contemporaneous charter, Statement of Architecture Work, delivery contract, Phase A–D artefacts, Phase-G review, gate receipt or closure review existed; this set is retrospective and does not attest contemporaneous intent.
- Issue #4 is open: the one shared decision boundary and the Telegram sender identity are unresolved.
- Issue #604 is closed but records the multicast approval test timing out at 10 s under full-suite load; the flakiness is re-tested, not assumed fixed.
- The plan frontmatter is status: planned while the project meta says measured_status: built; the two are not reconciled.
- audience and audience_member are PENDING-S0; the signed mcp transport is S06a, project_request.timeout is S07 and the UI is S12, so none of them is proved by this rework.
