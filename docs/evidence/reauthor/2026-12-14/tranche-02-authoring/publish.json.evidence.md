# Publish reauth — the approved re-authored outputs (#2414)


```
== write: documents.publish ==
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
    "gate": "01a274a8-5978-7b64-a93e-7e339d721f75",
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
  "publishable": true,
  "published_at": "2026-12-14T13:08:17.861313Z",
  "published_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "published_by_name": "georgiedekker",
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:17.861313Z",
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
    "gate": "01a274a8-5978-7b64-a93e-7e339d721f75",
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
  "publishable": true,
  "published_at": "2026-12-14T13:08:17.861313Z",
  "published_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "published_by_name": "georgiedekker",
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:17.861313Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.publish ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
  "content_type": "text/markdown",
  "created_at": "2026-11-21T18:22:46.580246Z",
  "created_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
  "created_by_name": "conveyor-e2e",
  "external_ref": null,
  "id": "01a1ff58-b79a-70dc-a429-20345ad49214",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
    "size_bytes": 1092,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1092,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:23.250636Z",
  "updated_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
  "updated_by_name": "conveyor-e2e",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
  "content_type": "text/markdown",
  "created_at": "2026-11-21T18:22:46.580246Z",
  "created_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
  "created_by_name": "conveyor-e2e",
  "external_ref": null,
  "id": "01a1ff58-b79a-70dc-a429-20345ad49214",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
    "size_bytes": 1092,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1092,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:23.250636Z",
  "updated_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
  "updated_by_name": "conveyor-e2e",
  "version": 1
}
```

```
== write: documents.publish ==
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
    "gate": "01a274a8-8ddf-7d07-8cf7-63b059c5da20",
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
  "publishable": true,
  "published_at": "2026-12-14T13:08:30.055904Z",
  "published_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "published_by_name": "georgiedekker",
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:30.055904Z",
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
    "gate": "01a274a8-8ddf-7d07-8cf7-63b059c5da20",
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
  "publishable": true,
  "published_at": "2026-12-14T13:08:30.055904Z",
  "published_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "published_by_name": "georgiedekker",
  "size_bytes": 1756,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:30.055904Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.publish ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T18:07:00.228816Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26649-76dc-741f-802e-0426b974265e",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "gate": "01a26649-8fc7-77c3-9e5a-6ca4e380b058",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd"
    },
    "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
    "size_bytes": 1092,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1092,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:35.565344Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)\n\n## Context\n\nThe v4 acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7` cited the snapshot's manifest hash\nas `None`: the snapshot's `manifest.json` carries per-file hashes, not a single `manifest_sha256`,\nand the acceptance template read the wrong field.\n\n## Decision\n\nThe snapshot that baseline v4 was derived from hashes to `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4` \u2014 the sha256 of its\n`manifest.json`, at `git_sha` `d7293f96082dbf2f99f53bb8fd765834dddf6858`, generated\n`2026-11-21T18:17:55.718331+00:00`, 116 outputs. The ledger's `snapshot.manifest_sha256` carries it.\nThis is a correction to the evidence line, not a re-acceptance: the acceptance and its decision\nstand unchanged.\n\n## Consequences\n\nThe v4 baseline is traceable to the exact snapshot bytes. No entry changes, no disposition changes.\n\n## Evidence\n\n- the snapshot's `manifest.json`, sha256 `ba8129181a213aa76e642f9a83673c26ed82dabec3f8eeaa364fe825e18968c4`\n- acceptance document `01a1ff54-eb5c-7581-91c6-4e1ea2cde8c7`\n",
  "card_id": null,
  "category": "decision",
  "content_hash": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
  "content_type": "text/markdown",
  "created_at": "2026-12-11T18:07:00.228816Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a26649-76dc-741f-802e-0426b974265e",
  "kind": "document",
  "meta": {
    "category": "decision",
    "content_type": "text/markdown",
    "gate": "01a26649-8fc7-77c3-9e5a-6ca4e380b058",
    "reauthor_of": {
      "category": "decision",
      "claim_id": "output:01a1ff58-b79a-70dc-a429-20345ad49214",
      "document_id": "01a1ff58-b79a-70dc-a429-20345ad49214",
      "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd"
    },
    "sha256": "035bdb6f57e5965b7e345d511d1d8b2b0b4caf8b350d7ed16415ba4a786412dd",
    "size_bytes": 1092,
    "unit": "#526"
  },
  "parent_document_id": null,
  "project_id": "01a1dcb8-d24b-76de-b901-56fd56e001bc",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 1092,
  "status": "active",
  "title": "Correction \u2014 conformance baseline v4's snapshot hash (2026-11-21)",
  "unit": "#526",
  "updated_at": "2026-12-14T13:08:35.565344Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```
