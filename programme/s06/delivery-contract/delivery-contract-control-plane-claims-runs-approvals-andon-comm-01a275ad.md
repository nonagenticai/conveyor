---
document_id: "01a275ad-acf4-70b7-8341-36442c269f4d"
version: 1
title: "Delivery Contract — Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "artefact:S06:delivery-contract:e6ea21c311751cc3"
category: "delivery-contract"
published_at: "2026-12-14T17:54:56.512376+00:00"
---

# Delivery Contract — Control plane — claims, runs, approvals, andon, comms and notifications

## Commitments

This document is the governed delivery contract `artefact:S06:delivery-contract:e6ea21c311751cc3` in category `delivery-contract`, recorded under unit `artefact:S06:delivery-contract:e6ea21c311751cc3`. Its contract of record is `01a2282c-bc53-7053-b3cf-3ba75a7ad2e0`, titled “Delivery contract — S06 Control Plane (retrospective, 2026-11-27)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2a-7007-bcd8-29bb24f36b54`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T16:39:15.789037+00:00`, with creation at `2026-11-29T16:39:09.953546+00:00` and last update at `2026-11-29T16:39:15.789037+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S06:delivery-contract:e6ea21c311751cc3` |
| Unit | `artefact:S06:delivery-contract:e6ea21c311751cc3` |
| Contract id | `01a2282c-bc53-7053-b3cf-3ba75a7ad2e0` |
| Contract title | Delivery contract — S06 Control Plane (retrospective, 2026-11-27) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2a-7007-bcd8-29bb24f36b54` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-29T16:39:15.789037+00:00` |
| Created at | `2026-11-29T16:39:09.953546+00:00` |
| Updated at | `2026-11-29T16:39:15.789037+00:00` |

**Commitments.** S06 commits to the control plane — claims, runs, approvals, andon, comms and notifications — as one durable boundary: one conditional UPDATE per claim with a monotonic claim_fence, one idempotent job row per period in place of fr's timers, one approvals.decide path with required_decisions and decided_by_kind shared by web and Telegram, an andon_state singleton that pauses the poller and refuses runs, and one message plus N delivery rows with a bounded retry.

**Retrospective basis.** `true`

**Record evidence.** The verbatim records this section reads from are:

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

Compliance is recorded for contract `01a2282c-bc53-7053-b3cf-3ba75a7ad2e0` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2a-7007-bcd8-29bb24f36b54`.

**Compliance.** S06 is assessed clause by clause against the slice gate of `acceptance/programme/S06.toml` and plan §7. The properties are: (a) golden path — card → claim → run → gate → decide → cards.move(done) with run succeeded and one audit, invocation and event row each; (b) dual control — required_decisions=2, one approve stays pending, the same approver again is 409, a second closes; (c) retry — a killed run is reaped as failed/crashed and the next create is attempt=2; (d) andon — engaged gives 409 and a 60 s pending run, released resumes within one poll; (e) delivery retry — a stub 500 lands attempts=5, failed, one row; (f) no timers — the setInterval scan is empty and every cadence is a schedule row; (g) human vs agent — decided_by_kind differs for one human and one agent decision through approvals.decide. Each property is carried by a named test in plan §7. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven A–D artefacts, this contract, the Phase-G review and the evidence output, records the level non_conformant, and keeps the project active until the instrument runs.

**Acceptance snapshot.** the live record at the 2026-11-27 rework snapshot: project 01a1d039-0d2a-7007-bcd8-29bb24f36b54 status active, version 10; tranche 5 01a1e9e0-fe45-77e0-993a-d571fecc5ec1 authorised 2026-11-28T21:46:39Z

**Manifest.** acceptance/programme/S06.toml

The contract carries the category `delivery-contract` with natural key `artefact:S06:delivery-contract:e6ea21c311751cc3`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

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

The approval of contract `01a2282c-bc53-7053-b3cf-3ba75a7ad2e0` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-29T16:39:15.789037+00:00`, `status` `live` and `version` 2.

**Approval.** At the 2026-11-27 snapshot S06 has no charter, Statement of Architecture Work, delivery contract, Phase A–D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3, its Phase-G level is recorded as non_conformant through this rework, and any close gate is decided by an approver other than the requester against acceptance/programme/S06.toml.

**Delegation reference.** `01a1fb9f-ac2d-732d-b274-1079be3dd2b3`

The `contract_approval` record linked to this contract is `01a2282c-c7f3-7ba5-a852-517ab25004e6` — “approval 01a2282c-c7f3-7ba5-a852-517ab25004e6 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-29T16:39:15.789037+00:00`.

The live contract row `01a2282c-bc53-7053-b3cf-3ba75a7ad2e0` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2a-7007-bcd8-29bb24f36b54`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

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
