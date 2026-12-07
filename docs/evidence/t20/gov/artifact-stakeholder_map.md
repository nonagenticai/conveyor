# T20 — Stakeholder map

Action `architecture.artifacts_create` for project T20, type `stakeholder_map` (a/psa, matrix).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "matrix",
  "artifact_type_id": "01a1f2c1-13ea-7764-afc8-4f6322e0ad3e",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Owner / sponsoring group",
      "axis_b": "the command structure is auditable; a benefit names an accountable seat",
      "id": "01a25031-011f-78b2-9168-11858b84b9e7",
      "position": 0,
      "value": {
        "engagement": "approves the tranche; owner of D70\u2013D76",
        "influence": "high",
        "interest": "high"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Programme manager",
      "axis_b": "every programme and project renders its chart from the one graph",
      "id": "01a25031-013f-7179-8fb6-d8ae63db68fa",
      "position": 1,
      "value": {
        "engagement": "reads positions.chart; assigns RACI letters",
        "influence": "high",
        "interest": "high"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Department / line seat holder",
      "axis_b": "standing authority survives every project",
      "id": "01a25031-015f-748b-b984-02c816b2073f",
      "position": 2,
      "value": {
        "engagement": "holds line seats; grants and withholds",
        "influence": "high",
        "interest": "high"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Delivery seat / job binding",
      "axis_b": "queue truth; escalation is bounded and computed",
      "id": "01a25031-017e-7b01-8f17-aa193240409d",
      "position": 3,
      "value": {
        "engagement": "reads the three queues; escalates up the chain",
        "influence": "high",
        "interest": "high"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Verification / security seat",
      "axis_b": "R \u2260 A; the implementer cannot accept their own work",
      "id": "01a25031-01ba-76be-a505-d8dc46a2ae23",
      "position": 4,
      "value": {
        "engagement": "holds A or R as the subject requires",
        "influence": "high",
        "interest": "medium"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Benefit owner / BCM",
      "axis_b": "the benefit resolves to an accountable seat, not a name",
      "id": "01a25031-0202-7eaa-aa1a-a61e4a03f069",
      "position": 5,
      "value": {
        "engagement": "reads benefits.accountable_seat",
        "influence": "medium",
        "interest": "high"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Implementer",
      "axis_b": "excluded from the accepting A when the tenant has two or more humans",
      "id": "01a25031-0264-72f4-a2df-8a7cde0a3504",
      "position": 6,
      "value": {
        "engagement": "subject of the refusal; sole-holder exception",
        "influence": "high",
        "interest": "medium"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Console and walk user",
      "axis_b": "honest empty, denied and refusal states",
      "id": "01a25031-0309-73a1-a52a-caa134ce849f",
      "position": 7,
      "value": {
        "engagement": "apps/web and walk destinations",
        "influence": "medium",
        "interest": "medium"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
      "axis_a": "Architecture Board",
      "axis_b": "the set is reviewed; approval is not claimed here",
      "id": "01a25031-0329-720c-b579-97bebb4ec579",
      "position": 8,
      "value": {
        "engagement": "reviews this document",
        "influence": "high",
        "interest": "low"
      },
      "version": 1
    }
  ],
  "id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "Who holds an interest in the command structure and how they are engaged.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A3 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Stakeholder map",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "matrix",
  "artifact_type_id": "01a1f2c1-13ea-7764-afc8-4f6322e0ad3e",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25031-00d1-7a2b-8ad4-4703fd7156c5",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "Who holds an interest in the command structure and how they are engaged.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A3 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Stakeholder map",
  "version": 1
}
```
