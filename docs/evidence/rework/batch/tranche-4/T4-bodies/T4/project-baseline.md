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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "id": "01a22410-34e5-7114-a8fc-454c54c91e09",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:31.610081+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "id": "01a22410-40a2-7952-af23-9293c83933f2",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:34.618624+00:00",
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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "id": "01a22410-34e5-7114-a8fc-454c54c91e09",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:31.610081+00:00",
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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "id": "01a22410-34e5-7114-a8fc-454c54c91e09",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:31.610081+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "id": "01a22410-40a2-7952-af23-9293c83933f2",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:34.618624+00:00",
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
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "id": "01a22410-40a2-7952-af23-9293c83933f2",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:34.618624+00:00",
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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "id": "01a22410-34e5-7114-a8fc-454c54c91e09",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:31.610081+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "id": "01a22410-40a2-7952-af23-9293c83933f2",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:34.618624+00:00",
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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22410-34e8-7987-9dbc-730ba6eb505f",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22410-34e5-7114-a8fc-454c54c91e09",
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
      "updated_at": "2026-11-28T21:29:33.049234+00:00",
      "version": 2
    },
    {
      "card_id": null,
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "expires_at": null,
      "gate": "baseline",
      "id": "01a22410-40a5-7240-a26f-f0d77abe1c50",
      "kind": "pm",
      "meta": {
        "approver_kind": "human",
        "baseline_id": "01a22410-40a2-7952-af23-9293c83933f2",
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
      "updated_at": "2026-11-28T21:29:36.193816+00:00",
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
      "created_at": "2026-11-28T21:29:31.610081+00:00",
      "id": "01a22410-34e5-7114-a8fc-454c54c91e09",
      "kind": "schedule",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:31.610081+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    },
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "approved_by_name": "conveyor-approver",
      "created_at": "2026-11-28T21:29:34.618624+00:00",
      "id": "01a22410-40a2-7952-af23-9293c83933f2",
      "kind": "cost",
      "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
      "snapshot": {
        "frozen": true,
        "project_id": "01a1d039-0d33-7e7e-890e-b437b0c78db9",
        "register": [
          {
            "code": "T4-B2",
            "id": "01a22410-2ebe-7829-8b35-13f378ec19de",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "Systemic classes become one measured kata rather than a recurring fault"
          },
          {
            "code": "T4-B1",
            "id": "01a22410-2881-7be7-9814-7d802604ba77",
            "impact": null,
            "kind": "benefit",
            "severity": null,
            "status": "open",
            "title": "One coach card, one triage and at most one remedy per interruption, with a repeat signature escalating instead of flooding the board"
          },
          {
            "code": "T4-D2",
            "id": "01a22410-2168-7cf3-b46e-11503e35eeca",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "Systemic-class learning depends on T5 (issue #77) for the kata lifecycle after open"
          },
          {
            "code": "T4-D1",
            "id": "01a22410-1b51-7e90-82a6-6bf178136915",
            "impact": null,
            "kind": "dependency",
            "severity": null,
            "status": "open",
            "title": "The coach depends on T3's failed-run provenance and on P0's board, process, action and approval primitives"
          },
          {
            "code": "T4-A1",
            "id": "01a22410-155b-7295-aedf-0576bcc7afd1",
            "impact": null,
            "kind": "assumption",
            "severity": null,
            "status": "open",
            "title": "The kata lifecycle after open stays with T5 (issue #77), so the pack stops at the kata.open hand-off"
          },
          {
            "code": "T4-I1",
            "id": "01a22410-1000-7a90-8f26-37fab8e05453",
            "impact": null,
            "kind": "issue",
            "severity": "high",
            "status": "open",
            "title": "docs/evidence/rework/T4.json is red: four governance checks fail at 2026-11-24T21:07:28Z"
          },
          {
            "code": "T4-R2",
            "id": "01a22410-0a1a-7a68-8e2a-ac2c7d99de65",
            "impact": 4,
            "kind": "risk",
            "severity": "high",
            "status": "open",
            "title": "The acceptance run cannot reach the charter transport, so the governance gate fails at its first check"
          },
          {
            "code": "T4-R1",
            "id": "01a22410-0457-7b08-8d10-fbfbc1663393",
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
      "taken_at": "2026-11-28T21:29:34.618624+00:00",
      "taken_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "taken_by_name": "conveyor-e2e",
      "version": 1
    }
  ],
  "source": "msp.json#/project_baselines"
}
```
