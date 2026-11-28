# Compliance Review — SOP, RDF/OWL and process-document ingestion

## Relationship

Exactly one of irrelevant, consistent, compliant, conformant, fully conformant or non-conformant.

```json
{
  "category": "compliance-review",
  "count": 1,
  "rows": [
    {
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
      "created_at": "2026-11-28T20:30:31.467177+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "3f23bba34bc48ef469e1e310463fc512f508692c",
        "snapshot": "/tmp/conv526-w1-snap/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:30:31.467177+00:00",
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
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
      "created_at": "2026-11-28T20:30:31.467177+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "3f23bba34bc48ef469e1e310463fc512f508692c",
        "snapshot": "/tmp/conv526-w1-snap/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:30:31.467177+00:00",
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
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
      "created_at": "2026-11-28T20:30:31.467177+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "3f23bba34bc48ef469e1e310463fc512f508692c",
        "snapshot": "/tmp/conv526-w1-snap/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:30:31.467177+00:00",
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
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
      "created_at": "2026-11-28T20:30:31.467177+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "3f23bba34bc48ef469e1e310463fc512f508692c",
        "snapshot": "/tmp/conv526-w1-snap/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:30:31.467177+00:00",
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
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "kind": "governing_review",
      "level": "consistent",
      "phase_h_outcome": null,
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by_name": "conveyor-approver",
      "title": "governing review 01a223da-3042-7406-9b09-a005576b8f80: consistent governs; phase-H outcome not recorded (a phase-G decision is its level)"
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
      "contract_id": "01a223da-0fca-73e5-96a8-faeaff650564",
      "created_at": "2026-11-28T20:30:31.467177+00:00",
      "evidence": {
        "acceptance_manifest": "acceptance/programme/T16.toml",
        "artefacts": [
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "authorisation_review": "01a22231-474d-7ce9-bc57-8bb7c99c2dbb",
        "baseline": "",
        "baseline_approver": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "documents": [
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          "",
          ""
        ],
        "issues": [
          85,
          448
        ],
        "manifest": "acceptance/programme/T16.toml",
        "pi_cadence": "01a202a1-dbb9-7e49-b64a-cf97c3fab095",
        "programme": "01a1d039-0d24-7d16-ae52-4841e96ccfac",
        "project": "01a1d039-0d38-76fb-9394-b75934d16fcd",
        "refinement_cadence": "01a202a2-2705-7392-a2d1-03ca2b3a174e",
        "reopen_decision": "document/01a1fb9f-f19e-749b-9218-a4428b2e3dac",
        "sha": "3f23bba34bc48ef469e1e310463fc512f508692c",
        "snapshot": "/tmp/conv526-w1-snap/data",
        "tranche": "01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce",
        "wsjf": {
          "business_value": 10,
          "job_size": 8,
          "risk_reduction": 7,
          "time_criticality": 8
        }
      },
      "findings": "This retrospective Phase-G review records the level consistent for T16 under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14. There is no earlier Phase-G review row: the project's review set is empty, and the old review is the published closure review ('T16 \u2014 Closure review (record completed, 2026-11-23)'), which completed the record at 2026-11-24T16:58:23Z, before tranche 4 was authorised at 17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb. The reopen decision document/01a1fb9f-f19e-749b-9218-a4428b2e3dac records that the project had closed without a charter, baseline, delivery contract, Phase-G review or published closure review, and this pack supplies the missing charter, SoAW and contract retrospectively. The seven approved Phase A\u2013D artefacts, the scope baseline, the published project brief, the evidence and eleven other published documents support a coherent record, which is why the level is consistent rather than irrelevant or non_conformant; it is not compliant because the record was reconstructed after an out-of-sequence close and no contemporaneous review, contract or in-sequence acceptance exists. Remaining limits: the T16 gate in acceptance/programme/T16.toml is not re-executed by this retrospective; the build level rests on meta.measured_status: built and the approved artefacts; the earlier close predates the tranche authorisation and needs the tranche-4 review to decide continue; and the project remains active, with no closure or closure review authored here.",
      "id": "01a223da-3042-7406-9b09-a005576b8f80",
      "level": "consistent",
      "outcome": null,
      "project_id": "01a1d039-0d38-76fb-9394-b75934d16fcd",
      "reviewed_at": "2026-11-28T20:30:31.467177+00:00",
      "reviewed_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "reviewed_by_name": "conveyor-approver",
      "updated_at": "2026-11-28T20:30:31.467177+00:00",
      "version": 1
    }
  ],
  "source": "architecture.json#/compliance_reviews"
}
```
