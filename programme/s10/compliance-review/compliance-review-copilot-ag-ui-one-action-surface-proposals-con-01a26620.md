---
document_id: "01a26620-6b12-77ff-8e97-562c9fbf7967"
version: 1
title: "Compliance Review — Copilot / AG-UI — one action surface, proposals, conversations"
project: "S10"
unit: "artefact:S10:compliance-review:bcf5fb121a90552d"
category: "compliance-review"
published_at: "2026-12-11T18:03:13.572863+00:00"
---

# Compliance Review — Copilot / AG-UI — one action surface, proposals, conversations

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "created_at": "2026-11-29T17:45:37.726998+00:00",
      "evidence": {
        "agui_suite": "crates/api/tests/agui_parity.rs",
        "approval_suite": "crates/api/tests/copilot_approve.rs",
        "coverage_suite": "crates/actions/tests/copilot_coverage.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S10.toml",
        "proposal_suite": "crates/api/tests/copilot_proposal.rs",
        "session_suite": "crates/api/tests/copilot_session.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "surface_suite": "crates/api/tests/copilot_surface.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:45:37.726998+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "created_at": "2026-11-29T17:45:37.726998+00:00",
      "evidence": {
        "agui_suite": "crates/api/tests/agui_parity.rs",
        "approval_suite": "crates/api/tests/copilot_approve.rs",
        "coverage_suite": "crates/actions/tests/copilot_coverage.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S10.toml",
        "proposal_suite": "crates/api/tests/copilot_proposal.rs",
        "session_suite": "crates/api/tests/copilot_session.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "surface_suite": "crates/api/tests/copilot_surface.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:45:37.726998+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Findings

The evidence for each finding, against the contract.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "created_at": "2026-11-29T17:45:37.726998+00:00",
      "evidence": {
        "agui_suite": "crates/api/tests/agui_parity.rs",
        "approval_suite": "crates/api/tests/copilot_approve.rs",
        "coverage_suite": "crates/actions/tests/copilot_coverage.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S10.toml",
        "proposal_suite": "crates/api/tests/copilot_proposal.rs",
        "session_suite": "crates/api/tests/copilot_session.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "surface_suite": "crates/api/tests/copilot_surface.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:45:37.726998+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "created_at": "2026-11-29T17:45:37.726998+00:00",
      "evidence": {
        "agui_suite": "crates/api/tests/agui_parity.rs",
        "approval_suite": "crates/api/tests/copilot_approve.rs",
        "coverage_suite": "crates/actions/tests/copilot_coverage.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S10.toml",
        "proposal_suite": "crates/api/tests/copilot_proposal.rs",
        "session_suite": "crates/api/tests/copilot_session.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "surface_suite": "crates/api/tests/copilot_surface.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:45:37.726998+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

## Waivers

Each accepted deviation with its owner, reason, cost, risk and reassessment date.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "kind": "waiver_status",
      "title": "None recorded \u2014 0 waivers for this project",
      "waivers": 0
    }
  ],
  "source": "computed:waiver_status"
}
```

## Decision

The outcome and the conditions that attach to it.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "conditions": "none recorded",
      "decision": "compliant",
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22869-94c4-7c47-9aa3-31df56ac1c45: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22868-54d9-7c47-be1a-588ebd312a1e",
      "created_at": "2026-11-29T17:45:37.726998+00:00",
      "evidence": {
        "agui_suite": "crates/api/tests/agui_parity.rs",
        "approval_suite": "crates/api/tests/copilot_approve.rs",
        "coverage_suite": "crates/actions/tests/copilot_coverage.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S10.toml",
        "proposal_suite": "crates/api/tests/copilot_proposal.rs",
        "session_suite": "crates/api/tests/copilot_session.rs",
        "sha": "980975503e399146d3a3b608d6f51592cc332189",
        "surface_suite": "crates/api/tests/copilot_surface.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was measured and re-read at the 2026-11-27 snapshot: the action projection is a query over `ActionSpec` and `copilot_surface.rs` asserts equality with `/mcp` `tools/list`; a must-decide call becomes one pending approval with zero invocations in `copilot_proposal.rs`; `copilot_approve.rs` shows the approval gates execution and a second decision changes nothing; `copilot_destructive.rs` binds the approval target; `copilot_crash_replay.rs` and `copilot_replay.rs` cover exactly-once replay; `copilot_reap.rs` interrupts a stale streaming turn; `copilot_turn.rs`, `copilot_retry.rs`, `copilot_rounds.rs`, `copilot_truncated.rs` and `copilot_bad_args.rs` cover the fail-closed model boundary; `copilot_coverage.rs` is the coverage gate; `copilot_identity.rs` records the S16 W7 recipe identity and ledger; and `agui_parity.rs` pins the eight AG-UI frames. The pre-pack receipt `docs/evidence/rework/S10.json` is red because no lifecycle set existed, and this pack is the repair rather than a claim that the receipt was green. No deployed copilot, chat UI or production router run is claimed; those are S12 and S14 work and are recorded as deferred. The stale plan paths and the module-header contradiction are carried as open issue rows, not waived.",
      "id": "01a22869-94c4-7c47-9aa3-31df56ac1c45",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d2d-787e-853e-fef542ec8815",
      "reviewed_at": "2026-11-29T17:45:37.726998+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:45:37.726998+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
