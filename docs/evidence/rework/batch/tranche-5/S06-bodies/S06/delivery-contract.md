# Delivery Contract — Control plane — claims, runs, approvals, andon, comms and notifications

## Commitments

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2282c-bc53-7053-b3cf-3ba75a7ad2e0",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S06 commits to the control plane \u2014 claims, runs, approvals, andon, comms and notifications \u2014 as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry.",
      "value": "S06 commits to the control plane \u2014 claims, runs, approvals, andon, comms and notifications \u2014 as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2282c-c7f3-7ba5-a852-517ab25004e6",
      "approved_at": "2026-11-29T16:39:15.789037+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-27 rework snapshot: project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 status active, version 10; tranche 5 01a1e9e0-fe45-77e0-993a-d571fecc5ec1 authorised 2026-11-28T21:46:39Z",
        "approval": "At the 2026-11-27 snapshot S06 has no charter, Statement of Architecture Work, delivery contract, Phase A\u2013D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3, its Phase-G level is recorded as non_conformant through this rework, and any close gate is decided by an approver other than the requester against acceptance/programme/S06.toml.",
        "commitments": "S06 commits to the control plane \u2014 claims, runs, approvals, andon, comms and notifications \u2014 as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry.",
        "compliance": "S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan \u00a77. The properties are: (a) golden path \u2014 card \u2192 claim \u2192 run \u2192 gate \u2192 decide \u2192 cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control \u2014 required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry \u2014 a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon \u2014 engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry \u2014 a stub 500 lands attempts=5, failed, one row; (f) no timers \u2014 the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent \u2014 decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06.toml",
        "retrospective": true
      },
      "created_at": "2026-11-29T16:39:09.953546+00:00",
      "id": "01a2282c-bc53-7053-b3cf-3ba75a7ad2e0",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S06 Control Plane (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:39:15.789037+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a2282c-bc53-7053-b3cf-3ba75a7ad2e0",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan \u00a77. The properties are: (a) golden path \u2014 card \u2192 claim \u2192 run \u2192 gate \u2192 decide \u2192 cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control \u2014 required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry \u2014 a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon \u2014 engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry \u2014 a stub 500 lands attempts=5, failed, one row; (f) no timers \u2014 the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent \u2014 decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs.",
      "value": "S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan \u00a77. The properties are: (a) golden path \u2014 card \u2192 claim \u2192 run \u2192 gate \u2192 decide \u2192 cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control \u2014 required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry \u2014 a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon \u2014 engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry \u2014 a stub 500 lands attempts=5, failed, one row; (f) no timers \u2014 the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent \u2014 decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2282c-c7f3-7ba5-a852-517ab25004e6",
      "approved_at": "2026-11-29T16:39:15.789037+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-27 rework snapshot: project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 status active, version 10; tranche 5 01a1e9e0-fe45-77e0-993a-d571fecc5ec1 authorised 2026-11-28T21:46:39Z",
        "approval": "At the 2026-11-27 snapshot S06 has no charter, Statement of Architecture Work, delivery contract, Phase A\u2013D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3, its Phase-G level is recorded as non_conformant through this rework, and any close gate is decided by an approver other than the requester against acceptance/programme/S06.toml.",
        "commitments": "S06 commits to the control plane \u2014 claims, runs, approvals, andon, comms and notifications \u2014 as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry.",
        "compliance": "S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan \u00a77. The properties are: (a) golden path \u2014 card \u2192 claim \u2192 run \u2192 gate \u2192 decide \u2192 cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control \u2014 required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry \u2014 a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon \u2014 engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry \u2014 a stub 500 lands attempts=5, failed, one row; (f) no timers \u2014 the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent \u2014 decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06.toml",
        "retrospective": true
      },
      "created_at": "2026-11-29T16:39:09.953546+00:00",
      "id": "01a2282c-bc53-7053-b3cf-3ba75a7ad2e0",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S06 Control Plane (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:39:15.789037+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-29T16:39:15.789037+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a2282c-c7f3-7ba5-a852-517ab25004e6",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a2282c-c7f3-7ba5-a852-517ab25004e6 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a2282c-c7f3-7ba5-a852-517ab25004e6",
      "approved_at": "2026-11-29T16:39:15.789037+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-27 rework snapshot: project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 status active, version 10; tranche 5 01a1e9e0-fe45-77e0-993a-d571fecc5ec1 authorised 2026-11-28T21:46:39Z",
        "approval": "At the 2026-11-27 snapshot S06 has no charter, Statement of Architecture Work, delivery contract, Phase A\u2013D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3, its Phase-G level is recorded as non_conformant through this rework, and any close gate is decided by an approver other than the requester against acceptance/programme/S06.toml.",
        "commitments": "S06 commits to the control plane \u2014 claims, runs, approvals, andon, comms and notifications \u2014 as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry.",
        "compliance": "S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan \u00a77. The properties are: (a) golden path \u2014 card \u2192 claim \u2192 run \u2192 gate \u2192 decide \u2192 cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control \u2014 required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry \u2014 a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon \u2014 engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry \u2014 a stub 500 lands attempts=5, failed, one row; (f) no timers \u2014 the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent \u2014 decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan \u00a77. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A\u2013D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs.",
        "delegation_ref": "01a1fb9f-ac2d-732d-b274-1079be3dd2b3",
        "manifest": "acceptance/programme/S06.toml",
        "retrospective": true
      },
      "created_at": "2026-11-29T16:39:09.953546+00:00",
      "id": "01a2282c-bc53-7053-b3cf-3ba75a7ad2e0",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S06 Control Plane (retrospective, 2026-11-27)",
      "updated_at": "2026-11-29T16:39:15.789037+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
