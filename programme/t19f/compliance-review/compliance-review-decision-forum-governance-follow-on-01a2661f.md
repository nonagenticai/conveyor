---
document_id: "01a2661f-cbac-749d-9e20-c59d1d130992"
version: 1
title: "Compliance Review — Decision-forum governance (follow-on)"
project: "T19F"
unit: "artefact:T19F:compliance-review:62b811a27a414ebd"
category: "compliance-review"
published_at: "2026-12-11T18:02:56.476366+00:00"
---

# Compliance Review — Decision-forum governance (follow-on)

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a210bd-ba25-78c1-a363-3eea5aa71335",
      "created_at": "2026-11-25T03:27:11.515312+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the statement_of_architecture_work",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-3a02-75f3-b39d-5309d7a2cd92",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:11.515312+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:11.515312+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "created_at": "2026-11-25T03:27:16.632283+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the delivery_contract",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-4ded-728e-96ba-d4805b5f9b29",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:16.632283+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:16.632283+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "created_at": "2026-11-29T17:55:56.09112+00:00",
      "evidence": {
        "authoring_suite": "crates/api/tests/meetings_authoring.rs",
        "binding_suite": "crates/api/tests/meetings_binding.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "live_gate": "docs/evidence/t19f/live-gate-check.txt",
        "manifest": "acceptance/programme/T19F.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:55:56.09112+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a210bd-ba25-78c1-a363-3eea5aa71335",
      "created_at": "2026-11-25T03:27:11.515312+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the statement_of_architecture_work",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-3a02-75f3-b39d-5309d7a2cd92",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:11.515312+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:11.515312+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "created_at": "2026-11-25T03:27:16.632283+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the delivery_contract",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-4ded-728e-96ba-d4805b5f9b29",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:16.632283+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:16.632283+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "created_at": "2026-11-29T17:55:56.09112+00:00",
      "evidence": {
        "authoring_suite": "crates/api/tests/meetings_authoring.rs",
        "binding_suite": "crates/api/tests/meetings_binding.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "live_gate": "docs/evidence/t19f/live-gate-check.txt",
        "manifest": "acceptance/programme/T19F.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:55:56.09112+00:00",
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
  "count": 3,
  "rows": [
    {
      "contract_id": "01a210bd-ba25-78c1-a363-3eea5aa71335",
      "created_at": "2026-11-25T03:27:11.515312+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the statement_of_architecture_work",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-3a02-75f3-b39d-5309d7a2cd92",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:11.515312+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:11.515312+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "created_at": "2026-11-25T03:27:16.632283+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the delivery_contract",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-4ded-728e-96ba-d4805b5f9b29",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:16.632283+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:16.632283+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "created_at": "2026-11-29T17:55:56.09112+00:00",
      "evidence": {
        "authoring_suite": "crates/api/tests/meetings_authoring.rs",
        "binding_suite": "crates/api/tests/meetings_binding.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "live_gate": "docs/evidence/t19f/live-gate-check.txt",
        "manifest": "acceptance/programme/T19F.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:55:56.09112+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a210bd-ba25-78c1-a363-3eea5aa71335",
      "created_at": "2026-11-25T03:27:11.515312+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the statement_of_architecture_work",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-3a02-75f3-b39d-5309d7a2cd92",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:11.515312+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:11.515312+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "created_at": "2026-11-25T03:27:16.632283+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the delivery_contract",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-4ded-728e-96ba-d4805b5f9b29",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:16.632283+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:16.632283+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "created_at": "2026-11-29T17:55:56.09112+00:00",
      "evidence": {
        "authoring_suite": "crates/api/tests/meetings_authoring.rs",
        "binding_suite": "crates/api/tests/meetings_binding.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "live_gate": "docs/evidence/t19f/live-gate-check.txt",
        "manifest": "acceptance/programme/T19F.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:55:56.09112+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22873-044b-71e1-8afd-d3801ab46a6d: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
    }
  ],
  "source": "computed:governing_review"
}
```

```json
{
  "category": "compliance-review",
  "count": 3,
  "rows": [
    {
      "contract_id": "01a210bd-ba25-78c1-a363-3eea5aa71335",
      "created_at": "2026-11-25T03:27:11.515312+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the statement_of_architecture_work",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-3a02-75f3-b39d-5309d7a2cd92",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:11.515312+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:11.515312+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210bd-f408-778a-b67e-9b6cf36ca62a",
      "created_at": "2026-11-25T03:27:16.632283+00:00",
      "evidence": {
        "basis": "T19F's live gate and published evidence against the delivery_contract",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"
      },
      "findings": [],
      "id": "01a210be-4ded-728e-96ba-d4805b5f9b29",
      "level": "conformant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-25T03:27:16.632283+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-25T03:27:16.632283+00:00",
      "version": 1
    },
    {
      "contract_id": "01a210c8-7ea8-7dc9-8104-700ecfe2905b",
      "created_at": "2026-11-29T17:55:56.09112+00:00",
      "evidence": {
        "authoring_suite": "crates/api/tests/meetings_authoring.rs",
        "binding_suite": "crates/api/tests/meetings_binding.rs",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "live_gate": "docs/evidence/t19f/live-gate-check.txt",
        "manifest": "acceptance/programme/T19F.toml",
        "sha": "980975503e399146d3a3b608d6f51592cc332189"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3. The capability was delivered through #682\u2013#684 and re-read at the 2026-11-27 snapshot: the policy authoring route writes immutable versions while a pinned meeting resolves v1; the board sitting decides through T19's arithmetic with per-seat via='meeting' rows; the cadence materialises one meeting; and the direct path is unchanged. The contemporaneous MSP/TOGAF/SAFe documents exist under docs/plans/T19F/, so this pack supplies the programme-record lifecycle set rather than substituting for the delivery's own documentation. The live gate's approval lookup paging fragility is recorded as T19F-R1 and fixed before the receipt is cited; the project stays active because its own plan defers closure to the tranche-6 review.",
      "id": "01a22873-044b-71e1-8afd-d3801ab46a6d",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
      "reviewed_at": "2026-11-29T17:55:56.09112+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T17:55:56.09112+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
