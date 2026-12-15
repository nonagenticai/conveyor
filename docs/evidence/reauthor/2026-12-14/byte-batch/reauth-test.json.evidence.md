# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.create ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615641Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "kind": "document",
  "meta": {
    "artifact_type_key": "business_capability_map",
    "authoring_key": "t19f-business_capability_map-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "bdaaf5bb7543eea67273cd3c258e00d2efb01e4a604ed8ffe15e693c4c017a92",
    "model_id": "01a23054-ec34-7352-bb42-f6a8ad558a3e",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23057-6870-7395-9a0c-42f609351a4d",
      "content_type": "image/svg+xml",
      "document_id": "01a23057-6870-7395-9a0c-42f609351a4d",
      "sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484"
    },
    "render_sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 5202,
    "unit": "T19F",
    "view_id": "01a23055-fd80-790c-996d-47f7add10858"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5202,
  "status": "active",
  "title": "T19F \u2014 Business capability map \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:08.615641Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615641Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "kind": "document",
  "meta": {
    "artifact_type_key": "business_capability_map",
    "authoring_key": "t19f-business_capability_map-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "bdaaf5bb7543eea67273cd3c258e00d2efb01e4a604ed8ffe15e693c4c017a92",
    "model_id": "01a23054-ec34-7352-bb42-f6a8ad558a3e",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23057-6870-7395-9a0c-42f609351a4d",
      "content_type": "image/svg+xml",
      "document_id": "01a23057-6870-7395-9a0c-42f609351a4d",
      "sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484"
    },
    "render_sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 5202,
    "unit": "T19F",
    "view_id": "01a23055-fd80-790c-996d-47f7add10858"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5202,
  "status": "active",
  "title": "T19F \u2014 Business capability map \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:08.615641Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.create ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-7014-b651-82934bf71ada",
  "kind": "document",
  "meta": {
    "artifact_type_key": "solution_concept",
    "authoring_key": "t19f-solution_concept-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "61e9615cff80f4399ea09f718a6570cbcc8ba13e82aa9319e7f263614b8acd57",
    "model_id": "01a23048-0cb4-7c9a-85b7-61eac0010711",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23051-e7ac-77be-a863-2f271605b738",
      "content_type": "image/svg+xml",
      "document_id": "01a23051-e7ac-77be-a863-2f271605b738",
      "sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c"
    },
    "render_sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 13490,
    "unit": "T19F",
    "view_id": "01a2304b-3858-757c-aaaa-6724d5797712"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 13490,
  "status": "active",
  "title": "T19F \u2014 Solution concept diagram \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:08.615760Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-7014-b651-82934bf71ada",
  "kind": "document",
  "meta": {
    "artifact_type_key": "solution_concept",
    "authoring_key": "t19f-solution_concept-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "61e9615cff80f4399ea09f718a6570cbcc8ba13e82aa9319e7f263614b8acd57",
    "model_id": "01a23048-0cb4-7c9a-85b7-61eac0010711",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23051-e7ac-77be-a863-2f271605b738",
      "content_type": "image/svg+xml",
      "document_id": "01a23051-e7ac-77be-a863-2f271605b738",
      "sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c"
    },
    "render_sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 13490,
    "unit": "T19F",
    "view_id": "01a2304b-3858-757c-aaaa-6724d5797712"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 13490,
  "status": "active",
  "title": "T19F \u2014 Solution concept diagram \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:08.615760Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-7014-b651-82934bf71ada",
  "kind": "document",
  "meta": {
    "artifact_type_key": "solution_concept",
    "authoring_key": "t19f-solution_concept-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "61e9615cff80f4399ea09f718a6570cbcc8ba13e82aa9319e7f263614b8acd57",
    "model_id": "01a23048-0cb4-7c9a-85b7-61eac0010711",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23051-e7ac-77be-a863-2f271605b738",
      "content_type": "image/svg+xml",
      "document_id": "01a23051-e7ac-77be-a863-2f271605b738",
      "sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c"
    },
    "render_sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 13490,
    "unit": "T19F",
    "view_id": "01a2304b-3858-757c-aaaa-6724d5797712"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-14T18:04:12.026513Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 13490,
  "status": "active",
  "title": "T19F \u2014 Solution concept diagram \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:12.026513Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615760Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-7014-b651-82934bf71ada",
  "kind": "document",
  "meta": {
    "artifact_type_key": "solution_concept",
    "authoring_key": "t19f-solution_concept-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "61e9615cff80f4399ea09f718a6570cbcc8ba13e82aa9319e7f263614b8acd57",
    "model_id": "01a23048-0cb4-7c9a-85b7-61eac0010711",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23051-e7ac-77be-a863-2f271605b738",
      "content_type": "image/svg+xml",
      "document_id": "01a23051-e7ac-77be-a863-2f271605b738",
      "sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c"
    },
    "render_sha256": "d8cda51177aa2e550d5c9727739be8ec2adcdf72422e03e4cf5253cb933dbf3c",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 13490,
    "unit": "T19F",
    "view_id": "01a2304b-3858-757c-aaaa-6724d5797712"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-14T18:04:12.026513Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 13490,
  "status": "active",
  "title": "T19F \u2014 Solution concept diagram \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:12.026513Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615641Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "kind": "document",
  "meta": {
    "artifact_type_key": "business_capability_map",
    "authoring_key": "t19f-business_capability_map-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "bdaaf5bb7543eea67273cd3c258e00d2efb01e4a604ed8ffe15e693c4c017a92",
    "model_id": "01a23054-ec34-7352-bb42-f6a8ad558a3e",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23057-6870-7395-9a0c-42f609351a4d",
      "content_type": "image/svg+xml",
      "document_id": "01a23057-6870-7395-9a0c-42f609351a4d",
      "sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484"
    },
    "render_sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 5202,
    "unit": "T19F",
    "view_id": "01a23055-fd80-790c-996d-47f7add10858"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-14T18:04:11.985242Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5202,
  "status": "active",
  "title": "T19F \u2014 Business capability map \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:11.985242Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": null,
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
  "content_type": "image/svg+xml",
  "created_at": "2026-12-14T18:04:08.615641Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "kind": "document",
  "meta": {
    "artifact_type_key": "business_capability_map",
    "authoring_key": "t19f-business_capability_map-v1",
    "category": "architecture-artifact-instance",
    "content_type": "image/svg+xml",
    "graph_hash": "bdaaf5bb7543eea67273cd3c258e00d2efb01e4a604ed8ffe15e693c4c017a92",
    "model_id": "01a23054-ec34-7352-bb42-f6a8ad558a3e",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a23057-6870-7395-9a0c-42f609351a4d",
      "content_type": "image/svg+xml",
      "document_id": "01a23057-6870-7395-9a0c-42f609351a4d",
      "sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484"
    },
    "render_sha256": "dc45508a657c956372c9ceecefc1d71003aa77cffecd54c2aa88a7442f627484",
    "renderer_version": "conveyor-render/2",
    "size_bytes": 5202,
    "unit": "T19F",
    "view_id": "01a23055-fd80-790c-996d-47f7add10858"
  },
  "parent_document_id": null,
  "project_id": "01a210ba-b6cb-76cc-82a3-a2b45cfb498f",
  "publish_requested_at": "2026-12-14T18:04:11.985242Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5202,
  "status": "active",
  "title": "T19F \u2014 Business capability map \u2014 rendered svg",
  "unit": "T19F",
  "updated_at": "2026-12-14T18:04:11.985242Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T18:04:15.442049Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a23057-6870-7395-9a0c-42f609351a4d as a new version with the same body (sha256 dc45508a657c), then publish 01a275b9-ec87-75cc-a8e1-260bb4b0ace7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a275ba-07b8-723b-9bb1-f1d94ae50af2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T18:04:15.442049Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a23057-6870-7395-9a0c-42f609351a4d as a new version with the same body (sha256 dc45508a657c), then publish 01a275b9-ec87-75cc-a8e1-260bb4b0ace7 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a275ba-07b8-723b-9bb1-f1d94ae50af2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a275b9-ec87-75cc-a8e1-260bb4b0ace7",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T18:04:15.441630Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a23051-e7ac-77be-a863-2f271605b738 as a new version with the same body (sha256 d8cda51177aa), then publish 01a275b9-ec87-7014-b651-82934bf71ada under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a275ba-07b7-7e84-9eaa-e1ffb6c81d3d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a275b9-ec87-7014-b651-82934bf71ada",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a275b9-ec87-7014-b651-82934bf71ada",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T18:04:15.441630Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a23051-e7ac-77be-a863-2f271605b738 as a new version with the same body (sha256 d8cda51177aa), then publish 01a275b9-ec87-7014-b651-82934bf71ada under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a275ba-07b7-7e84-9eaa-e1ffb6c81d3d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a275b9-ec87-7014-b651-82934bf71ada",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a275b9-ec87-7014-b651-82934bf71ada",
  "version": 1
}
```
