---
document_id: "01a26619-d25b-7328-886a-677ec5b16930"
version: 1
title: "Compliance Review — SOP, RDF/OWL and process-document ingestion"
project: "T16"
unit: "artefact:T16:compliance-review:351461dd93e53c86"
category: "compliance-review"
published_at: "2026-12-11T18:00:15.993605+00:00"
---

# Compliance Review — SOP, RDF/OWL and process-document ingestion

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "created_at": "2026-11-28T21:13:21.803502+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "01a22212-bfc8-7e03-9369-a979b5db3947",
          "01a22212-dc6e-7ddc-a3da-56bddcbdbcd1",
          "01a22212-f6ff-7b22-b2da-39fce0615573",
          "01a22213-11cf-7d68-bd9f-5f63486541e8",
          "01a22213-2d11-7a71-abe8-aa099196cb1c",
          "01a22213-4746-783f-8ad7-a4e2f6fc0bd1",
          "01a22213-6220-7dd4-971c-18664a9bbe89"
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "01a22212-4c27-7b38-bb6b-b49f6312ad9d",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "contract": "requested by this retrospective under the standing delegation; the live record carries none",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "01a21a13-56a6-7119-bc26-96d865079fd5",
          "01a21a17-132e-76ad-afe2-d1266572f318",
          "01a21a17-3b84-74d9-a644-195ebdf00a64",
          "01a21a17-6427-71c1-af30-f74e08021058",
          "01a21a17-8bb8-706f-8b41-842941e15e72",
          "01a21a17-b375-72f0-aa0d-ccc3cb14ad09",
          "01a21a17-dcb1-7561-bed4-45d3cf442268",
          "01a22213-78d5-71d9-9001-3461829d9102",
          "01a22213-89db-748b-9bf1-0696536768e6",
          "01a22213-9be9-769c-b988-e1d69b30717a",
          "01a22213-abb4-70a7-9a91-ce46bfe3afa3",
          "01a21a18-22f4-7535-bb6f-43808de2a410",
          "01a21a18-4ab3-750f-aa4f-15c3907bdec6"
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "phase_g": "recorded by this retrospective (level consistent)",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/t16-live/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:13:21.803502+00:00",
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
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "created_at": "2026-11-28T21:13:21.803502+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "01a22212-bfc8-7e03-9369-a979b5db3947",
          "01a22212-dc6e-7ddc-a3da-56bddcbdbcd1",
          "01a22212-f6ff-7b22-b2da-39fce0615573",
          "01a22213-11cf-7d68-bd9f-5f63486541e8",
          "01a22213-2d11-7a71-abe8-aa099196cb1c",
          "01a22213-4746-783f-8ad7-a4e2f6fc0bd1",
          "01a22213-6220-7dd4-971c-18664a9bbe89"
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "01a22212-4c27-7b38-bb6b-b49f6312ad9d",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "contract": "requested by this retrospective under the standing delegation; the live record carries none",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "01a21a13-56a6-7119-bc26-96d865079fd5",
          "01a21a17-132e-76ad-afe2-d1266572f318",
          "01a21a17-3b84-74d9-a644-195ebdf00a64",
          "01a21a17-6427-71c1-af30-f74e08021058",
          "01a21a17-8bb8-706f-8b41-842941e15e72",
          "01a21a17-b375-72f0-aa0d-ccc3cb14ad09",
          "01a21a17-dcb1-7561-bed4-45d3cf442268",
          "01a22213-78d5-71d9-9001-3461829d9102",
          "01a22213-89db-748b-9bf1-0696536768e6",
          "01a22213-9be9-769c-b988-e1d69b30717a",
          "01a22213-abb4-70a7-9a91-ce46bfe3afa3",
          "01a21a18-22f4-7535-bb6f-43808de2a410",
          "01a21a18-4ab3-750f-aa4f-15c3907bdec6"
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "phase_g": "recorded by this retrospective (level consistent)",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/t16-live/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:13:21.803502+00:00",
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
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "created_at": "2026-11-28T21:13:21.803502+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "01a22212-bfc8-7e03-9369-a979b5db3947",
          "01a22212-dc6e-7ddc-a3da-56bddcbdbcd1",
          "01a22212-f6ff-7b22-b2da-39fce0615573",
          "01a22213-11cf-7d68-bd9f-5f63486541e8",
          "01a22213-2d11-7a71-abe8-aa099196cb1c",
          "01a22213-4746-783f-8ad7-a4e2f6fc0bd1",
          "01a22213-6220-7dd4-971c-18664a9bbe89"
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "01a22212-4c27-7b38-bb6b-b49f6312ad9d",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "contract": "requested by this retrospective under the standing delegation; the live record carries none",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "01a21a13-56a6-7119-bc26-96d865079fd5",
          "01a21a17-132e-76ad-afe2-d1266572f318",
          "01a21a17-3b84-74d9-a644-195ebdf00a64",
          "01a21a17-6427-71c1-af30-f74e08021058",
          "01a21a17-8bb8-706f-8b41-842941e15e72",
          "01a21a17-b375-72f0-aa0d-ccc3cb14ad09",
          "01a21a17-dcb1-7561-bed4-45d3cf442268",
          "01a22213-78d5-71d9-9001-3461829d9102",
          "01a22213-89db-748b-9bf1-0696536768e6",
          "01a22213-9be9-769c-b988-e1d69b30717a",
          "01a22213-abb4-70a7-9a91-ce46bfe3afa3",
          "01a21a18-22f4-7535-bb6f-43808de2a410",
          "01a21a18-4ab3-750f-aa4f-15c3907bdec6"
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "phase_g": "recorded by this retrospective (level consistent)",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/t16-live/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:13:21.803502+00:00",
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
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "created_at": "2026-11-28T21:13:21.803502+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "01a22212-bfc8-7e03-9369-a979b5db3947",
          "01a22212-dc6e-7ddc-a3da-56bddcbdbcd1",
          "01a22212-f6ff-7b22-b2da-39fce0615573",
          "01a22213-11cf-7d68-bd9f-5f63486541e8",
          "01a22213-2d11-7a71-abe8-aa099196cb1c",
          "01a22213-4746-783f-8ad7-a4e2f6fc0bd1",
          "01a22213-6220-7dd4-971c-18664a9bbe89"
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "01a22212-4c27-7b38-bb6b-b49f6312ad9d",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "contract": "requested by this retrospective under the standing delegation; the live record carries none",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "01a21a13-56a6-7119-bc26-96d865079fd5",
          "01a21a17-132e-76ad-afe2-d1266572f318",
          "01a21a17-3b84-74d9-a644-195ebdf00a64",
          "01a21a17-6427-71c1-af30-f74e08021058",
          "01a21a17-8bb8-706f-8b41-842941e15e72",
          "01a21a17-b375-72f0-aa0d-ccc3cb14ad09",
          "01a21a17-dcb1-7561-bed4-45d3cf442268",
          "01a22213-78d5-71d9-9001-3461829d9102",
          "01a22213-89db-748b-9bf1-0696536768e6",
          "01a22213-9be9-769c-b988-e1d69b30717a",
          "01a22213-abb4-70a7-9a91-ce46bfe3afa3",
          "01a21a18-22f4-7535-bb6f-43808de2a410",
          "01a21a18-4ab3-750f-aa4f-15c3907bdec6"
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "phase_g": "recorded by this retrospective (level consistent)",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/t16-live/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:13:21.803502+00:00",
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
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a22401-6891-79b9-bfaf-5e5baec03774: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a22400-a233-7256-8fbc-b80fe3eca76c",
      "created_at": "2026-11-28T21:13:21.803502+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "01a22212-bfc8-7e03-9369-a979b5db3947",
          "01a22212-dc6e-7ddc-a3da-56bddcbdbcd1",
          "01a22212-f6ff-7b22-b2da-39fce0615573",
          "01a22213-11cf-7d68-bd9f-5f63486541e8",
          "01a22213-2d11-7a71-abe8-aa099196cb1c",
          "01a22213-4746-783f-8ad7-a4e2f6fc0bd1",
          "01a22213-6220-7dd4-971c-18664a9bbe89"
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "01a22212-4c27-7b38-bb6b-b49f6312ad9d",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "contract": "requested by this retrospective under the standing delegation; the live record carries none",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "01a21a13-56a6-7119-bc26-96d865079fd5",
          "01a21a17-132e-76ad-afe2-d1266572f318",
          "01a21a17-3b84-74d9-a644-195ebdf00a64",
          "01a21a17-6427-71c1-af30-f74e08021058",
          "01a21a17-8bb8-706f-8b41-842941e15e72",
          "01a21a17-b375-72f0-aa0d-ccc3cb14ad09",
          "01a21a17-dcb1-7561-bed4-45d3cf442268",
          "01a22213-78d5-71d9-9001-3461829d9102",
          "01a22213-89db-748b-9bf1-0696536768e6",
          "01a22213-9be9-769c-b988-e1d69b30717a",
          "01a22213-abb4-70a7-9a91-ce46bfe3afa3",
          "01a21a18-22f4-7535-bb6f-43808de2a410",
          "01a21a18-4ab3-750f-aa4f-15c3907bdec6"
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "phase_g": "recorded by this retrospective (level consistent)",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "74d8925966045cbefe2d6e7fa8c3cb062f1092f3",
        "snapshot": "/tmp/t16-live/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. The live record of 2026-11-28 is `closed` at version 10 with the charter gate 01a22212-3b9c-75a6-900b-8abcac2d1b27 and the scope baseline 01a22212-4c27-7b38-bb6b-b49f6312ad9d approved, the seven A\u2013D artefacts bound to their instance documents, thirteen published documents and one register change row; the delivery contract and a Phase-G review did not exist on the record, which is why this rework requests the contract and records this review. The 2026-11-23 closure review claimed a live contract and a compliant review; that claim is superseded here rather than repeated. The level is consistent rather than compliant because the gate in acceptance/programme/T16.toml is not re-executed by this retrospective: the record rests on the 2026-11-23 closure's clause-to-test map (25/25 at lane head 46fc49e2) and on the 2026-11-28 CODE work at commit 05450e279 (sop_ingestion 20/20), which resolves v1-p56-1 and v1-p56-2.",
      "id": "01a22401-6891-79b9-bfaf-5e5baec03774",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T21:13:21.803502+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T21:13:21.803502+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
