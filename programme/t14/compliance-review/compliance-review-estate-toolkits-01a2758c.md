---
document_id: "01a2758c-4479-76c9-874f-ed775d6f8034"
version: 1
title: "Compliance Review — Estate toolkits"
project: "T14"
unit: "artefact:T14:compliance-review:a25b9b8ee860df82"
category: "compliance-review"
published_at: "2026-12-14T17:36:35.237065+00:00"
---

# Compliance Review — Estate toolkits

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a2239f-6915-717e-9a8e-37d19014feed",
      "created_at": "2026-11-28T19:28:15.962463+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T14.toml",
        "closure_review": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T14.toml",
        "open_item": "scientific_processor \u2014 (b), not evidenced",
        "receipts": "docs/evidence/t14/live/2026-11-26/",
        "sha": "3002465df4322cb3300080ba9ee5a81341c755ae",
        "tests": "crates/actions/tests/t14_live_receipts.rs, estate_toolkits.rs, tool_platform.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T19:28:15.962463+00:00",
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
      "contract_id": "01a2239f-6915-717e-9a8e-37d19014feed",
      "created_at": "2026-11-28T19:28:15.962463+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T14.toml",
        "closure_review": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T14.toml",
        "open_item": "scientific_processor \u2014 (b), not evidenced",
        "receipts": "docs/evidence/t14/live/2026-11-26/",
        "sha": "3002465df4322cb3300080ba9ee5a81341c755ae",
        "tests": "crates/actions/tests/t14_live_receipts.rs, estate_toolkits.rs, tool_platform.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T19:28:15.962463+00:00",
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
      "contract_id": "01a2239f-6915-717e-9a8e-37d19014feed",
      "created_at": "2026-11-28T19:28:15.962463+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T14.toml",
        "closure_review": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T14.toml",
        "open_item": "scientific_processor \u2014 (b), not evidenced",
        "receipts": "docs/evidence/t14/live/2026-11-26/",
        "sha": "3002465df4322cb3300080ba9ee5a81341c755ae",
        "tests": "crates/actions/tests/t14_live_receipts.rs, estate_toolkits.rs, tool_platform.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T19:28:15.962463+00:00",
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
      "contract_id": "01a2239f-6915-717e-9a8e-37d19014feed",
      "created_at": "2026-11-28T19:28:15.962463+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T14.toml",
        "closure_review": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T14.toml",
        "open_item": "scientific_processor \u2014 (b), not evidenced",
        "receipts": "docs/evidence/t14/live/2026-11-26/",
        "sha": "3002465df4322cb3300080ba9ee5a81341c755ae",
        "tests": "crates/actions/tests/t14_live_receipts.rs, estate_toolkits.rs, tool_platform.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T19:28:15.962463+00:00",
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
      "decision": "consistent",
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a223a1-31bc-7792-8cb2-b6e6f29ee4df: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a2239f-6915-717e-9a8e-37d19014feed",
      "created_at": "2026-11-28T19:28:15.962463+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T14.toml",
        "closure_review": "01a21ca3-bfd4-739f-828d-4972d2b801ea",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/T14.toml",
        "open_item": "scientific_processor \u2014 (b), not evidenced",
        "receipts": "docs/evidence/t14/live/2026-11-26/",
        "sha": "3002465df4322cb3300080ba9ee5a81341c755ae",
        "tests": "crates/actions/tests/t14_live_receipts.rs, estate_toolkits.rs, tool_platform.rs"
      },
      "findings": "This retrospective Phase-G review records the level consistent for the delivery contract this rework requests, under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record was measured at the 2026-11-27 closure: four published toolkits (coding, speech, transcription, image_gen), five published tools, 28 tool_call rows, and the gate's probe, zero-use and outage clauses passing on the checked-in receipts under docs/evidence/t14/live/2026-11-26/. The scientific_processor clause is not evidenced \u2014 the live catalogue has no processor row and #560 delivered the scientific toolkit as a draft \u2014 and the closure carries it as open item 1 with its owner and next step, recorded and not waived. The level is consistent rather than compliant for that reason: the record supports the contract's delivery model and three of the four gate clauses, and the deviation is named rather than cured.",
      "id": "01a223a1-31bc-7792-8cb2-b6e6f29ee4df",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
      "reviewed_at": "2026-11-28T19:28:15.962463+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T19:28:15.962463+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
