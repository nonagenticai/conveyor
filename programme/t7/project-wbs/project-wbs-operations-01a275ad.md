---
document_id: "01a275ad-fb80-72e6-8731-26048792d3b6"
version: 1
title: "Project Wbs — Operations"
project: "T7"
unit: "artefact:T7:project-wbs:7d0ad132182dfba3"
category: "project-wbs"
published_at: "2026-12-14T17:56:20.192301+00:00"
---

# Project Wbs — Operations

## Work packages

The work-breakdown record `msp.json#/wbs_nodes` holds 6 work-package nodes for this project wbs, recorded under the artefact unit `artefact:T7:project-wbs:7d0ad132182dfba3`. All 6 nodes belong to project `01a1d039-0d34-7f89-a0be-f3de3c9f540e` and are `deliverable` nodes at positions 1 through 6. The nodes are: 1. "Incidents are opened and triaged on the board from the operations queue" (`01a22214-5780-780f-9424-3dd00c0aaf79`); 2. "Runbooks and postmortems are governed documents linked to the incident" (`01a22214-5783-7d9a-858d-df7627e81f50`); 3. "The four write verbs are callable and read back; an undeclared verb is refused" (`01a22214-5786-7e64-8923-b8ac9eb99008`); 4. "A destructive call without the tenant's configured approvals is refused" (`01a22214-578a-7060-be05-258dc32b6f18`); 5. "An approved mitigation sets mitigated_at with a read-back" (`01a22214-578d-7a38-85bb-af59ed8216aa`); 6. "Hosts are registered before use and a systemic finding opens exactly one kata" (`01a22214-5790-7b32-9da0-513a3cbf2af3`). Each node records its own job size, business value, risk reduction, time criticality, status and version, tabulated below with the full live record reproduced verbatim.

| ID | Title | Kind | Status | Position | Job size | Business value | Risk reduction | Time criticality | Version |
|---|---|---|---|---|---|---|---|---|---|
| `01a22214-5780-780f-9424-3dd00c0aaf79` | Incidents are opened and triaged on the board from the operations queue | `deliverable` | `accepted` | 1 | 2 | 9 | 7 | 8 | 2 |
| `01a22214-5783-7d9a-858d-df7627e81f50` | Runbooks and postmortems are governed documents linked to the incident | `deliverable` | `accepted` | 2 | 2 | 8 | 6 | 7 | 2 |
| `01a22214-5786-7e64-8923-b8ac9eb99008` | The four write verbs are callable and read back; an undeclared verb is refused | `deliverable` | `accepted` | 3 | 3 | 9 | 8 | 8 | 2 |
| `01a22214-578a-7060-be05-258dc32b6f18` | A destructive call without the tenant's configured approvals is refused | `deliverable` | `accepted` | 4 | 2 | 9 | 9 | 7 | 2 |
| `01a22214-578d-7a38-85bb-af59ed8216aa` | An approved mitigation sets mitigated_at with a read-back | `deliverable` | `accepted` | 5 | 2 | 8 | 7 | 7 | 2 |
| `01a22214-5790-7b32-9da0-513a3cbf2af3` | Hosts are registered before use and a systemic finding opens exactly one kata | `deliverable` | `accepted` | 6 | 2 | 7 | 6 | 6 | 2 |

The live record fields are reproduced verbatim below:

