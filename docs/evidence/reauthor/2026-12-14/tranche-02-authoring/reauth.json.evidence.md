# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.844570Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a1ff58-b79a-70dc-a429-20345ad49214.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:11.844570Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.844570Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a1ff58-b79a-70dc-a429-20345ad49214.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:11.844570Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.844570Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a1ff58-b79a-70dc-a429-20345ad49214.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T13:05:15.420467Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:15.420467Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:11.844570Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a1ff58-b79a-70dc-a429-20345ad49214.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T13:05:15.420467Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:15.420467Z",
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
  "created_at": "2026-12-14T13:05:19.423112Z",
  "decisions": [],
  "description": "Re-author the decision output 01a1ff58-b79a-70dc-a429-20345ad49214 as a new version with the same body (sha256 7c65d787bfe6), then publish 01a274a8-3aff-74a7-b50f-fcd4135f070d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-5978-7b64-a93e-7e339d721f75",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:19.423112Z",
  "decisions": [],
  "description": "Re-author the decision output 01a1ff58-b79a-70dc-a429-20345ad49214 as a new version with the same body (sha256 7c65d787bfe6), then publish 01a274a8-3aff-74a7-b50f-fcd4135f070d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-5978-7b64-a93e-7e339d721f75",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-3aff-74a7-b50f-fcd4135f070d",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-3aff-74a7-b50f-fcd4135f070d",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.567513Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a26649-76dc-741f-802e-0426b974265e",
      "document_id": "01a26649-76dc-741f-802e-0426b974265e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a26649-76dc-741f-802e-0426b974265e.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:24.567513Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.567513Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a26649-76dc-741f-802e-0426b974265e",
      "document_id": "01a26649-76dc-741f-802e-0426b974265e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a26649-76dc-741f-802e-0426b974265e.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:24.567513Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.567513Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a26649-76dc-741f-802e-0426b974265e",
      "document_id": "01a26649-76dc-741f-802e-0426b974265e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a26649-76dc-741f-802e-0426b974265e.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T13:05:28.389700Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:28.389700Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field. The snapshot bytes existed and can be hashed; the\nempty value came from the template asking the manifest for a single field it does not carry, so the\nhash was recorded as `None` instead of the digest of the manifest itself.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\nThe correction records the manifest hash on the evidence line only; the acceptance and its decision\nremain as recorded, and no baseline entry or disposition is reopened or altered.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n\nThe cited hash is the sha256 of the snapshot's `manifest.json` (116 outputs, generated\n`2026-11-21T18:17:55.718331+00:00` at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`), and the\nacceptance document above is the one whose evidence line it corrects.\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
  "content_type": "text/markdown",
  "created_at": "2026-12-14T13:05:24.567513Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a26649-76dc-741f-802e-0426b974265e",
      "document_id": "01a26649-76dc-741f-802e-0426b974265e",
      "recovered": {
        "body_file": "docs/evidence/reauthor/2026-12-14/tranche-02-authoring/bodies/01a26649-76dc-741f-802e-0426b974265e.md",
        "rationale": "authored by a fresh authoring agent from the live document; validated by a fresh independent validator",
        "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
        "source": "worklist:docs/evidence/reauthor/2026-12-14/worklist"
      },
      "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd"
    },
    "sha256": "7c65d787bfe6115618ab871823cd07d02b70b5289015d5585acedf2058ad1bbd",
    "size_bytes": 1756,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": "2026-12-14T13:05:28.389700Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:05:28.389700Z",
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
  "created_at": "2026-12-14T13:05:32.882735Z",
  "decisions": [],
  "description": "Re-author the decision output 01a26649-76dc-741f-802e-0426b974265e as a new version with the same body (sha256 7c65d787bfe6), then publish 01a274a8-6cb5-7199-939f-88383aaf4b9a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-8ddf-7d07-8cf7-63b059c5da20",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-14T13:05:32.882735Z",
  "decisions": [],
  "description": "Re-author the decision output 01a26649-76dc-741f-802e-0426b974265e as a new version with the same body (sha256 7c65d787bfe6), then publish 01a274a8-6cb5-7199-939f-88383aaf4b9a under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a274a8-8ddf-7d07-8cf7-63b059c5da20",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a274a8-6cb5-7199-939f-88383aaf4b9a",
    "publish": true
  },
  "requested_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "requested_by_label": "georgiedekker",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a274a8-6cb5-7199-939f-88383aaf4b9a",
  "version": 1
}
```
