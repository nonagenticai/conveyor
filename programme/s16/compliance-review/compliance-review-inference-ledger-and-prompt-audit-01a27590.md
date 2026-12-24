---
document_id: "01a27590-f68c-70df-a382-e29f84e146d9"
version: 1
title: "Compliance Review — Inference ledger and prompt audit"
project: "S16"
unit: "artefact:S16:compliance-review:2d589f372d7d1c14"
category: "compliance-review"
published_at: "2026-12-14T17:38:01.312025+00:00"
---

# Compliance Review — Inference ledger and prompt audit

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "created_at": "2026-11-29T20:58:22.253147+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S16.toml",
        "receipt": "docs/evidence/rework/S16.json",
        "resolver_suite": "crates/store/tests/inference_cache.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/actions/tests/inference_live.rs",
        "suite": "crates/actions/tests/inference_capture.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:58:22.253147+00:00",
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
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "created_at": "2026-11-29T20:58:22.253147+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S16.toml",
        "receipt": "docs/evidence/rework/S16.json",
        "resolver_suite": "crates/store/tests/inference_cache.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/actions/tests/inference_live.rs",
        "suite": "crates/actions/tests/inference_capture.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:58:22.253147+00:00",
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
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "created_at": "2026-11-29T20:58:22.253147+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S16.toml",
        "receipt": "docs/evidence/rework/S16.json",
        "resolver_suite": "crates/store/tests/inference_cache.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/actions/tests/inference_live.rs",
        "suite": "crates/actions/tests/inference_capture.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:58:22.253147+00:00",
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
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "created_at": "2026-11-29T20:58:22.253147+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S16.toml",
        "receipt": "docs/evidence/rework/S16.json",
        "resolver_suite": "crates/store/tests/inference_cache.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/actions/tests/inference_live.rs",
        "suite": "crates/actions/tests/inference_capture.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:58:22.253147+00:00",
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
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "kind": "governing_review",
      "level": "compliant",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a2291a-0ac1-7df8-b98e-d1ae634e9c88: compliant governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22918-c94c-7482-8b30-7d76830d5037",
      "created_at": "2026-11-29T20:58:22.253147+00:00",
      "evidence": {
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S16.toml",
        "receipt": "docs/evidence/rework/S16.json",
        "resolver_suite": "crates/store/tests/inference_cache.rs",
        "sha": "cda09a8c6ea20ce44ced0b4a9795394df91a7c72",
        "start_suite": "crates/actions/tests/inference_live.rs",
        "suite": "crates/actions/tests/inference_capture.rs"
      },
      "findings": "This retrospective Phase-G review records the level compliant for the record set it assesses under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The 2026-11-09 build was measured and re-read at the 2026-11-28 snapshot: the three tables exist with row-level security forced, the capture is the engine's single seam, the audit is a bounded procedure and the report groups by prompt sha. No contemporaneous lifecycle review or contract exists, and that absence is carried as the project's open record item rather than as non-conformance, because the pack supplies the set and the receipt is green on the fixed checks. The live-router rehearsal remains unproved and is recorded as deferred, not as met.",
      "id": "01a2291a-0ac1-7df8-b98e-d1ae634e9c88",
      "level": "compliant",
      "outcome": null,
      "project_id": "01a1d039-0d30-72a1-9bba-29fadf6170cf",
      "reviewed_at": "2026-11-29T20:58:22.253147+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-29T20:58:22.253147+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