```json
{
  "category": "project-wbs",
  "count": 6,
  "rows": [
    {
      "acceptance": [],
      "body": "",
      "business_value": 9,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::an_incident_is_triaged_with_no_write"
        },
        {
          "kind": "document",
          "path": "/tmp/u5a-r9/evidence/T7-acceptance.md",
          "ref": "T7 acceptance transcript"
        }
      ],
      "id": "01a22214-5780-780f-9424-3dd00c0aaf79",
      "job_size": 2,
      "kind": "deliverable",
      "parent_id": null,
      "position": 1,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 7,
      "status": "accepted",
      "time_criticality": 8,
      "title": "Incidents are opened and triaged on the board from the operations queue",
      "updated_at": "2026-11-28T12:14:59.732035+00:00",
      "version": 2
    },
    {
      "acceptance": [],
      "body": "",
      "business_value": 8,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::an_incident_resolves_with_a_linked_postmortem"
        },
        {
          "kind": "document",
          "path": "/tmp/u5a-r9/evidence/T7-acceptance.md",
          "ref": "T7 acceptance transcript"
        }
      ],
      "id": "01a22214-5783-7d9a-858d-df7627e81f50",
      "job_size": 2,
      "kind": "deliverable",
      "parent_id": null,
      "position": 2,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 6,
      "status": "accepted",
      "time_criticality": 7,
      "title": "Runbooks and postmortems are governed documents linked to the incident",
      "updated_at": "2026-11-28T12:15:02.118754+00:00",
      "version": 2
    },
    {
      "acceptance": [],
      "body": "",
      "business_value": 9,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::the_four_write_verbs_are_callable_and_read_back"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::an_undeclared_verb_is_refused"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops_write.rs",
          "ref": "ops_write::the_write_reads_back"
        }
      ],
      "id": "01a22214-5786-7e64-8923-b8ac9eb99008",
      "job_size": 3,
      "kind": "deliverable",
      "parent_id": null,
      "position": 3,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 8,
      "status": "accepted",
      "time_criticality": 8,
      "title": "The four write verbs are callable and read back; an undeclared verb is refused",
      "updated_at": "2026-11-28T12:15:04.59779+00:00",
      "version": 2
    },
    {
      "acceptance": [],
      "body": "",
      "business_value": 9,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops_write.rs",
          "ref": "ops_write::a_destructive_call_without_approval_is_refused"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops_write.rs",
          "ref": "ops_write::an_approval_for_another_target_is_refused"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::the_tenant_policy_sets_the_quorum"
        }
      ],
      "id": "01a22214-578a-7060-be05-258dc32b6f18",
      "job_size": 2,
      "kind": "deliverable",
      "parent_id": null,
      "position": 4,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 9,
      "status": "accepted",
      "time_criticality": 7,
      "title": "A destructive call without the tenant's configured approvals is refused",
      "updated_at": "2026-11-28T12:15:06.957462+00:00",
      "version": 2
    },
    {
      "acceptance": [],
      "body": "",
      "business_value": 8,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::an_approved_mitigation_sets_mitigated_at_with_a_read_back"
        },
        {
          "kind": "document",
          "path": "/tmp/u5a-r9/evidence/T7-acceptance.md",
          "ref": "T7 acceptance transcript"
        }
      ],
      "id": "01a22214-578d-7a38-85bb-af59ed8216aa",
      "job_size": 2,
      "kind": "deliverable",
      "parent_id": null,
      "position": 5,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 7,
      "status": "accepted",
      "time_criticality": 7,
      "title": "An approved mitigation sets mitigated_at with a read-back",
      "updated_at": "2026-11-28T12:15:09.350356+00:00",
      "version": 2
    },
    {
      "acceptance": [],
      "body": "",
      "business_value": 7,
      "card_id": null,
      "created_at": "2026-11-28T12:14:48.175138+00:00",
      "evidence": [
        {
          "kind": "test",
          "path": "crates/actions/tests/ops_host.rs",
          "ref": "ops_host::an_unregistered_host_refuses"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops.rs",
          "ref": "ops::a_systemic_finding_opens_exactly_one_kata"
        },
        {
          "kind": "test",
          "path": "crates/actions/tests/ops_read.rs",
          "ref": "ops_read::the_live_read_returns_the_pod_list (skipped: harness env)"
        }
      ],
      "id": "01a22214-5790-7b32-9da0-513a3cbf2af3",
      "job_size": 2,
      "kind": "deliverable",
      "parent_id": null,
      "position": 6,
      "project_id": "01a1d039-0d34-7f89-a0be-f3de3c9f540e",
      "risk_reduction": 6,
      "status": "accepted",
      "time_criticality": 6,
      "title": "Hosts are registered before use and a systemic finding opens exactly one kata",
      "updated_at": "2026-11-28T12:15:12.044196+00:00",
      "version": 2
    }
  ],
  "source": "msp.json#/wbs_nodes"
}
```

## Acceptance

The `acceptance` array is empty on all 6 live work-package nodes, so the acceptance evidence is carried by the 15 entries in the per-node `evidence` arrays. Each entry is listed below with its kind, path and ref exactly as recorded in the live record from `msp.json#/wbs_nodes`.

- Node `01a22214-5780-780f-9424-3dd00c0aaf79` (Incidents are opened and triaged on the board from the operations queue): None.
- Node `01a22214-5780-780f-9424-3dd00c0aaf79` (Incidents are opened and triaged on the board from the operations queue): None.
- Node `01a22214-5783-7d9a-858d-df7627e81f50` (Runbooks and postmortems are governed documents linked to the incident): None.
- Node `01a22214-5783-7d9a-858d-df7627e81f50` (Runbooks and postmortems are governed documents linked to the incident): None.
- Node `01a22214-5786-7e64-8923-b8ac9eb99008` (The four write verbs are callable and read back; an undeclared verb is refused): None.
- Node `01a22214-5786-7e64-8923-b8ac9eb99008` (The four write verbs are callable and read back; an undeclared verb is refused): None.
- Node `01a22214-5786-7e64-8923-b8ac9eb99008` (The four write verbs are callable and read back; an undeclared verb is refused): None.
- Node `01a22214-578a-7060-be05-258dc32b6f18` (A destructive call without the tenant's configured approvals is refused): None.
- Node `01a22214-578a-7060-be05-258dc32b6f18` (A destructive call without the tenant's configured approvals is refused): None.
- Node `01a22214-578a-7060-be05-258dc32b6f18` (A destructive call without the tenant's configured approvals is refused): None.
- Node `01a22214-578d-7a38-85bb-af59ed8216aa` (An approved mitigation sets mitigated_at with a read-back): None.
- Node `01a22214-578d-7a38-85bb-af59ed8216aa` (An approved mitigation sets mitigated_at with a read-back): None.
- Node `01a22214-5790-7b32-9da0-513a3cbf2af3` (Hosts are registered before use and a systemic finding opens exactly one kata): None.
- Node `01a22214-5790-7b32-9da0-513a3cbf2af3` (Hosts are registered before use and a systemic finding opens exactly one kata): None.
- Node `01a22214-5790-7b32-9da0-513a3cbf2af3` (Hosts are registered before use and a systemic finding opens exactly one kata): None.

## Status

All 6 work-package nodes are recorded with status(es) `accepted` and version(s) 2. They share project `01a1d039-0d34-7f89-a0be-f3de3c9f540e` and creation timestamp(s) `2026-11-28T12:14:48.175138+00:00`; their update timestamps are `2026-11-28T12:14:59.732035+00:00`, `2026-11-28T12:15:02.118754+00:00`, `2026-11-28T12:15:04.59779+00:00`, `2026-11-28T12:15:06.957462+00:00`, `2026-11-28T12:15:09.350356+00:00`, `2026-11-28T12:15:12.044196+00:00`. Each node is a `deliverable` at position 1 to 6, and the record source is `msp.json#/wbs_nodes`.
