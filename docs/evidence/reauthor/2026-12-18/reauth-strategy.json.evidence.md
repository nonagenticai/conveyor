# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Conveyor strategy and brand set (v1)\n\nSubject: conveyor\n\n## Positioning\n\n{\n  \"category\": \"delivery governance\",\n  \"differentiators\": [\n    \"one capability definition across governance, domains and execution\",\n    \"every unit is claimed by an issue, one branch and one PR with a declared gate\",\n    \"governed autonomy: stored ceiling, derived mode, halt and approvals\",\n    \"multi-tenant isolation with RLS verified from both sides\"\n  ],\n  \"statement\": \"Conveyor is the governed delivery platform for AI-assisted software work: one capability definition, one console, multi-tenant from the start, and every unit delivered as a claimed issue, one branch, one PR, a declared gate and a recorded Definition of Done \u2014 so delivery is evidenced rather than asserted.\"\n}\n\n## ICP\n\n{\n  \"exclusions\": [\n    \"sales pipeline, proposals, pricing and contracts are deferred for V1 (ruling 26)\",\n    \"bought lists and bulk spam are excluded from the pull marketing motion\"\n  ],\n  \"segment\": \"owner-led product and service companies shipping software with AI agents\",\n  \"traits\": [\n    \"multi-tenant SaaS product\",\n    \"audit and governance requirements\",\n    \"small senior teams using coding agents\"\n  ]\n}\n\n## Personas\n\n- {\n  \"goal\": \"ship governed work with evidence and control autonomy and spend\",\n  \"name\": \"Founder / CTO\",\n  \"pains\": [\n    \"unverifiable delivery claims\",\n    \"uncontrolled agent actions\"\n  ]\n}\n- {\n  \"goal\": \"take one issue through one branch, one PR, the declared gate and a recorded Definition of Done\",\n  \"name\": \"Delivery lead\"\n}\n- {\n  \"goal\": \"steer the roadmap, WBS milestones and validation from one studio record\",\n  \"name\": \"Programme manager\"\n}\n- {\n  \"goal\": \"invoke governed actions under capability domains with approvals and audit\",\n  \"name\": \"Agent operator\"\n}\n\n## Messaging\n\n{\n  \"headline\": \"Governed delivery \u2014 evidence, not assertions.\",\n  \"proof_points\": [\n    \"Every unit is an issue, a branch, one PR and a declared gate with a recorded Definition of Done\",\n    \"Every strategy claim cites an approved source and a person approves every claim and brand identity\",\n    \"Three tenants on one deployment with row-level security verified from both sides\"\n  ],\n  \"subheadline\": \"One capability definition, one console, multi-tenant from the start.\"\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:24.609869Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "document_id": "01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb"
    },
    "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
    "size_bytes": 2278
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2278,
  "status": "active",
  "title": "Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:24.609869Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Conveyor strategy and brand set (v1)\n\nSubject: conveyor\n\n## Positioning\n\n{\n  \"category\": \"delivery governance\",\n  \"differentiators\": [\n    \"one capability definition across governance, domains and execution\",\n    \"every unit is claimed by an issue, one branch and one PR with a declared gate\",\n    \"governed autonomy: stored ceiling, derived mode, halt and approvals\",\n    \"multi-tenant isolation with RLS verified from both sides\"\n  ],\n  \"statement\": \"Conveyor is the governed delivery platform for AI-assisted software work: one capability definition, one console, multi-tenant from the start, and every unit delivered as a claimed issue, one branch, one PR, a declared gate and a recorded Definition of Done \u2014 so delivery is evidenced rather than asserted.\"\n}\n\n## ICP\n\n{\n  \"exclusions\": [\n    \"sales pipeline, proposals, pricing and contracts are deferred for V1 (ruling 26)\",\n    \"bought lists and bulk spam are excluded from the pull marketing motion\"\n  ],\n  \"segment\": \"owner-led product and service companies shipping software with AI agents\",\n  \"traits\": [\n    \"multi-tenant SaaS product\",\n    \"audit and governance requirements\",\n    \"small senior teams using coding agents\"\n  ]\n}\n\n## Personas\n\n- {\n  \"goal\": \"ship governed work with evidence and control autonomy and spend\",\n  \"name\": \"Founder / CTO\",\n  \"pains\": [\n    \"unverifiable delivery claims\",\n    \"uncontrolled agent actions\"\n  ]\n}\n- {\n  \"goal\": \"take one issue through one branch, one PR, the declared gate and a recorded Definition of Done\",\n  \"name\": \"Delivery lead\"\n}\n- {\n  \"goal\": \"steer the roadmap, WBS milestones and validation from one studio record\",\n  \"name\": \"Programme manager\"\n}\n- {\n  \"goal\": \"invoke governed actions under capability domains with approvals and audit\",\n  \"name\": \"Agent operator\"\n}\n\n## Messaging\n\n{\n  \"headline\": \"Governed delivery \u2014 evidence, not assertions.\",\n  \"proof_points\": [\n    \"Every unit is an issue, a branch, one PR and a declared gate with a recorded Definition of Done\",\n    \"Every strategy claim cites an approved source and a person approves every claim and brand identity\",\n    \"Three tenants on one deployment with row-level security verified from both sides\"\n  ],\n  \"subheadline\": \"One capability definition, one console, multi-tenant from the start.\"\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:24.609869Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "document_id": "01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb"
    },
    "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
    "size_bytes": 2278
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2278,
  "status": "active",
  "title": "Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:24.609869Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Conveyor strategy and brand set (v1)\n\nSubject: conveyor\n\n## Positioning\n\n{\n  \"category\": \"delivery governance\",\n  \"differentiators\": [\n    \"one capability definition across governance, domains and execution\",\n    \"every unit is claimed by an issue, one branch and one PR with a declared gate\",\n    \"governed autonomy: stored ceiling, derived mode, halt and approvals\",\n    \"multi-tenant isolation with RLS verified from both sides\"\n  ],\n  \"statement\": \"Conveyor is the governed delivery platform for AI-assisted software work: one capability definition, one console, multi-tenant from the start, and every unit delivered as a claimed issue, one branch, one PR, a declared gate and a recorded Definition of Done \u2014 so delivery is evidenced rather than asserted.\"\n}\n\n## ICP\n\n{\n  \"exclusions\": [\n    \"sales pipeline, proposals, pricing and contracts are deferred for V1 (ruling 26)\",\n    \"bought lists and bulk spam are excluded from the pull marketing motion\"\n  ],\n  \"segment\": \"owner-led product and service companies shipping software with AI agents\",\n  \"traits\": [\n    \"multi-tenant SaaS product\",\n    \"audit and governance requirements\",\n    \"small senior teams using coding agents\"\n  ]\n}\n\n## Personas\n\n- {\n  \"goal\": \"ship governed work with evidence and control autonomy and spend\",\n  \"name\": \"Founder / CTO\",\n  \"pains\": [\n    \"unverifiable delivery claims\",\n    \"uncontrolled agent actions\"\n  ]\n}\n- {\n  \"goal\": \"take one issue through one branch, one PR, the declared gate and a recorded Definition of Done\",\n  \"name\": \"Delivery lead\"\n}\n- {\n  \"goal\": \"steer the roadmap, WBS milestones and validation from one studio record\",\n  \"name\": \"Programme manager\"\n}\n- {\n  \"goal\": \"invoke governed actions under capability domains with approvals and audit\",\n  \"name\": \"Agent operator\"\n}\n\n## Messaging\n\n{\n  \"headline\": \"Governed delivery \u2014 evidence, not assertions.\",\n  \"proof_points\": [\n    \"Every unit is an issue, a branch, one PR and a declared gate with a recorded Definition of Done\",\n    \"Every strategy claim cites an approved source and a person approves every claim and brand identity\",\n    \"Three tenants on one deployment with row-level security verified from both sides\"\n  ],\n  \"subheadline\": \"One capability definition, one console, multi-tenant from the start.\"\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:24.609869Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "document_id": "01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb"
    },
    "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
    "size_bytes": 2278
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-18T17:09:28.235948Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2278,
  "status": "active",
  "title": "Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:28.235948Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Conveyor strategy and brand set (v1)\n\nSubject: conveyor\n\n## Positioning\n\n{\n  \"category\": \"delivery governance\",\n  \"differentiators\": [\n    \"one capability definition across governance, domains and execution\",\n    \"every unit is claimed by an issue, one branch and one PR with a declared gate\",\n    \"governed autonomy: stored ceiling, derived mode, halt and approvals\",\n    \"multi-tenant isolation with RLS verified from both sides\"\n  ],\n  \"statement\": \"Conveyor is the governed delivery platform for AI-assisted software work: one capability definition, one console, multi-tenant from the start, and every unit delivered as a claimed issue, one branch, one PR, a declared gate and a recorded Definition of Done \u2014 so delivery is evidenced rather than asserted.\"\n}\n\n## ICP\n\n{\n  \"exclusions\": [\n    \"sales pipeline, proposals, pricing and contracts are deferred for V1 (ruling 26)\",\n    \"bought lists and bulk spam are excluded from the pull marketing motion\"\n  ],\n  \"segment\": \"owner-led product and service companies shipping software with AI agents\",\n  \"traits\": [\n    \"multi-tenant SaaS product\",\n    \"audit and governance requirements\",\n    \"small senior teams using coding agents\"\n  ]\n}\n\n## Personas\n\n- {\n  \"goal\": \"ship governed work with evidence and control autonomy and spend\",\n  \"name\": \"Founder / CTO\",\n  \"pains\": [\n    \"unverifiable delivery claims\",\n    \"uncontrolled agent actions\"\n  ]\n}\n- {\n  \"goal\": \"take one issue through one branch, one PR, the declared gate and a recorded Definition of Done\",\n  \"name\": \"Delivery lead\"\n}\n- {\n  \"goal\": \"steer the roadmap, WBS milestones and validation from one studio record\",\n  \"name\": \"Programme manager\"\n}\n- {\n  \"goal\": \"invoke governed actions under capability domains with approvals and audit\",\n  \"name\": \"Agent operator\"\n}\n\n## Messaging\n\n{\n  \"headline\": \"Governed delivery \u2014 evidence, not assertions.\",\n  \"proof_points\": [\n    \"Every unit is an issue, a branch, one PR and a declared gate with a recorded Definition of Done\",\n    \"Every strategy claim cites an approved source and a person approves every claim and brand identity\",\n    \"Three tenants on one deployment with row-level security verified from both sides\"\n  ],\n  \"subheadline\": \"One capability definition, one console, multi-tenant from the start.\"\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:24.609869Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "document_id": "01a27f49-db3b-7574-a8a8-4c7085b77ff3",
      "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb"
    },
    "sha256": "485577246056d80be5e21cb03d0155d69b9344a404e1b1a2125b1c3e0f9c69bb",
    "size_bytes": 2278
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-18T17:09:28.235948Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2278,
  "status": "active",
  "title": "Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:28.235948Z",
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
  "created_at": "2026-12-18T17:09:32.101700Z",
  "decisions": [],
  "description": "Re-author the uncategorised output 01a27f49-db3b-7574-a8a8-4c7085b77ff3 as a new version with the same body (sha256 485577246056), then publish 01a28a21-4056-719d-b6bc-165f02dd2e65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a28a21-5e4e-7a3e-9dc9-db90989e1839",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a28a21-4056-719d-b6bc-165f02dd2e65",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-18T17:09:32.101700Z",
  "decisions": [],
  "description": "Re-author the uncategorised output 01a27f49-db3b-7574-a8a8-4c7085b77ff3 as a new version with the same body (sha256 485577246056), then publish 01a28a21-4056-719d-b6bc-165f02dd2e65 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a28a21-5e4e-7a3e-9dc9-db90989e1839",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a28a21-4056-719d-b6bc-165f02dd2e65",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a28a21-4056-719d-b6bc-165f02dd2e65",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Brand identity \u2014 Conveyor strategy and brand set (v1)\n\nName: Conveyor\n\n## Narrative\n\nConveyor governs the work, not the toil: one capability definition, one console, multi-tenant from the start, and every unit delivered as an issue, a branch, one PR, a declared gate and a recorded Definition of Done.\n\n## Voice\n\n{\n  \"avoid\": [\n    \"hype\",\n    \"unsupported claims\",\n    \"completion prose without code or evidence\"\n  ],\n  \"principles\": [\n    \"cite the measured result, the exact command and the SHA\",\n    \"name the gate and the evidence before claiming done\"\n  ],\n  \"tone\": \"direct, evidence-first, precise\"\n}\n\n## Visuals\n\n{\n  \"mark\": \"conveyor-mark\",\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ]\n}\n\n## Perceived value index\n\n{\n  \"candidate\": true,\n  \"dimensions\": [\n    \"governed autonomy\",\n    \"evidence-first delivery\",\n    \"multi-tenant isolation\"\n  ],\n  \"note\": \"candidate identity; measurement pending the C1 diagnostics wave\"\n}\n\n## Brand facts\n\n{\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ],\n  \"voice\": {\n    \"forbidden_terms\": [\n      \"hype\",\n      \"revolutionary\"\n    ],\n    \"required_terms\": [\n      \"evidence\",\n      \"governed\"\n    ]\n  }\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:37.532439Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "document_id": "01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96"
    },
    "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Brand identity \u2014 Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:37.532439Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Brand identity \u2014 Conveyor strategy and brand set (v1)\n\nName: Conveyor\n\n## Narrative\n\nConveyor governs the work, not the toil: one capability definition, one console, multi-tenant from the start, and every unit delivered as an issue, a branch, one PR, a declared gate and a recorded Definition of Done.\n\n## Voice\n\n{\n  \"avoid\": [\n    \"hype\",\n    \"unsupported claims\",\n    \"completion prose without code or evidence\"\n  ],\n  \"principles\": [\n    \"cite the measured result, the exact command and the SHA\",\n    \"name the gate and the evidence before claiming done\"\n  ],\n  \"tone\": \"direct, evidence-first, precise\"\n}\n\n## Visuals\n\n{\n  \"mark\": \"conveyor-mark\",\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ]\n}\n\n## Perceived value index\n\n{\n  \"candidate\": true,\n  \"dimensions\": [\n    \"governed autonomy\",\n    \"evidence-first delivery\",\n    \"multi-tenant isolation\"\n  ],\n  \"note\": \"candidate identity; measurement pending the C1 diagnostics wave\"\n}\n\n## Brand facts\n\n{\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ],\n  \"voice\": {\n    \"forbidden_terms\": [\n      \"hype\",\n      \"revolutionary\"\n    ],\n    \"required_terms\": [\n      \"evidence\",\n      \"governed\"\n    ]\n  }\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:37.532439Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "document_id": "01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96"
    },
    "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Brand identity \u2014 Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:37.532439Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Brand identity \u2014 Conveyor strategy and brand set (v1)\n\nName: Conveyor\n\n## Narrative\n\nConveyor governs the work, not the toil: one capability definition, one console, multi-tenant from the start, and every unit delivered as an issue, a branch, one PR, a declared gate and a recorded Definition of Done.\n\n## Voice\n\n{\n  \"avoid\": [\n    \"hype\",\n    \"unsupported claims\",\n    \"completion prose without code or evidence\"\n  ],\n  \"principles\": [\n    \"cite the measured result, the exact command and the SHA\",\n    \"name the gate and the evidence before claiming done\"\n  ],\n  \"tone\": \"direct, evidence-first, precise\"\n}\n\n## Visuals\n\n{\n  \"mark\": \"conveyor-mark\",\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ]\n}\n\n## Perceived value index\n\n{\n  \"candidate\": true,\n  \"dimensions\": [\n    \"governed autonomy\",\n    \"evidence-first delivery\",\n    \"multi-tenant isolation\"\n  ],\n  \"note\": \"candidate identity; measurement pending the C1 diagnostics wave\"\n}\n\n## Brand facts\n\n{\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ],\n  \"voice\": {\n    \"forbidden_terms\": [\n      \"hype\",\n      \"revolutionary\"\n    ],\n    \"required_terms\": [\n      \"evidence\",\n      \"governed\"\n    ]\n  }\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:37.532439Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "document_id": "01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96"
    },
    "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-18T17:09:41.325643Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Brand identity \u2014 Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:41.325643Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Brand identity \u2014 Conveyor strategy and brand set (v1)\n\nName: Conveyor\n\n## Narrative\n\nConveyor governs the work, not the toil: one capability definition, one console, multi-tenant from the start, and every unit delivered as an issue, a branch, one PR, a declared gate and a recorded Definition of Done.\n\n## Voice\n\n{\n  \"avoid\": [\n    \"hype\",\n    \"unsupported claims\",\n    \"completion prose without code or evidence\"\n  ],\n  \"principles\": [\n    \"cite the measured result, the exact command and the SHA\",\n    \"name the gate and the evidence before claiming done\"\n  ],\n  \"tone\": \"direct, evidence-first, precise\"\n}\n\n## Visuals\n\n{\n  \"mark\": \"conveyor-mark\",\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ]\n}\n\n## Perceived value index\n\n{\n  \"candidate\": true,\n  \"dimensions\": [\n    \"governed autonomy\",\n    \"evidence-first delivery\",\n    \"multi-tenant isolation\"\n  ],\n  \"note\": \"candidate identity; measurement pending the C1 diagnostics wave\"\n}\n\n## Brand facts\n\n{\n  \"palette\": [\n    \"#0b3d2e\",\n    \"#f4f1e8\"\n  ],\n  \"typography\": [\n    \"Inter\"\n  ],\n  \"voice\": {\n    \"forbidden_terms\": [\n      \"hype\",\n      \"revolutionary\"\n    ],\n    \"required_terms\": [\n      \"evidence\",\n      \"governed\"\n    ]\n  }\n}\n",
  "card_id": null,
  "category": null,
  "content_hash": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
  "content_type": "text/markdown",
  "created_at": "2026-12-18T17:09:37.532439Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
  "kind": "document",
  "meta": {
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "uncategorised",
      "claim_id": "output:01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "document_id": "01a27f4a-06c9-70b7-a3f0-101ca41d0e92",
      "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96"
    },
    "sha256": "d2b9d2b899bc256ee197090cef6b8c73006d980f0a8e4bc00b25fc3c76099c96",
    "size_bytes": 1231
  },
  "parent_document_id": null,
  "project_id": null,
  "publish_requested_at": "2026-12-18T17:09:41.325643Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1231,
  "status": "active",
  "title": "Brand identity \u2014 Conveyor strategy and brand set (v1)",
  "unit": null,
  "updated_at": "2026-12-18T17:09:41.325643Z",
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
  "created_at": "2026-12-18T17:09:45.290067Z",
  "decisions": [],
  "description": "Re-author the uncategorised output 01a27f4a-06c9-70b7-a3f0-101ca41d0e92 as a new version with the same body (sha256 d2b9d2b899bc), then publish 01a28a21-72d7-7696-aee6-23ee94aaad24 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a28a21-91b4-7bf9-9f14-1c9ae594cd05",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a28a21-72d7-7696-aee6-23ee94aaad24",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-18T17:09:45.290067Z",
  "decisions": [],
  "description": "Re-author the uncategorised output 01a27f4a-06c9-70b7-a3f0-101ca41d0e92 as a new version with the same body (sha256 d2b9d2b899bc), then publish 01a28a21-72d7-7696-aee6-23ee94aaad24 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a28a21-91b4-7bf9-9f14-1c9ae594cd05",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a28a21-72d7-7696-aee6-23ee94aaad24",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a28a21-72d7-7696-aee6-23ee94aaad24",
  "version": 1
}
```
