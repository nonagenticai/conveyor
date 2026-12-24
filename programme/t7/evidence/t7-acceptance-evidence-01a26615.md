---
document_id: "01a26615-b12a-7005-a206-1dd52066610a"
version: 1
title: "T7 — Acceptance evidence"
project: "T7"
unit: "T7"
category: "evidence"
published_at: "2026-12-11T17:58:23.977580+00:00"
---

# Evidence — T7 Operations (retrospective, 2026-11-27)

## Claim

T7 is built and its acceptance is proven by `acceptance/programme/T7.toml`: an incident is triaged, mitigated through an approved write, postmortemed and resolved; a destructive ops action without the tenant's approvals is refused; restart, scale, rollback and flag-flip are callable; and a one-decision or no-dry-run ops call is refused.

## Evidence

The evidence is docs/evidence/record/evidence/T7-acceptance.md (31 tests, 2026-11-24, the clause map), PRs #438 and #434, the two fixes at ca155fada (the dual-control/dry-run gate and the no-action mitigation) and their tests in destructive_gate.rs, ops.rs and ops_write.rs. The fresh receipt verifies 17 checks green at the snapshot.

## Verification

Verification is `verify-project.py --project T7` at a fresh snapshot: 17 checks plus the gate and closure review, 0 failures. The executed commands are the operations suite named in T7-acceptance.md; the live cluster script is deploy-bound and is not claimed. The findings ledger verifies with scripts/verify-findings.py (200 findings, 185 resolved).

## Links

The links are the SPEC_V2 §12 T7 row, the acceptance manifest, the seven A–D artefacts and the index, the delivery contract, the Phase-G review and the closure review. The delivery is #78/PR #438 and #434; the fixes are ca155fada.

## Gap

The gap is the live cluster proof: scripts/ops-live-proof.sh did not run because the operator CLI is absent and the deployed image predated the lane. The deployed image must carry ca155fada before a live proof can claim the dual-control and no-action behaviour. The residual v1-u5-copilot-gate-quorum finding remains S10's.
