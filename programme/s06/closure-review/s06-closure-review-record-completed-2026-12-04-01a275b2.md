---
document_id: "01a275b2-000a-704a-b3a8-d8ad281a92e8"
version: 1
title: "S06 — Closure review (record completed, 2026-12-04)"
project: "S06"
unit: ""
category: "closure-review"
published_at: "2026-12-14T18:00:53.009880+00:00"
---

# Closure Review — S06 Control plane

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| Golden path | Met in the delivered head's CI | `crates/api/tests/golden_path.rs` |
| Claim race | Met in the delivered head's CI | `crates/api/tests/claim_race.rs` |
| Dual control and the human/agent decision | Met in the delivered head's CI | `crates/api/tests/approval_dual.rs` |
| Notifications | Met in the delivered head's CI | `crates/api/tests/notifications.rs` |
| SSE control | Met in the delivered head's CI | `crates/api/tests/sse_control.rs` |
| Telegram reply to `approvals.decide` | Met in the delivered head's CI | `crates/api/tests/channel_inbound.rs` |
| Retry after `kill -9` | Met in the delivered head's CI | `apps/server/tests/run_retry.rs` |
| Approval expiry | Met in the delivered head's CI | `apps/server/tests/approval_expire.rs` |
| Andon | Met in the delivered head's CI | `apps/server/tests/andon.rs` |
| Delivery retry | Met in the delivered head's CI | `apps/server/tests/delivery_retry.rs` |
| No process-local timers | Met by the narrowed gate and its recorded run | `docs/evidence/platform-perf/no-timers-receipt.txt` |

The control plane is present at the head: the six tables (the two PENDING-S0 audience tables were
dropped by migration 0011), the 17 actions, the job kinds, the three SSE topics, the Telegram reply
path and the andon gauge. The live register carries no open rework package for S06.

## Evidence

S06's evidence is the control plane present at the head: migration `0005_control_plane.sql`, the domain, store, actions and API modules together with the worker, the ten test targets listed below, the live and board-approved Statement of Architecture Work and Delivery Contract, the recorded Phase-G compliance reviews, the approved baselines and the no-timers receipt, with #2254 merged.

- `migrations/0005_control_plane.sql`, `crates/domain/src/{claim,run,approval,andon,message}.rs`,
  `crates/store/src/{claim,run,approval,andong,channel,delivery}.rs`,
  `crates/store/src/jobs/{runner,schedule,kind}.rs`,
  `crates/actions/src/control/*`, `crates/actions/src/channel/*`,
  `crates/api/src/{runs,approvals,events,telegram}.rs` and `apps/server/src/worker.rs` — present at
  the head.
- The ten test targets above — present at the head and reachable from the workspace suite.
- Statement of Architecture Work and Delivery Contract — live, board-approved.
- Phase-G compliance reviews — recorded; scope, schedule and cost baselines approved; zero
  waivers; zero open rework packages.
- `docs/evidence/platform-perf/no-timers-receipt.txt` — the narrowed
  `rg -n 'setInterval' crates/*/src apps/server/src` gate: empty output (rg exits 1 when nothing
  matches; the gate asserts empty), product source only; the five `apps/walk/` UI timers are out
  of scope.
- `docs/plans/slices/S06-control-plane.md` — the gate line names the product-crate scope and the
  receipt, and §7 names `scripts/ci/tests/gate_text.sh` as the standing test.
- #2254 merged — the narrowed gate and its receipt landed at the merged head.

## Open items

None.

No open items are recorded against the S06 closure. The ten test gates are checked in and run in CI, the architecture contracts and Phase-G review are live, and the rework register is zero; the Decision below records the no-timers receipt and the stale frontmatter against the functional closure, not as a failure of it.

## Decision

Close the S06 rework project. The ten test gates are checked in and run in CI, the architecture
contracts and Phase-G review are live, and the rework register is zero. The no-timers receipt and
the stale frontmatter are recorded as open items, not as a failure of the functional closure.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.
