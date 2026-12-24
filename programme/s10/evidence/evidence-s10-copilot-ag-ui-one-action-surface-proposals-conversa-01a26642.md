---
document_id: "01a26642-d6e9-77e1-ad28-0f9abb365b9d"
version: 1
title: "Evidence — S10 Copilot / AG-UI — one action surface, proposals, conversations"
project: "S10"
unit: "S10"
category: "evidence"
published_at: "2026-12-11T18:13:22.720824+00:00"
---

# Evidence — S10 Copilot / AG-UI (retrospective, 2026-11-27)

## Claim

S10 delivers the copilot's one action surface. A scripted session opens a conversation and runs a read tool; a must-decide tool call becomes one pending `approval(kind='copilot.action')` with zero invocations; an authorised decision executes the action once and the second decision changes nothing; a reconnect replays the turn once; a low-scope principal sees the same omitted tools on `/api/copilot/actions` and `/mcp`; an unavailable router fails the turn with zero tool invocations; and every mutating operation resolves to an action or the declared `copilot.chat` exemption.

## Evidence

`crates/api/tests/copilot_session.rs` runs the read-tool session. `copilot_surface.rs` asserts the two surfaces are the same set, that a low-scope principal omits the tool, and that the known omitted name is `403 action-forbidden` on HTTP and an `isError` tool result on `/mcp`. `copilot_proposal.rs` asserts one pending approval with no invocation and the per-turn unique index. `copilot_approve.rs` asserts one invocation after approval and no second effect. `copilot_destructive.rs` asserts the recorded target, the rejected proposal and the foreign-approval refusal. `copilot_crash_replay.rs`, `copilot_replay.rs` and `copilot_reap.rs` cover replay and interruption. `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary. `copilot_identity.rs` is the S16 W7 recipe identity and ledger proof. `agui_parity.rs` pins the eight golden frames. `crates/actions/tests/copilot_coverage.rs` is the coverage gate, including the secret-redaction projection test.

## Verification

The plan's gate commands are `cargo test -p conveyor-api --test copilot_session --test copilot_surface --test copilot_replay --test copilot_turn`, `cargo test -p conveyor-api --test copilot_proposal --test copilot_approve --test copilot_reap --test agui_parity`, and `cargo test -p conveyor-actions --test copilot_coverage`, followed by clippy on the workspace. This retrospective pack does not claim a fresh local compile or test run; the repository's preflight and the PR's CI are the compile-and-run gate, and the content checker verifies the pack against the pinned snapshot. The pre-pack receipt is `docs/evidence/rework/S10.json` and is red on lifecycle checks; the pack supplies the missing set.

## Links

The plan is `docs/plans/slices/S10-copilot-ag-ui.md`; the migration is `migrations/0018_copilot.sql`; the modules are `crates/actions/src/agent_surface.rs`, `crates/api/src/copilot/turns.rs`, `crates/api/src/copilot/proposal.rs`, `crates/api/src/copilot/agui.rs`, `crates/store/src/copilot.rs` and `crates/actions/src/integrations/inference.rs`. The record's manifest is `acceptance/programme/S10.toml`; its PI cadence, PI plan and PI objectives checks are the programme-level records it reads, and the tranche-6 review is the closure forum.

## Gap

No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work. The AG-UI adapter's live consumer is not proven by the golden-frame suite and stays an open risk. The plan's `0011_copilot.sql` and `crates/store/src/jobs/kind/copilot.rs` paths do not exist in the tree; the built migration is 0018 and the sweeps live in `crates/store/src/schedule.rs`. The identity suites are S16 W7 work carried under the copilot prefix and are not re-scoped to S10. No other gap is claimed closed.
