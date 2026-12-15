# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# S04 Stakeholder Map\n\n## Metadata\n\nRetrospective matrix for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe matrix names who S04 answers to. The consumers are the S12/S13/S14 gates that read `.actions[]` from the manifest without guessing and the S05\u2013S11 slices that add domain actions without adding a surface; the sources are fr's registry and the agent runtime catalog whose field sets the slice carries; the operators run migrations and guard the contract in CI; external services describe themselves through `openapi.json`; and the tenant's users receive only the tools their scopes permit. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Driver, Goal and Objective Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Stakeholder Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:39.597123Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "document_id": "01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a"
    },
    "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
    "size_bytes": 2004
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2004,
  "status": "active",
  "title": "S04 Stakeholder Map",
  "unit": null,
  "updated_at": "2026-12-14T13:03:39.597123Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Stakeholder Map\n\n## Metadata\n\nRetrospective matrix for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe matrix names who S04 answers to. The consumers are the S12/S13/S14 gates that read `.actions[]` from the manifest without guessing and the S05\u2013S11 slices that add domain actions without adding a surface; the sources are fr's registry and the agent runtime catalog whose field sets the slice carries; the operators run migrations and guard the contract in CI; external services describe themselves through `openapi.json`; and the tenant's users receive only the tools their scopes permit. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Driver, Goal and Objective Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Stakeholder Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:39.597123Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "document_id": "01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a"
    },
    "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
    "size_bytes": 2004
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2004,
  "status": "active",
  "title": "S04 Stakeholder Map",
  "unit": null,
  "updated_at": "2026-12-14T13:03:39.597123Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Stakeholder Map\n\n## Metadata\n\nRetrospective matrix for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe matrix names who S04 answers to. The consumers are the S12/S13/S14 gates that read `.actions[]` from the manifest without guessing and the S05\u2013S11 slices that add domain actions without adding a surface; the sources are fr's registry and the agent runtime catalog whose field sets the slice carries; the operators run migrations and guard the contract in CI; external services describe themselves through `openapi.json`; and the tenant's users receive only the tools their scopes permit. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Driver, Goal and Objective Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Stakeholder Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:39.597123Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "document_id": "01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a"
    },
    "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
    "size_bytes": 2004
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:03:43.332526Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2004,
  "status": "active",
  "title": "S04 Stakeholder Map",
  "unit": null,
  "updated_at": "2026-12-14T13:03:43.332526Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Stakeholder Map\n\n## Metadata\n\nRetrospective matrix for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe matrix names who S04 answers to. The consumers are the S12/S13/S14 gates that read `.actions[]` from the manifest without guessing and the S05\u2013S11 slices that add domain actions without adding a surface; the sources are fr's registry and the agent runtime catalog whose field sets the slice carries; the operators run migrations and guard the contract in CI; external services describe themselves through `openapi.json`; and the tenant's users receive only the tools their scopes permit. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Driver, Goal and Objective Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Stakeholder Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:39.597123Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "document_id": "01a2221e-cf05-71cb-9b28-d1424dd24c16",
      "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a"
    },
    "sha256": "a3f2394f9f9707db7dd3bc8e2e4d019725fe63e2c65ddeb6eef6a9dd923cd90a",
    "size_bytes": 2004
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:03:43.332526Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2004,
  "status": "active",
  "title": "S04 Stakeholder Map",
  "unit": null,
  "updated_at": "2026-12-14T13:03:43.332526Z",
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
  "created_at": "2026-12-14T13:03:46.902853Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221e-cf05-71cb-9b28-d1424dd24c16 as a new version with the same body (sha256 a3f2394f9f97), then publish 01a274a6-d2a5-7462-bf43-f834068ce90f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a6-efc4-7a63-90fb-75af325c52d1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a6-d2a5-7462-bf43-f834068ce90f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:03:46.902853Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221e-cf05-71cb-9b28-d1424dd24c16 as a new version with the same body (sha256 a3f2394f9f97), then publish 01a274a6-d2a5-7462-bf43-f834068ce90f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a6-efc4-7a63-90fb-75af325c52d1",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a6-d2a5-7462-bf43-f834068ce90f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a6-d2a5-7462-bf43-f834068ce90f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Driver, Goal and Objective Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue records why the slice exists. Two drivers \u2014 four generated artefacts drifting apart, and the legacy surface proliferation of 24 node packages plus fr's 88 capability declarations \u2014 force one goal, the SPEC \u00a78 S4 gate of twenty actions identical over HTTP and MCP, and five objectives that reach it: a single declaration, a fail-closed registry, invocation integrity, external integration and scope-filtered MCP parity. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Requirements Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Driver, Goal and Objective Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:52.476576Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "document_id": "01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368"
    },
    "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
    "size_bytes": 1978
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1978,
  "status": "active",
  "title": "S04 Driver, Goal and Objective Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:03:52.476576Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Driver, Goal and Objective Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue records why the slice exists. Two drivers \u2014 four generated artefacts drifting apart, and the legacy surface proliferation of 24 node packages plus fr's 88 capability declarations \u2014 force one goal, the SPEC \u00a78 S4 gate of twenty actions identical over HTTP and MCP, and five objectives that reach it: a single declaration, a fail-closed registry, invocation integrity, external integration and scope-filtered MCP parity. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Requirements Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Driver, Goal and Objective Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:52.476576Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "document_id": "01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368"
    },
    "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
    "size_bytes": 1978
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1978,
  "status": "active",
  "title": "S04 Driver, Goal and Objective Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:03:52.476576Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Driver, Goal and Objective Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue records why the slice exists. Two drivers \u2014 four generated artefacts drifting apart, and the legacy surface proliferation of 24 node packages plus fr's 88 capability declarations \u2014 force one goal, the SPEC \u00a78 S4 gate of twenty actions identical over HTTP and MCP, and five objectives that reach it: a single declaration, a fail-closed registry, invocation integrity, external integration and scope-filtered MCP parity. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Requirements Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Driver, Goal and Objective Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:52.476576Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "document_id": "01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368"
    },
    "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
    "size_bytes": 1978
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:03:56.036906Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1978,
  "status": "active",
  "title": "S04 Driver, Goal and Objective Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:03:56.036906Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Driver, Goal and Objective Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue records why the slice exists. Two drivers \u2014 four generated artefacts drifting apart, and the legacy surface proliferation of 24 node packages plus fr's 88 capability declarations \u2014 force one goal, the SPEC \u00a78 S4 gate of twenty actions identical over HTTP and MCP, and five objectives that reach it: a single declaration, a fail-closed registry, invocation integrity, external integration and scope-filtered MCP parity. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Requirements Catalogue** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Driver, Goal and Objective Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:03:52.476576Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "document_id": "01a2221e-f52c-75ad-850d-9d453ab1c7e0",
      "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368"
    },
    "sha256": "5ee5ee7edd2ac8bfeda5d328ba39986912675f69820b92270f03f8f99c25c368",
    "size_bytes": 1978
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:03:56.036906Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1978,
  "status": "active",
  "title": "S04 Driver, Goal and Objective Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:03:56.036906Z",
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
  "created_at": "2026-12-14T13:04:00.946666Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221e-f52c-75ad-850d-9d453ab1c7e0 as a new version with the same body (sha256 5ee5ee7edd2a), then publish 01a274a7-04f5-72f3-a1e2-65c74e9fd785 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-26b0-72bc-801a-5651ad4f5ce2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:04:00.946666Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221e-f52c-75ad-850d-9d453ab1c7e0 as a new version with the same body (sha256 5ee5ee7edd2a), then publish 01a274a7-04f5-72f3-a1e2-65c74e9fd785 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-26b0-72bc-801a-5651ad4f5ce2",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-04f5-72f3-a1e2-65c74e9fd785",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-04f5-72f3-a1e2-65c74e9fd785",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Requirements Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe requirements are the gate restated as testable statements. The functional set is the manifest route, the invocation route, the sixteen internal actions and the four `fixtures.*` external actions; the non-functional set is HTTP/MCP parity, scoped idempotent replay, the deadline that bounds every invocation, and the stable RFC 9457 mapping of external failures. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Solution Concept Diagram** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Requirements Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:06.429416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-1d4d-7377-9299-980f6706600d",
      "document_id": "01a2221f-1d4d-7377-9299-980f6706600d",
      "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04"
    },
    "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
    "size_bytes": 1880
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1880,
  "status": "active",
  "title": "S04 Requirements Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:06.429416Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Requirements Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe requirements are the gate restated as testable statements. The functional set is the manifest route, the invocation route, the sixteen internal actions and the four `fixtures.*` external actions; the non-functional set is HTTP/MCP parity, scoped idempotent replay, the deadline that bounds every invocation, and the stable RFC 9457 mapping of external failures. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Solution Concept Diagram** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Requirements Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:06.429416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-1d4d-7377-9299-980f6706600d",
      "document_id": "01a2221f-1d4d-7377-9299-980f6706600d",
      "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04"
    },
    "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
    "size_bytes": 1880
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1880,
  "status": "active",
  "title": "S04 Requirements Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:06.429416Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Requirements Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe requirements are the gate restated as testable statements. The functional set is the manifest route, the invocation route, the sixteen internal actions and the four `fixtures.*` external actions; the non-functional set is HTTP/MCP parity, scoped idempotent replay, the deadline that bounds every invocation, and the stable RFC 9457 mapping of external failures. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Solution Concept Diagram** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Requirements Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:06.429416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-1d4d-7377-9299-980f6706600d",
      "document_id": "01a2221f-1d4d-7377-9299-980f6706600d",
      "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04"
    },
    "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
    "size_bytes": 1880
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:10.611999Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1880,
  "status": "active",
  "title": "S04 Requirements Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:10.611999Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Requirements Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe requirements are the gate restated as testable statements. The functional set is the manifest route, the invocation route, the sixteen internal actions and the four `fixtures.*` external actions; the non-functional set is HTTP/MCP parity, scoped idempotent replay, the deadline that bounds every invocation, and the stable RFC 9457 mapping of external failures. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Solution Concept Diagram** as a `derivation`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Requirements Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:06.429416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-1d4d-7377-9299-980f6706600d",
      "document_id": "01a2221f-1d4d-7377-9299-980f6706600d",
      "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04"
    },
    "sha256": "ca729080d4d6507983ce3dccc93301b0a3eda81434b7b9c28377aa259035ee04",
    "size_bytes": 1880
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:10.611999Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1880,
  "status": "active",
  "title": "S04 Requirements Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:10.611999Z",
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
  "created_at": "2026-12-14T13:04:15.158927Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-1d4d-7377-9299-980f6706600d as a new version with the same body (sha256 ca729080d4d6), then publish 01a274a7-3b85-765d-8499-f152f337a6f8 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-5e29-7be7-9729-d9756b256d47",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-3b85-765d-8499-f152f337a6f8",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:04:15.158927Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-1d4d-7377-9299-980f6706600d as a new version with the same body (sha256 ca729080d4d6), then publish 01a274a7-3b85-765d-8499-f152f337a6f8 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-5e29-7be7-9729-d9756b256d47",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-3b85-765d-8499-f152f337a6f8",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-3b85-765d-8499-f152f337a6f8",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Solution Concept Diagram\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe solution shape has six components and two flows. `crates/actions-derive` emits the spec value and the `inventory::submit!` from one `#[action]`; the `crates/actions` `Registry` collects and validates them once; the invocation path carries every call; the MCP surface serves the same registry at `/mcp`; the OpenAPI fold and lock project a literal path item per action; and the external ingester derives `kind: external` actions. The boot assertion fails startup before bind when the binary and the database disagree. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Business Capability Map** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Solution Concept Diagram` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:21.038952Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-748b-72e9-a08a-532168e71b27",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "document_id": "01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699"
    },
    "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
    "size_bytes": 2038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2038,
  "status": "active",
  "title": "S04 Solution Concept Diagram",
  "unit": null,
  "updated_at": "2026-12-14T13:04:21.038952Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Solution Concept Diagram\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe solution shape has six components and two flows. `crates/actions-derive` emits the spec value and the `inventory::submit!` from one `#[action]`; the `crates/actions` `Registry` collects and validates them once; the invocation path carries every call; the MCP surface serves the same registry at `/mcp`; the OpenAPI fold and lock project a literal path item per action; and the external ingester derives `kind: external` actions. The boot assertion fails startup before bind when the binary and the database disagree. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Business Capability Map** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Solution Concept Diagram` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:21.038952Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-748b-72e9-a08a-532168e71b27",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "document_id": "01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699"
    },
    "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
    "size_bytes": 2038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2038,
  "status": "active",
  "title": "S04 Solution Concept Diagram",
  "unit": null,
  "updated_at": "2026-12-14T13:04:21.038952Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Solution Concept Diagram\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe solution shape has six components and two flows. `crates/actions-derive` emits the spec value and the `inventory::submit!` from one `#[action]`; the `crates/actions` `Registry` collects and validates them once; the invocation path carries every call; the MCP surface serves the same registry at `/mcp`; the OpenAPI fold and lock project a literal path item per action; and the external ingester derives `kind: external` actions. The boot assertion fails startup before bind when the binary and the database disagree. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Business Capability Map** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Solution Concept Diagram` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:21.038952Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-748b-72e9-a08a-532168e71b27",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "document_id": "01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699"
    },
    "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
    "size_bytes": 2038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:24.791013Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2038,
  "status": "active",
  "title": "S04 Solution Concept Diagram",
  "unit": null,
  "updated_at": "2026-12-14T13:04:24.791013Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Solution Concept Diagram\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe solution shape has six components and two flows. `crates/actions-derive` emits the spec value and the `inventory::submit!` from one `#[action]`; the `crates/actions` `Registry` collects and validates them once; the invocation path carries every call; the MCP surface serves the same registry at `/mcp`; the OpenAPI fold and lock project a literal path item per action; and the external ingester derives `kind: external` actions. The boot assertion fails startup before bind when the binary and the database disagree. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Business Capability Map** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Solution Concept Diagram` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:21.038952Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-748b-72e9-a08a-532168e71b27",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "document_id": "01a2221f-44c6-7046-bf9c-043d17e3ac19",
      "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699"
    },
    "sha256": "0bfe5012ed3824f76a382fb105ccb30cfc2388dc5655c3222e00f0f590518699",
    "size_bytes": 2038
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:24.791013Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2038,
  "status": "active",
  "title": "S04 Solution Concept Diagram",
  "unit": null,
  "updated_at": "2026-12-14T13:04:24.791013Z",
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
  "created_at": "2026-12-14T13:04:28.230408Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-44c6-7046-bf9c-043d17e3ac19 as a new version with the same body (sha256 0bfe5012ed38), then publish 01a274a7-748b-72e9-a08a-532168e71b27 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-9137-7994-99d6-7450ee5dfa8a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-748b-72e9-a08a-532168e71b27",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-748b-72e9-a08a-532168e71b27",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:04:28.230408Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-44c6-7046-bf9c-043d17e3ac19 as a new version with the same body (sha256 0bfe5012ed38), then publish 01a274a7-748b-72e9-a08a-532168e71b27 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-9137-7994-99d6-7450ee5dfa8a",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-748b-72e9-a08a-532168e71b27",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-748b-72e9-a08a-532168e71b27",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Business Capability Map\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe capability map states what the slice leaves behind. The action declaration and its projections, a registry that fails closed, idempotent invocation, external action ingest under the same contract, contained outbound failures, MCP parity and an OpenAPI lock that catches drift before release. Workflow actions stay declared and deferred: the enum carries the kind, the engine belongs to S13. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Data Entity Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Business Capability Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:33.726980Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "document_id": "01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3"
    },
    "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
    "size_bytes": 1908
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1908,
  "status": "active",
  "title": "S04 Business Capability Map",
  "unit": null,
  "updated_at": "2026-12-14T13:04:33.726980Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Business Capability Map\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe capability map states what the slice leaves behind. The action declaration and its projections, a registry that fails closed, idempotent invocation, external action ingest under the same contract, contained outbound failures, MCP parity and an OpenAPI lock that catches drift before release. Workflow actions stay declared and deferred: the enum carries the kind, the engine belongs to S13. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Data Entity Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Business Capability Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:33.726980Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "document_id": "01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3"
    },
    "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
    "size_bytes": 1908
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1908,
  "status": "active",
  "title": "S04 Business Capability Map",
  "unit": null,
  "updated_at": "2026-12-14T13:04:33.726980Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Business Capability Map\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe capability map states what the slice leaves behind. The action declaration and its projections, a registry that fails closed, idempotent invocation, external action ingest under the same contract, contained outbound failures, MCP parity and an OpenAPI lock that catches drift before release. Workflow actions stay declared and deferred: the enum carries the kind, the engine belongs to S13. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Data Entity Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Business Capability Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:33.726980Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "document_id": "01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3"
    },
    "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
    "size_bytes": 1908
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:37.450365Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1908,
  "status": "active",
  "title": "S04 Business Capability Map",
  "unit": null,
  "updated_at": "2026-12-14T13:04:37.450365Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Business Capability Map\n\n## Metadata\n\nRetrospective diagram for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe capability map states what the slice leaves behind. The action declaration and its projections, a registry that fails closed, idempotent invocation, external action ingest under the same contract, contained outbound failures, MCP parity and an OpenAPI lock that catches drift before release. Workflow actions stay declared and deferred: the enum carries the kind, the engine belongs to S13. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Data Entity Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Business Capability Map` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:33.726980Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "document_id": "01a2221f-6d03-73f8-a2a0-bd790e6370f4",
      "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3"
    },
    "sha256": "9a6847f9b508139e7db0088d4eab285ec19ab822588d1ef51b4a519dc39613e3",
    "size_bytes": 1908
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:37.450365Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1908,
  "status": "active",
  "title": "S04 Business Capability Map",
  "unit": null,
  "updated_at": "2026-12-14T13:04:37.450365Z",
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
  "created_at": "2026-12-14T13:04:40.975333Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-6d03-73f8-a2a0-bd790e6370f4 as a new version with the same body (sha256 9a6847f9b508), then publish 01a274a7-a621-7117-9a7a-7a6491684f3f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-c304-7124-b44c-fcc03d8bb06c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-a621-7117-9a7a-7a6491684f3f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:04:40.975333Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-6d03-73f8-a2a0-bd790e6370f4 as a new version with the same body (sha256 9a6847f9b508), then publish 01a274a7-a621-7117-9a7a-7a6491684f3f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-c304-7124-b44c-fcc03d8bb06c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-a621-7117-9a7a-7a6491684f3f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-a621-7117-9a7a-7a6491684f3f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Data Entity Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue lists the record S04 owns or relies on. The declaration is `ActionSpec`; the projection is `ActionManifest`; the tables are `action_registry`, `idempotency_key`, `action_invocation` and the S02 `audit_event`; the derived artefact is `served-spec.lock.json`; and the ingested external specification is pinned as its own record. S04 writes no event row; the outbox is S02's. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Technology Standards Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Data Entity Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:46.370427Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-9296-7045-8761-704cbc27c822",
      "document_id": "01a2221f-9296-7045-8761-704cbc27c822",
      "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8"
    },
    "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
    "size_bytes": 1905
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1905,
  "status": "active",
  "title": "S04 Data Entity Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:46.370427Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Data Entity Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue lists the record S04 owns or relies on. The declaration is `ActionSpec`; the projection is `ActionManifest`; the tables are `action_registry`, `idempotency_key`, `action_invocation` and the S02 `audit_event`; the derived artefact is `served-spec.lock.json`; and the ingested external specification is pinned as its own record. S04 writes no event row; the outbox is S02's. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Technology Standards Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Data Entity Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:46.370427Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-9296-7045-8761-704cbc27c822",
      "document_id": "01a2221f-9296-7045-8761-704cbc27c822",
      "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8"
    },
    "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
    "size_bytes": 1905
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1905,
  "status": "active",
  "title": "S04 Data Entity Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:46.370427Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Data Entity Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue lists the record S04 owns or relies on. The declaration is `ActionSpec`; the projection is `ActionManifest`; the tables are `action_registry`, `idempotency_key`, `action_invocation` and the S02 `audit_event`; the derived artefact is `served-spec.lock.json`; and the ingested external specification is pinned as its own record. S04 writes no event row; the outbox is S02's. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Technology Standards Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Data Entity Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:46.370427Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-9296-7045-8761-704cbc27c822",
      "document_id": "01a2221f-9296-7045-8761-704cbc27c822",
      "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8"
    },
    "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
    "size_bytes": 1905
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:49.903914Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1905,
  "status": "active",
  "title": "S04 Data Entity Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:49.903914Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Data Entity Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe catalogue lists the record S04 owns or relies on. The declaration is `ActionSpec`; the projection is `ActionManifest`; the tables are `action_registry`, `idempotency_key`, `action_invocation` and the S02 `audit_event`; the derived artefact is `served-spec.lock.json`; and the ingested external specification is pinned as its own record. S04 writes no event row; the outbox is S02's. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Technology Standards Catalogue** as a `dependency`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Data Entity Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:46.370427Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-9296-7045-8761-704cbc27c822",
      "document_id": "01a2221f-9296-7045-8761-704cbc27c822",
      "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8"
    },
    "sha256": "79d9cda8aca155c0bc96d89ad2a2df7fe67cc9cf9087cb97f8cba8ba14311db8",
    "size_bytes": 1905
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:04:49.903914Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1905,
  "status": "active",
  "title": "S04 Data Entity Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:49.903914Z",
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
  "created_at": "2026-12-14T13:04:53.565235Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-9296-7045-8761-704cbc27c822 as a new version with the same body (sha256 79d9cda8aca1), then publish 01a274a7-d77b-721a-b4c6-3f61ece18419 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-f42b-7bd6-ba48-828f472ee87b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-d77b-721a-b4c6-3f61ece18419",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:04:53.565235Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-9296-7045-8761-704cbc27c822 as a new version with the same body (sha256 79d9cda8aca1), then publish 01a274a7-d77b-721a-b4c6-3f61ece18419 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a7-f42b-7bd6-ba48-828f472ee87b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a7-d77b-721a-b4c6-3f61ece18419",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a7-d77b-721a-b4c6-3f61ece18419",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# S04 Technology Standards Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe standards are those the plan pins. The Rust workspace and the `schemars`/JSON Schema pair keep one declaration and one schema; `rmcp` streamable HTTP is the MCP transport; `openapiv3` with `OpenApiRouter` folds and ingests OpenAPI; RFC 9457 problem details are the only error shape; PostgreSQL with row-level security holds the registry and the invocation state; and the workspace quality gate is the slice's own preflight. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Stakeholder Map** as a `reuse`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Technology Standards Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:58.853790Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-b9bb-7119-b438-12d815cff06d",
      "document_id": "01a2221f-b9bb-7119-b438-12d815cff06d",
      "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade"
    },
    "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
    "size_bytes": 1944
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1944,
  "status": "active",
  "title": "S04 Technology Standards Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:58.853790Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Technology Standards Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe standards are those the plan pins. The Rust workspace and the `schemars`/JSON Schema pair keep one declaration and one schema; `rmcp` streamable HTTP is the MCP transport; `openapiv3` with `OpenApiRouter` folds and ingests OpenAPI; RFC 9457 problem details are the only error shape; PostgreSQL with row-level security holds the registry and the invocation state; and the workspace quality gate is the slice's own preflight. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Stakeholder Map** as a `reuse`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Technology Standards Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:58.853790Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-b9bb-7119-b438-12d815cff06d",
      "document_id": "01a2221f-b9bb-7119-b438-12d815cff06d",
      "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade"
    },
    "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
    "size_bytes": 1944
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1944,
  "status": "active",
  "title": "S04 Technology Standards Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:04:58.853790Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# S04 Technology Standards Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe standards are those the plan pins. The Rust workspace and the `schemars`/JSON Schema pair keep one declaration and one schema; `rmcp` streamable HTTP is the MCP transport; `openapiv3` with `OpenApiRouter` folds and ingests OpenAPI; RFC 9457 problem details are the only error shape; PostgreSQL with row-level security holds the registry and the invocation state; and the workspace quality gate is the slice's own preflight. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Stakeholder Map** as a `reuse`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Technology Standards Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:58.853790Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-b9bb-7119-b438-12d815cff06d",
      "document_id": "01a2221f-b9bb-7119-b438-12d815cff06d",
      "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade"
    },
    "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
    "size_bytes": 1944
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:05:02.483507Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1944,
  "status": "active",
  "title": "S04 Technology Standards Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:05:02.483507Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# S04 Technology Standards Catalogue\n\n## Metadata\n\nRetrospective catalog for S04, authored 2026-11-26 from the record's own artefact row and the slice plan `docs/plans/slices/S04-action-registry.md`. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; reviewer the Architecture Board; subject project `01a1d039-0d28-7eb6-a62a-f420e742595c`. The row this pack re-versions was authored on 2026-11-22 and carries `meta.record: #526`, so the content is the slice's own, not a restatement.\n\n## Entries\n\nThe standards are those the plan pins. The Rust workspace and the `schemars`/JSON Schema pair keep one declaration and one schema; `rmcp` streamable HTTP is the MCP transport; `openapiv3` with `OpenApiRouter` folds and ingests OpenAPI; RFC 9457 problem details are the only error shape; PostgreSQL with row-level security holds the registry and the invocation state; and the workspace quality gate is the slice's own preflight. The rows below carry 8 entries; their `axis_a` and `axis_b` are the artefact's own vocabulary and the `value` object is the substance the \u00a78.1 create action stores.\n\n## Links\n\nThis artefact links to **S04 Stakeholder Map** as a `reuse`. The edge is the lifecycle order the standard seeds: the stakeholder questions shape the drivers, the drivers produce the requirements, the requirements select the solution, and the solution decomposes into capabilities, data and standards. No artefact in the set is an orphan.\n\n## Document\n\nThe artefact's published document is `S04 Technology Standards Catalogue` \u2014 its category-`architecture-artifact-instance` body carries the same four sections and is the row the mandatory-artefact standard resolves its Document section from. The factory publishes the document before it binds the artefact, so the row pins a real body from its first version and the standard's instance rule finds it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:04:58.853790Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2221f-b9bb-7119-b438-12d815cff06d",
      "document_id": "01a2221f-b9bb-7119-b438-12d815cff06d",
      "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade"
    },
    "sha256": "503fbe92a7fd648c6d5ed7f7c44a6326f6a4eaa9f2aaa1df2032ab5089840ade",
    "size_bytes": 1944
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-7eb6-a62a-f420e742595c",
  "publish_requested_at": "2026-12-14T13:05:02.483507Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1944,
  "status": "active",
  "title": "S04 Technology Standards Catalogue",
  "unit": null,
  "updated_at": "2026-12-14T13:05:02.483507Z",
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
  "created_at": "2026-12-14T13:05:06.295490Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-b9bb-7119-b438-12d815cff06d as a new version with the same body (sha256 503fbe92a7fd), then publish 01a274a8-0846-76c9-88cd-55e478ef1511 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-25ec-7ec2-b6df-28a66d3debbb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-0846-76c9-88cd-55e478ef1511",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:06.295490Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2221f-b9bb-7119-b438-12d815cff06d as a new version with the same body (sha256 503fbe92a7fd), then publish 01a274a8-0846-76c9-88cd-55e478ef1511 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-25ec-7ec2-b6df-28a66d3debbb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-0846-76c9-88cd-55e478ef1511",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-0846-76c9-88cd-55e478ef1511",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective matrix for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d. The record is the one authored on 2026-11-22 and re-read here act by act; nothing in it is a live elicitation.\n\n## Entries\n\nEight actors on the influence, interest and engagement axes. The development job family is the consumer whose only path to a backend is tools.call. The programme owner and the Architecture Board hold the decision and the approval, and the board acts under the standing delegation with an approver distinct from the requester. The programme architect is responsible for this retrospective record. The coding fleet owner registers the destination alias, tenant admins configure destructive approvals and BYO publication, and the platform operator publishes versions, probes and retires. The agent platform gateway is named as a boundary rather than a consumer.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as dependency, because the requirements fix what each actor receives from the broker. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the tool platform so each concern has a named owner and a stated engagement. Scope: the stakeholders of the tool platform and its two contracts. It was reconstructed retrospectively on 2026-11-26 from the recorded roles, not from a live elicitation, and it does not claim that any actor re-accepted the platform after the 2026-11-22 record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.916491Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22223-ebac-734f-a8ed-0dfd15656126",
      "document_id": "01a22223-ebac-734f-a8ed-0dfd15656126",
      "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3"
    },
    "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
    "size_bytes": 1792
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1792,
  "status": "active",
  "title": "Stakeholder Map \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:11.916491Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective matrix for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d. The record is the one authored on 2026-11-22 and re-read here act by act; nothing in it is a live elicitation.\n\n## Entries\n\nEight actors on the influence, interest and engagement axes. The development job family is the consumer whose only path to a backend is tools.call. The programme owner and the Architecture Board hold the decision and the approval, and the board acts under the standing delegation with an approver distinct from the requester. The programme architect is responsible for this retrospective record. The coding fleet owner registers the destination alias, tenant admins configure destructive approvals and BYO publication, and the platform operator publishes versions, probes and retires. The agent platform gateway is named as a boundary rather than a consumer.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as dependency, because the requirements fix what each actor receives from the broker. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the tool platform so each concern has a named owner and a stated engagement. Scope: the stakeholders of the tool platform and its two contracts. It was reconstructed retrospectively on 2026-11-26 from the recorded roles, not from a live elicitation, and it does not claim that any actor re-accepted the platform after the 2026-11-22 record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.916491Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22223-ebac-734f-a8ed-0dfd15656126",
      "document_id": "01a22223-ebac-734f-a8ed-0dfd15656126",
      "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3"
    },
    "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
    "size_bytes": 1792
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1792,
  "status": "active",
  "title": "Stakeholder Map \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:11.916491Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective matrix for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d. The record is the one authored on 2026-11-22 and re-read here act by act; nothing in it is a live elicitation.\n\n## Entries\n\nEight actors on the influence, interest and engagement axes. The development job family is the consumer whose only path to a backend is tools.call. The programme owner and the Architecture Board hold the decision and the approval, and the board acts under the standing delegation with an approver distinct from the requester. The programme architect is responsible for this retrospective record. The coding fleet owner registers the destination alias, tenant admins configure destructive approvals and BYO publication, and the platform operator publishes versions, probes and retires. The agent platform gateway is named as a boundary rather than a consumer.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as dependency, because the requirements fix what each actor receives from the broker. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the tool platform so each concern has a named owner and a stated engagement. Scope: the stakeholders of the tool platform and its two contracts. It was reconstructed retrospectively on 2026-11-26 from the recorded roles, not from a live elicitation, and it does not claim that any actor re-accepted the platform after the 2026-11-22 record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.916491Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22223-ebac-734f-a8ed-0dfd15656126",
      "document_id": "01a22223-ebac-734f-a8ed-0dfd15656126",
      "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3"
    },
    "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
    "size_bytes": 1792
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:15.375268Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1792,
  "status": "active",
  "title": "Stakeholder Map \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:15.375268Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective matrix for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d. The record is the one authored on 2026-11-22 and re-read here act by act; nothing in it is a live elicitation.\n\n## Entries\n\nEight actors on the influence, interest and engagement axes. The development job family is the consumer whose only path to a backend is tools.call. The programme owner and the Architecture Board hold the decision and the approval, and the board acts under the standing delegation with an approver distinct from the requester. The programme architect is responsible for this retrospective record. The coding fleet owner registers the destination alias, tenant admins configure destructive approvals and BYO publication, and the platform operator publishes versions, probes and retires. The agent platform gateway is named as a boundary rather than a consumer.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as dependency, because the requirements fix what each actor receives from the broker. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the tool platform so each concern has a named owner and a stated engagement. Scope: the stakeholders of the tool platform and its two contracts. It was reconstructed retrospectively on 2026-11-26 from the recorded roles, not from a live elicitation, and it does not claim that any actor re-accepted the platform after the 2026-11-22 record.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.916491Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22223-ebac-734f-a8ed-0dfd15656126",
      "document_id": "01a22223-ebac-734f-a8ed-0dfd15656126",
      "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3"
    },
    "sha256": "aa564122eb08cd16569ad365fa848e13ae3cec28d47b18e8fdf24f7e96cd76f3",
    "size_bytes": 1792
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:15.375268Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1792,
  "status": "active",
  "title": "Stakeholder Map \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:15.375268Z",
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
  "created_at": "2026-12-14T13:05:19.116486Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22223-ebac-734f-a8ed-0dfd15656126 as a new version with the same body (sha256 aa564122eb08), then publish 01a274a8-3b49-7480-8994-622a9f4a2d80 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-58f6-75fb-b16b-7dd93937bae5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-3b49-7480-8994-622a9f4a2d80",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:19.116486Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22223-ebac-734f-a8ed-0dfd15656126 as a new version with the same body (sha256 aa564122eb08), then publish 01a274a8-3b49-7480-8994-622a9f4a2d80 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-58f6-75fb-b16b-7dd93937bae5",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-3b49-7480-8994-622a9f4a2d80",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-3b49-7480-8994-622a9f4a2d80",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/goal/objective \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nSeven drivers, each with a goal and a measurable objective. D1 records the ad-hoc call and G1 makes one broker path. D2 records the second-control-plane pressure and G2 refuses it while borrowing the catalogue shape. D3 records secret leakage and G3 keeps keys out of prompts and ledgers. D4 records ungoverned destructive effects and G4 gates them on tenant approvals. D5 records backend-side rejection and G5 refuses invalid input before egress. D6 records caller-built keys and G6 lets the adapter build every tenant-prefixed key. D7 records invisible calls and G7 writes one ledger row and one event per call.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 T13 tool platform as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the tool platform exists and what it is meant to achieve. Scope: the drivers and goals of one governed call path. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711 and the proving suite, and it records the objective the slice set rather than claiming a wider capability than the six proofs support.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.883416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-1336-75fc-a686-8018842ee6bb",
      "document_id": "01a22224-1336-75fc-a686-8018842ee6bb",
      "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b"
    },
    "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
    "size_bytes": 1586
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1586,
  "status": "active",
  "title": "Driver/Goal/Objective Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:24.883416Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nSeven drivers, each with a goal and a measurable objective. D1 records the ad-hoc call and G1 makes one broker path. D2 records the second-control-plane pressure and G2 refuses it while borrowing the catalogue shape. D3 records secret leakage and G3 keeps keys out of prompts and ledgers. D4 records ungoverned destructive effects and G4 gates them on tenant approvals. D5 records backend-side rejection and G5 refuses invalid input before egress. D6 records caller-built keys and G6 lets the adapter build every tenant-prefixed key. D7 records invisible calls and G7 writes one ledger row and one event per call.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 T13 tool platform as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the tool platform exists and what it is meant to achieve. Scope: the drivers and goals of one governed call path. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711 and the proving suite, and it records the objective the slice set rather than claiming a wider capability than the six proofs support.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.883416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-1336-75fc-a686-8018842ee6bb",
      "document_id": "01a22224-1336-75fc-a686-8018842ee6bb",
      "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b"
    },
    "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
    "size_bytes": 1586
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1586,
  "status": "active",
  "title": "Driver/Goal/Objective Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:24.883416Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/goal/objective \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nSeven drivers, each with a goal and a measurable objective. D1 records the ad-hoc call and G1 makes one broker path. D2 records the second-control-plane pressure and G2 refuses it while borrowing the catalogue shape. D3 records secret leakage and G3 keeps keys out of prompts and ledgers. D4 records ungoverned destructive effects and G4 gates them on tenant approvals. D5 records backend-side rejection and G5 refuses invalid input before egress. D6 records caller-built keys and G6 lets the adapter build every tenant-prefixed key. D7 records invisible calls and G7 writes one ledger row and one event per call.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 T13 tool platform as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the tool platform exists and what it is meant to achieve. Scope: the drivers and goals of one governed call path. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711 and the proving suite, and it records the objective the slice set rather than claiming a wider capability than the six proofs support.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.883416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-1336-75fc-a686-8018842ee6bb",
      "document_id": "01a22224-1336-75fc-a686-8018842ee6bb",
      "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b"
    },
    "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
    "size_bytes": 1586
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:30.412606Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1586,
  "status": "active",
  "title": "Driver/Goal/Objective Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:30.412606Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nSeven drivers, each with a goal and a measurable objective. D1 records the ad-hoc call and G1 makes one broker path. D2 records the second-control-plane pressure and G2 refuses it while borrowing the catalogue shape. D3 records secret leakage and G3 keeps keys out of prompts and ledgers. D4 records ungoverned destructive effects and G4 gates them on tenant approvals. D5 records backend-side rejection and G5 refuses invalid input before egress. D6 records caller-built keys and G6 lets the adapter build every tenant-prefixed key. D7 records invisible calls and G7 writes one ledger row and one event per call.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 T13 tool platform as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the tool platform exists and what it is meant to achieve. Scope: the drivers and goals of one governed call path. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711 and the proving suite, and it records the objective the slice set rather than claiming a wider capability than the six proofs support.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.883416Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-1336-75fc-a686-8018842ee6bb",
      "document_id": "01a22224-1336-75fc-a686-8018842ee6bb",
      "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b"
    },
    "sha256": "bd4c4099d3822c1777f4bf1fc76d5db6b35eba81cc957d874ffb94f43210e49b",
    "size_bytes": 1586
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:30.412606Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1586,
  "status": "active",
  "title": "Driver/Goal/Objective Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:30.412606Z",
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
  "created_at": "2026-12-14T13:05:34.346251Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-1336-75fc-a686-8018842ee6bb as a new version with the same body (sha256 bd4c4099d382), then publish 01a274a8-6ded-77f4-ac8c-251f002a63de under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-9484-7f17-8998-e138040a9738",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-6ded-77f4-ac8c-251f002a63de",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:34.346251Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-1336-75fc-a686-8018842ee6bb as a new version with the same body (sha256 bd4c4099d382), then publish 01a274a8-6ded-77f4-ac8c-251f002a63de under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-9484-7f17-8998-e138040a9738",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-6ded-77f4-ac8c-251f002a63de",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-6ded-77f4-ac8c-251f002a63de",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nTen requirements. R1 to R6 restate the six SPEC_V2 \u00a712 gate clauses and name their proofs: broker dispatch, the ledger row, the destructive refusal, the closed-schema refusal, the tenant-prefixed round trip and prompt secrecy. R7 and R8 make the binding row the authority and keep credential resolution behind an alias. R9 makes retries safe. R10 is the instrument requirement that gives every refusal its force: the counting stub proves the call did not leave the process.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 T13 tool platform as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the tool platform must satisfy. Scope: broker dispatch, ledger, effect gating, schema refusal, credentials, storage, idempotency and instrumentation. It was reconstructed retrospectively on 2026-11-26 from the verified tests and the manifest, so each acceptance line names a check that actually ran at lane head 582e2dc6 rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:39.772820Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-39b9-759d-b841-2afdee5abf0e",
      "document_id": "01a22224-39b9-759d-b841-2afdee5abf0e",
      "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c"
    },
    "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
    "size_bytes": 1509
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1509,
  "status": "active",
  "title": "Requirements Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:39.772820Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nTen requirements. R1 to R6 restate the six SPEC_V2 \u00a712 gate clauses and name their proofs: broker dispatch, the ledger row, the destructive refusal, the closed-schema refusal, the tenant-prefixed round trip and prompt secrecy. R7 and R8 make the binding row the authority and keep credential resolution behind an alias. R9 makes retries safe. R10 is the instrument requirement that gives every refusal its force: the counting stub proves the call did not leave the process.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 T13 tool platform as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the tool platform must satisfy. Scope: broker dispatch, ledger, effect gating, schema refusal, credentials, storage, idempotency and instrumentation. It was reconstructed retrospectively on 2026-11-26 from the verified tests and the manifest, so each acceptance line names a check that actually ran at lane head 582e2dc6 rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:39.772820Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-39b9-759d-b841-2afdee5abf0e",
      "document_id": "01a22224-39b9-759d-b841-2afdee5abf0e",
      "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c"
    },
    "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
    "size_bytes": 1509
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1509,
  "status": "active",
  "title": "Requirements Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:39.772820Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nTen requirements. R1 to R6 restate the six SPEC_V2 \u00a712 gate clauses and name their proofs: broker dispatch, the ledger row, the destructive refusal, the closed-schema refusal, the tenant-prefixed round trip and prompt secrecy. R7 and R8 make the binding row the authority and keep credential resolution behind an alias. R9 makes retries safe. R10 is the instrument requirement that gives every refusal its force: the counting stub proves the call did not leave the process.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 T13 tool platform as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the tool platform must satisfy. Scope: broker dispatch, ledger, effect gating, schema refusal, credentials, storage, idempotency and instrumentation. It was reconstructed retrospectively on 2026-11-26 from the verified tests and the manifest, so each acceptance line names a check that actually ran at lane head 582e2dc6 rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:39.772820Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-39b9-759d-b841-2afdee5abf0e",
      "document_id": "01a22224-39b9-759d-b841-2afdee5abf0e",
      "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c"
    },
    "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
    "size_bytes": 1509
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:45.192559Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1509,
  "status": "active",
  "title": "Requirements Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:45.192559Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nTen requirements. R1 to R6 restate the six SPEC_V2 \u00a712 gate clauses and name their proofs: broker dispatch, the ledger row, the destructive refusal, the closed-schema refusal, the tenant-prefixed round trip and prompt secrecy. R7 and R8 make the binding row the authority and keep credential resolution behind an alias. R9 makes retries safe. R10 is the instrument requirement that gives every refusal its force: the counting stub proves the call did not leave the process.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 T13 tool platform as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the tool platform must satisfy. Scope: broker dispatch, ledger, effect gating, schema refusal, credentials, storage, idempotency and instrumentation. It was reconstructed retrospectively on 2026-11-26 from the verified tests and the manifest, so each acceptance line names a check that actually ran at lane head 582e2dc6 rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:39.772820Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-39b9-759d-b841-2afdee5abf0e",
      "document_id": "01a22224-39b9-759d-b841-2afdee5abf0e",
      "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c"
    },
    "sha256": "68cc54256e9fd5c082c589d11bacb919f96e941298832548080c031e2146687c",
    "size_bytes": 1509
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:05:45.192559Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1509,
  "status": "active",
  "title": "Requirements Catalogue \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:45.192559Z",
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
  "created_at": "2026-12-14T13:05:49.447523Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-39b9-759d-b841-2afdee5abf0e as a new version with the same body (sha256 68cc54256e9f), then publish 01a274a8-a815-73de-b475-cec39ddc8bc3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-ce75-7572-be8c-daadb443286d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-a815-73de-b475-cec39ddc8bc3",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:49.447523Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-39b9-759d-b841-2afdee5abf0e as a new version with the same body (sha256 68cc54256e9f), then publish 01a274a8-a815-73de-b475-cec39ddc8bc3 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-ce75-7572-be8c-daadb443286d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-a815-73de-b475-cec39ddc8bc3",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-a815-73de-b475-cec39ddc8bc3",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution concept \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nThirteen rows: nine components and four edges. The broker is one seven-step path with refusal before egress. The four tables hold the operation, the immutable bundle, the tenant-scoped binding and the ledger. Credential profiles put sealed secrets behind aliases; the adapter owns every tenant-prefixed key; the alias registry keeps the destination out of the caller's hands; verify-then-judge makes a write carry its read-back. The four edges record the path from authority to evidence, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn a bound call into one governed destination call and one ledger row. Scope: the broker, the tables, credentials, the alias registry, the adapter and the write verification. It was drawn retrospectively on 2026-11-26 from the build order in SPEC_V2 \u00a711.3 and the tests, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:56.523857Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-6011-75a2-933d-ea02314fc35d",
      "document_id": "01a22224-6011-75a2-933d-ea02314fc35d",
      "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d"
    },
    "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
    "size_bytes": 1556
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1556,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:56.523857Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nThirteen rows: nine components and four edges. The broker is one seven-step path with refusal before egress. The four tables hold the operation, the immutable bundle, the tenant-scoped binding and the ledger. Credential profiles put sealed secrets behind aliases; the adapter owns every tenant-prefixed key; the alias registry keeps the destination out of the caller's hands; verify-then-judge makes a write carry its read-back. The four edges record the path from authority to evidence, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn a bound call into one governed destination call and one ledger row. Scope: the broker, the tables, credentials, the alias registry, the adapter and the write verification. It was drawn retrospectively on 2026-11-26 from the build order in SPEC_V2 \u00a711.3 and the tests, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:56.523857Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-6011-75a2-933d-ea02314fc35d",
      "document_id": "01a22224-6011-75a2-933d-ea02314fc35d",
      "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d"
    },
    "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
    "size_bytes": 1556
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1556,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:05:56.523857Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution concept \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nThirteen rows: nine components and four edges. The broker is one seven-step path with refusal before egress. The four tables hold the operation, the immutable bundle, the tenant-scoped binding and the ledger. Credential profiles put sealed secrets behind aliases; the adapter owns every tenant-prefixed key; the alias registry keeps the destination out of the caller's hands; verify-then-judge makes a write carry its read-back. The four edges record the path from authority to evidence, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn a bound call into one governed destination call and one ledger row. Scope: the broker, the tables, credentials, the alias registry, the adapter and the write verification. It was drawn retrospectively on 2026-11-26 from the build order in SPEC_V2 \u00a711.3 and the tests, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:56.523857Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-6011-75a2-933d-ea02314fc35d",
      "document_id": "01a22224-6011-75a2-933d-ea02314fc35d",
      "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d"
    },
    "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
    "size_bytes": 1556
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:00.552351Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1556,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:00.552351Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nThirteen rows: nine components and four edges. The broker is one seven-step path with refusal before egress. The four tables hold the operation, the immutable bundle, the tenant-scoped binding and the ledger. Credential profiles put sealed secrets behind aliases; the adapter owns every tenant-prefixed key; the alias registry keeps the destination out of the caller's hands; verify-then-judge makes a write carry its read-back. The four edges record the path from authority to evidence, with a refusal at each step rather than a silent repair.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 T13 tool platform as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn a bound call into one governed destination call and one ledger row. Scope: the broker, the tables, credentials, the alias registry, the adapter and the write verification. It was drawn retrospectively on 2026-11-26 from the build order in SPEC_V2 \u00a711.3 and the tests, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:56.523857Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-6011-75a2-933d-ea02314fc35d",
      "document_id": "01a22224-6011-75a2-933d-ea02314fc35d",
      "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d"
    },
    "sha256": "c0b4822b387a755ea32d5343d800ad1f6e34228224ec87bb87abf63e34aa946d",
    "size_bytes": 1556
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:00.552351Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1556,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T13 Tool platform (Phase A, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:00.552351Z",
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
  "created_at": "2026-12-14T13:06:04.260115Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-6011-75a2-933d-ea02314fc35d as a new version with the same body (sha256 c0b4822b387a), then publish 01a274a8-e9aa-7732-b022-a1dd3ca6defe under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-0858-73be-ae98-fd47ed6b4960",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:06:04.260115Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-6011-75a2-933d-ea02314fc35d as a new version with the same body (sha256 c0b4822b387a), then publish 01a274a8-e9aa-7732-b022-a1dd3ca6defe under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-0858-73be-ae98-fd47ed6b4960",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-e9aa-7732-b022-a1dd3ca6defe",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-e9aa-7732-b022-a1dd3ca6defe",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business capability map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight capabilities. Tool and toolkit lifecycle makes every callable operation an immutable version. Binding-scoped access gives a run exactly what its binding pins. Broker dispatch makes one path real. Effect-class gating separates read, write, destructive and spend, and its approved execution path is the one capability recorded as open. Input enforcement refuses a closed-schema violation before egress. The ledger makes each call visible. Storage separates tenant bytes under an adapter-built key. Probe and retirement is specified and enabled here, exercised by the estate import in T14.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 T13 tool platform and Requirements catalog \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the tool platform establishes and the evidence each leaves behind. Scope: lifecycle, access, dispatch, gating, enforcement, ledger, storage and retirement. It is retrospective and dated 2026-11-26; it records the capability set as proved on 2026-11-22 and states plainly which capability the record leaves open rather than upgrading it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:09.948440Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-8794-7054-9950-19be528e99e2",
      "document_id": "01a22224-8794-7054-9950-19be528e99e2",
      "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69"
    },
    "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Business Capability Map \u2014 T13 Tool platform (Phase B, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:09.948440Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight capabilities. Tool and toolkit lifecycle makes every callable operation an immutable version. Binding-scoped access gives a run exactly what its binding pins. Broker dispatch makes one path real. Effect-class gating separates read, write, destructive and spend, and its approved execution path is the one capability recorded as open. Input enforcement refuses a closed-schema violation before egress. The ledger makes each call visible. Storage separates tenant bytes under an adapter-built key. Probe and retirement is specified and enabled here, exercised by the estate import in T14.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 T13 tool platform and Requirements catalog \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the tool platform establishes and the evidence each leaves behind. Scope: lifecycle, access, dispatch, gating, enforcement, ledger, storage and retirement. It is retrospective and dated 2026-11-26; it records the capability set as proved on 2026-11-22 and states plainly which capability the record leaves open rather than upgrading it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:09.948440Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-8794-7054-9950-19be528e99e2",
      "document_id": "01a22224-8794-7054-9950-19be528e99e2",
      "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69"
    },
    "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Business Capability Map \u2014 T13 Tool platform (Phase B, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:09.948440Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business capability map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight capabilities. Tool and toolkit lifecycle makes every callable operation an immutable version. Binding-scoped access gives a run exactly what its binding pins. Broker dispatch makes one path real. Effect-class gating separates read, write, destructive and spend, and its approved execution path is the one capability recorded as open. Input enforcement refuses a closed-schema violation before egress. The ledger makes each call visible. Storage separates tenant bytes under an adapter-built key. Probe and retirement is specified and enabled here, exercised by the estate import in T14.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 T13 tool platform and Requirements catalog \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the tool platform establishes and the evidence each leaves behind. Scope: lifecycle, access, dispatch, gating, enforcement, ledger, storage and retirement. It is retrospective and dated 2026-11-26; it records the capability set as proved on 2026-11-22 and states plainly which capability the record leaves open rather than upgrading it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:09.948440Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-8794-7054-9950-19be528e99e2",
      "document_id": "01a22224-8794-7054-9950-19be528e99e2",
      "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69"
    },
    "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:13.726371Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Business Capability Map \u2014 T13 Tool platform (Phase B, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:13.726371Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective diagram for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight capabilities. Tool and toolkit lifecycle makes every callable operation an immutable version. Binding-scoped access gives a run exactly what its binding pins. Broker dispatch makes one path real. Effect-class gating separates read, write, destructive and spend, and its approved execution path is the one capability recorded as open. Input enforcement refuses a closed-schema violation before egress. The ledger makes each call visible. Storage separates tenant bytes under an adapter-built key. Probe and retirement is specified and enabled here, exercised by the estate import in T14.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 T13 tool platform and Requirements catalog \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the tool platform establishes and the evidence each leaves behind. Scope: lifecycle, access, dispatch, gating, enforcement, ledger, storage and retirement. It is retrospective and dated 2026-11-26; it records the capability set as proved on 2026-11-22 and states plainly which capability the record leaves open rather than upgrading it.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:09.948440Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-8794-7054-9950-19be528e99e2",
      "document_id": "01a22224-8794-7054-9950-19be528e99e2",
      "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69"
    },
    "sha256": "13a89dc21e0b72a2a7cb1f2ee50d3a4932d92c65b00de767cc4b9d55677aaf69",
    "size_bytes": 1602
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:13.726371Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1602,
  "status": "active",
  "title": "Business Capability Map \u2014 T13 Tool platform (Phase B, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:13.726371Z",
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
  "created_at": "2026-12-14T13:06:17.239559Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-8794-7054-9950-19be528e99e2 as a new version with the same body (sha256 13a89dc21e0b), then publish 01a274a9-1dfb-7411-978f-09b313f5996b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-3b0c-7ad8-998a-7e53c51cb167",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-1dfb-7411-978f-09b313f5996b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:06:17.239559Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-8794-7054-9950-19be528e99e2 as a new version with the same body (sha256 13a89dc21e0b), then publish 01a274a9-1dfb-7411-978f-09b313f5996b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-3b0c-7ad8-998a-7e53c51cb167",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-1dfb-7411-978f-09b313f5996b",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-1dfb-7411-978f-09b313f5996b",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data entity catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nNine entities. Four are created: the tool operation, the immutable toolkit, the tenant-scoped binding and the call ledger. Four are reused rather than rebuilt: the sealed secret, the governed-asset draft, the event and the audit trail, and the MinIO object itself. The destination alias is its own record because it is the anti-SSRF control. Each line names the key that makes the row addressable, and the ledger row is explicitly not action_invocation.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 T13 tool platform and Solution concept \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the tool platform creates or reuses and the key each carries. Scope: the four tables, the reused secret, governed-asset, event and audit rows, the alias and the storage object. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711.8 and the tests, so it does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:22.423105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-b171-7174-aab4-91e414ca373b",
      "document_id": "01a22224-b171-7174-aab4-91e414ca373b",
      "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2"
    },
    "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
    "size_bytes": 1452
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1452,
  "status": "active",
  "title": "Data Entity Catalogue \u2014 T13 Tool platform (Phase C, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:22.423105Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nNine entities. Four are created: the tool operation, the immutable toolkit, the tenant-scoped binding and the call ledger. Four are reused rather than rebuilt: the sealed secret, the governed-asset draft, the event and the audit trail, and the MinIO object itself. The destination alias is its own record because it is the anti-SSRF control. Each line names the key that makes the row addressable, and the ledger row is explicitly not action_invocation.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 T13 tool platform and Solution concept \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the tool platform creates or reuses and the key each carries. Scope: the four tables, the reused secret, governed-asset, event and audit rows, the alias and the storage object. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711.8 and the tests, so it does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:22.423105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-b171-7174-aab4-91e414ca373b",
      "document_id": "01a22224-b171-7174-aab4-91e414ca373b",
      "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2"
    },
    "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
    "size_bytes": 1452
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1452,
  "status": "active",
  "title": "Data Entity Catalogue \u2014 T13 Tool platform (Phase C, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:22.423105Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data entity catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nNine entities. Four are created: the tool operation, the immutable toolkit, the tenant-scoped binding and the call ledger. Four are reused rather than rebuilt: the sealed secret, the governed-asset draft, the event and the audit trail, and the MinIO object itself. The destination alias is its own record because it is the anti-SSRF control. Each line names the key that makes the row addressable, and the ledger row is explicitly not action_invocation.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 T13 tool platform and Solution concept \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the tool platform creates or reuses and the key each carries. Scope: the four tables, the reused secret, governed-asset, event and audit rows, the alias and the storage object. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711.8 and the tests, so it does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:22.423105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-b171-7174-aab4-91e414ca373b",
      "document_id": "01a22224-b171-7174-aab4-91e414ca373b",
      "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2"
    },
    "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
    "size_bytes": 1452
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:26.008629Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1452,
  "status": "active",
  "title": "Data Entity Catalogue \u2014 T13 Tool platform (Phase C, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:26.008629Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nNine entities. Four are created: the tool operation, the immutable toolkit, the tenant-scoped binding and the call ledger. Four are reused rather than rebuilt: the sealed secret, the governed-asset draft, the event and the audit trail, and the MinIO object itself. The destination alias is its own record because it is the anti-SSRF control. Each line names the key that makes the row addressable, and the ledger row is explicitly not action_invocation.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 T13 tool platform and Solution concept \u2014 T13 tool platform, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the tool platform creates or reuses and the key each carries. Scope: the four tables, the reused secret, governed-asset, event and audit rows, the alias and the storage object. It was authored retrospectively on 2026-11-26 from SPEC_V2 \u00a711.8 and the tests, so it does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:22.423105Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-b171-7174-aab4-91e414ca373b",
      "document_id": "01a22224-b171-7174-aab4-91e414ca373b",
      "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2"
    },
    "sha256": "ebe2631be54b8b858c92ca9d227c9583f1d5bbb6b9646ad18e200c4c21b7eab2",
    "size_bytes": 1452
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:26.008629Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1452,
  "status": "active",
  "title": "Data Entity Catalogue \u2014 T13 Tool platform (Phase C, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:26.008629Z",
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
  "created_at": "2026-12-14T13:06:30.748842Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-b171-7174-aab4-91e414ca373b as a new version with the same body (sha256 ebe2631be54b), then publish 01a274a9-4eb0-7005-9171-f9d55a8440ec under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-6fcc-7cfd-bc2b-f3d36bb62b08",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:06:30.748842Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-b171-7174-aab4-91e414ca373b as a new version with the same body (sha256 ebe2631be54b), then publish 01a274a9-4eb0-7005-9171-f9d55a8440ec under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-6fcc-7cfd-bc2b-f3d36bb62b08",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-4eb0-7005-9171-f9d55a8440ec",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-4eb0-7005-9171-f9d55a8440ec",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology standards \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight standards. The workspace keeps tool code in one Rust repository. Postgres 18 holds the four tables and the reused rows under tenant-scoped writes. MinIO is reached directly by the adapter, with the tenant prefix as the separation rule. The closed schema subset decides input before egress. Destination aliases keep URLs out of a caller's hands, and the two BYO protocols are fixed at OpenAPI 3.1 and streamable-HTTP MCP. The counting stub makes each refusal a wire assertion, and idempotency keys with bounded polls keep retries safe.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 T13 tool platform as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, protocols and instruments the tool platform relies on. Scope: the workspace, the database, the object store, the schema subset, addressing, BYO protocols, instrumentation and idempotency. It was authored retrospectively on 2026-11-26 and names only standards that SPEC_V2 \u00a711 and the proving suite actually apply, with no version pin asserted beyond what the sources state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:36.380017Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "document_id": "01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c"
    },
    "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
    "size_bytes": 1583
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1583,
  "status": "active",
  "title": "Technology Standards Catalogue \u2014 T13 Tool platform (Phase D, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:36.380017Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight standards. The workspace keeps tool code in one Rust repository. Postgres 18 holds the four tables and the reused rows under tenant-scoped writes. MinIO is reached directly by the adapter, with the tenant prefix as the separation rule. The closed schema subset decides input before egress. Destination aliases keep URLs out of a caller's hands, and the two BYO protocols are fixed at OpenAPI 3.1 and streamable-HTTP MCP. The counting stub makes each refusal a wire assertion, and idempotency keys with bounded polls keep retries safe.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 T13 tool platform as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, protocols and instruments the tool platform relies on. Scope: the workspace, the database, the object store, the schema subset, addressing, BYO protocols, instrumentation and idempotency. It was authored retrospectively on 2026-11-26 and names only standards that SPEC_V2 \u00a711 and the proving suite actually apply, with no version pin asserted beyond what the sources state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:36.380017Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "document_id": "01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c"
    },
    "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
    "size_bytes": 1583
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1583,
  "status": "active",
  "title": "Technology Standards Catalogue \u2014 T13 Tool platform (Phase D, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:36.380017Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology standards \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight standards. The workspace keeps tool code in one Rust repository. Postgres 18 holds the four tables and the reused rows under tenant-scoped writes. MinIO is reached directly by the adapter, with the tenant prefix as the separation rule. The closed schema subset decides input before egress. Destination aliases keep URLs out of a caller's hands, and the two BYO protocols are fixed at OpenAPI 3.1 and streamable-HTTP MCP. The counting stub makes each refusal a wire assertion, and idempotency keys with bounded polls keep retries safe.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 T13 tool platform as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, protocols and instruments the tool platform relies on. Scope: the workspace, the database, the object store, the schema subset, addressing, BYO protocols, instrumentation and idempotency. It was authored retrospectively on 2026-11-26 and names only standards that SPEC_V2 \u00a711 and the proving suite actually apply, with no version pin asserted beyond what the sources state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:36.380017Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "document_id": "01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c"
    },
    "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
    "size_bytes": 1583
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:40.180931Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1583,
  "status": "active",
  "title": "Technology Standards Catalogue \u2014 T13 Tool platform (Phase D, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:40.180931Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 T13 tool platform\n\n## Metadata\n\nRetrospective catalog for T13, authored 2026-11-26 from SPEC_V2 \u00a711.1\u2013\u00a711.10, the T13 row in SPEC_V2 \u00a712 and the project transcript. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d37-730f-8f8a-2f50e5a0933d.\n\n## Entries\n\nEight standards. The workspace keeps tool code in one Rust repository. Postgres 18 holds the four tables and the reused rows under tenant-scoped writes. MinIO is reached directly by the adapter, with the tenant prefix as the separation rule. The closed schema subset decides input before egress. Destination aliases keep URLs out of a caller's hands, and the two BYO protocols are fixed at OpenAPI 3.1 and streamable-HTTP MCP. The counting stub makes each refusal a wire assertion, and idempotency keys with bounded polls keep retries safe.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 T13 tool platform as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, protocols and instruments the tool platform relies on. Scope: the workspace, the database, the object store, the schema subset, addressing, BYO protocols, instrumentation and idempotency. It was authored retrospectively on 2026-11-26 and names only standards that SPEC_V2 \u00a711 and the proving suite actually apply, with no version pin asserted beyond what the sources state.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:36.380017Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "document_id": "01a22224-dbcd-73bc-9eaf-8228acfb07b0",
      "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c"
    },
    "sha256": "02682be792d40fd749897e74dfa9dfe73587fd60cbba203bd3f3295fcd0f8f4c",
    "size_bytes": 1583
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-730f-8f8a-2f50e5a0933d",
  "publish_requested_at": "2026-12-14T13:06:40.180931Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1583,
  "status": "active",
  "title": "Technology Standards Catalogue \u2014 T13 Tool platform (Phase D, retrospective)",
  "unit": null,
  "updated_at": "2026-12-14T13:06:40.180931Z",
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
  "created_at": "2026-12-14T13:06:43.842295Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-dbcd-73bc-9eaf-8228acfb07b0 as a new version with the same body (sha256 02682be792d4), then publish 01a274a9-8540-7216-8226-7fbdf0182f2e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-a2ee-7097-b9da-a6422b3a9248",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-8540-7216-8226-7fbdf0182f2e",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:06:43.842295Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a22224-dbcd-73bc-9eaf-8228acfb07b0 as a new version with the same body (sha256 02682be792d4), then publish 01a274a9-8540-7216-8226-7fbdf0182f2e under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-a2ee-7097-b9da-a6422b3a9248",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-8540-7216-8226-7fbdf0182f2e",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-8540-7216-8226-7fbdf0182f2e",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder map \u2014 PM job\n\n## Metadata\n\nRetrospective matrix for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row at docs/SPEC_V2.md and the existing receipt docs/evidence/rework/T3.json. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix actors. The programme owner approves the delivery contract and the closure and owns the approved scope baseline. The PM runs the request end to end and may not approve a gate it raised. The Architecture Board reviews the seven A\u2013D artefacts and the Phase-G record. The programme office keeps the WBS, the baseline and the registers current and runs the tranche review. The delivery team staffs the WBS deliverables and supplies the acceptance evidence. The downstream slices T4, T9 and T10 consume the routed approvals and the closed project record.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as dependency, because the requirements fix what each actor receives from the PM job. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the PM job so each concern has a named owner and a stated engagement. Scope: the stakeholders of the PM job, its gate record and its approved scope baseline. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the existing receipt rather than from a live elicitation, and it does not claim that any actor re-accepted the project after the tranche-3 review.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:49.706168Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "document_id": "01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2"
    },
    "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
    "size_bytes": 1631
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1631,
  "status": "active",
  "title": "Stakeholder map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:06:49.706168Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 PM job\n\n## Metadata\n\nRetrospective matrix for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row at docs/SPEC_V2.md and the existing receipt docs/evidence/rework/T3.json. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix actors. The programme owner approves the delivery contract and the closure and owns the approved scope baseline. The PM runs the request end to end and may not approve a gate it raised. The Architecture Board reviews the seven A\u2013D artefacts and the Phase-G record. The programme office keeps the WBS, the baseline and the registers current and runs the tranche review. The delivery team staffs the WBS deliverables and supplies the acceptance evidence. The downstream slices T4, T9 and T10 consume the routed approvals and the closed project record.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as dependency, because the requirements fix what each actor receives from the PM job. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the PM job so each concern has a named owner and a stated engagement. Scope: the stakeholders of the PM job, its gate record and its approved scope baseline. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the existing receipt rather than from a live elicitation, and it does not claim that any actor re-accepted the project after the tranche-3 review.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:49.706168Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "document_id": "01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2"
    },
    "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
    "size_bytes": 1631
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1631,
  "status": "active",
  "title": "Stakeholder map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:06:49.706168Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder map \u2014 PM job\n\n## Metadata\n\nRetrospective matrix for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row at docs/SPEC_V2.md and the existing receipt docs/evidence/rework/T3.json. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix actors. The programme owner approves the delivery contract and the closure and owns the approved scope baseline. The PM runs the request end to end and may not approve a gate it raised. The Architecture Board reviews the seven A\u2013D artefacts and the Phase-G record. The programme office keeps the WBS, the baseline and the registers current and runs the tranche review. The delivery team staffs the WBS deliverables and supplies the acceptance evidence. The downstream slices T4, T9 and T10 consume the routed approvals and the closed project record.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as dependency, because the requirements fix what each actor receives from the PM job. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the PM job so each concern has a named owner and a stated engagement. Scope: the stakeholders of the PM job, its gate record and its approved scope baseline. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the existing receipt rather than from a live elicitation, and it does not claim that any actor re-accepted the project after the tranche-3 review.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:49.706168Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "document_id": "01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2"
    },
    "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
    "size_bytes": 1631
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:06:53.721472Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1631,
  "status": "active",
  "title": "Stakeholder map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:06:53.721472Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder map \u2014 PM job\n\n## Metadata\n\nRetrospective matrix for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row at docs/SPEC_V2.md and the existing receipt docs/evidence/rework/T3.json. Phase a, plateau psa, kind matrix; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix actors. The programme owner approves the delivery contract and the closure and owns the approved scope baseline. The PM runs the request end to end and may not approve a gate it raised. The Architecture Board reviews the seven A\u2013D artefacts and the Phase-G record. The programme office keeps the WBS, the baseline and the registers current and runs the tranche review. The delivery team staffs the WBS deliverables and supplies the acceptance evidence. The downstream slices T4, T9 and T10 consume the routed approvals and the closed project record.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as dependency, because the requirements fix what each actor receives from the PM job. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: place the actors of the PM job so each concern has a named owner and a stated engagement. Scope: the stakeholders of the PM job, its gate record and its approved scope baseline. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the existing receipt rather than from a live elicitation, and it does not claim that any actor re-accepted the project after the tranche-3 review.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:06:49.706168Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "document_id": "01a2222b-26f5-7063-82b2-7ec2ee9251e7",
      "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2"
    },
    "sha256": "c205bf7f867d270cc95b84df79b5ab958dfca757b199b908dd5257acaaf0b8e2",
    "size_bytes": 1631
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:06:53.721472Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1631,
  "status": "active",
  "title": "Stakeholder map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:06:53.721472Z",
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
  "created_at": "2026-12-14T13:06:57.444117Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-26f5-7063-82b2-7ec2ee9251e7 as a new version with the same body (sha256 c205bf7f867d), then publish 01a274a9-b942-7129-9c86-c9f2ce10f9b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-d81b-7e0a-8fcf-38ee8ed53b32",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:06:57.444117Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-26f5-7063-82b2-7ec2ee9251e7 as a new version with the same body (sha256 c205bf7f867d), then publish 01a274a9-b942-7129-9c86-c9f2ce10f9b5 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a9-d81b-7e0a-8fcf-38ee8ed53b32",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-b942-7129-9c86-c9f2ce10f9b5",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-b942-7129-9c86-c9f2ce10f9b5",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/goal/objective \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the self-approval hazard; G1 makes the approver distinct from the requester. D2 records the in-place baseline edit; G2 freezes the baseline and routes a change through a change request. D3 records the unbounded request; G3 requires a charter first. D4 records the unsized work; G4 carries the four WSJF inputs. D5 records the ownerless plan; G5 staffs before routing a gate. D6 records the record gap the tranche-3 review found; G6 closes only on a live contract, a review and the declared outputs.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 PM job as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the PM job exists and what each of its six mechanisms is meant to achieve. Scope: the drivers and goals behind charter, WBS, baseline, staffing, gate routing and closure. It was authored retrospectively on 2026-11-26 from the snapshot facts and the SPEC_V2 row, and it records the objective the programme set rather than claiming that a later reader can replay each PM run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:02.954675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-ed02-7166-b88e-249902485b65",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-5297-73c6-842e-785273773e14",
      "document_id": "01a2222b-5297-73c6-842e-785273773e14",
      "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677"
    },
    "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
    "size_bytes": 1565
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1565,
  "status": "active",
  "title": "Driver/goal/objective \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:02.954675Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the self-approval hazard; G1 makes the approver distinct from the requester. D2 records the in-place baseline edit; G2 freezes the baseline and routes a change through a change request. D3 records the unbounded request; G3 requires a charter first. D4 records the unsized work; G4 carries the four WSJF inputs. D5 records the ownerless plan; G5 staffs before routing a gate. D6 records the record gap the tranche-3 review found; G6 closes only on a live contract, a review and the declared outputs.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 PM job as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the PM job exists and what each of its six mechanisms is meant to achieve. Scope: the drivers and goals behind charter, WBS, baseline, staffing, gate routing and closure. It was authored retrospectively on 2026-11-26 from the snapshot facts and the SPEC_V2 row, and it records the objective the programme set rather than claiming that a later reader can replay each PM run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:02.954675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-ed02-7166-b88e-249902485b65",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-5297-73c6-842e-785273773e14",
      "document_id": "01a2222b-5297-73c6-842e-785273773e14",
      "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677"
    },
    "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
    "size_bytes": 1565
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1565,
  "status": "active",
  "title": "Driver/goal/objective \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:02.954675Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/goal/objective \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the self-approval hazard; G1 makes the approver distinct from the requester. D2 records the in-place baseline edit; G2 freezes the baseline and routes a change through a change request. D3 records the unbounded request; G3 requires a charter first. D4 records the unsized work; G4 carries the four WSJF inputs. D5 records the ownerless plan; G5 staffs before routing a gate. D6 records the record gap the tranche-3 review found; G6 closes only on a live contract, a review and the declared outputs.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 PM job as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the PM job exists and what each of its six mechanisms is meant to achieve. Scope: the drivers and goals behind charter, WBS, baseline, staffing, gate routing and closure. It was authored retrospectively on 2026-11-26 from the snapshot facts and the SPEC_V2 row, and it records the objective the programme set rather than claiming that a later reader can replay each PM run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:02.954675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-ed02-7166-b88e-249902485b65",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-5297-73c6-842e-785273773e14",
      "document_id": "01a2222b-5297-73c6-842e-785273773e14",
      "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677"
    },
    "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
    "size_bytes": 1565
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:06.445844Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1565,
  "status": "active",
  "title": "Driver/goal/objective \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:06.445844Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/goal/objective \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSix drivers, each with a goal and a measurable objective. D1 records the self-approval hazard; G1 makes the approver distinct from the requester. D2 records the in-place baseline edit; G2 freezes the baseline and routes a change through a change request. D3 records the unbounded request; G3 requires a charter first. D4 records the unsized work; G4 carries the four WSJF inputs. D5 records the ownerless plan; G5 staffs before routing a gate. D6 records the record gap the tranche-3 review found; G6 closes only on a live contract, a review and the declared outputs.\n\n## Links\n\nThis artefact carries one typed edge: Stakeholder map \u2014 PM job as derivation, because the drivers are held by the actors named there. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: trace why the PM job exists and what each of its six mechanisms is meant to achieve. Scope: the drivers and goals behind charter, WBS, baseline, staffing, gate routing and closure. It was authored retrospectively on 2026-11-26 from the snapshot facts and the SPEC_V2 row, and it records the objective the programme set rather than claiming that a later reader can replay each PM run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:02.954675Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a9-ed02-7166-b88e-249902485b65",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-5297-73c6-842e-785273773e14",
      "document_id": "01a2222b-5297-73c6-842e-785273773e14",
      "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677"
    },
    "sha256": "08da3b225e4a8342f068b3d68231e1f231510b8a21b3feab4c993bf925d9a677",
    "size_bytes": 1565
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:06.445844Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1565,
  "status": "active",
  "title": "Driver/goal/objective \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:06.445844Z",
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
  "created_at": "2026-12-14T13:07:10.050794Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-5297-73c6-842e-785273773e14 as a new version with the same body (sha256 08da3b225e4a), then publish 01a274a9-ed02-7166-b88e-249902485b65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-095d-7e90-90e9-ed1f58f2d2d6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-ed02-7166-b88e-249902485b65",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-ed02-7166-b88e-249902485b65",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:07:10.050794Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-5297-73c6-842e-785273773e14 as a new version with the same body (sha256 08da3b225e4a), then publish 01a274a9-ed02-7166-b88e-249902485b65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-095d-7e90-90e9-ed1f58f2d2d6",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a9-ed02-7166-b88e-249902485b65",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a9-ed02-7166-b88e-249902485b65",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen requirements. R1 to R3 fix the project's opening: an approved charter, a sized WBS and one frozen scope baseline. R4 and R5 fix who executes and who decides, with the approver distinct from the requester. R6 makes every baseline change a change request. R7 and R8 bind closure to the declared outputs and the GitHub issue. R9 keeps the retrospective rework inside the record. R10 gives every register row a code so the project-registers document can resolve each one.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 PM job as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the PM job must satisfy. Scope: charter, WBS, baseline, staffing, gate routing, change control, closure, issue linkage, rework boundary and register codes. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the receipt, so each acceptance line names a record the close gate reads rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:15.824744Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-77b1-772e-99b9-d284190da39c",
      "document_id": "01a2222b-77b1-772e-99b9-d284190da39c",
      "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91"
    },
    "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
    "size_bytes": 1457
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1457,
  "status": "active",
  "title": "Requirements catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:15.824744Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen requirements. R1 to R3 fix the project's opening: an approved charter, a sized WBS and one frozen scope baseline. R4 and R5 fix who executes and who decides, with the approver distinct from the requester. R6 makes every baseline change a change request. R7 and R8 bind closure to the declared outputs and the GitHub issue. R9 keeps the retrospective rework inside the record. R10 gives every register row a code so the project-registers document can resolve each one.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 PM job as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the PM job must satisfy. Scope: charter, WBS, baseline, staffing, gate routing, change control, closure, issue linkage, rework boundary and register codes. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the receipt, so each acceptance line names a record the close gate reads rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:15.824744Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-77b1-772e-99b9-d284190da39c",
      "document_id": "01a2222b-77b1-772e-99b9-d284190da39c",
      "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91"
    },
    "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
    "size_bytes": 1457
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1457,
  "status": "active",
  "title": "Requirements catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:15.824744Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen requirements. R1 to R3 fix the project's opening: an approved charter, a sized WBS and one frozen scope baseline. R4 and R5 fix who executes and who decides, with the approver distinct from the requester. R6 makes every baseline change a change request. R7 and R8 bind closure to the declared outputs and the GitHub issue. R9 keeps the retrospective rework inside the record. R10 gives every register row a code so the project-registers document can resolve each one.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 PM job as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the PM job must satisfy. Scope: charter, WBS, baseline, staffing, gate routing, change control, closure, issue linkage, rework boundary and register codes. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the receipt, so each acceptance line names a record the close gate reads rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:15.824744Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-77b1-772e-99b9-d284190da39c",
      "document_id": "01a2222b-77b1-772e-99b9-d284190da39c",
      "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91"
    },
    "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
    "size_bytes": 1457
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:19.564909Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1457,
  "status": "active",
  "title": "Requirements catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:19.564909Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen requirements. R1 to R3 fix the project's opening: an approved charter, a sized WBS and one frozen scope baseline. R4 and R5 fix who executes and who decides, with the approver distinct from the requester. R6 makes every baseline change a change request. R7 and R8 bind closure to the declared outputs and the GitHub issue. R9 keeps the retrospective rework inside the record. R10 gives every register row a code so the project-registers document can resolve each one.\n\n## Links\n\nThis artefact carries one typed edge: Driver/goal/objective \u2014 PM job as derivation, because each requirement serves a stated goal. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: state the requirements the PM job must satisfy. Scope: charter, WBS, baseline, staffing, gate routing, change control, closure, issue linkage, rework boundary and register codes. It was reconstructed retrospectively on 2026-11-26 from the snapshot facts and the receipt, so each acceptance line names a record the close gate reads rather than a check the pack hopes will run.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:15.824744Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-77b1-772e-99b9-d284190da39c",
      "document_id": "01a2222b-77b1-772e-99b9-d284190da39c",
      "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91"
    },
    "sha256": "80ae19c17c814bc93e2cf7af683bd84c5420941489826daee49c343c0b88bb91",
    "size_bytes": 1457
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:19.564909Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1457,
  "status": "active",
  "title": "Requirements catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:19.564909Z",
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
  "created_at": "2026-12-14T13:07:23.682537Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-77b1-772e-99b9-d284190da39c as a new version with the same body (sha256 80ae19c17c81), then publish 01a274aa-1f64-73a4-8da5-4dd3f7892d36 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-3ea1-756b-8b28-fa6d968b95d8",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:07:23.682537Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-77b1-772e-99b9-d284190da39c as a new version with the same body (sha256 80ae19c17c81), then publish 01a274aa-1f64-73a4-8da5-4dd3f7892d36 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-3ea1-756b-8b28-fa6d968b95d8",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-1f64-73a4-8da5-4dd3f7892d36",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-1f64-73a4-8da5-4dd3f7892d36",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution concept \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nFourteen rows: nine components and five edges. The request row names the unit and its outputs; the charter fixes the boundary; the WBS and its four inputs size the work; the scope baseline freezes it; staffing names the executor; the gate router keeps the approver distinct from the requester; the change request is the only path to a baseline change; the Phase-G review records a level; and the closure record publishes the declared outputs. The five edges run from charter to WBS, WBS to baseline, baseline to gate, gate to closure, and change request to baseline supersession.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn one project request into a closed record. Scope: the request row, charter, WBS, baseline, staffing, gate router, change request, review, closure record and register. It was drawn retrospectively on 2026-11-26 from the SPEC_V2 row and the snapshot facts, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:30.090700Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "document_id": "01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca"
    },
    "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
    "size_bytes": 1538
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1538,
  "status": "active",
  "title": "Solution concept \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:30.090700Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nFourteen rows: nine components and five edges. The request row names the unit and its outputs; the charter fixes the boundary; the WBS and its four inputs size the work; the scope baseline freezes it; staffing names the executor; the gate router keeps the approver distinct from the requester; the change request is the only path to a baseline change; the Phase-G review records a level; and the closure record publishes the declared outputs. The five edges run from charter to WBS, WBS to baseline, baseline to gate, gate to closure, and change request to baseline supersession.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn one project request into a closed record. Scope: the request row, charter, WBS, baseline, staffing, gate router, change request, review, closure record and register. It was drawn retrospectively on 2026-11-26 from the SPEC_V2 row and the snapshot facts, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:30.090700Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "document_id": "01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca"
    },
    "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
    "size_bytes": 1538
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1538,
  "status": "active",
  "title": "Solution concept \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:30.090700Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution concept \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nFourteen rows: nine components and five edges. The request row names the unit and its outputs; the charter fixes the boundary; the WBS and its four inputs size the work; the scope baseline freezes it; staffing names the executor; the gate router keeps the approver distinct from the requester; the change request is the only path to a baseline change; the Phase-G review records a level; and the closure record publishes the declared outputs. The five edges run from charter to WBS, WBS to baseline, baseline to gate, gate to closure, and change request to baseline supersession.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn one project request into a closed record. Scope: the request row, charter, WBS, baseline, staffing, gate router, change request, review, closure record and register. It was drawn retrospectively on 2026-11-26 from the SPEC_V2 row and the snapshot facts, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:30.090700Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "document_id": "01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca"
    },
    "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
    "size_bytes": 1538
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:33.967128Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1538,
  "status": "active",
  "title": "Solution concept \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:33.967128Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution concept \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase a, plateau psa, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nFourteen rows: nine components and five edges. The request row names the unit and its outputs; the charter fixes the boundary; the WBS and its four inputs size the work; the scope baseline freezes it; staffing names the executor; the gate router keeps the approver distinct from the requester; the change request is the only path to a baseline change; the Phase-G review records a level; and the closure record publishes the declared outputs. The five edges run from charter to WBS, WBS to baseline, baseline to gate, gate to closure, and change request to baseline supersession.\n\n## Links\n\nThis artefact carries one typed edge: Requirements catalog \u2014 PM job as realization, because the components exist to satisfy those requirements. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: show the components and edges that turn one project request into a closed record. Scope: the request row, charter, WBS, baseline, staffing, gate router, change request, review, closure record and register. It was drawn retrospectively on 2026-11-26 from the SPEC_V2 row and the snapshot facts, not from a design session held before the work.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:30.090700Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "document_id": "01a2222b-9c71-72bf-8e02-777f120cb8d2",
      "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca"
    },
    "sha256": "aade72132d6272b38dc36cd0d89ac358bd0535da0a2b0f093cfadd961b8adfca",
    "size_bytes": 1538
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:33.967128Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1538,
  "status": "active",
  "title": "Solution concept \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:33.967128Z",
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
  "created_at": "2026-12-14T13:07:38.988586Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-9c71-72bf-8e02-777f120cb8d2 as a new version with the same body (sha256 aade72132d62), then publish 01a274aa-5726-763d-a4f3-ef7af2e2b992 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-7a70-7aed-b2a8-52a6131720ba",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:07:38.988586Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-9c71-72bf-8e02-777f120cb8d2 as a new version with the same body (sha256 aade72132d62), then publish 01a274aa-5726-763d-a4f3-ef7af2e2b992 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-7a70-7aed-b2a8-52a6131720ba",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-5726-763d-a4f3-ef7af2e2b992",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-5726-763d-a4f3-ef7af2e2b992",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Business capability map \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSeven capabilities. Chartered execution turns a request into a bounded project. Sized decomposition gives every deliverable its four WSJF inputs. Frozen scope baseline fixes the agreed scope at. Staffed delivery names the executor. Independent gate routing keeps the approver distinct from the requester. Controlled change makes a baseline change a request. Complete closure publishes the contract, the review and the declared outputs before the project closes; the 2026-11-26 rework is what supplies that last capability's record.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 PM job and Requirements catalog \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the PM job exercises and the evidence each leaves behind. Scope: chartered execution, sized decomposition, frozen baseline, staffed delivery, independent gates, controlled change and complete closure. It is retrospective and dated 2026-11-26; it records the capabilities as built and reclosed, and it does not claim a fresh run of the PM job in this session.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:44.285659Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-c125-725e-9291-817179cc722b",
      "document_id": "01a2222b-c125-725e-9291-817179cc722b",
      "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b"
    },
    "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
    "size_bytes": 1514
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1514,
  "status": "active",
  "title": "Business capability map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:44.285659Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSeven capabilities. Chartered execution turns a request into a bounded project. Sized decomposition gives every deliverable its four WSJF inputs. Frozen scope baseline fixes the agreed scope at. Staffed delivery names the executor. Independent gate routing keeps the approver distinct from the requester. Controlled change makes a baseline change a request. Complete closure publishes the contract, the review and the declared outputs before the project closes; the 2026-11-26 rework is what supplies that last capability's record.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 PM job and Requirements catalog \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the PM job exercises and the evidence each leaves behind. Scope: chartered execution, sized decomposition, frozen baseline, staffed delivery, independent gates, controlled change and complete closure. It is retrospective and dated 2026-11-26; it records the capabilities as built and reclosed, and it does not claim a fresh run of the PM job in this session.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:44.285659Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-c125-725e-9291-817179cc722b",
      "document_id": "01a2222b-c125-725e-9291-817179cc722b",
      "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b"
    },
    "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
    "size_bytes": 1514
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1514,
  "status": "active",
  "title": "Business capability map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:44.285659Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Business capability map \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSeven capabilities. Chartered execution turns a request into a bounded project. Sized decomposition gives every deliverable its four WSJF inputs. Frozen scope baseline fixes the agreed scope at. Staffed delivery names the executor. Independent gate routing keeps the approver distinct from the requester. Controlled change makes a baseline change a request. Complete closure publishes the contract, the review and the declared outputs before the project closes; the 2026-11-26 rework is what supplies that last capability's record.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 PM job and Requirements catalog \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the PM job exercises and the evidence each leaves behind. Scope: chartered execution, sized decomposition, frozen baseline, staffed delivery, independent gates, controlled change and complete closure. It is retrospective and dated 2026-11-26; it records the capabilities as built and reclosed, and it does not claim a fresh run of the PM job in this session.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:44.285659Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-c125-725e-9291-817179cc722b",
      "document_id": "01a2222b-c125-725e-9291-817179cc722b",
      "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b"
    },
    "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
    "size_bytes": 1514
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:48.405761Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1514,
  "status": "active",
  "title": "Business capability map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:48.405761Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Business capability map \u2014 PM job\n\n## Metadata\n\nRetrospective diagram for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase b, plateau hld, kind diagram; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nSeven capabilities. Chartered execution turns a request into a bounded project. Sized decomposition gives every deliverable its four WSJF inputs. Frozen scope baseline fixes the agreed scope at. Staffed delivery names the executor. Independent gate routing keeps the approver distinct from the requester. Controlled change makes a baseline change a request. Complete closure publishes the contract, the review and the declared outputs before the project closes; the 2026-11-26 rework is what supplies that last capability's record.\n\n## Links\n\nThis artefact carries two typed edges: Solution concept \u2014 PM job and Requirements catalog \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the capabilities the PM job exercises and the evidence each leaves behind. Scope: chartered execution, sized decomposition, frozen baseline, staffed delivery, independent gates, controlled change and complete closure. It is retrospective and dated 2026-11-26; it records the capabilities as built and reclosed, and it does not claim a fresh run of the PM job in this session.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:44.285659Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-c125-725e-9291-817179cc722b",
      "document_id": "01a2222b-c125-725e-9291-817179cc722b",
      "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b"
    },
    "sha256": "ffae2a0896daa363a86e0d4946e6c6a5fc4588eb5aa0cd2fa51254c6cb8c0c9b",
    "size_bytes": 1514
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:07:48.405761Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1514,
  "status": "active",
  "title": "Business capability map \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:48.405761Z",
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
  "created_at": "2026-12-14T13:07:52.102249Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-c125-725e-9291-817179cc722b as a new version with the same body (sha256 ffae2a0896da), then publish 01a274aa-8e8e-74c7-8c5c-6774e4747410 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-ad93-79a3-a197-37162908866b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:07:52.102249Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-c125-725e-9291-817179cc722b as a new version with the same body (sha256 ffae2a0896da), then publish 01a274aa-8e8e-74c7-8c5c-6774e4747410 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-ad93-79a3-a197-37162908866b",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-8e8e-74c7-8c5c-6774e4747410",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-8e8e-74c7-8c5c-6774e4747410",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data entity catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen entities. The project row names the unit and its meta. The charter record fixes the boundary. The WBS node carries the four WSJF inputs. The project baseline is the frozen scope. The change request is its supersession path. The staffing assignment names the executor, and the gate decision names the approver. The register item carries a code per kind. The compliance review records one level against the live contract. The published output carries the project-brief, evidence and closure-review records.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 PM job and Solution concept \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the PM job is built from and proved with. Scope: the project row, charter, WBS node, baseline, change request, staffing, gate decision, register item, compliance review and published output. It was authored retrospectively on 2026-11-26 from the snapshot schema and the existing receipt, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:57.598391Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-e599-7357-b223-a8449014fe1c",
      "document_id": "01a2222b-e599-7357-b223-a8449014fe1c",
      "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72"
    },
    "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
    "size_bytes": 1501
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1501,
  "status": "active",
  "title": "Data entity catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:57.598391Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen entities. The project row names the unit and its meta. The charter record fixes the boundary. The WBS node carries the four WSJF inputs. The project baseline is the frozen scope. The change request is its supersession path. The staffing assignment names the executor, and the gate decision names the approver. The register item carries a code per kind. The compliance review records one level against the live contract. The published output carries the project-brief, evidence and closure-review records.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 PM job and Solution concept \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the PM job is built from and proved with. Scope: the project row, charter, WBS node, baseline, change request, staffing, gate decision, register item, compliance review and published output. It was authored retrospectively on 2026-11-26 from the snapshot schema and the existing receipt, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:57.598391Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-e599-7357-b223-a8449014fe1c",
      "document_id": "01a2222b-e599-7357-b223-a8449014fe1c",
      "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72"
    },
    "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
    "size_bytes": 1501
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1501,
  "status": "active",
  "title": "Data entity catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:07:57.598391Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data entity catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen entities. The project row names the unit and its meta. The charter record fixes the boundary. The WBS node carries the four WSJF inputs. The project baseline is the frozen scope. The change request is its supersession path. The staffing assignment names the executor, and the gate decision names the approver. The register item carries a code per kind. The compliance review records one level against the live contract. The published output carries the project-brief, evidence and closure-review records.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 PM job and Solution concept \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the PM job is built from and proved with. Scope: the project row, charter, WBS node, baseline, change request, staffing, gate decision, register item, compliance review and published output. It was authored retrospectively on 2026-11-26 from the snapshot schema and the existing receipt, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:57.598391Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-e599-7357-b223-a8449014fe1c",
      "document_id": "01a2222b-e599-7357-b223-a8449014fe1c",
      "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72"
    },
    "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
    "size_bytes": 1501
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:08:01.729497Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1501,
  "status": "active",
  "title": "Data entity catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:01.729497Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data entity catalog \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase c, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nTen entities. The project row names the unit and its meta. The charter record fixes the boundary. The WBS node carries the four WSJF inputs. The project baseline is the frozen scope. The change request is its supersession path. The staffing assignment names the executor, and the gate decision names the approver. The register item carries a code per kind. The compliance review records one level against the live contract. The published output carries the project-brief, evidence and closure-review records.\n\n## Links\n\nThis artefact carries two typed edges: Business capability map \u2014 PM job and Solution concept \u2014 PM job, both as derivation. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the stored entities the PM job is built from and proved with. Scope: the project row, charter, WBS node, baseline, change request, staffing, gate decision, register item, compliance review and published output. It was authored retrospectively on 2026-11-26 from the snapshot schema and the existing receipt, so the catalogue does not invent a table or a key the record does not carry.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:07:57.598391Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222b-e599-7357-b223-a8449014fe1c",
      "document_id": "01a2222b-e599-7357-b223-a8449014fe1c",
      "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72"
    },
    "sha256": "711afb80a1694157a4b18f2c735d0a9a026323abec84c8450bbcb4c229805c72",
    "size_bytes": 1501
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:08:01.729497Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1501,
  "status": "active",
  "title": "Data entity catalog \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:01.729497Z",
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
  "created_at": "2026-12-14T13:08:05.868476Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-e599-7357-b223-a8449014fe1c as a new version with the same body (sha256 711afb80a169), then publish 01a274aa-c27c-73eb-bae4-6dd9ebbafd1f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-e361-7c36-a7a3-413ca6fa151c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:08:05.868476Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222b-e599-7357-b223-a8449014fe1c as a new version with the same body (sha256 711afb80a169), then publish 01a274aa-c27c-73eb-bae4-6dd9ebbafd1f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274aa-e361-7c36-a7a3-413ca6fa151c",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-c27c-73eb-bae4-6dd9ebbafd1f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Technology standards \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nEight standards. WSJF stores four typed integers and recomputes the score; T3 carries 8, 8, 5, 3. The baseline is approved and frozen, and a change request supersedes it rather than editing it. Approval distinctness records both the requester and the approver at every gate. Register codes are non-empty so the project-registers document can resolve each row. The declared outputs are project-brief and evidence, with closure-review as the closure output. The retrospective record is dated and additive. The offline content check runs before any live write.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 PM job as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the PM job relies on. Scope: WSJF inputs, baseline immutability, change requests, approval distinctness, register codes, declared outputs, retrospective discipline and the offline check. It was authored retrospectively on 2026-11-26 and names only standards that the SPEC_V2 row, the snapshot facts and the receipt actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:11.540003Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222c-0b81-7510-a151-97ae142a25a0",
      "document_id": "01a2222c-0b81-7510-a151-97ae142a25a0",
      "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743"
    },
    "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
    "size_bytes": 1548
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1548,
  "status": "active",
  "title": "Technology standards \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:11.540003Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nEight standards. WSJF stores four typed integers and recomputes the score; T3 carries 8, 8, 5, 3. The baseline is approved and frozen, and a change request supersedes it rather than editing it. Approval distinctness records both the requester and the approver at every gate. Register codes are non-empty so the project-registers document can resolve each row. The declared outputs are project-brief and evidence, with closure-review as the closure output. The retrospective record is dated and additive. The offline content check runs before any live write.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 PM job as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the PM job relies on. Scope: WSJF inputs, baseline immutability, change requests, approval distinctness, register codes, declared outputs, retrospective discipline and the offline check. It was authored retrospectively on 2026-11-26 and names only standards that the SPEC_V2 row, the snapshot facts and the receipt actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:11.540003Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222c-0b81-7510-a151-97ae142a25a0",
      "document_id": "01a2222c-0b81-7510-a151-97ae142a25a0",
      "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743"
    },
    "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
    "size_bytes": 1548
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1548,
  "status": "active",
  "title": "Technology standards \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:11.540003Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Technology standards \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nEight standards. WSJF stores four typed integers and recomputes the score; T3 carries 8, 8, 5, 3. The baseline is approved and frozen, and a change request supersedes it rather than editing it. Approval distinctness records both the requester and the approver at every gate. Register codes are non-empty so the project-registers document can resolve each row. The declared outputs are project-brief and evidence, with closure-review as the closure output. The retrospective record is dated and additive. The offline content check runs before any live write.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 PM job as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the PM job relies on. Scope: WSJF inputs, baseline immutability, change requests, approval distinctness, register codes, declared outputs, retrospective discipline and the offline check. It was authored retrospectively on 2026-11-26 and names only standards that the SPEC_V2 row, the snapshot facts and the receipt actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:11.540003Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222c-0b81-7510-a151-97ae142a25a0",
      "document_id": "01a2222c-0b81-7510-a151-97ae142a25a0",
      "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743"
    },
    "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
    "size_bytes": 1548
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:08:16.099560Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1548,
  "status": "active",
  "title": "Technology standards \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:16.099560Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Technology standards \u2014 PM job\n\n## Metadata\n\nRetrospective catalogue for T3, authored 2026-11-26 from the snapshot facts, the SPEC_V2 \u00a712 row and the existing receipt. Phase d, plateau hld, kind catalog; owner the programme architect under the #526 rework delegation; reviewer the Architecture Board; project 01a1d039-0d33-7915-8833-75f4dc31cc07.\n\n## Entries\n\nEight standards. WSJF stores four typed integers and recomputes the score; T3 carries 8, 8, 5, 3. The baseline is approved and frozen, and a change request supersedes it rather than editing it. Approval distinctness records both the requester and the approver at every gate. Register codes are non-empty so the project-registers document can resolve each row. The declared outputs are project-brief and evidence, with closure-review as the closure output. The retrospective record is dated and additive. The offline content check runs before any live write.\n\n## Links\n\nThis artefact carries one typed edge: Data entity catalog \u2014 PM job as derivation, because each entity is held in one of these formats. Every edge names another artefact this pack creates, so the set has no orphan.\n\n## Document\n\nPurpose: name the formats, disciplines and instruments the PM job relies on. Scope: WSJF inputs, baseline immutability, change requests, approval distinctness, register codes, declared outputs, retrospective discipline and the offline check. It was authored retrospectively on 2026-11-26 and names only standards that the SPEC_V2 row, the snapshot facts and the receipt actually apply.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:11.540003Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2222c-0b81-7510-a151-97ae142a25a0",
      "document_id": "01a2222c-0b81-7510-a151-97ae142a25a0",
      "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743"
    },
    "sha256": "b5087087907ceea6781fe85a5fcc22971a7f9a6b9bb70e5ef28b0d08ba0a8743",
    "size_bytes": 1548
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d33-7915-8833-75f4dc31cc07",
  "publish_requested_at": "2026-12-14T13:08:16.099560Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1548,
  "status": "active",
  "title": "Technology standards \u2014 PM job",
  "unit": null,
  "updated_at": "2026-12-14T13:08:16.099560Z",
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
  "created_at": "2026-12-14T13:08:19.453237Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222c-0b81-7510-a151-97ae142a25a0 as a new version with the same body (sha256 b5087087907c), then publish 01a274aa-f95a-767e-b654-9a34588b4e92 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-186d-7269-8ee9-b07a83382305",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-f95a-767e-b654-9a34588b4e92",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:08:19.453237Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2222c-0b81-7510-a151-97ae142a25a0 as a new version with the same body (sha256 b5087087907c), then publish 01a274aa-f95a-767e-b654-9a34588b4e92 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-186d-7269-8ee9-b07a83382305",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274aa-f95a-767e-b654-9a34588b4e92",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274aa-f95a-767e-b654-9a34588b4e92",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Stakeholder Map \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen stakeholders on the influence, interest and engagement axes: the sponsoring group decides the tranche and any future closure, the SRO is accountable, the programme architect is responsible, the Architecture Board approves, the T13 platform team and the estate and scientific-compute owners are consulted, and operators and tenants are informed. The map is read against the SPEC_V2 \u00a712 T14 row.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and the estate inventory in `docs/plans/04-TOOL-ESTATE-INVENTORY.md`; realizes the Phase A stakeholder view for the import wave; reuses the programme roles and the T13 tool-platform ownership already recorded in the conveyor buildout programme 01a1d039-0d24-7d16-ae52-4841e96ccfac.\n\n## Document\n\nThe artefact sits under the T14 project row and the acceptance instrument `acceptance/programme/T14.toml`; it describes who must supply the live windows the four gate clauses need, and it records that no such window and no receipt appears in the 2026-11-24 snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:24.942873Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "document_id": "01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a"
    },
    "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
    "size_bytes": 1385
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1385,
  "status": "active",
  "title": "Stakeholder Map \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:24.942873Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen stakeholders on the influence, interest and engagement axes: the sponsoring group decides the tranche and any future closure, the SRO is accountable, the programme architect is responsible, the Architecture Board approves, the T13 platform team and the estate and scientific-compute owners are consulted, and operators and tenants are informed. The map is read against the SPEC_V2 \u00a712 T14 row.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and the estate inventory in `docs/plans/04-TOOL-ESTATE-INVENTORY.md`; realizes the Phase A stakeholder view for the import wave; reuses the programme roles and the T13 tool-platform ownership already recorded in the conveyor buildout programme 01a1d039-0d24-7d16-ae52-4841e96ccfac.\n\n## Document\n\nThe artefact sits under the T14 project row and the acceptance instrument `acceptance/programme/T14.toml`; it describes who must supply the live windows the four gate clauses need, and it records that no such window and no receipt appears in the 2026-11-24 snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:24.942873Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "document_id": "01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a"
    },
    "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
    "size_bytes": 1385
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1385,
  "status": "active",
  "title": "Stakeholder Map \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:24.942873Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Stakeholder Map \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen stakeholders on the influence, interest and engagement axes: the sponsoring group decides the tranche and any future closure, the SRO is accountable, the programme architect is responsible, the Architecture Board approves, the T13 platform team and the estate and scientific-compute owners are consulted, and operators and tenants are informed. The map is read against the SPEC_V2 \u00a712 T14 row.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and the estate inventory in `docs/plans/04-TOOL-ESTATE-INVENTORY.md`; realizes the Phase A stakeholder view for the import wave; reuses the programme roles and the T13 tool-platform ownership already recorded in the conveyor buildout programme 01a1d039-0d24-7d16-ae52-4841e96ccfac.\n\n## Document\n\nThe artefact sits under the T14 project row and the acceptance instrument `acceptance/programme/T14.toml`; it describes who must supply the live windows the four gate clauses need, and it records that no such window and no receipt appears in the 2026-11-24 snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:24.942873Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "document_id": "01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a"
    },
    "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
    "size_bytes": 1385
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:28.387833Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1385,
  "status": "active",
  "title": "Stakeholder Map \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:28.387833Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Stakeholder Map \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType matrix; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board (conveyor-architecture-board); review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen stakeholders on the influence, interest and engagement axes: the sponsoring group decides the tranche and any future closure, the SRO is accountable, the programme architect is responsible, the Architecture Board approves, the T13 platform team and the estate and scientific-compute owners are consulted, and operators and tenants are informed. The map is read against the SPEC_V2 \u00a712 T14 row.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and the estate inventory in `docs/plans/04-TOOL-ESTATE-INVENTORY.md`; realizes the Phase A stakeholder view for the import wave; reuses the programme roles and the T13 tool-platform ownership already recorded in the conveyor buildout programme 01a1d039-0d24-7d16-ae52-4841e96ccfac.\n\n## Document\n\nThe artefact sits under the T14 project row and the acceptance instrument `acceptance/programme/T14.toml`; it describes who must supply the live windows the four gate clauses need, and it records that no such window and no receipt appears in the 2026-11-24 snapshot.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:24.942873Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "document_id": "01a2239b-98cd-7667-8b7f-cbd30330dfc4",
      "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a"
    },
    "sha256": "b1dfbeb9b4efc482651e5a2bad3028b4b0f8c0030705985f7c5a8503ca088c5a",
    "size_bytes": 1385
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:28.387833Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1385,
  "status": "active",
  "title": "Stakeholder Map \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:28.387833Z",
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
  "created_at": "2026-12-14T13:08:31.811364Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239b-98cd-7667-8b7f-cbd30330dfc4 as a new version with the same body (sha256 b1dfbeb9b4ef), then publish 01a274ab-2d4b-7430-ada6-092d51237fee under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-48a8-75e2-9a75-e578515a23d3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-2d4b-7430-ada6-092d51237fee",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:08:31.811364Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239b-98cd-7667-8b7f-cbd30330dfc4 as a new version with the same body (sha256 b1dfbeb9b4ef), then publish 01a274ab-2d4b-7430-ada6-092d51237fee under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-48a8-75e2-9a75-e578515a23d3",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-2d4b-7430-ada6-092d51237fee",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-2d4b-7430-ada6-092d51237fee",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver, goal and objective rows: the governed call path, proof per published toolkit, the scientific_processor scale discipline, zero-use retirement, outage resilience, the draft state, the single registry and receipt-backed evidence. Each row ties a record risk to the gate clause that answers it, and the eighth records the evidence gap honestly.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, T13's tool platform (tool, toolkit, tool_binding, tool_call, the broker, effect classes and credential profiles) and the provenance direction in `docs/plans/06-TOOL-PROVENANCE.md`; realizes the Phase A driver view for the estate toolkits.\n\n## Document\n\nThe artefact sits under the T14 project row; issues 558 (the executable provenance and retirement gate) and 560 (the scientific toolkit as a draft) are closed, and issue 561 (research and Lean toolkits, first wave) is still open at the snapshot, which is why the wave is recorded as incomplete rather than done.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:37.293348Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-d8a1-768e-919f-14988d705d34",
      "document_id": "01a2239b-d8a1-768e-919f-14988d705d34",
      "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee"
    },
    "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:37.293348Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver, goal and objective rows: the governed call path, proof per published toolkit, the scientific_processor scale discipline, zero-use retirement, outage resilience, the draft state, the single registry and receipt-backed evidence. Each row ties a record risk to the gate clause that answers it, and the eighth records the evidence gap honestly.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, T13's tool platform (tool, toolkit, tool_binding, tool_call, the broker, effect classes and credential profiles) and the provenance direction in `docs/plans/06-TOOL-PROVENANCE.md`; realizes the Phase A driver view for the estate toolkits.\n\n## Document\n\nThe artefact sits under the T14 project row; issues 558 (the executable provenance and retirement gate) and 560 (the scientific toolkit as a draft) are closed, and issue 561 (research and Lean toolkits, first wave) is still open at the snapshot, which is why the wave is recorded as incomplete rather than done.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:37.293348Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-d8a1-768e-919f-14988d705d34",
      "document_id": "01a2239b-d8a1-768e-919f-14988d705d34",
      "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee"
    },
    "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:37.293348Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver, goal and objective rows: the governed call path, proof per published toolkit, the scientific_processor scale discipline, zero-use retirement, outage resilience, the draft state, the single registry and receipt-backed evidence. Each row ties a record risk to the gate clause that answers it, and the eighth records the evidence gap honestly.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, T13's tool platform (tool, toolkit, tool_binding, tool_call, the broker, effect classes and credential profiles) and the provenance direction in `docs/plans/06-TOOL-PROVENANCE.md`; realizes the Phase A driver view for the estate toolkits.\n\n## Document\n\nThe artefact sits under the T14 project row; issues 558 (the executable provenance and retirement gate) and 560 (the scientific toolkit as a draft) are closed, and issue 561 (research and Lean toolkits, first wave) is still open at the snapshot, which is why the wave is recorded as incomplete rather than done.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:37.293348Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-d8a1-768e-919f-14988d705d34",
      "document_id": "01a2239b-d8a1-768e-919f-14988d705d34",
      "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee"
    },
    "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:41.847574Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:41.847574Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nEight driver, goal and objective rows: the governed call path, proof per published toolkit, the scientific_processor scale discipline, zero-use retirement, outage resilience, the draft state, the single registry and receipt-backed evidence. Each row ties a record risk to the gate clause that answers it, and the eighth records the evidence gap honestly.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, T13's tool platform (tool, toolkit, tool_binding, tool_call, the broker, effect classes and credential profiles) and the provenance direction in `docs/plans/06-TOOL-PROVENANCE.md`; realizes the Phase A driver view for the estate toolkits.\n\n## Document\n\nThe artefact sits under the T14 project row; issues 558 (the executable provenance and retirement gate) and 560 (the scientific toolkit as a draft) are closed, and issue 561 (research and Lean toolkits, first wave) is still open at the snapshot, which is why the wave is recorded as incomplete rather than done.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:37.293348Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239b-d8a1-768e-919f-14988d705d34",
      "document_id": "01a2239b-d8a1-768e-919f-14988d705d34",
      "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee"
    },
    "sha256": "d1341eed28116221388215824d8cb929ba3f59a3666e96bd8530382d962e19ee",
    "size_bytes": 1316
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:41.847574Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1316,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:41.847574Z",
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
  "created_at": "2026-12-14T13:08:45.426245Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239b-d8a1-768e-919f-14988d705d34 as a new version with the same body (sha256 d1341eed2811), then publish 01a274ab-5d94-72c5-9e59-21d80fbd0d0f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-7de2-7f0d-ab49-c1b3ed4cd625",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:08:45.426245Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239b-d8a1-768e-919f-14988d705d34 as a new version with the same body (sha256 d1341eed2811), then publish 01a274ab-5d94-72c5-9e59-21d80fbd0d0f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-7de2-7f0d-ab49-c1b3ed4cd625",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-5d94-72c5-9e59-21d80fbd0d0f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Requirements Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the four gate clauses (probe and live call, the scientific_processor scale receipt, the zero-use report and the outage unbind), the draft services, the import-wave coverage, the provenance and retirement gate, the still-open research and Lean wave, the broker-only call path and the binding's effect class and credential profile.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, the T13 tool platform's contract in acceptance/programme/T13.toml, the estate inventory in docs/plans/04-TOOL-ESTATE-INVENTORY.md and the provenance direction in docs/plans/06-TOOL-PROVENANCE.md; realizes the Phase A requirements view.\n\n## Document\n\nThe artefact sits under the T14 project row and acceptance/programme/T14.toml; the snapshot records no run of any of these requirements, so the catalogue is the specification of the open verification item, not a record of a pass.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:50.448108Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-18a3-7499-abca-c7aba9fb0900",
      "document_id": "01a2239c-18a3-7499-abca-c7aba9fb0900",
      "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a"
    },
    "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
    "size_bytes": 1215
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1215,
  "status": "active",
  "title": "Requirements Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:50.448108Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the four gate clauses (probe and live call, the scientific_processor scale receipt, the zero-use report and the outage unbind), the draft services, the import-wave coverage, the provenance and retirement gate, the still-open research and Lean wave, the broker-only call path and the binding's effect class and credential profile.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, the T13 tool platform's contract in acceptance/programme/T13.toml, the estate inventory in docs/plans/04-TOOL-ESTATE-INVENTORY.md and the provenance direction in docs/plans/06-TOOL-PROVENANCE.md; realizes the Phase A requirements view.\n\n## Document\n\nThe artefact sits under the T14 project row and acceptance/programme/T14.toml; the snapshot records no run of any of these requirements, so the catalogue is the specification of the open verification item, not a record of a pass.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:50.448108Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-18a3-7499-abca-c7aba9fb0900",
      "document_id": "01a2239c-18a3-7499-abca-c7aba9fb0900",
      "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a"
    },
    "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
    "size_bytes": 1215
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1215,
  "status": "active",
  "title": "Requirements Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:50.448108Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Requirements Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the four gate clauses (probe and live call, the scientific_processor scale receipt, the zero-use report and the outage unbind), the draft services, the import-wave coverage, the provenance and retirement gate, the still-open research and Lean wave, the broker-only call path and the binding's effect class and credential profile.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, the T13 tool platform's contract in acceptance/programme/T13.toml, the estate inventory in docs/plans/04-TOOL-ESTATE-INVENTORY.md and the provenance direction in docs/plans/06-TOOL-PROVENANCE.md; realizes the Phase A requirements view.\n\n## Document\n\nThe artefact sits under the T14 project row and acceptance/programme/T14.toml; the snapshot records no run of any of these requirements, so the catalogue is the specification of the open verification item, not a record of a pass.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:50.448108Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-18a3-7499-abca-c7aba9fb0900",
      "document_id": "01a2239c-18a3-7499-abca-c7aba9fb0900",
      "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a"
    },
    "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
    "size_bytes": 1215
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:53.869330Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1215,
  "status": "active",
  "title": "Requirements Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:53.869330Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Requirements Catalog \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType catalog; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nTen requirements: the four gate clauses (probe and live call, the scientific_processor scale receipt, the zero-use report and the outage unbind), the draft services, the import-wave coverage, the provenance and retirement gate, the still-open research and Lean wave, the broker-only call path and the binding's effect class and credential profile.\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row, the T13 tool platform's contract in acceptance/programme/T13.toml, the estate inventory in docs/plans/04-TOOL-ESTATE-INVENTORY.md and the provenance direction in docs/plans/06-TOOL-PROVENANCE.md; realizes the Phase A requirements view.\n\n## Document\n\nThe artefact sits under the T14 project row and acceptance/programme/T14.toml; the snapshot records no run of any of these requirements, so the catalogue is the specification of the open verification item, not a record of a pass.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:08:50.448108Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-18a3-7499-abca-c7aba9fb0900",
      "document_id": "01a2239c-18a3-7499-abca-c7aba9fb0900",
      "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a"
    },
    "sha256": "987cf82adb791f1b4aee35e57176a52ca39ec613216b1e865e31e46485f9a48a",
    "size_bytes": 1215
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:08:53.869330Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1215,
  "status": "active",
  "title": "Requirements Catalog \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:08:53.869330Z",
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
  "created_at": "2026-12-14T13:08:57.264443Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239c-18a3-7499-abca-c7aba9fb0900 as a new version with the same body (sha256 987cf82adb79), then publish 01a274ab-90e9-70ba-b3e6-6ee8fe64a010 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-ac2a-772f-9708-77e0239e3fcd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:08:57.264443Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239c-18a3-7499-abca-c7aba9fb0900 as a new version with the same body (sha256 987cf82adb79), then publish 01a274ab-90e9-70ba-b3e6-6ee8fe64a010 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-ac2a-772f-9708-77e0239e3fcd",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-90e9-70ba-b3e6-6ee8fe64a010",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: nine components (the T13 tool family, the broker, the import wave, the probe and live-call harnesses, the scientific_processor scale controller, the zero-use report, the outage-unbind test and the retirement gate) and five edges (toolkit to binding, call to receipts, zero-use to retirement, outage to binding, and the T13 registry to the T14 wave).\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and T13's tool platform described in acceptance/programme/T13.toml; realizes the Phase A solution concept; reuses the broker, effect classes and credential profiles rather than duplicating them, and names issue 558's gate as the retirement component.\n\n## Document\n\nThe artefact sits under the T14 project row; its executable counterpart would be the probe, live-call, scale, zero-use and outage instruments named by the gate, and the snapshot contains no run of any of them, which the rework records as the open verification item.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:09:02.803691Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-5830-77d7-aeba-834ab303e9a9",
      "document_id": "01a2239c-5830-77d7-aeba-834ab303e9a9",
      "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db"
    },
    "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
    "size_bytes": 1286
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1286,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:09:02.803691Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: nine components (the T13 tool family, the broker, the import wave, the probe and live-call harnesses, the scientific_processor scale controller, the zero-use report, the outage-unbind test and the retirement gate) and five edges (toolkit to binding, call to receipts, zero-use to retirement, outage to binding, and the T13 registry to the T14 wave).\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and T13's tool platform described in acceptance/programme/T13.toml; realizes the Phase A solution concept; reuses the broker, effect classes and credential profiles rather than duplicating them, and names issue 558's gate as the retirement component.\n\n## Document\n\nThe artefact sits under the T14 project row; its executable counterpart would be the probe, live-call, scale, zero-use and outage instruments named by the gate, and the snapshot contains no run of any of them, which the rework records as the open verification item.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:09:02.803691Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-5830-77d7-aeba-834ab303e9a9",
      "document_id": "01a2239c-5830-77d7-aeba-834ab303e9a9",
      "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db"
    },
    "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
    "size_bytes": 1286
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1286,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:09:02.803691Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: nine components (the T13 tool family, the broker, the import wave, the probe and live-call harnesses, the scientific_processor scale controller, the zero-use report, the outage-unbind test and the retirement gate) and five edges (toolkit to binding, call to receipts, zero-use to retirement, outage to binding, and the T13 registry to the T14 wave).\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and T13's tool platform described in acceptance/programme/T13.toml; realizes the Phase A solution concept; reuses the broker, effect classes and credential profiles rather than duplicating them, and names issue 558's gate as the retirement component.\n\n## Document\n\nThe artefact sits under the T14 project row; its executable counterpart would be the probe, live-call, scale, zero-use and outage instruments named by the gate, and the snapshot contains no run of any of them, which the rework records as the open verification item.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:09:02.803691Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-5830-77d7-aeba-834ab303e9a9",
      "document_id": "01a2239c-5830-77d7-aeba-834ab303e9a9",
      "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db"
    },
    "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
    "size_bytes": 1286
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:09:07.302733Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1286,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:09:07.302733Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)\n\n## Metadata\n\nType diagram; phase A; plateau psa; owner the programme architect (conveyor-e2e); reviewer the Architecture Board; review date 2026-11-24; project 01a1d039-0d37-7896-adfb-fa7bd2279dfd; retrospective under delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.\n\n## Entries\n\nFourteen rows: nine components (the T13 tool family, the broker, the import wave, the probe and live-call harnesses, the scientific_processor scale controller, the zero-use report, the outage-unbind test and the retirement gate) and five edges (toolkit to binding, call to receipts, zero-use to retirement, outage to binding, and the T13 registry to the T14 wave).\n\n## Links\n\nDerives from the SPEC_V2 \u00a712 T14 row and T13's tool platform described in acceptance/programme/T13.toml; realizes the Phase A solution concept; reuses the broker, effect classes and credential profiles rather than duplicating them, and names issue 558's gate as the retirement component.\n\n## Document\n\nThe artefact sits under the T14 project row; its executable counterpart would be the probe, live-call, scale, zero-use and outage instruments named by the gate, and the snapshot contains no run of any of them, which the rework records as the open verification item.",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:09:02.803691Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2239c-5830-77d7-aeba-834ab303e9a9",
      "document_id": "01a2239c-5830-77d7-aeba-834ab303e9a9",
      "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db"
    },
    "sha256": "24e5707293163dd7ab3b2add5551ab7b6a0537b3b73c72adb9b52405413b13db",
    "size_bytes": 1286
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d37-7896-adfb-fa7bd2279dfd",
  "publish_requested_at": "2026-12-14T13:09:07.302733Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1286,
  "status": "active",
  "title": "Solution Concept Diagram \u2014 T14 Estate toolkits (Phase A)",
  "unit": null,
  "updated_at": "2026-12-14T13:09:07.302733Z",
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
  "created_at": "2026-12-14T13:09:10.735774Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239c-5830-77d7-aeba-834ab303e9a9 as a new version with the same body (sha256 24e570729316), then publish 01a274ab-c148-71c1-94bc-f8ac6099039c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-e0b7-7c18-946e-1dbcf30f30eb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-c148-71c1-94bc-f8ac6099039c",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:09:10.735774Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2239c-5830-77d7-aeba-834ab303e9a9 as a new version with the same body (sha256 24e570729316), then publish 01a274ab-c148-71c1-94bc-f8ac6099039c under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274ab-e0b7-7c18-946e-1dbcf30f30eb",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274ab-c148-71c1-94bc-f8ac6099039c",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274ab-c148-71c1-94bc-f8ac6099039c",
  "version": 1
}
```
