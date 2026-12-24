---
document_id: "01a2661f-46a6-70a0-a09d-5381c2cf1913"
version: 1
title: "Closure review — S06b (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:02:41.643027+00:00"
---

# Closure Review — S06b Agent Direct Interface (retrospective, 2026-11-27)

## Outcome vs acceptance

The outcome is an agent operating the conveyor over `/mcp` with an attributable decision. Against the plan's §7 properties, the local proof covers the tool key, the machine-auth isolation, the JWT-shape rule, attribution, escalation and the end-to-end task; the importer check and the deployed run are S14's and are recorded as deferred rather than met. The retrospective level is compliant for the record set because the pack supplies the lifecycle and the receipt is green on every check the manifest can run.

## Evidence

The evidence is `crates/api/tests/mcp_agent.rs` and `crates/actions/tests/mcp_meta.rs`, the S06B-RECEIPT in `docs/evidence/S06b-agent-task.md`, the receipt `docs/evidence/rework/S06b.json` at the pinned snapshot, and the seventeen checks in `acceptance/programme/S06b.toml`. The Phase-G review records the same set and names the deferred items explicitly.

## Open items

The deployed agent-app task and the agent's importer check are S14's gate. The licences service's availability risk and the token-hash cache's blast radius stay registered as S06b-R2. The S06a retirement receipt depends on this receipt being green, and it is produced after this one on the same snapshot, so the ordering is recorded and not circular.

## Decision

The project is closed. The closure is taken by an approver other than the requester under the standing delegation, the closure review is recorded in the same pack, and the tranche-6 review is the forum that accepts it. No waiver is claimed, and no check in the manifest is weakened to reach this decision.
