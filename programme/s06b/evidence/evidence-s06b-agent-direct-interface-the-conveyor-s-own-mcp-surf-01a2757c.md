---
document_id: "01a2757c-523f-74bf-a4ac-29ee9ab023e4"
version: 1
title: "Evidence — S06b Agent direct interface — the conveyor's own MCP surface"
project: "S06b"
unit: "S06b"
category: "evidence"
published_at: "2026-12-14T17:02:39.134745+00:00"
---

# Evidence — S06b Agent Direct Interface (retrospective, 2026-11-27)

## Claim

S06b delivers the conveyor's own `/mcp` as the agent interface. One real agent task creates a project, reads its progress, answers an approval and closes the project; the decision records `decided_by_kind='agent'`; no component called `nonagenticai_mcp_server` is in the path; and every tool carries `_meta.operation`.

## Evidence

`crates/api/tests/mcp_agent.rs` runs the whole task over the real HTTP surface as a licence principal and prints the S06B-RECEIPT quoted in `docs/evidence/S06b-agent-task.md`: the agent's tool count, the project id, a non-null run id, one approval with `allowed_decisions`, the decision `approve` and `decided_by_kind='agent'` with `via.channel='mcp'`. `crates/actions/tests/mcp_meta.rs` asserts every registered action's tool carries its operation key. The machine-authenticator tests cover the JWT-shape rule, the tenant isolation and the cache refusal.

## Verification

The commands are `cargo test -p conveyor-api --test mcp_agent one_licence_principal_task -- --nocapture`, `cargo test -p conveyor-actions --test mcp_meta`, `cargo test -p conveyor-api --test approval_dual` and `cargo test -p conveyor-auth machine`. The receipt for this pack is `docs/evidence/rework/S06b.json`, green on `acceptance/programme/S06b.toml` at the pinned snapshot; the compiled checks are the repository's preflight and the PR's CI.

## Links

The plan is `docs/plans/slices/S06b-agent-direct-interface.md`; the evidence file is `docs/evidence/S06b-agent-task.md`; the approval dual-control suite is `crates/api/tests/approval_dual.rs`; the channel policy is `crates/actions/src/channel.rs`. The record carries the project's PI cadence, PI plan, objectives and the tranche-6 review.

## Gap

The agent's own `mcp-import` is not executed in this repository, and the deployed agent-app task is not run here; both are S14's gate, recorded as deferred. The S06a retirement is a recorded supersession whose receipt depends on this project's receipt being green; that order is deliberate. No other gap is claimed closed.
