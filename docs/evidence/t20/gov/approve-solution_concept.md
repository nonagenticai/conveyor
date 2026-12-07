# T20 — Solution concept — approval

Action `architecture.artifacts_approve` for artefact 01a25031-ca55-7cf3-b474-c57522374436, If-Match 3 (the artefact had been updated to v3 by the `document_id` and `meta.viewpoint` attaches the diagram completeness rule requires), returning v4. The reviewer is the tenant's `conveyor-approver` seat acting under the standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_approve ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "id": "01a25031-ca55-7cf3-b474-c57522374436",
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Solution Concept"
  },
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The elements of the command structure and how one graph becomes four projections.",
  "reviewed_at": "2026-12-07T11:19:12.898599Z",
  "reviewer_id": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "scope": "\u00a7A4 and \u00a7C1\u2013C6 of the T20 architecture design.",
  "stakeholders": [],
  "status": "approved",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Solution concept",
  "version": 4
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "id": "01a25031-ca55-7cf3-b474-c57522374436",
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Solution Concept"
  },
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The elements of the command structure and how one graph becomes four projections.",
  "reviewed_at": "2026-12-07T11:19:12.898599Z",
  "reviewer_id": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
  "scope": "\u00a7A4 and \u00a7C1\u2013C6 of the T20 architecture design.",
  "stakeholders": [],
  "status": "approved",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Solution concept",
  "version": 4
}
```
