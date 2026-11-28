# Project Baseline — Kanban coach

## Scope

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-22T09:19:40.844998+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-22T09:19:40.844998+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:21.95355+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:22.260888+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Schedule

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:21.95355+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-22T09:19:40.844998+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:21.95355+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:22.260888+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Cost

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:22.260888+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-22T09:19:40.844998+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:21.95355+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:22.260888+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "card_id": null,
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a2028d-e2ad-71fb-b3a9-656be39ce8ba",
      "kind": "pm",
      "meta": {
        "baseline_id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
        "description": "Approve the scope baseline"
      },
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-22T09:45:22.454329+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223dc-ca2d-7d9f-91a8-889eba3e98ff",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
        "description": "Approve the schedule baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:33:22.105166+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a223dc-cb5d-7e62-9d25-fd043090777a",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
        "description": "Approve the cost baseline",
        "gate_policy": {
          "floor": 1,
          "source": "default"
        }
      },
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "required_decisions": 1,
      "run_id": null,
      "status": "approved",
      "updated_at": "2026-11-28T20:33:22.407489+00:00",
      "version": 2
    }
  ],
  "source": "work.json#/approvals"
}
```

```json
{
  "category": "project-baseline",
  "count": 3,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-22T09:19:40.844998+00:00",
      "id": "01a2028d-e17b-793d-9ea2-fe4f7f8e2b72",
      "kind": "scope",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "open",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-22T09:19:40.844998+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:21.95355+00:00",
      "id": "01a223dc-ca2b-73b3-87dc-25aa95a390dd",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:21.95355+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T20:33:22.260888+00:00",
      "id": "01a223dc-cb5b-7794-802d-f79177fe51ef",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a223dc-c98a-72af-a990-b345cbb219a2",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a223dc-c8fb-745e-90c6-87185bef602f",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a223dc-c86c-75e5-9835-f52745320bef",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a223dc-c7dc-7cb3-92cd-8b08020cb898",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a223dc-c74b-7c46-9057-bd436ec68a3d",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a223dc-c6ba-7980-98a4-185f201142fd",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a223dc-c621-706e-9dcf-efbdc9356c26",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a223dc-c562-75aa-bae3-54c0a367e18a",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "No sha-bound green run of the coach gate exists, so T4's acceptance is unproven"
          },
          {
            "code": "",
            "id": "01a22214-e1c4-7420-9290-e1dcd6bda9cf",
            "impact": null,
            "kind": "change",
            "severity": null,
            "status": "approved",
            "title": "Remediate T4's four Phase-G findings"
          },
          {
            "code": "U3-EXC-T4",
            "id": "01a1fbad-ac1e-709a-8410-9e8553098661",
            "impact": null,
            "kind": "issue",
            "severity": "P0",
            "status": "accepted",
            "title": "Out-of-sequence closure accepted as a retrospective exception (T4)"
          }
        ],
        "wbs": [
          {
            "business_value": 8,
            "id": "01a2028d-dec8-7b26-9bde-e4cd578eaa62",
            "job_size": 5,
            "kind": "deliverable",
            "parent_id": null,
            "position": 1.0,
            "risk_reduction": 8,
            "status": "accepted",
            "time_criticality": 7,
            "title": "The coach loop \u2014 one card, one triage, one remedy, per-signature escalation and the depth cap"
          }
        ]
      },
      "taken_at": "2026-11-28T20:33:22.260888+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
