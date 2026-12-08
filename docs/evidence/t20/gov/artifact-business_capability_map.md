# T20 — Business capability map

Action `architecture.artifacts_create` for project T20, type `business_capability_map` (b/hld, diagram).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-1456-7505-bb5b-5b8656aa8a1b",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Command structure",
      "axis_b": "positions",
      "id": "01a25034-d417-7da5-b088-a0ada6d09bd6",
      "position": 0,
      "value": {
        "realisation": "A seat with a parent, an authority set and a holder; the four charts are projections of the one graph (D70, D71)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Authority resolution",
      "axis_b": "authority",
      "id": "01a25034-d43b-75fb-aab1-0b77aa660af2",
      "position": 1,
      "value": {
        "realisation": "The precheck resolver and positions.escalate_for; a grant withholds, never adds (D73, D76)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Accountable assignment",
      "axis_b": "raci",
      "id": "01a25034-d459-7efa-ac8c-d0a9b114a740",
      "position": 2,
      "value": {
        "realisation": "raci.matrix over the five subject kinds; exactly one A per subject; the sole-holder exception is visible (D72)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Structured collaboration",
      "axis_b": "collaboration",
      "id": "01a25034-d479-7804-93e3-84c2a07fb59b",
      "position": 3,
      "value": {
        "realisation": "consultation, review, handoff and co-assignment requests; a handoff is still a card."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Recorded messaging",
      "axis_b": "messages",
      "id": "01a25034-d4a0-795e-b037-8aceea84cae4",
      "position": 4,
      "value": {
        "realisation": "message_thread and message; a thread resolves into a card or an approval, never a decision (D75)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Computed work surface",
      "axis_b": "queues",
      "id": "01a25034-d4bf-7412-842e-b12a51e0aedf",
      "position": 5,
      "value": {
        "realisation": "position_queue, working_set and team_queue over card, run and lease; no stored surface."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Accountable benefit ownership",
      "axis_b": "benefits",
      "id": "01a25034-d4df-7679-a58e-b7fad5b545ec",
      "position": 6,
      "value": {
        "realisation": "benefits.accountable_seat resolves the A over the project (else programme), else the change chain's approve seat."
      },
      "version": 1
    }
  ],
  "id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "meta": {},
  "phase_code": "b",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The capabilities the command structure provides, their action families and rules.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7B1 of the T20 architecture design; the context boundary.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Business capability map",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-1456-7505-bb5b-5b8656aa8a1b",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "meta": {},
  "phase_code": "b",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The capabilities the command structure provides, their action families and rules.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7B1 of the T20 architecture design; the context boundary.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Business capability map",
  "version": 1
}
```
