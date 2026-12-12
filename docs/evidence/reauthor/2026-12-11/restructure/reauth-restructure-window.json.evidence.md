# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# The programme site is live\n\n## Claim\n\nThis output is the first published through the app itself.\n\n## Evidence\n\nIt was composed on P0 through the operator CLI, stored in Postgres, and marked publishable by the run that created it.\n\nThe design site now reads the programme and its published outputs from the database: `snapshot.js`, `outputs.js` and every output page are live routes, not files copied by a publish.\n\n## Verification\n\nNone recorded in the original body.\n\n## Links\n\nNone recorded in the original body.\n\n## Gap\n\nNone recorded in the original body.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T21:01:17.860810Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1ded3-c134-7788-983c-69702f004525",
      "document_id": "01a1ded3-c134-7788-983c-69702f004525",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/restructure/bodies/01a1ded3-c134-7788-983c-69702f004525.md",
        "rationale": "the pre-template original body, text preserved verbatim, restructured under the evidence template's headings",
        "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
        "source": "the live document body (documents.get)"
      },
      "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44"
    },
    "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
    "size_bytes": 562
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 562,
  "status": "active",
  "title": "The programme site is live",
  "unit": null,
  "updated_at": "2026-12-11T21:01:17.860810Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# The programme site is live\n\n## Claim\n\nThis output is the first published through the app itself.\n\n## Evidence\n\nIt was composed on P0 through the operator CLI, stored in Postgres, and marked publishable by the run that created it.\n\nThe design site now reads the programme and its published outputs from the database: `snapshot.js`, `outputs.js` and every output page are live routes, not files copied by a publish.\n\n## Verification\n\nNone recorded in the original body.\n\n## Links\n\nNone recorded in the original body.\n\n## Gap\n\nNone recorded in the original body.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T21:01:17.860810Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1ded3-c134-7788-983c-69702f004525",
      "document_id": "01a1ded3-c134-7788-983c-69702f004525",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/restructure/bodies/01a1ded3-c134-7788-983c-69702f004525.md",
        "rationale": "the pre-template original body, text preserved verbatim, restructured under the evidence template's headings",
        "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
        "source": "the live document body (documents.get)"
      },
      "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44"
    },
    "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
    "size_bytes": 562
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 562,
  "status": "active",
  "title": "The programme site is live",
  "unit": null,
  "updated_at": "2026-12-11T21:01:17.860810Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# The programme site is live\n\n## Claim\n\nThis output is the first published through the app itself.\n\n## Evidence\n\nIt was composed on P0 through the operator CLI, stored in Postgres, and marked publishable by the run that created it.\n\nThe design site now reads the programme and its published outputs from the database: `snapshot.js`, `outputs.js` and every output page are live routes, not files copied by a publish.\n\n## Verification\n\nNone recorded in the original body.\n\n## Links\n\nNone recorded in the original body.\n\n## Gap\n\nNone recorded in the original body.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T21:01:17.860810Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1ded3-c134-7788-983c-69702f004525",
      "document_id": "01a1ded3-c134-7788-983c-69702f004525",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/restructure/bodies/01a1ded3-c134-7788-983c-69702f004525.md",
        "rationale": "the pre-template original body, text preserved verbatim, restructured under the evidence template's headings",
        "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
        "source": "the live document body (documents.get)"
      },
      "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44"
    },
    "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
    "size_bytes": 562
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T21:01:21.962040Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 562,
  "status": "active",
  "title": "The programme site is live",
  "unit": null,
  "updated_at": "2026-12-11T21:01:21.962040Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# The programme site is live\n\n## Claim\n\nThis output is the first published through the app itself.\n\n## Evidence\n\nIt was composed on P0 through the operator CLI, stored in Postgres, and marked publishable by the run that created it.\n\nThe design site now reads the programme and its published outputs from the database: `snapshot.js`, `outputs.js` and every output page are live routes, not files copied by a publish.\n\n## Verification\n\nNone recorded in the original body.\n\n## Links\n\nNone recorded in the original body.\n\n## Gap\n\nNone recorded in the original body.\n",
  "card_id": null,
  "category": "evidence",
  "content_hash": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T21:01:17.860810Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
  "kind": "document",
  "meta": {
    "category": "evidence",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "evidence",
      "claim_id": "output:01a1ded3-c134-7788-983c-69702f004525",
      "document_id": "01a1ded3-c134-7788-983c-69702f004525",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-11/restructure/bodies/01a1ded3-c134-7788-983c-69702f004525.md",
        "rationale": "the pre-template original body, text preserved verbatim, restructured under the evidence template's headings",
        "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
        "source": "the live document body (documents.get)"
      },
      "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44"
    },
    "sha256": "53e1c174bc2dda78174928179217dbf4c9ac294264ec41b834d33b16a55d4b44",
    "size_bytes": 562
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-11T21:01:21.962040Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 562,
  "status": "active",
  "title": "The programme site is live",
  "unit": null,
  "updated_at": "2026-12-11T21:01:21.962040Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: approvals.request ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T21:01:25.341773Z",
  "decisions": [],
  "description": "Re-author the evidence output 01a1ded3-c134-7788-983c-69702f004525 as a new version with the same body (sha256 53e1c174bc2d), then publish 01a266e9-0910-752d-b170-e9a28d0f45ea under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a266e9-26c8-76a7-86be-f492802583c5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a266e9-0910-752d-b170-e9a28d0f45ea",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-11T21:01:25.341773Z",
  "decisions": [],
  "description": "Re-author the evidence output 01a1ded3-c134-7788-983c-69702f004525 as a new version with the same body (sha256 53e1c174bc2d), then publish 01a266e9-0910-752d-b170-e9a28d0f45ea under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a266e9-26c8-76a7-86be-f492802583c5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a266e9-0910-752d-b170-e9a28d0f45ea",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a266e9-0910-752d-b170-e9a28d0f45ea",
  "version": 1
}
```
