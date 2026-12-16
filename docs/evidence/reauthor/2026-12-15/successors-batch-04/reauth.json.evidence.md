# Re-author governance outputs — the governed batch

Every write this run made through `scripts/programme-record.py` (the deployed engine's operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and the row each write read back.

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The drivers behind the baseline domain, the goal each serves and the objective the migration and the machines install.\n- Scope: one migration, list-as-state, claim and lease, approval uniqueness, FORCE RLS, the anti-accretion rule and the archive invariant.\n\n## Entries\n\n- **D1 Fourteen aggregates with no single owning schema / G1 One baseline migration owns the tables** - {\"objective\": \"migrations/0002_domain.sql creates exactly 14 tables (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state); `grep -c 'CREATE TABLE'` returns 14; later slices add tables but never re-invent one (S3 mandate; plan \\u00a71).\"}\n- **D2 A card carries its own status column, which drifts from its list / G2 list.kind is the only state** - {\"objective\": \"`card` has no state or status column; `information_schema.columns` for card and (state,status) returns zero rows; `may_move` reads project_type.meta.matrix and an absent entry, card type or row denies (S3-D1, S3-D3; plan trap 1).\"}\n- **D3 Two claims can grant the same card / G3 A conditional claim UPDATE with a fence** - {\"objective\": \"claim_card_tx is one `UPDATE \\u2026 WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; claim_fence rises on every grant and release is fenced. The lease arm also lets the current assignee renew, so the exclusive reading is the P1 package v1-s03-1.\"}\n- **D4 Two pending approvals per (run, gate) / G4 A partial unique index is the guarantee** - {\"objective\": \"uq_appr_pending (tenant_id, run_id, gate) WHERE status='pending'; a duplicate is 23505 and maps to ApprovalConflict; sixteen concurrent inserts yield one pending row. A NULL run_id escapes the index; the card-level path is S06's (plan trap 5).\"}\n- **D5 ENABLE RLS still lets the table owner read everything / G5 FORCE RLS on all fourteen tables** - {\"objective\": \"every table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY and the tenant_isolation policy; as conveyor_runtime scoped to A, B's rows are absent and a forged tenant_id=B insert fails WITH CHECK; the owner sees 0 and a superuser both (plan trap 7).\"}\n- **D6 Porting fr's 224-migration accretion is the largest failure mode / G6 The baseline is SPEC \u00a76, not fr's history** - {\"objective\": \"R10: a column enters only because \\u00a72.3/\\u00a72.4 names it; a deviation is a contract change; the schema-review step checks every table line by line and records a reviewed list rather than a silent drift (plan trap 10).\"}\n- **D7 Archive has two notions \u2014 a lane and a stamp \u2014 that can disagree / G7 One proptestable archive invariant** - {\"objective\": \"archived_at IS NOT NULL implies list.kind='archive', proved by board.rs::archived_implies_the_card_sits_in_an_archive_list; restore off a non-archive list is an error. The stronger claim that every hot index filters archived cards is true only of the two board-scan indexes \\u2014 the P2 package v1-s03-2.\"}\n\n## Links\n\nThis catalogue records the drivers behind the S03 baseline domain and opens the S03 artefact chain. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (status built; gate: proptest on transitions and schema review) and from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4. It is listed in the S03 architecture index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and its entries are realised by the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` and the approved Solution Concept Diagram artefact `01a23aa4-b608-7628-b864-29898587924a` whose published document is `01a275ba-f40b-70a8-8a45-0ba9ca418e51`. The index names two contracts governing the project, `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and this artefact carries the phase a, plateau psa placement shown in its Metadata.\n\n## Document\n\nThis document is the artefact document of the approved Driver/Goal/Objective Catalog row `01a2020c-5529-792e-adaa-993d63595ce9` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a2020c-684b-7277-b45f-e20c5377ed2b`. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` names the project's recorded artefact set, and the entries above state the checkable objective for each driver against `migrations/0002_domain.sql`, the Rust machines in `crates/domain` and the named store tests. The artefact was authored retrospectively from the S03 plan and the merged domain code ; the P2 review note v1-s03-2 is retained in the Driver/Goal/Objective entries rather than silently dropped.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:37:51.072258Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2020c-684b-7277-b45f-e20c5377ed2b",
      "document_id": "01a2020c-684b-7277-b45f-e20c5377ed2b",
      "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c"
    },
    "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
    "size_bytes": 4917,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4917,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:37:51.072258Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The drivers behind the baseline domain, the goal each serves and the objective the migration and the machines install.\n- Scope: one migration, list-as-state, claim and lease, approval uniqueness, FORCE RLS, the anti-accretion rule and the archive invariant.\n\n## Entries\n\n- **D1 Fourteen aggregates with no single owning schema / G1 One baseline migration owns the tables** - {\"objective\": \"migrations/0002_domain.sql creates exactly 14 tables (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state); `grep -c 'CREATE TABLE'` returns 14; later slices add tables but never re-invent one (S3 mandate; plan \\u00a71).\"}\n- **D2 A card carries its own status column, which drifts from its list / G2 list.kind is the only state** - {\"objective\": \"`card` has no state or status column; `information_schema.columns` for card and (state,status) returns zero rows; `may_move` reads project_type.meta.matrix and an absent entry, card type or row denies (S3-D1, S3-D3; plan trap 1).\"}\n- **D3 Two claims can grant the same card / G3 A conditional claim UPDATE with a fence** - {\"objective\": \"claim_card_tx is one `UPDATE \\u2026 WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; claim_fence rises on every grant and release is fenced. The lease arm also lets the current assignee renew, so the exclusive reading is the P1 package v1-s03-1.\"}\n- **D4 Two pending approvals per (run, gate) / G4 A partial unique index is the guarantee** - {\"objective\": \"uq_appr_pending (tenant_id, run_id, gate) WHERE status='pending'; a duplicate is 23505 and maps to ApprovalConflict; sixteen concurrent inserts yield one pending row. A NULL run_id escapes the index; the card-level path is S06's (plan trap 5).\"}\n- **D5 ENABLE RLS still lets the table owner read everything / G5 FORCE RLS on all fourteen tables** - {\"objective\": \"every table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY and the tenant_isolation policy; as conveyor_runtime scoped to A, B's rows are absent and a forged tenant_id=B insert fails WITH CHECK; the owner sees 0 and a superuser both (plan trap 7).\"}\n- **D6 Porting fr's 224-migration accretion is the largest failure mode / G6 The baseline is SPEC \u00a76, not fr's history** - {\"objective\": \"R10: a column enters only because \\u00a72.3/\\u00a72.4 names it; a deviation is a contract change; the schema-review step checks every table line by line and records a reviewed list rather than a silent drift (plan trap 10).\"}\n- **D7 Archive has two notions \u2014 a lane and a stamp \u2014 that can disagree / G7 One proptestable archive invariant** - {\"objective\": \"archived_at IS NOT NULL implies list.kind='archive', proved by board.rs::archived_implies_the_card_sits_in_an_archive_list; restore off a non-archive list is an error. The stronger claim that every hot index filters archived cards is true only of the two board-scan indexes \\u2014 the P2 package v1-s03-2.\"}\n\n## Links\n\nThis catalogue records the drivers behind the S03 baseline domain and opens the S03 artefact chain. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (status built; gate: proptest on transitions and schema review) and from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4. It is listed in the S03 architecture index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and its entries are realised by the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` and the approved Solution Concept Diagram artefact `01a23aa4-b608-7628-b864-29898587924a` whose published document is `01a275ba-f40b-70a8-8a45-0ba9ca418e51`. The index names two contracts governing the project, `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and this artefact carries the phase a, plateau psa placement shown in its Metadata.\n\n## Document\n\nThis document is the artefact document of the approved Driver/Goal/Objective Catalog row `01a2020c-5529-792e-adaa-993d63595ce9` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a2020c-684b-7277-b45f-e20c5377ed2b`. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` names the project's recorded artefact set, and the entries above state the checkable objective for each driver against `migrations/0002_domain.sql`, the Rust machines in `crates/domain` and the named store tests. The artefact was authored retrospectively from the S03 plan and the merged domain code ; the P2 review note v1-s03-2 is retained in the Driver/Goal/Objective entries rather than silently dropped.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:37:51.072258Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2020c-684b-7277-b45f-e20c5377ed2b",
      "document_id": "01a2020c-684b-7277-b45f-e20c5377ed2b",
      "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c"
    },
    "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
    "size_bytes": 4917,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4917,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:37:51.072258Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The drivers behind the baseline domain, the goal each serves and the objective the migration and the machines install.\n- Scope: one migration, list-as-state, claim and lease, approval uniqueness, FORCE RLS, the anti-accretion rule and the archive invariant.\n\n## Entries\n\n- **D1 Fourteen aggregates with no single owning schema / G1 One baseline migration owns the tables** - {\"objective\": \"migrations/0002_domain.sql creates exactly 14 tables (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state); `grep -c 'CREATE TABLE'` returns 14; later slices add tables but never re-invent one (S3 mandate; plan \\u00a71).\"}\n- **D2 A card carries its own status column, which drifts from its list / G2 list.kind is the only state** - {\"objective\": \"`card` has no state or status column; `information_schema.columns` for card and (state,status) returns zero rows; `may_move` reads project_type.meta.matrix and an absent entry, card type or row denies (S3-D1, S3-D3; plan trap 1).\"}\n- **D3 Two claims can grant the same card / G3 A conditional claim UPDATE with a fence** - {\"objective\": \"claim_card_tx is one `UPDATE \\u2026 WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; claim_fence rises on every grant and release is fenced. The lease arm also lets the current assignee renew, so the exclusive reading is the P1 package v1-s03-1.\"}\n- **D4 Two pending approvals per (run, gate) / G4 A partial unique index is the guarantee** - {\"objective\": \"uq_appr_pending (tenant_id, run_id, gate) WHERE status='pending'; a duplicate is 23505 and maps to ApprovalConflict; sixteen concurrent inserts yield one pending row. A NULL run_id escapes the index; the card-level path is S06's (plan trap 5).\"}\n- **D5 ENABLE RLS still lets the table owner read everything / G5 FORCE RLS on all fourteen tables** - {\"objective\": \"every table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY and the tenant_isolation policy; as conveyor_runtime scoped to A, B's rows are absent and a forged tenant_id=B insert fails WITH CHECK; the owner sees 0 and a superuser both (plan trap 7).\"}\n- **D6 Porting fr's 224-migration accretion is the largest failure mode / G6 The baseline is SPEC \u00a76, not fr's history** - {\"objective\": \"R10: a column enters only because \\u00a72.3/\\u00a72.4 names it; a deviation is a contract change; the schema-review step checks every table line by line and records a reviewed list rather than a silent drift (plan trap 10).\"}\n- **D7 Archive has two notions \u2014 a lane and a stamp \u2014 that can disagree / G7 One proptestable archive invariant** - {\"objective\": \"archived_at IS NOT NULL implies list.kind='archive', proved by board.rs::archived_implies_the_card_sits_in_an_archive_list; restore off a non-archive list is an error. The stronger claim that every hot index filters archived cards is true only of the two board-scan indexes \\u2014 the P2 package v1-s03-2.\"}\n\n## Links\n\nThis catalogue records the drivers behind the S03 baseline domain and opens the S03 artefact chain. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (status built; gate: proptest on transitions and schema review) and from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4. It is listed in the S03 architecture index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and its entries are realised by the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` and the approved Solution Concept Diagram artefact `01a23aa4-b608-7628-b864-29898587924a` whose published document is `01a275ba-f40b-70a8-8a45-0ba9ca418e51`. The index names two contracts governing the project, `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and this artefact carries the phase a, plateau psa placement shown in its Metadata.\n\n## Document\n\nThis document is the artefact document of the approved Driver/Goal/Objective Catalog row `01a2020c-5529-792e-adaa-993d63595ce9` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a2020c-684b-7277-b45f-e20c5377ed2b`. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` names the project's recorded artefact set, and the entries above state the checkable objective for each driver against `migrations/0002_domain.sql`, the Rust machines in `crates/domain` and the named store tests. The artefact was authored retrospectively from the S03 plan and the merged domain code ; the P2 review note v1-s03-2 is retained in the Driver/Goal/Objective entries rather than silently dropped.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:37:51.072258Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2020c-684b-7277-b45f-e20c5377ed2b",
      "document_id": "01a2020c-684b-7277-b45f-e20c5377ed2b",
      "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c"
    },
    "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
    "size_bytes": 4917,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:37:54.297119Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4917,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:37:54.297119Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The drivers behind the baseline domain, the goal each serves and the objective the migration and the machines install.\n- Scope: one migration, list-as-state, claim and lease, approval uniqueness, FORCE RLS, the anti-accretion rule and the archive invariant.\n\n## Entries\n\n- **D1 Fourteen aggregates with no single owning schema / G1 One baseline migration owns the tables** - {\"objective\": \"migrations/0002_domain.sql creates exactly 14 tables (programme, project, board, list, card_type, card, run, approval, approval_decision, governed_asset, trace_link, catalogue_entry, revision, andon_state); `grep -c 'CREATE TABLE'` returns 14; later slices add tables but never re-invent one (S3 mandate; plan \\u00a71).\"}\n- **D2 A card carries its own status column, which drifts from its list / G2 list.kind is the only state** - {\"objective\": \"`card` has no state or status column; `information_schema.columns` for card and (state,status) returns zero rows; `may_move` reads project_type.meta.matrix and an absent entry, card type or row denies (S3-D1, S3-D3; plan trap 1).\"}\n- **D3 Two claims can grant the same card / G3 A conditional claim UPDATE with a fence** - {\"objective\": \"claim_card_tx is one `UPDATE \\u2026 WHERE tenant_id = $1 AND id = $2 AND version = $5 AND (lease_expires_at IS NULL OR lease_expires_at < now() OR assignee_id = $3) RETURNING claim_fence, version`; claim_fence rises on every grant and release is fenced. The lease arm also lets the current assignee renew, so the exclusive reading is the P1 package v1-s03-1.\"}\n- **D4 Two pending approvals per (run, gate) / G4 A partial unique index is the guarantee** - {\"objective\": \"uq_appr_pending (tenant_id, run_id, gate) WHERE status='pending'; a duplicate is 23505 and maps to ApprovalConflict; sixteen concurrent inserts yield one pending row. A NULL run_id escapes the index; the card-level path is S06's (plan trap 5).\"}\n- **D5 ENABLE RLS still lets the table owner read everything / G5 FORCE RLS on all fourteen tables** - {\"objective\": \"every table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY and the tenant_isolation policy; as conveyor_runtime scoped to A, B's rows are absent and a forged tenant_id=B insert fails WITH CHECK; the owner sees 0 and a superuser both (plan trap 7).\"}\n- **D6 Porting fr's 224-migration accretion is the largest failure mode / G6 The baseline is SPEC \u00a76, not fr's history** - {\"objective\": \"R10: a column enters only because \\u00a72.3/\\u00a72.4 names it; a deviation is a contract change; the schema-review step checks every table line by line and records a reviewed list rather than a silent drift (plan trap 10).\"}\n- **D7 Archive has two notions \u2014 a lane and a stamp \u2014 that can disagree / G7 One proptestable archive invariant** - {\"objective\": \"archived_at IS NOT NULL implies list.kind='archive', proved by board.rs::archived_implies_the_card_sits_in_an_archive_list; restore off a non-archive list is an error. The stronger claim that every hot index filters archived cards is true only of the two board-scan indexes \\u2014 the P2 package v1-s03-2.\"}\n\n## Links\n\nThis catalogue records the drivers behind the S03 baseline domain and opens the S03 artefact chain. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (status built; gate: proptest on transitions and schema review) and from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4. It is listed in the S03 architecture index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and its entries are realised by the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` and the approved Solution Concept Diagram artefact `01a23aa4-b608-7628-b864-29898587924a` whose published document is `01a275ba-f40b-70a8-8a45-0ba9ca418e51`. The index names two contracts governing the project, `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and this artefact carries the phase a, plateau psa placement shown in its Metadata.\n\n## Document\n\nThis document is the artefact document of the approved Driver/Goal/Objective Catalog row `01a2020c-5529-792e-adaa-993d63595ce9` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a2020c-684b-7277-b45f-e20c5377ed2b`. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` names the project's recorded artefact set, and the entries above state the checkable objective for each driver against `migrations/0002_domain.sql`, the Rust machines in `crates/domain` and the named store tests. The artefact was authored retrospectively from the S03 plan and the merged domain code ; the P2 review note v1-s03-2 is retained in the Driver/Goal/Objective entries rather than silently dropped.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:37:51.072258Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2020c-684b-7277-b45f-e20c5377ed2b",
      "document_id": "01a2020c-684b-7277-b45f-e20c5377ed2b",
      "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c"
    },
    "sha256": "2e32d2cb722b661c234e198eb4bfdeeb0c59d7e9912a0cf47c7ca4c0bea4f97c",
    "size_bytes": 4917,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:37:54.297119Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4917,
  "status": "active",
  "title": "Driver/Goal/Objective Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:37:54.297119Z",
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
  "created_at": "2026-12-15T18:37:57.638841Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2020c-684b-7277-b45f-e20c5377ed2b as a new version with the same body (sha256 2e32d2cb722b), then publish 01a27aff-24bf-77ae-b2bd-484af44d6990 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-3eec-7206-a6a2-615926187cc9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-24bf-77ae-b2bd-484af44d6990",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:37:57.638841Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2020c-684b-7277-b45f-e20c5377ed2b as a new version with the same body (sha256 2e32d2cb722b), then publish 01a27aff-24bf-77ae-b2bd-484af44d6990 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-3eec-7206-a6a2-615926187cc9",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-24bf-77ae-b2bd-484af44d6990",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-24bf-77ae-b2bd-484af44d6990",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Requirements Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The requirements the S03 gate and its contracts must satisfy, each with an executable acceptance.\n- Scope: the four gate properties, tenant isolation, migration idempotence, the card-state proof, the catalogue vocabulary and the schema review.\n\n## Entries\n\n- **R1 Property (a) / No transition leaves list.kind and archived_at contradictory** - {\"acceptance\": \"proptest \\u2265256 cases: archived_at.is_some() implies from_kind == Archive; restore off a non-archive list is Err. crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error.\", \"priority\": \"must\"}\n- **R2 Property (b) / A claim never succeeds twice without release or expiry** - {\"acceptance\": \"crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic \\u2014 exactly one Some, fence 1 then monotonic renewals, stale-fence completion writes nothing. Admitted limit (v1-s03-1): all 32 racers share seed.user and Version::INITIAL, so the version predicate decides the winner and the test would pass with the lease arm deleted.\", \"priority\": \"must\"}\n- **R3 Property (c) / One pending approval per (run, gate)** - {\"acceptance\": \"approval_race.rs::sixteen_racers_create_exactly_one_pending_approval \\u2014 one Ok, fifteen ApprovalConflict, pending count 1; uq_appr_pending is the guarantee.\", \"priority\": \"must\"}\n- **R4 Property (d) / Terminal-run and revision invariants** - {\"acceptance\": \"transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense \\u2014 a terminal run rejects every transition; revision seq is dense from 1; is_prunable('model') is true past 50 and false for 'requirement' at any depth.\", \"priority\": \"must\"}\n- **R5 Tenant isolation / All fourteen tables isolate runtime, owner and superuser** - {\"acceptance\": \"rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser \\u2014 runtime scoped to A sees none of B's rows; a forged tenant_id=B insert fails WITH CHECK; owner 0; superuser both.\", \"priority\": \"must\"}\n- **R6 Migration idempotence / Two migrations, one embedded set, no IF NOT EXISTS** - {\"acceptance\": \"fresh database applies 2; the second `cargo run -p conveyor-server -- migrate` exits 0 with _sqlx_migrations unchanged; store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; no `IF NOT EXISTS` in the file.\", \"priority\": \"must\"}\n- **R7 Card-state proof / A card has no state or status column** - {\"acceptance\": \"information_schema.columns for card and column_name in ('state','status') returns zero rows; an insta snapshot pins Card's field set; the plan's word-boundary grep returns 0.\", \"priority\": \"must\"}\n- **R8 FORCE RLS count / Fourteen FORCE policies, no exception** - {\"acceptance\": \"`grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` returns 14; every policy is FOR ALL USING (tenant_id = app_current_tenant()) WITH CHECK (the same).\", \"priority\": \"must\"}\n- **R9 Catalogue vocabulary / Eleven kinds and one delivery matrix row** - {\"acceptance\": \"catalogue_entry.kind has no CHECK by design; S03 fixes the eleven labels (project_type, phase, recipe, wip_limit, gate, capability, deliverable_kind, milestone_kind, priority_level, board_template, architecture_standard); the delivery matrix is one project_type row with code='delivery' and meta.matrix (S3-D1).\", \"priority\": \"must\"}\n- **R10 Schema review / A second reader checks 14 tables against \u00a72.3/\u00a72.4** - {\"acceptance\": \"a line-by-line review yielding 14 tables with zero deviations or a reviewed list. No contemporaneous review record exists; this retrospective review re-performs the check and admits v1-s03-2 (the archive-exclusion claim covers only the two board-scan indexes).\", \"priority\": \"must\"}\n- **R11 Move invariant / A move keeps the boards in agreement and refuses a stale version** - {\"acceptance\": \"transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version \\u2014 card.board_id equals list.board_id in the same statement; a move from a stale version is refused (plan trap 8).\", \"priority\": \"must\"}\n\n## Links\n\nThe Requirements Catalog states the eleven requirements the S03 gate and its contracts must satisfy. It derives from the Driver/Goal/Objective Catalog `01a2020c-684b-7277-b45f-e20c5377ed2b` and from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (gate: proptest on transitions and schema review). Its requirements R1\u2013R11 are realised by the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` (document `01a275ba-f40b-70a8-8a45-0ba9ca418e51`), the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`. It is listed in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`.\n\n## Document\n\nThis document is the artefact document of the approved Requirements Catalog row `01a20210-ba6d-7f89-9b0a-93932ef5da7b` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20210-cab7-71e6-b75b-552aa081715f`. Each entry names its executable acceptance, from `crates/domain/src/board.rs` proptests and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs` to the migration idempotence check, and the admitted limits recorded as v1-s03-1 and v1-s03-2 remain stated alongside the requirements they qualify. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index of this document.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:02.566368Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20210-cab7-71e6-b75b-552aa081715f",
      "document_id": "01a20210-cab7-71e6-b75b-552aa081715f",
      "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa"
    },
    "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
    "size_bytes": 5764,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5764,
  "status": "active",
  "title": "Requirements Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:02.566368Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Requirements Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The requirements the S03 gate and its contracts must satisfy, each with an executable acceptance.\n- Scope: the four gate properties, tenant isolation, migration idempotence, the card-state proof, the catalogue vocabulary and the schema review.\n\n## Entries\n\n- **R1 Property (a) / No transition leaves list.kind and archived_at contradictory** - {\"acceptance\": \"proptest \\u2265256 cases: archived_at.is_some() implies from_kind == Archive; restore off a non-archive list is Err. crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error.\", \"priority\": \"must\"}\n- **R2 Property (b) / A claim never succeeds twice without release or expiry** - {\"acceptance\": \"crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic \\u2014 exactly one Some, fence 1 then monotonic renewals, stale-fence completion writes nothing. Admitted limit (v1-s03-1): all 32 racers share seed.user and Version::INITIAL, so the version predicate decides the winner and the test would pass with the lease arm deleted.\", \"priority\": \"must\"}\n- **R3 Property (c) / One pending approval per (run, gate)** - {\"acceptance\": \"approval_race.rs::sixteen_racers_create_exactly_one_pending_approval \\u2014 one Ok, fifteen ApprovalConflict, pending count 1; uq_appr_pending is the guarantee.\", \"priority\": \"must\"}\n- **R4 Property (d) / Terminal-run and revision invariants** - {\"acceptance\": \"transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense \\u2014 a terminal run rejects every transition; revision seq is dense from 1; is_prunable('model') is true past 50 and false for 'requirement' at any depth.\", \"priority\": \"must\"}\n- **R5 Tenant isolation / All fourteen tables isolate runtime, owner and superuser** - {\"acceptance\": \"rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser \\u2014 runtime scoped to A sees none of B's rows; a forged tenant_id=B insert fails WITH CHECK; owner 0; superuser both.\", \"priority\": \"must\"}\n- **R6 Migration idempotence / Two migrations, one embedded set, no IF NOT EXISTS** - {\"acceptance\": \"fresh database applies 2; the second `cargo run -p conveyor-server -- migrate` exits 0 with _sqlx_migrations unchanged; store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; no `IF NOT EXISTS` in the file.\", \"priority\": \"must\"}\n- **R7 Card-state proof / A card has no state or status column** - {\"acceptance\": \"information_schema.columns for card and column_name in ('state','status') returns zero rows; an insta snapshot pins Card's field set; the plan's word-boundary grep returns 0.\", \"priority\": \"must\"}\n- **R8 FORCE RLS count / Fourteen FORCE policies, no exception** - {\"acceptance\": \"`grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` returns 14; every policy is FOR ALL USING (tenant_id = app_current_tenant()) WITH CHECK (the same).\", \"priority\": \"must\"}\n- **R9 Catalogue vocabulary / Eleven kinds and one delivery matrix row** - {\"acceptance\": \"catalogue_entry.kind has no CHECK by design; S03 fixes the eleven labels (project_type, phase, recipe, wip_limit, gate, capability, deliverable_kind, milestone_kind, priority_level, board_template, architecture_standard); the delivery matrix is one project_type row with code='delivery' and meta.matrix (S3-D1).\", \"priority\": \"must\"}\n- **R10 Schema review / A second reader checks 14 tables against \u00a72.3/\u00a72.4** - {\"acceptance\": \"a line-by-line review yielding 14 tables with zero deviations or a reviewed list. No contemporaneous review record exists; this retrospective review re-performs the check and admits v1-s03-2 (the archive-exclusion claim covers only the two board-scan indexes).\", \"priority\": \"must\"}\n- **R11 Move invariant / A move keeps the boards in agreement and refuses a stale version** - {\"acceptance\": \"transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version \\u2014 card.board_id equals list.board_id in the same statement; a move from a stale version is refused (plan trap 8).\", \"priority\": \"must\"}\n\n## Links\n\nThe Requirements Catalog states the eleven requirements the S03 gate and its contracts must satisfy. It derives from the Driver/Goal/Objective Catalog `01a2020c-684b-7277-b45f-e20c5377ed2b` and from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (gate: proptest on transitions and schema review). Its requirements R1\u2013R11 are realised by the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` (document `01a275ba-f40b-70a8-8a45-0ba9ca418e51`), the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`. It is listed in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`.\n\n## Document\n\nThis document is the artefact document of the approved Requirements Catalog row `01a20210-ba6d-7f89-9b0a-93932ef5da7b` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20210-cab7-71e6-b75b-552aa081715f`. Each entry names its executable acceptance, from `crates/domain/src/board.rs` proptests and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs` to the migration idempotence check, and the admitted limits recorded as v1-s03-1 and v1-s03-2 remain stated alongside the requirements they qualify. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index of this document.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:02.566368Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20210-cab7-71e6-b75b-552aa081715f",
      "document_id": "01a20210-cab7-71e6-b75b-552aa081715f",
      "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa"
    },
    "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
    "size_bytes": 5764,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5764,
  "status": "active",
  "title": "Requirements Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:02.566368Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Requirements Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The requirements the S03 gate and its contracts must satisfy, each with an executable acceptance.\n- Scope: the four gate properties, tenant isolation, migration idempotence, the card-state proof, the catalogue vocabulary and the schema review.\n\n## Entries\n\n- **R1 Property (a) / No transition leaves list.kind and archived_at contradictory** - {\"acceptance\": \"proptest \\u2265256 cases: archived_at.is_some() implies from_kind == Archive; restore off a non-archive list is Err. crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error.\", \"priority\": \"must\"}\n- **R2 Property (b) / A claim never succeeds twice without release or expiry** - {\"acceptance\": \"crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic \\u2014 exactly one Some, fence 1 then monotonic renewals, stale-fence completion writes nothing. Admitted limit (v1-s03-1): all 32 racers share seed.user and Version::INITIAL, so the version predicate decides the winner and the test would pass with the lease arm deleted.\", \"priority\": \"must\"}\n- **R3 Property (c) / One pending approval per (run, gate)** - {\"acceptance\": \"approval_race.rs::sixteen_racers_create_exactly_one_pending_approval \\u2014 one Ok, fifteen ApprovalConflict, pending count 1; uq_appr_pending is the guarantee.\", \"priority\": \"must\"}\n- **R4 Property (d) / Terminal-run and revision invariants** - {\"acceptance\": \"transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense \\u2014 a terminal run rejects every transition; revision seq is dense from 1; is_prunable('model') is true past 50 and false for 'requirement' at any depth.\", \"priority\": \"must\"}\n- **R5 Tenant isolation / All fourteen tables isolate runtime, owner and superuser** - {\"acceptance\": \"rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser \\u2014 runtime scoped to A sees none of B's rows; a forged tenant_id=B insert fails WITH CHECK; owner 0; superuser both.\", \"priority\": \"must\"}\n- **R6 Migration idempotence / Two migrations, one embedded set, no IF NOT EXISTS** - {\"acceptance\": \"fresh database applies 2; the second `cargo run -p conveyor-server -- migrate` exits 0 with _sqlx_migrations unchanged; store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; no `IF NOT EXISTS` in the file.\", \"priority\": \"must\"}\n- **R7 Card-state proof / A card has no state or status column** - {\"acceptance\": \"information_schema.columns for card and column_name in ('state','status') returns zero rows; an insta snapshot pins Card's field set; the plan's word-boundary grep returns 0.\", \"priority\": \"must\"}\n- **R8 FORCE RLS count / Fourteen FORCE policies, no exception** - {\"acceptance\": \"`grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` returns 14; every policy is FOR ALL USING (tenant_id = app_current_tenant()) WITH CHECK (the same).\", \"priority\": \"must\"}\n- **R9 Catalogue vocabulary / Eleven kinds and one delivery matrix row** - {\"acceptance\": \"catalogue_entry.kind has no CHECK by design; S03 fixes the eleven labels (project_type, phase, recipe, wip_limit, gate, capability, deliverable_kind, milestone_kind, priority_level, board_template, architecture_standard); the delivery matrix is one project_type row with code='delivery' and meta.matrix (S3-D1).\", \"priority\": \"must\"}\n- **R10 Schema review / A second reader checks 14 tables against \u00a72.3/\u00a72.4** - {\"acceptance\": \"a line-by-line review yielding 14 tables with zero deviations or a reviewed list. No contemporaneous review record exists; this retrospective review re-performs the check and admits v1-s03-2 (the archive-exclusion claim covers only the two board-scan indexes).\", \"priority\": \"must\"}\n- **R11 Move invariant / A move keeps the boards in agreement and refuses a stale version** - {\"acceptance\": \"transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version \\u2014 card.board_id equals list.board_id in the same statement; a move from a stale version is refused (plan trap 8).\", \"priority\": \"must\"}\n\n## Links\n\nThe Requirements Catalog states the eleven requirements the S03 gate and its contracts must satisfy. It derives from the Driver/Goal/Objective Catalog `01a2020c-684b-7277-b45f-e20c5377ed2b` and from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (gate: proptest on transitions and schema review). Its requirements R1\u2013R11 are realised by the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` (document `01a275ba-f40b-70a8-8a45-0ba9ca418e51`), the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`. It is listed in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`.\n\n## Document\n\nThis document is the artefact document of the approved Requirements Catalog row `01a20210-ba6d-7f89-9b0a-93932ef5da7b` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20210-cab7-71e6-b75b-552aa081715f`. Each entry names its executable acceptance, from `crates/domain/src/board.rs` proptests and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs` to the migration idempotence check, and the admitted limits recorded as v1-s03-1 and v1-s03-2 remain stated alongside the requirements they qualify. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index of this document.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:02.566368Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20210-cab7-71e6-b75b-552aa081715f",
      "document_id": "01a20210-cab7-71e6-b75b-552aa081715f",
      "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa"
    },
    "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
    "size_bytes": 5764,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:06.001599Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5764,
  "status": "active",
  "title": "Requirements Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:06.001599Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Requirements Catalog \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: catalog\n- Purpose: The requirements the S03 gate and its contracts must satisfy, each with an executable acceptance.\n- Scope: the four gate properties, tenant isolation, migration idempotence, the card-state proof, the catalogue vocabulary and the schema review.\n\n## Entries\n\n- **R1 Property (a) / No transition leaves list.kind and archived_at contradictory** - {\"acceptance\": \"proptest \\u2265256 cases: archived_at.is_some() implies from_kind == Archive; restore off a non-archive list is Err. crates/domain/src/board.rs::archived_implies_the_card_sits_in_an_archive_list and ::restore_off_a_non_archive_list_is_an_error.\", \"priority\": \"must\"}\n- **R2 Property (b) / A claim never succeeds twice without release or expiry** - {\"acceptance\": \"crates/store/tests/claim_race.rs::thirty_two_racers_get_exactly_one_grant_and_the_fence_is_monotonic \\u2014 exactly one Some, fence 1 then monotonic renewals, stale-fence completion writes nothing. Admitted limit (v1-s03-1): all 32 racers share seed.user and Version::INITIAL, so the version predicate decides the winner and the test would pass with the lease arm deleted.\", \"priority\": \"must\"}\n- **R3 Property (c) / One pending approval per (run, gate)** - {\"acceptance\": \"approval_race.rs::sixteen_racers_create_exactly_one_pending_approval \\u2014 one Ok, fifteen ApprovalConflict, pending count 1; uq_appr_pending is the guarantee.\", \"priority\": \"must\"}\n- **R4 Property (d) / Terminal-run and revision invariants** - {\"acceptance\": \"transitions.rs::a_terminal_run_rejects_every_transition_and_a_revision_is_dense \\u2014 a terminal run rejects every transition; revision seq is dense from 1; is_prunable('model') is true past 50 and false for 'requirement' at any depth.\", \"priority\": \"must\"}\n- **R5 Tenant isolation / All fourteen tables isolate runtime, owner and superuser** - {\"acceptance\": \"rls_domain.rs::the_fourteen_domain_tables_isolate_runtime_owner_and_superuser \\u2014 runtime scoped to A sees none of B's rows; a forged tenant_id=B insert fails WITH CHECK; owner 0; superuser both.\", \"priority\": \"must\"}\n- **R6 Migration idempotence / Two migrations, one embedded set, no IF NOT EXISTS** - {\"acceptance\": \"fresh database applies 2; the second `cargo run -p conveyor-server -- migrate` exits 0 with _sqlx_migrations unchanged; store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; no `IF NOT EXISTS` in the file.\", \"priority\": \"must\"}\n- **R7 Card-state proof / A card has no state or status column** - {\"acceptance\": \"information_schema.columns for card and column_name in ('state','status') returns zero rows; an insta snapshot pins Card's field set; the plan's word-boundary grep returns 0.\", \"priority\": \"must\"}\n- **R8 FORCE RLS count / Fourteen FORCE policies, no exception** - {\"acceptance\": \"`grep -c 'FORCE ROW LEVEL SECURITY' migrations/0002_domain.sql` returns 14; every policy is FOR ALL USING (tenant_id = app_current_tenant()) WITH CHECK (the same).\", \"priority\": \"must\"}\n- **R9 Catalogue vocabulary / Eleven kinds and one delivery matrix row** - {\"acceptance\": \"catalogue_entry.kind has no CHECK by design; S03 fixes the eleven labels (project_type, phase, recipe, wip_limit, gate, capability, deliverable_kind, milestone_kind, priority_level, board_template, architecture_standard); the delivery matrix is one project_type row with code='delivery' and meta.matrix (S3-D1).\", \"priority\": \"must\"}\n- **R10 Schema review / A second reader checks 14 tables against \u00a72.3/\u00a72.4** - {\"acceptance\": \"a line-by-line review yielding 14 tables with zero deviations or a reviewed list. No contemporaneous review record exists; this retrospective review re-performs the check and admits v1-s03-2 (the archive-exclusion claim covers only the two board-scan indexes).\", \"priority\": \"must\"}\n- **R11 Move invariant / A move keeps the boards in agreement and refuses a stale version** - {\"acceptance\": \"transitions.rs::a_move_keeps_the_boards_in_agreement_and_refuses_a_stale_version \\u2014 card.board_id equals list.board_id in the same statement; a move from a stale version is refused (plan trap 8).\", \"priority\": \"must\"}\n\n## Links\n\nThe Requirements Catalog states the eleven requirements the S03 gate and its contracts must satisfy. It derives from the Driver/Goal/Objective Catalog `01a2020c-684b-7277-b45f-e20c5377ed2b` and from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` (gate: proptest on transitions and schema review). Its requirements R1\u2013R11 are realised by the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` (document `01a275ba-f40b-70a8-8a45-0ba9ca418e51`), the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`. It is listed in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`.\n\n## Document\n\nThis document is the artefact document of the approved Requirements Catalog row `01a20210-ba6d-7f89-9b0a-93932ef5da7b` (artifact_kind catalog, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20210-cab7-71e6-b75b-552aa081715f`. Each entry names its executable acceptance, from `crates/domain/src/board.rs` proptests and `crates/store/tests/{claim_race,approval_race,transitions,rls_domain}.rs` to the migration idempotence check, and the admitted limits recorded as v1-s03-1 and v1-s03-2 remain stated alongside the requirements they qualify. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index of this document.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:02.566368Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20210-cab7-71e6-b75b-552aa081715f",
      "document_id": "01a20210-cab7-71e6-b75b-552aa081715f",
      "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa"
    },
    "sha256": "472cc71e3b67b82d279f6c02192186081e256b32a41469b51844dcf7ef77b1aa",
    "size_bytes": 5764,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:06.001599Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 5764,
  "status": "active",
  "title": "Requirements Catalog \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:06.001599Z",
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
  "created_at": "2026-12-15T18:38:09.232083Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20210-cab7-71e6-b75b-552aa081715f as a new version with the same body (sha256 472cc71e3b67), then publish 01a27aff-51a3-75f5-9bf0-ed43f4035a6f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-6c52-72e5-86d0-da24139cc196",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:38:09.232083Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20210-cab7-71e6-b75b-552aa081715f as a new version with the same body (sha256 472cc71e3b67), then publish 01a27aff-51a3-75f5-9bf0-ed43f4035a6f under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-6c52-72e5-86d0-da24139cc196",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-51a3-75f5-9bf0-ed43f4035a6f",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Stakeholder Map \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: matrix\n- Purpose: Who is affected by the baseline domain and its refusals, what each needs, and how the rework engages them.\n- Scope: the fourteen aggregates, the 0002_domain.sql migration, the claim/approval/archive invariants and the tranche-2 governance around them.\n\n## Entries\n\n- **Sponsoring group / tranche-2 authorisation, its exit criteria and the re-close decision** - {\"engagement\": \"decide\", \"influence\": \"high\", \"interest\": \"high\"}\n- **SRO / accountable for the domain capability and the tranche's outcome** - {\"engagement\": \"accountable\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Programme architect (conveyor-e2e) / owns the fourteen aggregates, 0002_domain.sql and the schema review** - {\"engagement\": \"responsible\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Architecture Board / approves the Phase A\u2013D set and the delivery contract** - {\"engagement\": \"approve\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Independent schema reviewer / reads 0002_domain.sql against data-arch \u00a72.3/\u00a72.4 line by line** - {\"engagement\": \"consult\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Delivery teams S04\u2013S06 / register actions, routes and the control plane over these tables; they inherit the refusals** - {\"engagement\": \"consult\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Later slices S07\u2013S13 / add tables and never re-invent one; S03 is the schema they inherit** - {\"engagement\": \"inform\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Operators and tenants / tenant isolation of every domain table; FORCE RLS is their guarantee** - {\"engagement\": \"inform\", \"influence\": \"low\", \"interest\": \"high\"}\n\n## Links\n\nThe Stakeholder Map is the S03 influence/interest/engagement matrix. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and the project's governance arrangement, and it links the sponsoring group, SRO, programme architect, Architecture Board, independent schema reviewer, delivery teams S04\u2013S06, later slices S07\u2013S13 and operators and tenants to the domain capability. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, depends on the S03 contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and relates to the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` and Business Capability Map `01a23aa8-4281-7052-aab8-3a85797199cc`.\n\n## Document\n\nThis document is the artefact document of the approved Stakeholder Map row `01a20234-e932-7304-b0da-0628466300fe` (artifact_kind matrix, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20234-fa24-7704-af4d-93d6058c8a3a`. It records the matrix rows that place each stakeholder by engagement, influence and interest for the 0002_domain.sql migration and the claim, approval and archive invariants, and it is the matrix entry in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:13.992872Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20234-fa24-7704-af4d-93d6058c8a3a",
      "document_id": "01a20234-fa24-7704-af4d-93d6058c8a3a",
      "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8"
    },
    "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
    "size_bytes": 3077,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3077,
  "status": "active",
  "title": "Stakeholder Map \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:13.992872Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Stakeholder Map \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: matrix\n- Purpose: Who is affected by the baseline domain and its refusals, what each needs, and how the rework engages them.\n- Scope: the fourteen aggregates, the 0002_domain.sql migration, the claim/approval/archive invariants and the tranche-2 governance around them.\n\n## Entries\n\n- **Sponsoring group / tranche-2 authorisation, its exit criteria and the re-close decision** - {\"engagement\": \"decide\", \"influence\": \"high\", \"interest\": \"high\"}\n- **SRO / accountable for the domain capability and the tranche's outcome** - {\"engagement\": \"accountable\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Programme architect (conveyor-e2e) / owns the fourteen aggregates, 0002_domain.sql and the schema review** - {\"engagement\": \"responsible\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Architecture Board / approves the Phase A\u2013D set and the delivery contract** - {\"engagement\": \"approve\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Independent schema reviewer / reads 0002_domain.sql against data-arch \u00a72.3/\u00a72.4 line by line** - {\"engagement\": \"consult\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Delivery teams S04\u2013S06 / register actions, routes and the control plane over these tables; they inherit the refusals** - {\"engagement\": \"consult\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Later slices S07\u2013S13 / add tables and never re-invent one; S03 is the schema they inherit** - {\"engagement\": \"inform\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Operators and tenants / tenant isolation of every domain table; FORCE RLS is their guarantee** - {\"engagement\": \"inform\", \"influence\": \"low\", \"interest\": \"high\"}\n\n## Links\n\nThe Stakeholder Map is the S03 influence/interest/engagement matrix. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and the project's governance arrangement, and it links the sponsoring group, SRO, programme architect, Architecture Board, independent schema reviewer, delivery teams S04\u2013S06, later slices S07\u2013S13 and operators and tenants to the domain capability. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, depends on the S03 contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and relates to the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` and Business Capability Map `01a23aa8-4281-7052-aab8-3a85797199cc`.\n\n## Document\n\nThis document is the artefact document of the approved Stakeholder Map row `01a20234-e932-7304-b0da-0628466300fe` (artifact_kind matrix, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20234-fa24-7704-af4d-93d6058c8a3a`. It records the matrix rows that place each stakeholder by engagement, influence and interest for the 0002_domain.sql migration and the claim, approval and archive invariants, and it is the matrix entry in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:13.992872Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20234-fa24-7704-af4d-93d6058c8a3a",
      "document_id": "01a20234-fa24-7704-af4d-93d6058c8a3a",
      "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8"
    },
    "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
    "size_bytes": 3077,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3077,
  "status": "active",
  "title": "Stakeholder Map \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:13.992872Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Stakeholder Map \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: matrix\n- Purpose: Who is affected by the baseline domain and its refusals, what each needs, and how the rework engages them.\n- Scope: the fourteen aggregates, the 0002_domain.sql migration, the claim/approval/archive invariants and the tranche-2 governance around them.\n\n## Entries\n\n- **Sponsoring group / tranche-2 authorisation, its exit criteria and the re-close decision** - {\"engagement\": \"decide\", \"influence\": \"high\", \"interest\": \"high\"}\n- **SRO / accountable for the domain capability and the tranche's outcome** - {\"engagement\": \"accountable\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Programme architect (conveyor-e2e) / owns the fourteen aggregates, 0002_domain.sql and the schema review** - {\"engagement\": \"responsible\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Architecture Board / approves the Phase A\u2013D set and the delivery contract** - {\"engagement\": \"approve\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Independent schema reviewer / reads 0002_domain.sql against data-arch \u00a72.3/\u00a72.4 line by line** - {\"engagement\": \"consult\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Delivery teams S04\u2013S06 / register actions, routes and the control plane over these tables; they inherit the refusals** - {\"engagement\": \"consult\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Later slices S07\u2013S13 / add tables and never re-invent one; S03 is the schema they inherit** - {\"engagement\": \"inform\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Operators and tenants / tenant isolation of every domain table; FORCE RLS is their guarantee** - {\"engagement\": \"inform\", \"influence\": \"low\", \"interest\": \"high\"}\n\n## Links\n\nThe Stakeholder Map is the S03 influence/interest/engagement matrix. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and the project's governance arrangement, and it links the sponsoring group, SRO, programme architect, Architecture Board, independent schema reviewer, delivery teams S04\u2013S06, later slices S07\u2013S13 and operators and tenants to the domain capability. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, depends on the S03 contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and relates to the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` and Business Capability Map `01a23aa8-4281-7052-aab8-3a85797199cc`.\n\n## Document\n\nThis document is the artefact document of the approved Stakeholder Map row `01a20234-e932-7304-b0da-0628466300fe` (artifact_kind matrix, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20234-fa24-7704-af4d-93d6058c8a3a`. It records the matrix rows that place each stakeholder by engagement, influence and interest for the 0002_domain.sql migration and the claim, approval and archive invariants, and it is the matrix entry in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:13.992872Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20234-fa24-7704-af4d-93d6058c8a3a",
      "document_id": "01a20234-fa24-7704-af4d-93d6058c8a3a",
      "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8"
    },
    "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
    "size_bytes": 3077,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:17.351331Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3077,
  "status": "active",
  "title": "Stakeholder Map \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:17.351331Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Stakeholder Map \u2014 S03 Domain and schema (Phase A)\n- Phase: a\n- Kind: matrix\n- Purpose: Who is affected by the baseline domain and its refusals, what each needs, and how the rework engages them.\n- Scope: the fourteen aggregates, the 0002_domain.sql migration, the claim/approval/archive invariants and the tranche-2 governance around them.\n\n## Entries\n\n- **Sponsoring group / tranche-2 authorisation, its exit criteria and the re-close decision** - {\"engagement\": \"decide\", \"influence\": \"high\", \"interest\": \"high\"}\n- **SRO / accountable for the domain capability and the tranche's outcome** - {\"engagement\": \"accountable\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Programme architect (conveyor-e2e) / owns the fourteen aggregates, 0002_domain.sql and the schema review** - {\"engagement\": \"responsible\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Architecture Board / approves the Phase A\u2013D set and the delivery contract** - {\"engagement\": \"approve\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Independent schema reviewer / reads 0002_domain.sql against data-arch \u00a72.3/\u00a72.4 line by line** - {\"engagement\": \"consult\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Delivery teams S04\u2013S06 / register actions, routes and the control plane over these tables; they inherit the refusals** - {\"engagement\": \"consult\", \"influence\": \"high\", \"interest\": \"high\"}\n- **Later slices S07\u2013S13 / add tables and never re-invent one; S03 is the schema they inherit** - {\"engagement\": \"inform\", \"influence\": \"medium\", \"interest\": \"high\"}\n- **Operators and tenants / tenant isolation of every domain table; FORCE RLS is their guarantee** - {\"engagement\": \"inform\", \"influence\": \"low\", \"interest\": \"high\"}\n\n## Links\n\nThe Stakeholder Map is the S03 influence/interest/engagement matrix. It derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and the project's governance arrangement, and it links the sponsoring group, SRO, programme architect, Architecture Board, independent schema reviewer, delivery teams S04\u2013S06, later slices S07\u2013S13 and operators and tenants to the domain capability. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, depends on the S03 contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and relates to the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` and Business Capability Map `01a23aa8-4281-7052-aab8-3a85797199cc`.\n\n## Document\n\nThis document is the artefact document of the approved Stakeholder Map row `01a20234-e932-7304-b0da-0628466300fe` (artifact_kind matrix, version 3, phase a, plateau psa, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20234-fa24-7704-af4d-93d6058c8a3a`. It records the matrix rows that place each stakeholder by engagement, influence and interest for the 0002_domain.sql migration and the claim, approval and archive invariants, and it is the matrix entry in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:13.992872Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20234-fa24-7704-af4d-93d6058c8a3a",
      "document_id": "01a20234-fa24-7704-af4d-93d6058c8a3a",
      "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8"
    },
    "sha256": "ee947c0d1de940aa736c177111d5cc9817d915ba945a93a6e4f9b08bef15f8a8",
    "size_bytes": 3077,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:17.351331Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3077,
  "status": "active",
  "title": "Stakeholder Map \u2014 S03 Domain and schema (Phase A) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:17.351331Z",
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
  "created_at": "2026-12-15T18:38:20.780568Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20234-fa24-7704-af4d-93d6058c8a3a as a new version with the same body (sha256 ee947c0d1de9), then publish 01a27aff-7e41-76a2-8eac-73a89c109e2d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-9955-7c2f-beb7-7db1ffb13caf",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:38:20.780568Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20234-fa24-7704-af4d-93d6058c8a3a as a new version with the same body (sha256 ee947c0d1de9), then publish 01a27aff-7e41-76a2-8eac-73a89c109e2d under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-9955-7c2f-beb7-7db1ffb13caf",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-7e41-76a2-8eac-73a89c109e2d",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-7e41-76a2-8eac-73a89c109e2d",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C)\n- Phase: c\n- Kind: catalog\n- Purpose: The entities S03 adds, each with its owner and its one invariant.\n- Scope: the fourteen tables of migrations/0002_domain.sql, the claim primitive and the tenant policy.\n\n## Entries\n\n- **programme / the programme row** - {\"note\": \"tenant-scoped with FORCE RLS; the name is the programme identity\", \"owner\": \"domain\", \"table\": \"programme\"}\n- **project / the project row** - {\"note\": \"belongs to a programme; carries project_type_code and status; FORCE RLS\", \"owner\": \"domain\", \"table\": \"project\"}\n- **board / the board** - {\"note\": \"belongs to a project; position per project; FORCE RLS\", \"owner\": \"domain\", \"table\": \"board\"}\n- **list / the list lane** - {\"note\": \"kind is text CHECK intake|active|waiting|done|archive; wip_limit is the instance, the catalogue row is the template; position per board\", \"owner\": \"domain\", \"table\": \"list\"}\n- **card_type / the card type and its rules** - {\"note\": \"carries the rules/meta that may_move reads through project_type.meta.matrix; is_active index\", \"owner\": \"domain\", \"table\": \"card_type\"}\n- **card / the card** - {\"note\": \"no state/status column; claim columns and paired-null CHECK; prev_list_id and list_changed_at; generated tsv; version; three partial indexes plus gin(tsv)\", \"owner\": \"domain\", \"table\": \"card\"}\n- **run / the run** - {\"note\": \"status CHECK queued|running|waiting_approval|succeeded|failed|cancelled; 0002's uq_run_live is the card-wide form; the tree lands in 0037\", \"owner\": \"domain\", \"table\": \"run\"}\n- **approval / the approval** - {\"note\": \"status pending|approved|rejected|expired|voided; uq_appr_pending partial unique; pending-expiry index\", \"owner\": \"domain\", \"table\": \"approval\"}\n- **approval_decision / the decision fact** - {\"note\": \"decided_by_kind and via; no version; immutable after insert; approver index\", \"owner\": \"domain\", \"table\": \"approval_decision\"}\n- **governed_asset / the governed asset** - {\"note\": \"kind is a column, not a fork; status Draft|InReview|Approved|Superseded|Archived; superseded implies superseded_by_id as an immediate CHECK\", \"owner\": \"domain\", \"table\": \"governed_asset\"}\n- **trace_link / the trace edge** - {\"note\": \"typed from/to edges with indexes in both directions\", \"owner\": \"domain\", \"table\": \"trace_link\"}\n- **catalogue_entry / the catalogue row** - {\"note\": \"kind has no CHECK by design; S03 fixes the eleven labels; the delivery matrix is a project_type row with meta.matrix\", \"owner\": \"domain\", \"table\": \"catalogue_entry\"}\n- **revision / the revision** - {\"note\": \"seq = governed_asset.version, both from 1 (S3-D4); pruning is a job-applied policy on entity_type, never a trigger\", \"owner\": \"domain\", \"table\": \"revision\"}\n- **andon_state / the andon row** - {\"note\": \"one lazily created row per tenant; pk tenant_id; engaged partial index\", \"owner\": \"domain\", \"table\": \"andon_state\"}\n- **claim_card_tx / the claim primitive** - {\"component\": \"crates/store/src/card.rs\", \"note\": \"one UPDATE with the version precondition and the lease arm; returns Option<ClaimGranted{claim_fence, version}>; the same assignee may renew\", \"owner\": \"store\"}\n- **tenant_isolation / the tenancy policy** - {\"component\": \"migrations/0002_domain.sql and migrations/0001_platform.sql::app_current_tenant()\", \"note\": \"FOR ALL USING and WITH CHECK on all fourteen tables; ENABLE and FORCE; the runtime role is scoped, the owner sees 0 and a superuser both\", \"owner\": \"domain\"}\n\n## Links\n\nThe Data Entity/Data Component Catalog names the fourteen domain entities and the two store components S03 adds. It derives from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4 and from `migrations/0002_domain.sql`, and it realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` on the data side. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and is depended on by the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`; the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` is its component view.\n\n## Document\n\nThis document is the artefact document of the approved Data Entity/Data Component Catalog row `01a20243-4b8e-743d-bd3a-9e62015f32fe` (artifact_kind catalog, version 3, phase c, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20243-56a8-7605-ba48-01048b685c61`. Each table entry names the table's one invariant and its owner, each component entry names the file that carries the primitive, and the counts match `migrations/0002_domain.sql` (14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY); the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` lists this phase C catalogue.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:27.067611Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20243-56a8-7605-ba48-01048b685c61",
      "document_id": "01a20243-56a8-7605-ba48-01048b685c61",
      "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4"
    },
    "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
    "size_bytes": 4888,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4888,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:27.067611Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C)\n- Phase: c\n- Kind: catalog\n- Purpose: The entities S03 adds, each with its owner and its one invariant.\n- Scope: the fourteen tables of migrations/0002_domain.sql, the claim primitive and the tenant policy.\n\n## Entries\n\n- **programme / the programme row** - {\"note\": \"tenant-scoped with FORCE RLS; the name is the programme identity\", \"owner\": \"domain\", \"table\": \"programme\"}\n- **project / the project row** - {\"note\": \"belongs to a programme; carries project_type_code and status; FORCE RLS\", \"owner\": \"domain\", \"table\": \"project\"}\n- **board / the board** - {\"note\": \"belongs to a project; position per project; FORCE RLS\", \"owner\": \"domain\", \"table\": \"board\"}\n- **list / the list lane** - {\"note\": \"kind is text CHECK intake|active|waiting|done|archive; wip_limit is the instance, the catalogue row is the template; position per board\", \"owner\": \"domain\", \"table\": \"list\"}\n- **card_type / the card type and its rules** - {\"note\": \"carries the rules/meta that may_move reads through project_type.meta.matrix; is_active index\", \"owner\": \"domain\", \"table\": \"card_type\"}\n- **card / the card** - {\"note\": \"no state/status column; claim columns and paired-null CHECK; prev_list_id and list_changed_at; generated tsv; version; three partial indexes plus gin(tsv)\", \"owner\": \"domain\", \"table\": \"card\"}\n- **run / the run** - {\"note\": \"status CHECK queued|running|waiting_approval|succeeded|failed|cancelled; 0002's uq_run_live is the card-wide form; the tree lands in 0037\", \"owner\": \"domain\", \"table\": \"run\"}\n- **approval / the approval** - {\"note\": \"status pending|approved|rejected|expired|voided; uq_appr_pending partial unique; pending-expiry index\", \"owner\": \"domain\", \"table\": \"approval\"}\n- **approval_decision / the decision fact** - {\"note\": \"decided_by_kind and via; no version; immutable after insert; approver index\", \"owner\": \"domain\", \"table\": \"approval_decision\"}\n- **governed_asset / the governed asset** - {\"note\": \"kind is a column, not a fork; status Draft|InReview|Approved|Superseded|Archived; superseded implies superseded_by_id as an immediate CHECK\", \"owner\": \"domain\", \"table\": \"governed_asset\"}\n- **trace_link / the trace edge** - {\"note\": \"typed from/to edges with indexes in both directions\", \"owner\": \"domain\", \"table\": \"trace_link\"}\n- **catalogue_entry / the catalogue row** - {\"note\": \"kind has no CHECK by design; S03 fixes the eleven labels; the delivery matrix is a project_type row with meta.matrix\", \"owner\": \"domain\", \"table\": \"catalogue_entry\"}\n- **revision / the revision** - {\"note\": \"seq = governed_asset.version, both from 1 (S3-D4); pruning is a job-applied policy on entity_type, never a trigger\", \"owner\": \"domain\", \"table\": \"revision\"}\n- **andon_state / the andon row** - {\"note\": \"one lazily created row per tenant; pk tenant_id; engaged partial index\", \"owner\": \"domain\", \"table\": \"andon_state\"}\n- **claim_card_tx / the claim primitive** - {\"component\": \"crates/store/src/card.rs\", \"note\": \"one UPDATE with the version precondition and the lease arm; returns Option<ClaimGranted{claim_fence, version}>; the same assignee may renew\", \"owner\": \"store\"}\n- **tenant_isolation / the tenancy policy** - {\"component\": \"migrations/0002_domain.sql and migrations/0001_platform.sql::app_current_tenant()\", \"note\": \"FOR ALL USING and WITH CHECK on all fourteen tables; ENABLE and FORCE; the runtime role is scoped, the owner sees 0 and a superuser both\", \"owner\": \"domain\"}\n\n## Links\n\nThe Data Entity/Data Component Catalog names the fourteen domain entities and the two store components S03 adds. It derives from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4 and from `migrations/0002_domain.sql`, and it realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` on the data side. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and is depended on by the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`; the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` is its component view.\n\n## Document\n\nThis document is the artefact document of the approved Data Entity/Data Component Catalog row `01a20243-4b8e-743d-bd3a-9e62015f32fe` (artifact_kind catalog, version 3, phase c, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20243-56a8-7605-ba48-01048b685c61`. Each table entry names the table's one invariant and its owner, each component entry names the file that carries the primitive, and the counts match `migrations/0002_domain.sql` (14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY); the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` lists this phase C catalogue.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:27.067611Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20243-56a8-7605-ba48-01048b685c61",
      "document_id": "01a20243-56a8-7605-ba48-01048b685c61",
      "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4"
    },
    "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
    "size_bytes": 4888,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4888,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:27.067611Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C)\n- Phase: c\n- Kind: catalog\n- Purpose: The entities S03 adds, each with its owner and its one invariant.\n- Scope: the fourteen tables of migrations/0002_domain.sql, the claim primitive and the tenant policy.\n\n## Entries\n\n- **programme / the programme row** - {\"note\": \"tenant-scoped with FORCE RLS; the name is the programme identity\", \"owner\": \"domain\", \"table\": \"programme\"}\n- **project / the project row** - {\"note\": \"belongs to a programme; carries project_type_code and status; FORCE RLS\", \"owner\": \"domain\", \"table\": \"project\"}\n- **board / the board** - {\"note\": \"belongs to a project; position per project; FORCE RLS\", \"owner\": \"domain\", \"table\": \"board\"}\n- **list / the list lane** - {\"note\": \"kind is text CHECK intake|active|waiting|done|archive; wip_limit is the instance, the catalogue row is the template; position per board\", \"owner\": \"domain\", \"table\": \"list\"}\n- **card_type / the card type and its rules** - {\"note\": \"carries the rules/meta that may_move reads through project_type.meta.matrix; is_active index\", \"owner\": \"domain\", \"table\": \"card_type\"}\n- **card / the card** - {\"note\": \"no state/status column; claim columns and paired-null CHECK; prev_list_id and list_changed_at; generated tsv; version; three partial indexes plus gin(tsv)\", \"owner\": \"domain\", \"table\": \"card\"}\n- **run / the run** - {\"note\": \"status CHECK queued|running|waiting_approval|succeeded|failed|cancelled; 0002's uq_run_live is the card-wide form; the tree lands in 0037\", \"owner\": \"domain\", \"table\": \"run\"}\n- **approval / the approval** - {\"note\": \"status pending|approved|rejected|expired|voided; uq_appr_pending partial unique; pending-expiry index\", \"owner\": \"domain\", \"table\": \"approval\"}\n- **approval_decision / the decision fact** - {\"note\": \"decided_by_kind and via; no version; immutable after insert; approver index\", \"owner\": \"domain\", \"table\": \"approval_decision\"}\n- **governed_asset / the governed asset** - {\"note\": \"kind is a column, not a fork; status Draft|InReview|Approved|Superseded|Archived; superseded implies superseded_by_id as an immediate CHECK\", \"owner\": \"domain\", \"table\": \"governed_asset\"}\n- **trace_link / the trace edge** - {\"note\": \"typed from/to edges with indexes in both directions\", \"owner\": \"domain\", \"table\": \"trace_link\"}\n- **catalogue_entry / the catalogue row** - {\"note\": \"kind has no CHECK by design; S03 fixes the eleven labels; the delivery matrix is a project_type row with meta.matrix\", \"owner\": \"domain\", \"table\": \"catalogue_entry\"}\n- **revision / the revision** - {\"note\": \"seq = governed_asset.version, both from 1 (S3-D4); pruning is a job-applied policy on entity_type, never a trigger\", \"owner\": \"domain\", \"table\": \"revision\"}\n- **andon_state / the andon row** - {\"note\": \"one lazily created row per tenant; pk tenant_id; engaged partial index\", \"owner\": \"domain\", \"table\": \"andon_state\"}\n- **claim_card_tx / the claim primitive** - {\"component\": \"crates/store/src/card.rs\", \"note\": \"one UPDATE with the version precondition and the lease arm; returns Option<ClaimGranted{claim_fence, version}>; the same assignee may renew\", \"owner\": \"store\"}\n- **tenant_isolation / the tenancy policy** - {\"component\": \"migrations/0002_domain.sql and migrations/0001_platform.sql::app_current_tenant()\", \"note\": \"FOR ALL USING and WITH CHECK on all fourteen tables; ENABLE and FORCE; the runtime role is scoped, the owner sees 0 and a superuser both\", \"owner\": \"domain\"}\n\n## Links\n\nThe Data Entity/Data Component Catalog names the fourteen domain entities and the two store components S03 adds. It derives from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4 and from `migrations/0002_domain.sql`, and it realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` on the data side. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and is depended on by the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`; the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` is its component view.\n\n## Document\n\nThis document is the artefact document of the approved Data Entity/Data Component Catalog row `01a20243-4b8e-743d-bd3a-9e62015f32fe` (artifact_kind catalog, version 3, phase c, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20243-56a8-7605-ba48-01048b685c61`. Each table entry names the table's one invariant and its owner, each component entry names the file that carries the primitive, and the counts match `migrations/0002_domain.sql` (14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY); the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` lists this phase C catalogue.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:27.067611Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20243-56a8-7605-ba48-01048b685c61",
      "document_id": "01a20243-56a8-7605-ba48-01048b685c61",
      "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4"
    },
    "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
    "size_bytes": 4888,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:30.385478Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4888,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:30.385478Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C)\n- Phase: c\n- Kind: catalog\n- Purpose: The entities S03 adds, each with its owner and its one invariant.\n- Scope: the fourteen tables of migrations/0002_domain.sql, the claim primitive and the tenant policy.\n\n## Entries\n\n- **programme / the programme row** - {\"note\": \"tenant-scoped with FORCE RLS; the name is the programme identity\", \"owner\": \"domain\", \"table\": \"programme\"}\n- **project / the project row** - {\"note\": \"belongs to a programme; carries project_type_code and status; FORCE RLS\", \"owner\": \"domain\", \"table\": \"project\"}\n- **board / the board** - {\"note\": \"belongs to a project; position per project; FORCE RLS\", \"owner\": \"domain\", \"table\": \"board\"}\n- **list / the list lane** - {\"note\": \"kind is text CHECK intake|active|waiting|done|archive; wip_limit is the instance, the catalogue row is the template; position per board\", \"owner\": \"domain\", \"table\": \"list\"}\n- **card_type / the card type and its rules** - {\"note\": \"carries the rules/meta that may_move reads through project_type.meta.matrix; is_active index\", \"owner\": \"domain\", \"table\": \"card_type\"}\n- **card / the card** - {\"note\": \"no state/status column; claim columns and paired-null CHECK; prev_list_id and list_changed_at; generated tsv; version; three partial indexes plus gin(tsv)\", \"owner\": \"domain\", \"table\": \"card\"}\n- **run / the run** - {\"note\": \"status CHECK queued|running|waiting_approval|succeeded|failed|cancelled; 0002's uq_run_live is the card-wide form; the tree lands in 0037\", \"owner\": \"domain\", \"table\": \"run\"}\n- **approval / the approval** - {\"note\": \"status pending|approved|rejected|expired|voided; uq_appr_pending partial unique; pending-expiry index\", \"owner\": \"domain\", \"table\": \"approval\"}\n- **approval_decision / the decision fact** - {\"note\": \"decided_by_kind and via; no version; immutable after insert; approver index\", \"owner\": \"domain\", \"table\": \"approval_decision\"}\n- **governed_asset / the governed asset** - {\"note\": \"kind is a column, not a fork; status Draft|InReview|Approved|Superseded|Archived; superseded implies superseded_by_id as an immediate CHECK\", \"owner\": \"domain\", \"table\": \"governed_asset\"}\n- **trace_link / the trace edge** - {\"note\": \"typed from/to edges with indexes in both directions\", \"owner\": \"domain\", \"table\": \"trace_link\"}\n- **catalogue_entry / the catalogue row** - {\"note\": \"kind has no CHECK by design; S03 fixes the eleven labels; the delivery matrix is a project_type row with meta.matrix\", \"owner\": \"domain\", \"table\": \"catalogue_entry\"}\n- **revision / the revision** - {\"note\": \"seq = governed_asset.version, both from 1 (S3-D4); pruning is a job-applied policy on entity_type, never a trigger\", \"owner\": \"domain\", \"table\": \"revision\"}\n- **andon_state / the andon row** - {\"note\": \"one lazily created row per tenant; pk tenant_id; engaged partial index\", \"owner\": \"domain\", \"table\": \"andon_state\"}\n- **claim_card_tx / the claim primitive** - {\"component\": \"crates/store/src/card.rs\", \"note\": \"one UPDATE with the version precondition and the lease arm; returns Option<ClaimGranted{claim_fence, version}>; the same assignee may renew\", \"owner\": \"store\"}\n- **tenant_isolation / the tenancy policy** - {\"component\": \"migrations/0002_domain.sql and migrations/0001_platform.sql::app_current_tenant()\", \"note\": \"FOR ALL USING and WITH CHECK on all fourteen tables; ENABLE and FORCE; the runtime role is scoped, the owner sees 0 and a superuser both\", \"owner\": \"domain\"}\n\n## Links\n\nThe Data Entity/Data Component Catalog names the fourteen domain entities and the two store components S03 adds. It derives from the binding data architecture `docs/plans/02-DATA-ARCHITECTURE.md` \u00a72.3\u2013\u00a72.4 and from `migrations/0002_domain.sql`, and it realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` on the data side. It sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`, and is depended on by the Technology Standards Catalog `01a20247-2027-71af-a747-b86ecca63e79`; the Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` is its component view.\n\n## Document\n\nThis document is the artefact document of the approved Data Entity/Data Component Catalog row `01a20243-4b8e-743d-bd3a-9e62015f32fe` (artifact_kind catalog, version 3, phase c, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20243-56a8-7605-ba48-01048b685c61`. Each table entry names the table's one invariant and its owner, each component entry names the file that carries the primitive, and the counts match `migrations/0002_domain.sql` (14 CREATE TABLE, 14 FORCE ROW LEVEL SECURITY); the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` lists this phase C catalogue.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:27.067611Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20243-56a8-7605-ba48-01048b685c61",
      "document_id": "01a20243-56a8-7605-ba48-01048b685c61",
      "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4"
    },
    "sha256": "c33185c14174b7e1896df16e79ffe50be317bcd6ce02589b22bf4818f61f83b4",
    "size_bytes": 4888,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:30.385478Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4888,
  "status": "active",
  "title": "Data Entity/Data Component Catalog \u2014 S03 Domain and schema (Phase C) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:30.385478Z",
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
  "created_at": "2026-12-15T18:38:33.651484Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20243-56a8-7605-ba48-01048b685c61 as a new version with the same body (sha256 c33185c14174), then publish 01a27aff-b157-7666-84dd-a6438a2afdfd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-cba3-76ba-9552-b2916d6b9dee",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-b157-7666-84dd-a6438a2afdfd",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:38:33.651484Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20243-56a8-7605-ba48-01048b685c61 as a new version with the same body (sha256 c33185c14174), then publish 01a27aff-b157-7666-84dd-a6438a2afdfd under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-cba3-76ba-9552-b2916d6b9dee",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-b157-7666-84dd-a6438a2afdfd",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-b157-7666-84dd-a6438a2afdfd",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Technology Standards Catalog \u2014 S03 Domain and schema (Phase D)\n- Phase: d\n- Kind: catalog\n- Purpose: The standards S03's schema and store primitives fix for every later slice.\n- Scope: Postgres 18 and RLS, the migration set, the partial-index guarantee, time and position types, the `_tx` convention and the error vocabulary.\n\n## Entries\n\n- **PostgreSQL / 18 with ENABLE and FORCE row-level security** - {\"usage\": \"every domain table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY, and the tenant_isolation policy on app_current_tenant(); 14/14 in migrations/0002_domain.sql\"}\n- **Enumeration storage / text + CHECK, never CREATE TYPE** - {\"usage\": \"ALTER TYPE \\u2026 ADD VALUE cannot share a transaction with an index on the new label, and each migration file is one transaction (data-arch \\u00a71.8); the file has zero CREATE TYPE\"}\n- **Concurrency guarantee / a partial unique index, never check-then-insert** - {\"usage\": \"uq_appr_pending and uq_run_live are the guarantee; 23505 maps to a stable conflict; a refused decision writes no row\"}\n- **Time / timestamptz in UTC; lease tests in SQL** - {\"usage\": \"every lease test is `lease_expires_at < now()` in SQL, never a Rust clock (plan trap 6); claim TTL is a store parameter, DEFAULT_CLAIM_TTL 900 s (S3-D5)\"}\n- **Position / numeric midpoint, never double precision** - {\"usage\": \"(a+b)/2 between neighbours and max+1024 on append; Planka's double precision loses precision after ~50 halvings; a move writes list_id, prev_list_id, list_changed_at and position in one statement (plan trap 2)\"}\n- **Store convention / `_tx` functions taking TenantId and a connection** - {\"usage\": \"every store function takes TenantId and a PgConnection, never a pool; the caller owns the transaction; the stratum of tenant scope is begin_scoped\"}\n- **Migration set / forward-only, numbered, embedded, no IF NOT EXISTS** - {\"usage\": \"store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; a file outside the embedded set is a silent no-op (plan trap 9); no IF NOT EXISTS masks failure as a no-op\"}\n- **Error vocabulary / stable refusals at the action boundary** - {\"usage\": \"409 card-move-not-allowed for a refused matrix move; a stale version is refused; ApprovalConflict from 23505; the domain errors are typed in crates/domain and mapped once in the store\"}\n- **Rust domain crate / total functions, no I/O** - {\"usage\": \"crates/domain depends on serde, uuid, time and thiserror only \\u2014 no sqlx, tokio or axum; the machines are pure and the store carries the SQL\"}\n- **Verification / real Postgres, then the hosted preflight** - {\"usage\": \"crates/store/tests run against real Postgres 18 on the plan's port 5439 (never 5432, never 8000); the compile/test verdict is preflight.yml; the local gate is cargo fmt --all -- --check and cargo metadata --locked --format-version 1\"}\n\n## Links\n\nThe Technology Standards Catalog fixes the standards S03's schema and store primitives impose on every later slice. It depends on the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and `docs/plans/02-DATA-ARCHITECTURE.md` \u00a71. It realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` requirements R5, R6 and R8 on the technology side, sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`; the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` shows the components these standards govern.\n\n## Document\n\nThis document is the artefact document of the approved Technology Standards Catalog row `01a20247-100c-7dae-ae0b-449bd57b13da` (artifact_kind catalog, version 3, phase d, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20247-2027-71af-a747-b86ecca63e79`. It records the PostgreSQL, enumeration, partial-index, time, position, store, migration, error, domain-crate and verification standards the S03 schema and tests fix, while the live estate note that PostgreSQL 18 was later removed in favour of PostgreSQL 19 remains an owner-level change outside this authored phase D record. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:38.601511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20247-2027-71af-a747-b86ecca63e79",
      "document_id": "01a20247-2027-71af-a747-b86ecca63e79",
      "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762"
    },
    "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
    "size_bytes": 4384,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4384,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 S03 Domain and schema (Phase D) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:38.601511Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Technology Standards Catalog \u2014 S03 Domain and schema (Phase D)\n- Phase: d\n- Kind: catalog\n- Purpose: The standards S03's schema and store primitives fix for every later slice.\n- Scope: Postgres 18 and RLS, the migration set, the partial-index guarantee, time and position types, the `_tx` convention and the error vocabulary.\n\n## Entries\n\n- **PostgreSQL / 18 with ENABLE and FORCE row-level security** - {\"usage\": \"every domain table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY, and the tenant_isolation policy on app_current_tenant(); 14/14 in migrations/0002_domain.sql\"}\n- **Enumeration storage / text + CHECK, never CREATE TYPE** - {\"usage\": \"ALTER TYPE \\u2026 ADD VALUE cannot share a transaction with an index on the new label, and each migration file is one transaction (data-arch \\u00a71.8); the file has zero CREATE TYPE\"}\n- **Concurrency guarantee / a partial unique index, never check-then-insert** - {\"usage\": \"uq_appr_pending and uq_run_live are the guarantee; 23505 maps to a stable conflict; a refused decision writes no row\"}\n- **Time / timestamptz in UTC; lease tests in SQL** - {\"usage\": \"every lease test is `lease_expires_at < now()` in SQL, never a Rust clock (plan trap 6); claim TTL is a store parameter, DEFAULT_CLAIM_TTL 900 s (S3-D5)\"}\n- **Position / numeric midpoint, never double precision** - {\"usage\": \"(a+b)/2 between neighbours and max+1024 on append; Planka's double precision loses precision after ~50 halvings; a move writes list_id, prev_list_id, list_changed_at and position in one statement (plan trap 2)\"}\n- **Store convention / `_tx` functions taking TenantId and a connection** - {\"usage\": \"every store function takes TenantId and a PgConnection, never a pool; the caller owns the transaction; the stratum of tenant scope is begin_scoped\"}\n- **Migration set / forward-only, numbered, embedded, no IF NOT EXISTS** - {\"usage\": \"store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; a file outside the embedded set is a silent no-op (plan trap 9); no IF NOT EXISTS masks failure as a no-op\"}\n- **Error vocabulary / stable refusals at the action boundary** - {\"usage\": \"409 card-move-not-allowed for a refused matrix move; a stale version is refused; ApprovalConflict from 23505; the domain errors are typed in crates/domain and mapped once in the store\"}\n- **Rust domain crate / total functions, no I/O** - {\"usage\": \"crates/domain depends on serde, uuid, time and thiserror only \\u2014 no sqlx, tokio or axum; the machines are pure and the store carries the SQL\"}\n- **Verification / real Postgres, then the hosted preflight** - {\"usage\": \"crates/store/tests run against real Postgres 18 on the plan's port 5439 (never 5432, never 8000); the compile/test verdict is preflight.yml; the local gate is cargo fmt --all -- --check and cargo metadata --locked --format-version 1\"}\n\n## Links\n\nThe Technology Standards Catalog fixes the standards S03's schema and store primitives impose on every later slice. It depends on the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and `docs/plans/02-DATA-ARCHITECTURE.md` \u00a71. It realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` requirements R5, R6 and R8 on the technology side, sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`; the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` shows the components these standards govern.\n\n## Document\n\nThis document is the artefact document of the approved Technology Standards Catalog row `01a20247-100c-7dae-ae0b-449bd57b13da` (artifact_kind catalog, version 3, phase d, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20247-2027-71af-a747-b86ecca63e79`. It records the PostgreSQL, enumeration, partial-index, time, position, store, migration, error, domain-crate and verification standards the S03 schema and tests fix, while the live estate note that PostgreSQL 18 was later removed in favour of PostgreSQL 19 remains an owner-level change outside this authored phase D record. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:38.601511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20247-2027-71af-a747-b86ecca63e79",
      "document_id": "01a20247-2027-71af-a747-b86ecca63e79",
      "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762"
    },
    "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
    "size_bytes": 4384,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4384,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 S03 Domain and schema (Phase D) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:38.601511Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Technology Standards Catalog \u2014 S03 Domain and schema (Phase D)\n- Phase: d\n- Kind: catalog\n- Purpose: The standards S03's schema and store primitives fix for every later slice.\n- Scope: Postgres 18 and RLS, the migration set, the partial-index guarantee, time and position types, the `_tx` convention and the error vocabulary.\n\n## Entries\n\n- **PostgreSQL / 18 with ENABLE and FORCE row-level security** - {\"usage\": \"every domain table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY, and the tenant_isolation policy on app_current_tenant(); 14/14 in migrations/0002_domain.sql\"}\n- **Enumeration storage / text + CHECK, never CREATE TYPE** - {\"usage\": \"ALTER TYPE \\u2026 ADD VALUE cannot share a transaction with an index on the new label, and each migration file is one transaction (data-arch \\u00a71.8); the file has zero CREATE TYPE\"}\n- **Concurrency guarantee / a partial unique index, never check-then-insert** - {\"usage\": \"uq_appr_pending and uq_run_live are the guarantee; 23505 maps to a stable conflict; a refused decision writes no row\"}\n- **Time / timestamptz in UTC; lease tests in SQL** - {\"usage\": \"every lease test is `lease_expires_at < now()` in SQL, never a Rust clock (plan trap 6); claim TTL is a store parameter, DEFAULT_CLAIM_TTL 900 s (S3-D5)\"}\n- **Position / numeric midpoint, never double precision** - {\"usage\": \"(a+b)/2 between neighbours and max+1024 on append; Planka's double precision loses precision after ~50 halvings; a move writes list_id, prev_list_id, list_changed_at and position in one statement (plan trap 2)\"}\n- **Store convention / `_tx` functions taking TenantId and a connection** - {\"usage\": \"every store function takes TenantId and a PgConnection, never a pool; the caller owns the transaction; the stratum of tenant scope is begin_scoped\"}\n- **Migration set / forward-only, numbered, embedded, no IF NOT EXISTS** - {\"usage\": \"store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; a file outside the embedded set is a silent no-op (plan trap 9); no IF NOT EXISTS masks failure as a no-op\"}\n- **Error vocabulary / stable refusals at the action boundary** - {\"usage\": \"409 card-move-not-allowed for a refused matrix move; a stale version is refused; ApprovalConflict from 23505; the domain errors are typed in crates/domain and mapped once in the store\"}\n- **Rust domain crate / total functions, no I/O** - {\"usage\": \"crates/domain depends on serde, uuid, time and thiserror only \\u2014 no sqlx, tokio or axum; the machines are pure and the store carries the SQL\"}\n- **Verification / real Postgres, then the hosted preflight** - {\"usage\": \"crates/store/tests run against real Postgres 18 on the plan's port 5439 (never 5432, never 8000); the compile/test verdict is preflight.yml; the local gate is cargo fmt --all -- --check and cargo metadata --locked --format-version 1\"}\n\n## Links\n\nThe Technology Standards Catalog fixes the standards S03's schema and store primitives impose on every later slice. It depends on the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and `docs/plans/02-DATA-ARCHITECTURE.md` \u00a71. It realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` requirements R5, R6 and R8 on the technology side, sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`; the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` shows the components these standards govern.\n\n## Document\n\nThis document is the artefact document of the approved Technology Standards Catalog row `01a20247-100c-7dae-ae0b-449bd57b13da` (artifact_kind catalog, version 3, phase d, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20247-2027-71af-a747-b86ecca63e79`. It records the PostgreSQL, enumeration, partial-index, time, position, store, migration, error, domain-crate and verification standards the S03 schema and tests fix, while the live estate note that PostgreSQL 18 was later removed in favour of PostgreSQL 19 remains an owner-level change outside this authored phase D record. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:38.601511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20247-2027-71af-a747-b86ecca63e79",
      "document_id": "01a20247-2027-71af-a747-b86ecca63e79",
      "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762"
    },
    "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
    "size_bytes": 4384,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:41.906817Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4384,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 S03 Domain and schema (Phase D) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:41.906817Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Technology Standards Catalog \u2014 S03 Domain and schema (Phase D)\n- Phase: d\n- Kind: catalog\n- Purpose: The standards S03's schema and store primitives fix for every later slice.\n- Scope: Postgres 18 and RLS, the migration set, the partial-index guarantee, time and position types, the `_tx` convention and the error vocabulary.\n\n## Entries\n\n- **PostgreSQL / 18 with ENABLE and FORCE row-level security** - {\"usage\": \"every domain table carries tenant_id, ENABLE and FORCE ROW LEVEL SECURITY, and the tenant_isolation policy on app_current_tenant(); 14/14 in migrations/0002_domain.sql\"}\n- **Enumeration storage / text + CHECK, never CREATE TYPE** - {\"usage\": \"ALTER TYPE \\u2026 ADD VALUE cannot share a transaction with an index on the new label, and each migration file is one transaction (data-arch \\u00a71.8); the file has zero CREATE TYPE\"}\n- **Concurrency guarantee / a partial unique index, never check-then-insert** - {\"usage\": \"uq_appr_pending and uq_run_live are the guarantee; 23505 maps to a stable conflict; a refused decision writes no row\"}\n- **Time / timestamptz in UTC; lease tests in SQL** - {\"usage\": \"every lease test is `lease_expires_at < now()` in SQL, never a Rust clock (plan trap 6); claim TTL is a store parameter, DEFAULT_CLAIM_TTL 900 s (S3-D5)\"}\n- **Position / numeric midpoint, never double precision** - {\"usage\": \"(a+b)/2 between neighbours and max+1024 on append; Planka's double precision loses precision after ~50 halvings; a move writes list_id, prev_list_id, list_changed_at and position in one statement (plan trap 2)\"}\n- **Store convention / `_tx` functions taking TenantId and a connection** - {\"usage\": \"every store function takes TenantId and a PgConnection, never a pool; the caller owns the transaction; the stratum of tenant scope is begin_scoped\"}\n- **Migration set / forward-only, numbered, embedded, no IF NOT EXISTS** - {\"usage\": \"store/src/migrate.rs asserts [(1,\\\"platform\\\"),(2,\\\"domain\\\")]; a file outside the embedded set is a silent no-op (plan trap 9); no IF NOT EXISTS masks failure as a no-op\"}\n- **Error vocabulary / stable refusals at the action boundary** - {\"usage\": \"409 card-move-not-allowed for a refused matrix move; a stale version is refused; ApprovalConflict from 23505; the domain errors are typed in crates/domain and mapped once in the store\"}\n- **Rust domain crate / total functions, no I/O** - {\"usage\": \"crates/domain depends on serde, uuid, time and thiserror only \\u2014 no sqlx, tokio or axum; the machines are pure and the store carries the SQL\"}\n- **Verification / real Postgres, then the hosted preflight** - {\"usage\": \"crates/store/tests run against real Postgres 18 on the plan's port 5439 (never 5432, never 8000); the compile/test verdict is preflight.yml; the local gate is cargo fmt --all -- --check and cargo metadata --locked --format-version 1\"}\n\n## Links\n\nThe Technology Standards Catalog fixes the standards S03's schema and store primitives impose on every later slice. It depends on the Data Entity/Data Component Catalog `01a20243-56a8-7605-ba48-01048b685c61` and derives from the S03 slice plan `docs/plans/slices/S03-domain-schema.md` and `docs/plans/02-DATA-ARCHITECTURE.md` \u00a71. It realises the Requirements Catalog `01a20210-cab7-71e6-b75b-552aa081715f` requirements R5, R6 and R8 on the technology side, sits in the S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95`, and traces to contracts `01a20061-bd73-7a89-b08c-bd8b867eb061` and `01a20063-3a7d-7e67-a437-2e0884f6c46a`; the approved Solution Concept Diagram `01a23aa4-b608-7628-b864-29898587924a` shows the components these standards govern.\n\n## Document\n\nThis document is the artefact document of the approved Technology Standards Catalog row `01a20247-100c-7dae-ae0b-449bd57b13da` (artifact_kind catalog, version 3, phase d, plateau hld, project S03, project id `01a1d039-0d28-743b-86c7-0d0698ed69c1`), whose live `document_id` is this output `01a20247-2027-71af-a747-b86ecca63e79`. It records the PostgreSQL, enumeration, partial-index, time, position, store, migration, error, domain-crate and verification standards the S03 schema and tests fix, while the live estate note that PostgreSQL 18 was later removed in favour of PostgreSQL 19 remains an owner-level change outside this authored phase D record. The S03 artefact index `01a2758c-7f9c-70d2-8fa9-95906c9fab95` is the project's index.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:38.601511Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a20247-2027-71af-a747-b86ecca63e79",
      "document_id": "01a20247-2027-71af-a747-b86ecca63e79",
      "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762"
    },
    "sha256": "b98dfbd2f5eb6f8a0601411f55a3a4fda7f365cd8331bd4f022d564a8c4c8762",
    "size_bytes": 4384,
    "unit": "S03"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
  "publish_requested_at": "2026-12-15T18:38:41.906817Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 4384,
  "status": "active",
  "title": "Technology Standards Catalog \u2014 S03 Domain and schema (Phase D) - artifact document (2026-11-22)",
  "unit": "S03",
  "updated_at": "2026-12-15T18:38:41.906817Z",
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
  "created_at": "2026-12-15T18:38:46.341937Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20247-2027-71af-a747-b86ecca63e79 as a new version with the same body (sha256 b98dfbd2f5eb), then publish 01a27aff-de62-7333-82c8-0f86236d37ca under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-fd2d-77e5-849f-6142b3af83ac",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-de62-7333-82c8-0f86236d37ca",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:38:46.341937Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a20247-2027-71af-a747-b86ecca63e79 as a new version with the same body (sha256 b98dfbd2f5eb), then publish 01a27aff-de62-7333-82c8-0f86236d37ca under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27aff-fd2d-77e5-849f-6142b3af83ac",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27aff-de62-7333-82c8-0f86236d37ca",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27aff-de62-7333-82c8-0f86236d37ca",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Principle derivation \u2014 benefits to principles\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show which benefit each principle derives from, so a principle without a benefit and a benefit without a principle are both visible.\n- Scope: The ten principles of PF-1 against the benefits map's B1\u2013B6.\n\n## Entries\n\n- **B5 One model / P1** - {\"note\": \"A benefit recorded twice is a benefit nobody can trust; the principle makes the row the one record.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P4** - {\"note\": \"An auditable decision needs a publication act a reviewer can point at.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P5** - {\"note\": \"An auditable decision needs author, version and revision history.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P7** - {\"note\": \"An auditable decision needs gates that refuse and say why.\", \"relation\": \"derivation\"}\n- **B4 Public collaboration / P9** - {\"note\": \"A public repository and a public design pack can carry no secret, token or private host.\", \"relation\": \"derivation\"}\n- **B6 Predictable delivery / P8** - {\"note\": \"Predictable delivery comes from typed dependencies and explicit gates.\", \"relation\": \"derivation\"}\n- **B2 Less bespoke tooling / P10** - {\"note\": \"Less bespoke tooling means absorbed modules behind actions, not a second deployment.\", \"relation\": \"derivation\"}\n\n## Links\n\nThe derivation links the ten PF-1 principles P1\u2013P10 to the benefits map's B1\u2013B6, the programme benefit record named in the entries above. It reuses the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`), whose live document is the gated Architecture principles output `01a2757c-9199-7578-9358-31365340f499`. The PLATFORM typed artefact set supplies the benefit side: the approved Benefits diagram `01a2327b-213a-7d3f-acbb-fb758e52c57a` (document `01a275ba-4526-74bc-8191-a4f3b9374ca8`), the approved Solution concept `01a23289-1195-7f43-aa07-5ef0d474a859` (document `01a275ba-4573-7228-a221-042e1c322767`) and the approved Business capability map `01a23289-bc23-7838-8570-3ac98b6ee638` (document `01a275ba-4622-749b-8780-7b9a51b0a51f`).\n\n## Document\n\nThis document is the Preliminary-phase principle-derivation diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. Its entries are the derivation edges B5\u2192P1, B1\u2192P4, B1\u2192P5, B1\u2192P7, B4\u2192P9, B6\u2192P8 and B2\u2192P10, which together with the remaining principles connect PF-1 to the benefits map's B1\u2013B6. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015`, re-issued project-scoped on 2026-12-12 under owner direction (conveyor#2340), and its published document is `01a2757c-9199-7578-9358-31365340f499`; an edge is recorded only where the entry above states it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:51.537830Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-110f-753d-8778-d9b7845a15ce",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-189b-74a4-ab47-d84fcb283a8d",
      "document_id": "01a2024b-189b-74a4-ab47-d84fcb283a8d",
      "sha256": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904"
    },
    "sha256": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904",
    "size_bytes": 2962,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2962,
  "status": "active",
  "title": "Principle derivation \u2014 benefits to principles - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:38:51.537830Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Principle derivation \u2014 benefits to principles\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show which benefit each principle derives from, so a principle without a benefit and a benefit without a principle are both visible.\n- Scope: The ten principles of PF-1 against the benefits map's B1\u2013B6.\n\n## Entries\n\n- **B5 One model / P1** - {\"note\": \"A benefit recorded twice is a benefit nobody can trust; the principle makes the row the one record.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P4** - {\"note\": \"An auditable decision needs a publication act a reviewer can point at.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P5** - {\"note\": \"An auditable decision needs author, version and revision history.\", \"relation\": \"derivation\"}\n- **B1 Auditable decisions / P7** - {\"note\": \"An auditable decision needs gates that refuse and say why.\", \"relation\": \"derivation\"}\n- **B4 Public collaboration / P9** - {\"note\": \"A public repository and a public design pack can carry no secret, token or private host.\", \"relation\": \"derivation\"}\n- **B6 Predictable delivery / P8** - {\"note\": \"Predictable delivery comes from typed dependencies and explicit gates.\", \"relation\": \"derivation\"}\n- **B2 Less bespoke tooling / P10** - {\"note\": \"Less bespoke tooling means absorbed modules behind actions, not a second deployment.\", \"relation\": \"derivation\"}\n\n## Links\n\nThe derivation links the ten PF-1 principles P1\u2013P10 to the benefits map's B1\u2013B6, the programme benefit record named in the entries above. It reuses the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`), whose live document is the gated Architecture principles output `01a2757c-9199-7578-9358-31365340f499`. The PLATFORM typed artefact set supplies the benefit side: the approved Benefits diagram `01a2327b-213a-7d3f-acbb-fb758e52c57a` (document `01a275ba-4526-74bc-8191-a4f3b9374ca8`), the approved Solution concept `01a23289-1195-7f43-aa07-5ef0d474a859` (document `01a275ba-4573-7228-a221-042e1c322767`) and the approved Business capability map `01a23289-bc23-7838-8570-3ac98b6ee638` (document `01a275ba-4622-749b-8780-7b9a51b0a51f`).\n\n## Document\n\nThis document is the Preliminary-phase principle-derivation diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. Its entries are the derivation edges B5\u2192P1, B1\u2192P4, B1\u2192P5, B1\u2192P7, B4\u2192P9, B6\u2192P8 and B2\u2192P10, which together with the remaining principles connect PF-1 to the benefits map's B1\u2013B6. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015`, re-issued project-scoped on 2026-12-12 under owner direction (conveyor#2340), and its published document is `01a2757c-9199-7578-9358-31365340f499`; an edge is recorded only where the entry above states it.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:51.537830Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-110f-753d-8778-d9b7845a15ce",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-189b-74a4-ab47-d84fcb283a8d",
      "document_id": "01a2024b-189b-74a4-ab47-d84fcb283a8d",
      "sha256": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904"
    },
    "sha256": "107592ab506125a93ebfe7ba9519192aabfc54a19851c128a55b32cd1b7e6904",
    "size_bytes": 2962,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 2962,
  "status": "active",
  "title": "Principle derivation \u2014 benefits to principles - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:38:51.537830Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
command terminated with exit code 137
FAILED: documents.request_publish: transport exited 137
```

```
== write: documents.compose ==
{
  "body": "## Metadata\n\n- Artefact: Principle realization \u2014 principles to the code and gates that enforce them\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show, per principle, the code or gate that enforces it; a principle with no realization is a slogan.\n- Scope: The ten principles of PF-1 against the merged code at main@f14b7d36.\n\n## Entries\n\n- **P1 / implementation** - {\"evidence\": \"crates/actions/src/lib.rs \\u2014 the one compiled registry; crates/actions/tests/registry.rs asserts its exact set\", \"relation\": \"realization\"}\n- **P2 / implementation** - {\"evidence\": \"crates/actions/src/invoke.rs \\u2014 dispatch, precondition, RFC 9457 errors\", \"relation\": \"realization\"}\n- **P3 / implementation** - {\"evidence\": \"crates/store/src/scope.rs and the tenant_isolation policies in every migration\", \"relation\": \"realization\"}\n- **P4 / implementation** - {\"evidence\": \"crates/actions/src/documents/revisions.rs (documents.publish) and crates/render/src/markdown.rs\", \"relation\": \"realization\"}\n- **P5 / implementation** - {\"evidence\": \"migrations/0042_document_workflow.sql and crates/store/src/document.rs\", \"relation\": \"realization\"}\n- **P6 / implementation** - {\"evidence\": \"scripts/build-coverage.py, scripts/build-programme-seed.py, scripts/check-output-standard.py\", \"relation\": \"realization\"}\n- **P7 / implementation** - {\"evidence\": \"crates/actions/tests/authoring_standard.rs and the programme gates in crates/actions/src/programme.rs\", \"relation\": \"realization\"}\n- **P8 / implementation** - {\"evidence\": \"migrations/0044_plan_spine.sql and crates/actions/tests/plan_spine.rs\", \"relation\": \"realization\"}\n- **P9 / implementation** - {\"evidence\": \"crates/actions/src/documents/secrets.rs and scripts/ci/no-private-refs.sh\", \"relation\": \"realization\"}\n- **P10 / implementation** - {\"evidence\": \"docs/decisions/0005-absorption-sequence-and-repo-scope.md and the absorbed modules under crates/\", \"relation\": \"realization\"}\n\n## Links\n\nThe realization maps each of the ten PF-1 principles P1\u2013P10 to the code or gate in this repository that enforces it, as the entries above name. It realizes the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`) and its live document `01a2757c-9199-7578-9358-31365340f499`. It depends on the code and test evidence named in each entry (`crates/actions/src/lib.rs`, `crates/actions/src/invoke.rs`, `crates/store/src/scope.rs`, `crates/actions/src/documents/revisions.rs`, `migrations/0042_document_workflow.sql`, `scripts/build-coverage.py`, `crates/actions/tests/authoring_standard.rs`, `migrations/0044_plan_spine.sql`, `crates/actions/src/documents/secrets.rs`, `docs/decisions/0005-absorption-sequence-and-repo-scope.md`) at main@f14b7d36.\n\n## Document\n\nThis document is the Preliminary-phase principle-realization diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. It states where each PF-1 principle shows in the merged code and gates, with one realization row per principle P1\u2013P10. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015` (approved, re-issued project-scoped on 2026-12-12 under owner direction, conveyor#2340) and its published document is `01a2757c-9199-7578-9358-31365340f499`; a principle with no code or gate path in the entries above is not claimed as realized by this diagram.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:58.273381Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "document_id": "01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251"
    },
    "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
    "size_bytes": 3482,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3482,
  "status": "active",
  "title": "Principle realization \u2014 principles to the code and gates that enforce them - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:38:58.273381Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Principle realization \u2014 principles to the code and gates that enforce them\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show, per principle, the code or gate that enforces it; a principle with no realization is a slogan.\n- Scope: The ten principles of PF-1 against the merged code at main@f14b7d36.\n\n## Entries\n\n- **P1 / implementation** - {\"evidence\": \"crates/actions/src/lib.rs \\u2014 the one compiled registry; crates/actions/tests/registry.rs asserts its exact set\", \"relation\": \"realization\"}\n- **P2 / implementation** - {\"evidence\": \"crates/actions/src/invoke.rs \\u2014 dispatch, precondition, RFC 9457 errors\", \"relation\": \"realization\"}\n- **P3 / implementation** - {\"evidence\": \"crates/store/src/scope.rs and the tenant_isolation policies in every migration\", \"relation\": \"realization\"}\n- **P4 / implementation** - {\"evidence\": \"crates/actions/src/documents/revisions.rs (documents.publish) and crates/render/src/markdown.rs\", \"relation\": \"realization\"}\n- **P5 / implementation** - {\"evidence\": \"migrations/0042_document_workflow.sql and crates/store/src/document.rs\", \"relation\": \"realization\"}\n- **P6 / implementation** - {\"evidence\": \"scripts/build-coverage.py, scripts/build-programme-seed.py, scripts/check-output-standard.py\", \"relation\": \"realization\"}\n- **P7 / implementation** - {\"evidence\": \"crates/actions/tests/authoring_standard.rs and the programme gates in crates/actions/src/programme.rs\", \"relation\": \"realization\"}\n- **P8 / implementation** - {\"evidence\": \"migrations/0044_plan_spine.sql and crates/actions/tests/plan_spine.rs\", \"relation\": \"realization\"}\n- **P9 / implementation** - {\"evidence\": \"crates/actions/src/documents/secrets.rs and scripts/ci/no-private-refs.sh\", \"relation\": \"realization\"}\n- **P10 / implementation** - {\"evidence\": \"docs/decisions/0005-absorption-sequence-and-repo-scope.md and the absorbed modules under crates/\", \"relation\": \"realization\"}\n\n## Links\n\nThe realization maps each of the ten PF-1 principles P1\u2013P10 to the code or gate in this repository that enforces it, as the entries above name. It realizes the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`) and its live document `01a2757c-9199-7578-9358-31365340f499`. It depends on the code and test evidence named in each entry (`crates/actions/src/lib.rs`, `crates/actions/src/invoke.rs`, `crates/store/src/scope.rs`, `crates/actions/src/documents/revisions.rs`, `migrations/0042_document_workflow.sql`, `scripts/build-coverage.py`, `crates/actions/tests/authoring_standard.rs`, `migrations/0044_plan_spine.sql`, `crates/actions/src/documents/secrets.rs`, `docs/decisions/0005-absorption-sequence-and-repo-scope.md`) at main@f14b7d36.\n\n## Document\n\nThis document is the Preliminary-phase principle-realization diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. It states where each PF-1 principle shows in the merged code and gates, with one realization row per principle P1\u2013P10. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015` (approved, re-issued project-scoped on 2026-12-12 under owner direction, conveyor#2340) and its published document is `01a2757c-9199-7578-9358-31365340f499`; a principle with no code or gate path in the entries above is not claimed as realized by this diagram.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:58.273381Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "document_id": "01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251"
    },
    "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
    "size_bytes": 3482,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3482,
  "status": "active",
  "title": "Principle realization \u2014 principles to the code and gates that enforce them - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:38:58.273381Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "## Metadata\n\n- Artefact: Principle realization \u2014 principles to the code and gates that enforce them\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show, per principle, the code or gate that enforces it; a principle with no realization is a slogan.\n- Scope: The ten principles of PF-1 against the merged code at main@f14b7d36.\n\n## Entries\n\n- **P1 / implementation** - {\"evidence\": \"crates/actions/src/lib.rs \\u2014 the one compiled registry; crates/actions/tests/registry.rs asserts its exact set\", \"relation\": \"realization\"}\n- **P2 / implementation** - {\"evidence\": \"crates/actions/src/invoke.rs \\u2014 dispatch, precondition, RFC 9457 errors\", \"relation\": \"realization\"}\n- **P3 / implementation** - {\"evidence\": \"crates/store/src/scope.rs and the tenant_isolation policies in every migration\", \"relation\": \"realization\"}\n- **P4 / implementation** - {\"evidence\": \"crates/actions/src/documents/revisions.rs (documents.publish) and crates/render/src/markdown.rs\", \"relation\": \"realization\"}\n- **P5 / implementation** - {\"evidence\": \"migrations/0042_document_workflow.sql and crates/store/src/document.rs\", \"relation\": \"realization\"}\n- **P6 / implementation** - {\"evidence\": \"scripts/build-coverage.py, scripts/build-programme-seed.py, scripts/check-output-standard.py\", \"relation\": \"realization\"}\n- **P7 / implementation** - {\"evidence\": \"crates/actions/tests/authoring_standard.rs and the programme gates in crates/actions/src/programme.rs\", \"relation\": \"realization\"}\n- **P8 / implementation** - {\"evidence\": \"migrations/0044_plan_spine.sql and crates/actions/tests/plan_spine.rs\", \"relation\": \"realization\"}\n- **P9 / implementation** - {\"evidence\": \"crates/actions/src/documents/secrets.rs and scripts/ci/no-private-refs.sh\", \"relation\": \"realization\"}\n- **P10 / implementation** - {\"evidence\": \"docs/decisions/0005-absorption-sequence-and-repo-scope.md and the absorbed modules under crates/\", \"relation\": \"realization\"}\n\n## Links\n\nThe realization maps each of the ten PF-1 principles P1\u2013P10 to the code or gate in this repository that enforces it, as the entries above name. It realizes the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`) and its live document `01a2757c-9199-7578-9358-31365340f499`. It depends on the code and test evidence named in each entry (`crates/actions/src/lib.rs`, `crates/actions/src/invoke.rs`, `crates/store/src/scope.rs`, `crates/actions/src/documents/revisions.rs`, `migrations/0042_document_workflow.sql`, `scripts/build-coverage.py`, `crates/actions/tests/authoring_standard.rs`, `migrations/0044_plan_spine.sql`, `crates/actions/src/documents/secrets.rs`, `docs/decisions/0005-absorption-sequence-and-repo-scope.md`) at main@f14b7d36.\n\n## Document\n\nThis document is the Preliminary-phase principle-realization diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. It states where each PF-1 principle shows in the merged code and gates, with one realization row per principle P1\u2013P10. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015` (approved, re-issued project-scoped on 2026-12-12 under owner direction, conveyor#2340) and its published document is `01a2757c-9199-7578-9358-31365340f499`; a principle with no code or gate path in the entries above is not claimed as realized by this diagram.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:58.273381Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "document_id": "01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251"
    },
    "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
    "size_bytes": 3482,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:01.919751Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3482,
  "status": "active",
  "title": "Principle realization \u2014 principles to the code and gates that enforce them - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:39:01.919751Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "## Metadata\n\n- Artefact: Principle realization \u2014 principles to the code and gates that enforce them\n- Phase: preliminary\n- Kind: diagram\n- Purpose: Show, per principle, the code or gate that enforces it; a principle with no realization is a slogan.\n- Scope: The ten principles of PF-1 against the merged code at main@f14b7d36.\n\n## Entries\n\n- **P1 / implementation** - {\"evidence\": \"crates/actions/src/lib.rs \\u2014 the one compiled registry; crates/actions/tests/registry.rs asserts its exact set\", \"relation\": \"realization\"}\n- **P2 / implementation** - {\"evidence\": \"crates/actions/src/invoke.rs \\u2014 dispatch, precondition, RFC 9457 errors\", \"relation\": \"realization\"}\n- **P3 / implementation** - {\"evidence\": \"crates/store/src/scope.rs and the tenant_isolation policies in every migration\", \"relation\": \"realization\"}\n- **P4 / implementation** - {\"evidence\": \"crates/actions/src/documents/revisions.rs (documents.publish) and crates/render/src/markdown.rs\", \"relation\": \"realization\"}\n- **P5 / implementation** - {\"evidence\": \"migrations/0042_document_workflow.sql and crates/store/src/document.rs\", \"relation\": \"realization\"}\n- **P6 / implementation** - {\"evidence\": \"scripts/build-coverage.py, scripts/build-programme-seed.py, scripts/check-output-standard.py\", \"relation\": \"realization\"}\n- **P7 / implementation** - {\"evidence\": \"crates/actions/tests/authoring_standard.rs and the programme gates in crates/actions/src/programme.rs\", \"relation\": \"realization\"}\n- **P8 / implementation** - {\"evidence\": \"migrations/0044_plan_spine.sql and crates/actions/tests/plan_spine.rs\", \"relation\": \"realization\"}\n- **P9 / implementation** - {\"evidence\": \"crates/actions/src/documents/secrets.rs and scripts/ci/no-private-refs.sh\", \"relation\": \"realization\"}\n- **P10 / implementation** - {\"evidence\": \"docs/decisions/0005-absorption-sequence-and-repo-scope.md and the absorbed modules under crates/\", \"relation\": \"realization\"}\n\n## Links\n\nThe realization maps each of the ten PF-1 principles P1\u2013P10 to the code or gate in this repository that enforces it, as the entries above name. It realizes the approved PF-1 `principles_catalog` artefact `01a26a20-e88e-71d6-87b4-8aaacace8015` (version 3, phase preliminary, plateau psa, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`) and its live document `01a2757c-9199-7578-9358-31365340f499`. It depends on the code and test evidence named in each entry (`crates/actions/src/lib.rs`, `crates/actions/src/invoke.rs`, `crates/store/src/scope.rs`, `crates/actions/src/documents/revisions.rs`, `migrations/0042_document_workflow.sql`, `scripts/build-coverage.py`, `crates/actions/tests/authoring_standard.rs`, `migrations/0044_plan_spine.sql`, `crates/actions/src/documents/secrets.rs`, `docs/decisions/0005-absorption-sequence-and-repo-scope.md`) at main@f14b7d36.\n\n## Document\n\nThis document is the Preliminary-phase principle-realization diagram for the PLATFORM principles, an artifact-document mirror dated 2026-11-22 in the legacy output title. It states where each PF-1 principle shows in the merged code and gates, with one realization row per principle P1\u2013P10. The governing PF-1 artefact in the live record is `01a26a20-e88e-71d6-87b4-8aaacace8015` (approved, re-issued project-scoped on 2026-12-12 under owner direction, conveyor#2340) and its published document is `01a2757c-9199-7578-9358-31365340f499`; a principle with no code or gate path in the entries above is not claimed as realized by this diagram.\n",
  "card_id": null,
  "category": "architecture-artifact-instance",
  "content_hash": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:38:58.273381Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
  "kind": "document",
  "meta": {
    "category": "architecture-artifact-instance",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-artifact-instance",
      "claim_id": "output:01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "document_id": "01a2024b-6fec-76e7-9b7d-4c8f89fcead8",
      "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251"
    },
    "sha256": "993c7b8ff36dd1ce398b2e29d49051e4e053f7ce0a529f134f7e0d6e8a4d6251",
    "size_bytes": 3482,
    "unit": "programme"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:01.919751Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 3482,
  "status": "active",
  "title": "Principle realization \u2014 principles to the code and gates that enforce them - artifact document (2026-11-22)",
  "unit": "programme",
  "updated_at": "2026-12-15T18:39:01.919751Z",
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
  "created_at": "2026-12-15T18:39:05.319678Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2024b-6fec-76e7-9b7d-4c8f89fcead8 as a new version with the same body (sha256 993c7b8ff36d), then publish 01a27b00-2b3e-71a5-88fd-6b036906720b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-475f-715a-8ba6-39f67305d4f7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-2b3e-71a5-88fd-6b036906720b",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:39:05.319678Z",
  "decisions": [],
  "description": "Re-author the architecture-artifact-instance output 01a2024b-6fec-76e7-9b7d-4c8f89fcead8 as a new version with the same body (sha256 993c7b8ff36d), then publish 01a27b00-2b3e-71a5-88fd-6b036906720b under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-475f-715a-8ba6-39f67305d4f7",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-2b3e-71a5-88fd-6b036906720b",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-2b3e-71a5-88fd-6b036906720b",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# Data architecture \u2014 the conveyor record\n\nThe conveyor record is one Postgres database owned by the conveyor server. It is born-locked: every\nservice keeps its own database and its own user, and no service reaches into another's tables. This\ndocument is the TOGAF Phase C data architecture for that record \u2014 its principles, its conceptual and\nlogical model, its tenancy boundary, its lifecycle and its invariants. The machine-readable\ncatalogue is `data-entities.json`; the physical table list below and the canonical ERD are generated\nfrom it, so the picture and the record cannot disagree.\n\n## 1. Scope and sources\n\n| In scope | Out of scope |\n|---|---|\n| The tables created by the root `migrations/*.sql` \u2014 the conveyor record DB | The four `apps/*` services' own databases (the research, licensing, inference-router and scientific stores); see \u00a711 |\n| The catalogue `docs/design/architecture/data-entities.json` | The published snapshot `docs/design/data/architecture.json`, which is generated from the live record and must never be hand-edited |\n| The generated physical catalogue and ERD | Cluster-level storage (Postgres roles, backups, the standby); that is the estate's data runbook, not this record's model |\n\nSources: `docs/SPEC_V2.md` \u00a78.1 (the artefact standard's Phase C data set), the T9 architecture\nplan's artefact standard, and the migrations themselves \u2014 every table fact in this document is\nderived by replaying those files, never typed from memory.\n\nThe catalogue is `docs/design/architecture/data-entities.json`: one entry per current table carrying\nits bounded `context`, its `created_in` migration, its `tenancy` state, its `lifecycle` note, whether\nit is a `core` entity, and its foreign-key `relationships`. `scripts/check-data-architecture.py`\nderives the physical half (the table set, the RLS state, the foreign keys) from the migrations and\nrefuses any disagreement; the authored half is what the SQL cannot say.\n\n## 2. Data principles\n\n- **P1 \u2014 One record database, born-locked.** Every service owns exactly one database and one user.\n  A delivery service never reuses another's credentials and never queries another's tables. Exchange\n  is by typed action, not by join.\n- **P2 \u2014 Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table\n  enables and forces row-level security with a `tenant_isolation` policy keyed on\n  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the\n  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.\n- **P3 \u2014 Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),\n  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a\n  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`\n  and no `version`.\n- **P4 \u2014 The outbox is the only fan-out source.** `event` is the transactional outbox: a state\n  change and its event commit together, and every consumer reads the outbox rather than another\n  domain's tables.\n- **P5 \u2014 Append-only facts are told apart from mutable aggregates.** The catalogue's `lifecycle`\n  column records which shape a table has, derived from its columns: `deleted_at` is a soft delete,\n  `updated_at` is an in-place mutable aggregate, `created_at` alone is append-only, and a table with\n  none of them is mutable without history.\n- **P6 \u2014 Generated artefacts are never hand-edited.** The physical catalogue section of this\n  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.\n  The same rule applies to the published design snapshot, which only the publisher writes.\n\n## 3. The conceptual model\n\n### 3.1 Tenancy and identity\n\n`tenant` is the scoping root: its id is the key every scoped row carries. `app_user` is a **global**\nidentity (a person, an agent or a service), deliberately not tenant-scoped; `membership` joins a\nuser to a tenant and is the row that scopes them. `platform_admin` is a platform-level operator\ngrant, also global. `invite` and `tenant_role_scope` carry onboarding and role scope; `secret` holds\nwrite-only credentials; `host_registry` names the hosts an action may reach (a name a caller can\nuse, never an address a caller can supply).\n\n### 3.2 Programme and delivery\n\nThe delivery spine is `programme` \u2192 `programme_tranche` \u2192 `project` \u2192 `development_project`. A\ntranche review is a `programme_tranche_review`; baselines are `programme_baseline` and\n`project_baseline`; dependencies are `project_dependency`; the register is `project_register_item`.\nThe work breakdown is `wbs_node`, and a unit's proof policy is `proof_policy` with its certificate\n`proof`. `repository` and `project_repository` bind the delivery to its source; `stakeholder_profile`\nis the MSP stakeholder analysis, distinct from `project_stakeholder` (who is involved). `lesson` is\nthe lessons register.\n\n### 3.3 Architecture\n\nThe ADM record is `artifact_type` (the seeded standard), `adm_profile` (the tailored phase/plateau\nrequirement set), `architecture_artifact` with its entries and links, `architecture_contract`,\n`architecture_compliance_review`, `architecture_waiver` and `architecture_maturity`. Models are\n`model`, `model_element`, `model_relationship`, `model_validation_run` and `model_view`; a view's\nconnectors are `view_connection`/`view_object`. `governed_asset` holds requirements, principles and\nADRs under one lifecycle; `revision` is their one history table; `principle_conflict`,\n`quality_evaluation`, `governance_body` and `trace_link` complete the governance web.\n\n### 3.4 Work and execution\n\nA `board` holds `list`s; a `list` holds `card`s of a `card_type`, with labels and custom fields. The\n`card_ledger` is the append-only transition record. Execution is `run` \u2192 `run_step`, against a\n`process` \u2192 `process_step`; `workflow` names the run's workflow. `task`/`task_list` are the\nlightweight checklist; `conversation`/`conversation_turn` hold the interaction with the copilot.\n\n### 3.5 Governance and decisions\n\n`approval` is the gate; `approval_decision` is one person's decision on it; `approval_policy` sets\nthe gate rules. `decision` is the decision ladder's record, with option sets and policy refinements;\n`gate_refusal` records a refused gate. The approval ladder is the only route to a state transition.\n\n### 3.6 Knowledge and procedures\n\n`document` is the authored content attached to cards, projects and artefacts. `authoring_asset` and\n`authoring_intake` carry the authoring pipeline; `knowledge_retrieval` records what was retrieved.\n`procedure` is the SOP a step is judged against \u2014 distinct from `process`, the ordered work a card\nexecutes.\n\n### 3.7 Benefits\n\n`benefit_profile` defines a benefit; `benefit_link` maps it to the delivery that realises it;\n`benefit_measurement` records a measured value against a baseline and target; `benefit_transition`\nrecords the move between measured states.\n\n### 3.8 Inference and tools\n\n`tenant_inference_endpoint` and `laya_inference_config` bind a tenant's model route; `inference_call`\nrecords one routed call. The prompt registry is `prompt` (with its audits and sections); the tool\nestate is `tool`/`toolkit`/`tool_source`/`tool_binding`, and `tool_call` is the broker's ledger entry\nfor one call. `runner_run`/`runner_artefact` record the executor; `capability` with its agent,\nknowledge and relation rows is the configured agent capability.\n\n### 3.9 Improvement and evaluation\n\n`kata` is one improvement cycle, with adoption, candidate, get, measurement, propagation and revert\nrows. `eval` is the evaluation suite: cases, runs, results, grades, metrics, traces and versions.\n`benchmark_*` holds the benchmark suites, cases, instances and runs.\n\n### 3.10 Operations and licensing\n\n`andon_state` is the flow-protection signal; `coach_interruption` and `coach_remedy` are the coach's\nrecords; `feedback` is the feedback intake; `metric_threshold` and `metric_reconciliation` are the\nmeasured-level thresholds and the reconciliation record. `app_licence` and `commercial_price` are the\nlicensing and commercial records.\n\n## 4. The logical model\n\n### 4.1 Keys, scope and versioning\n\n- Every table has a `uuidv7()` primary key unless it is a natural-key table (`tenant.slug`,\n  `artifact_type.key`, `commercial_price.model`).\n- A tenant-scoped row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`, and the RLS\n  policy enforces it. The catalogue's `tenancy` column is the per-table truth.\n- A mutable aggregate carries `version bigint` and is updated with an `If-Match` check; an\n  append-only fact carries `created_at` only (and is never updated in place).\n- A foreign key is the relationship of record: the catalogue's `relationships` are the actual\n  `REFERENCES` edges, resolved through renames, with dropped tables removed.\n\n### 4.2 Cardinalities the schema enforces\n\n- One membership per (tenant, user); one platform-admin grant per user.\n- One published `process` per (tenant, card type, key): the partial unique index is the invariant,\n  not a handler check.\n- One live root `run` per card; one live child run per (parent run, step); run depth is capped at 3.\n- One live `schedule` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or\n  running is a no-op, never a second worker.\n- One governance body membership per (tenant, body, user); one approval decision per gate and user.\n- A `card` may name a parent card; a `wbs_node` may name a parent node; an `architecture_artifact`\n  may supersede another of the same key. These self-references are parent/supersession edges, not\n  second entities, and the ERD draws them as notes rather than loops.\n\n### 4.3 The core ERD\n\n`diagrams/er-canonical.mmd` is generated from the catalogue's `core` entities and their foreign\nkeys. The ERD is the readable backbone \u2014 tenancy, the delivery hierarchy, the work and execution\nmodel, the architecture record, governance, benefits, the tool ledger \u2014 not every table; the full\ntable graph is the catalogue's `relationships` field. It is rendered to light and dark\nSVGs by `docs/design/scripts/build-architecture-diagrams.sh` and shown on the architecture page.\n\n### 4.4 Ownership: the bounded contexts\n\nEach table belongs to exactly one bounded context; the catalogue is grouped by it.\n\n| Context | Owns |\n|---|---|\n| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder |\n| `architecture` | ADM artefacts, models, governance, requirements and their revisions |\n| `delivery` | Programme, tranche, project and unit delivery records |\n| `organisation` | Jobs, departments, positions, authority and decision forums |\n| `work` | Boards, cards, runs, processes and conversations |\n| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval |\n| `inference` | Model providers, prompts, tools, runners and agent capabilities |\n| `benefits` | Benefit profiles, links, measurements and transitions |\n| `kata` | Continuous-improvement cycles and their measurements |\n| `operations` | Andon, coaching, feedback and operational metrics |\n| `benchmark` | Benchmark suites, cases and runs |\n| `eval` | Evaluation cases, runs, grades and traces |\n| `licensing` | App licences and commercial pricing |\n\n## 5. Tenancy and the RLS boundary\n\nEvery tenant-scoped table in the record runs `ALTER TABLE \u2026 ENABLE ROW LEVEL SECURITY` and\n`ALTER TABLE \u2026 FORCE ROW LEVEL SECURITY` with one `tenant_isolation` policy; `FORCE` matters because\nthe table owner is then subject to the policy too. A migration that backfills across tenants\ntemporarily uses `NO FORCE` and restores `FORCE`, the pattern the Phase C artefact seed follows.\n\nFive tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with the\nreason: `tenant` (the root itself \u2014 its id is the scoping key), `app_user` (a global identity; the\ntenant scope is carried by `membership`), `platform_admin` (a platform operator grant),\n`host_registry` (the estate host registry) and `commercial_price` (a global price list). The gate\nrefuses a table with no RLS statement and no reason, and refuses an allowlisted table that does carry\nRLS \u2014 so the boundary cannot drift in either direction.\n\n## 6. Lifecycle, retention and deletion\n\nThe catalogue's `lifecycle` column is the per-table truth, derived from the columns:\n\n| Shape | Derived from | Consequence |\n|---|---|---|\n| Soft delete | `deleted_at` | The row remains; readers filter it out |\n| Mutable aggregate | `updated_at` | In-place update with `version` and `If-Match` |\n| Append-only fact | `created_at` only | Never updated in place; history is the rows |\n| Mutable, no history | neither | A configuration or join row |\n\nRetention follows the record's purpose: `revision` is the single history table for governed assets,\nand a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and\n`event` are the append-only evidence trail and are retained; `message` is written once per send and\nnever edited. A table that needs a different retention is a catalogue `lifecycle`/`notes` change and\na migration, not a query-time convention.\n\n## 7. Invariants the schema holds\n\n- A state transition passes through a gate: `decision` and `approval` are the only route, and the\n  dual-control rule refuses the same person satisfying both sides of a governed asset's approval.\n- An approved `architecture_artifact` that is a diagram carries a document and a viewpoint; a\n  catalogue carries entries (the Phase C completeness gate added with the artefact standard).\n- The outbox `event` is the only fan-out; a consumer that queries another domain's tables is a\n  defect, not an optimisation.\n- Migrations are forward-only: a schema change is a new numbered file, and the migration ledger is\n  checked before every push.\n\n## 8. Lineage and provenance\n\nThe record carries its own evidence chain: `card_ledger` (card transitions), `decision` and\n`approval` (the ladder), `run`/`run_step` and `tool_call` (execution and broker calls), `revision`\n(governed-asset history), `audit_event` (control-plane actions), `eval_trace` (evaluation) and\n`event` (the outbox). `trace_link` is the one many-to-many across governed assets, cards and model\nelements. A provenance question is answered by joining those ledgers, never by a second shadow\nhistory.\n\n## 9. The canonical ERD\n\nThe ERD below is generated from the catalogue's core entities and foreign keys. The source is\n`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by\n`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The\ndiagram changes only when the catalogue's core set or the migrations' foreign keys change.\n\n## 10. Physical catalogue (generated)\n\n<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->\n\n179 tables in 13 bounded contexts; 28 core entities.\n\n| Table | Context | Tenancy | Lifecycle | Created in |\n|---|---|---|---|---|\n| `adm_profile` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_entry` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_link` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_compliance_review` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_contract` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_maturity` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_skill_assessment` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_waiver` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `artifact_type` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governance_body` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governed_asset` | architecture | force | mutable (updated in place) | `0002_domain.sql` |\n| `model` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_element` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_relationship` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_validation_run` | architecture | force | append-only (created, never updated) | `0009_s08_models.sql` |\n| `model_view` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `principle_conflict` | architecture | force | mutable (updated in place) | `0007_requirements.sql` |\n| `quality_evaluation` | architecture | force | append-only (created, never updated) | `0007_requirements.sql` |\n| `revision` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `trace_link` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `view_connection` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `view_object` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `benchmark_case` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_instance` | benchmark | force | append-only (created, never updated) | `0025_s17_benchmark.sql` |\n| `benchmark_run` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_suite` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benefit_link` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_measurement` | benefits | force | mutable | `0089_benefit_measurement.sql` |\n| `benefit_profile` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_transition` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `development_closure` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `development_project` | delivery | force | mutable (updated in place) | `0068_development_project.sql` |\n| `development_step` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `lesson` | delivery | force | mutable (updated in place) | `0056_cadence_tranche.sql` |\n| `programme` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `programme_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_cadence` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_demo_credit` | delivery | force | mutable | `0056_cadence_tranche.sql` |\n| `programme_tranche` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_tranche_review` | delivery | force | mutable | `0051_tranche_review.sql` |\n| `project` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `project_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_dependency` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_register_item` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_repository` | delivery | force | append-only (created, never updated) | `0013_documents.sql` |\n| `project_request` | delivery | force | mutable (updated in place) | `0007_requirements.sql` |\n| `project_stakeholder` | delivery | force | mutable (updated in place) | `0008_s08_portfolio.sql` |\n| `proof` | delivery | force | append-only (created, never updated) | `0076_lean_proof.sql` |\n| `proof_policy` | delivery | force | mutable (updated in place) | `0081_unit_proof_policy.sql` |\n| `repository` | delivery | force | mutable (updated in place) | `0013_documents.sql` |\n| `stakeholder_profile` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `wbs_node` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `work_package_spec` | delivery | force | mutable (updated in place) | `0112_work_package_spec.sql` |\n| `eval` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_attempt_error` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_audit` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_audit_finding` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_case` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_case_result` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_climb` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_grade` | eval | force | mutable (updated in place) | `0036_s19_output_grade.sql` |\n| `eval_metric` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_run` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_trace` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_version` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `capability` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_agent` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_knowledge` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_relation` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `inference_call` | inference | force | append-only (created, never updated) | `0024_s16_inference_audit.sql` |\n| `laya_inference_config` | inference | force | mutable (updated in place) | `0040_organisation.sql` |\n| `prompt` | inference | force | mutable (updated in place) | `0030_prompt_catalogue.sql` |\n| `prompt_audit` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_audit_finding` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_section` | inference | force | append-only (created, never updated) | `0030_prompt_catalogue.sql` |\n| `runner_artefact` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `runner_run` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `tenant_inference_endpoint` | inference | force | mutable (updated in place) | `0043_tenant_inference_endpoint.sql` |\n| `tool` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_binding` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_call` | inference | force | append-only (created, never updated) | `0055_tool_platform.sql` |\n| `tool_promotion` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `tool_source` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `toolkit` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `work_package_memory` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `kata` | kata | force | mutable (updated in place) | `0066_kata.sql` |\n| `kata_adoption` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `kata_candidate` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_get` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_measurement` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_propagation` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_revert` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `authoring_asset` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `authoring_intake` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `document` | knowledge | force | mutable (updated in place) | `0013_documents.sql` |\n| `knowledge_retrieval` | knowledge | force | append-only (created, never updated) | `0104_knowledge_retrieval_ledger.sql` |\n| `procedure` | knowledge | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `app_licence` | licensing | force | mutable (updated in place) | `0001_platform.sql` |\n| `commercial_price` | licensing | none | mutable (updated in place) | `0045_commercial_price.sql` |\n| `andon_state` | operations | force | mutable (updated in place) | `0002_domain.sql` |\n| `coach_interruption` | operations | force | mutable (updated in place) | `0057_coach.sql` |\n| `coach_remedy` | operations | force | append-only (created, never updated) | `0057_coach.sql` |\n| `feedback` | operations | force | mutable (updated in place) | `0080_feedback.sql` |\n| `metric_reconciliation` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `metric_threshold` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `department` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `industry` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `job_authority` | organisation | force | mutable (updated in place) | `0095_job_authority.sql` |\n| `job_binding` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_catalogue` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_department` | organisation | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `job_release` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `meeting` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_agenda_item` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_attendance` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_position` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_type` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `organisation_layer` | organisation | force | mutable (updated in place) | `0074_organisation_layers.sql` |\n| `organisation_layer_setting` | organisation | force | mutable (updated in place) | `0109_release_layers.sql` |\n| `position` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_authority` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_delegation` | organisation | force | append-only (created, never updated) | `0119_organisation_position.sql` |\n| `action_invocation` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `action_registry` | spine | force | mutable (updated in place) | `0003_action_registry.sql` |\n| `app_user` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `approval` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `approval_decision` | spine | force | append-only (created, never updated) | `0002_domain.sql` |\n| `approval_policy` | spine | force | mutable (updated in place) | `0050_approval_policies.sql` |\n| `async_invocation` | spine | force | mutable (updated in place) | `0063_async_invocation.sql` |\n| `audit_event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `catalogue_entry` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `channel_action_grant` | spine | force | mutable (updated in place) | `0038_s06d_connector_standard.sql` |\n| `channel_binding` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `channel_preference` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `decision` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_option` | spine | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `decision_option_entry` | spine | force | append-only (created, never updated) | `0071_ladder_option_sets.sql` |\n| `decision_option_refinement` | spine | force | mutable (updated in place) | `0103_ladder_option_set_union.sql` |\n| `decision_option_set` | spine | force | mutable (updated in place) | `0071_ladder_option_sets.sql` |\n| `decision_policy` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_policy_refinement` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `delivery` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `gate_refusal` | spine | force | append-only (created, never updated) | `0105_gate_refusal_ledger.sql` |\n| `host_registry` | spine | none | mutable (updated in place) | `0048_host_registry.sql` |\n| `idempotency_key` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `interaction_dispatch` | spine | force | append-only (created, never updated) | `0038_s06d_connector_standard.sql` |\n| `invite` | spine | force | append-only (created, never updated) | `0028_rbac_provisioning.sql` |\n| `membership` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `message` | spine | force | append-only (created, never updated) | `0005_control_plane.sql` |\n| `platform_admin` | spine | none | mutable | `0028_rbac_provisioning.sql` |\n| `schedule` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `secret` | spine | force | mutable (updated in place) | `0013_documents.sql` |\n| `tenant` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `tenant_role_scope` | spine | force | mutable (updated in place) | `0028_rbac_provisioning.sql` |\n| `webhook_subscription` | spine | force | mutable (updated in place) | `0004_board.sql` |\n| `board` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `board_membership` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `card` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `card_label` | work | force | append-only (created, never updated) | `0004_board.sql` |\n| `card_ledger` | work | force | append-only (created, never updated) | `0053_card_ledger.sql` |\n| `card_type` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `comment` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `conversation` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `conversation_turn` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `custom_field` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `custom_field_value` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `label` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `list` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `process` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `process_map` | work | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `process_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `run` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `run_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `task` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `task_list` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `workflow` | work | force | mutable (updated in place) | `0019_s13_workflow.sql` |\n\n<!-- END GENERATED: physical-catalogue -->\n\n## 11. External stores (the dissemination view)\n\nThe four applications under `apps/` keep their own databases and their own migrations: the research\nservice, the licensing service, the inference router and the scientific client. They are outside\nthis catalogue by design \u2014 the record DB never joins across them. The conveyor reaches each through\nits typed actions; a data-dissemination view that needs their rows is a Phase C artefact for that\nproject, not a table in this record.\n\n## 12. How this stays true\n\n1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`\n   derives the new table set and fails unless the catalogue documents it, with a context, a tenancy\n   state and a lifecycle note.\n2. `--write` merges the derived facts into `data-entities.json`, preserving every authored field,\n   then regenerates the physical catalogue above and the ERD.\n3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the required\n   `delivery-governance` CI job, which fails the `checks` context \u2014 including on a docs-only PR, so\n   an architecture change cannot merge around it.\n4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the\n   update part of the unit's evidence, not a follow-up.\n\n## Context and boundary\n\nThis document is the TOGAF Phase C data architecture for the conveyor record database, one Postgres database owned by the conveyor server and born-locked to its own user. Its boundary is the tables created by the root `migrations/*.sql`, the authored catalogue `docs/design/architecture/data-entities.json`, and the generated physical catalogue and ERD; the databases of the four `apps/*` services and the cluster-level storage roles, backups and standby are out of scope. It is the High-Level Design data view the PLATFORM project holds, aligned to the artefact standard of `docs/SPEC_V2.md` \u00a78.1 and the T9 architecture plan, and every table fact below is derived by replaying the migrations rather than typed from memory.\n\n## Aggregates, tables and actions\n\nThe record is modelled in \u00a73 (conceptual entities and bounded contexts), \u00a74 (logical tables, keys, tenancy and relationships) and \u00a710 (the generated physical catalogue). The catalogue `docs/design/architecture/data-entities.json` carries one entry per current table with its bounded context, creating migration, tenancy state, lifecycle note, core flag and foreign-key relationships. Writes happen only through the registered action envelope, not through SQL joins across services; `event` is the transactional outbox and the only fan-out source. The table set, row-level-security state and foreign keys are derived from the migrations by `scripts/check-data-architecture.py`, so the picture and the record cannot disagree.\n\n## Decisions\n\nThe architecture fixes four data principles in \u00a72 and their consequence in the invariants of \u00a77. P1 makes one database and one user per service, born-locked, with exchange by typed action and never by join. P2 makes tenant isolation a database policy: every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy on `app_current_tenant()`, and a table without a tenant column is a named global in the catalogue's `tenancy_allowlist` with its reason. P3 makes identity and concurrency explicit through `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`. P4 makes the outbox the only fan-out source. Identity, retention, lineage and the external-store boundary are recorded in \u00a75, \u00a76, \u00a78 and \u00a711.\n\n## Acceptance\n\nA schema change enters only as a new `migrations/*.sql` file, and `python3 -I scripts/check-data-architecture.py --check` derives the new physical table set and fails unless the catalogue documents every table with a context, a tenancy state and a lifecycle note. The `--write` mode merges the derived facts into `data-entities.json`, preserving every authored field, and regenerates the physical catalogue and the ERD. The gate runs in `scripts/ci/design-pack.sh` and in the required `delivery-governance` CI job, which fails the `checks` context even on a docs-only pull request, so an architecture or data change cannot merge around it; the PR template's data-impact row and the Definition of Done make the update part of the unit's evidence.\n\n## Architecture artefacts\n\nThe live record attaches this document as the `document_id` of the draft diagram artefact `01a2317b-bf99-7485-b256-1d2cd45e97bc` (\"Logical Data Diagram \u2014 conveyor's canonical data architecture\", artifact_kind diagram, phase c, plateau hld, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`). Supporting artefacts are the authored catalogue `docs/design/architecture/data-entities.json`, the derived snapshot `docs/design/data/architecture.json` (which is generated and never hand-edited), the generated physical catalogue and ERD, and the PLATFORM architecture design `01a2759a-559c-75e7-b4ee-31aa95a49741`; it sits under the Phase C artefact set of the T9 architecture capability and the PLATFORM project.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:11.962917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-60be-7266-beff-d6c9e7722589",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "document_id": "01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c"
    },
    "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
    "size_bytes": 37340
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 37340,
  "status": "active",
  "title": "conveyor \u2014 the canonical data architecture (Phase C, HLD)",
  "unit": null,
  "updated_at": "2026-12-15T18:39:11.962917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data architecture \u2014 the conveyor record\n\nThe conveyor record is one Postgres database owned by the conveyor server. It is born-locked: every\nservice keeps its own database and its own user, and no service reaches into another's tables. This\ndocument is the TOGAF Phase C data architecture for that record \u2014 its principles, its conceptual and\nlogical model, its tenancy boundary, its lifecycle and its invariants. The machine-readable\ncatalogue is `data-entities.json`; the physical table list below and the canonical ERD are generated\nfrom it, so the picture and the record cannot disagree.\n\n## 1. Scope and sources\n\n| In scope | Out of scope |\n|---|---|\n| The tables created by the root `migrations/*.sql` \u2014 the conveyor record DB | The four `apps/*` services' own databases (the research, licensing, inference-router and scientific stores); see \u00a711 |\n| The catalogue `docs/design/architecture/data-entities.json` | The published snapshot `docs/design/data/architecture.json`, which is generated from the live record and must never be hand-edited |\n| The generated physical catalogue and ERD | Cluster-level storage (Postgres roles, backups, the standby); that is the estate's data runbook, not this record's model |\n\nSources: `docs/SPEC_V2.md` \u00a78.1 (the artefact standard's Phase C data set), the T9 architecture\nplan's artefact standard, and the migrations themselves \u2014 every table fact in this document is\nderived by replaying those files, never typed from memory.\n\nThe catalogue is `docs/design/architecture/data-entities.json`: one entry per current table carrying\nits bounded `context`, its `created_in` migration, its `tenancy` state, its `lifecycle` note, whether\nit is a `core` entity, and its foreign-key `relationships`. `scripts/check-data-architecture.py`\nderives the physical half (the table set, the RLS state, the foreign keys) from the migrations and\nrefuses any disagreement; the authored half is what the SQL cannot say.\n\n## 2. Data principles\n\n- **P1 \u2014 One record database, born-locked.** Every service owns exactly one database and one user.\n  A delivery service never reuses another's credentials and never queries another's tables. Exchange\n  is by typed action, not by join.\n- **P2 \u2014 Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table\n  enables and forces row-level security with a `tenant_isolation` policy keyed on\n  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the\n  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.\n- **P3 \u2014 Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),\n  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a\n  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`\n  and no `version`.\n- **P4 \u2014 The outbox is the only fan-out source.** `event` is the transactional outbox: a state\n  change and its event commit together, and every consumer reads the outbox rather than another\n  domain's tables.\n- **P5 \u2014 Append-only facts are told apart from mutable aggregates.** The catalogue's `lifecycle`\n  column records which shape a table has, derived from its columns: `deleted_at` is a soft delete,\n  `updated_at` is an in-place mutable aggregate, `created_at` alone is append-only, and a table with\n  none of them is mutable without history.\n- **P6 \u2014 Generated artefacts are never hand-edited.** The physical catalogue section of this\n  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.\n  The same rule applies to the published design snapshot, which only the publisher writes.\n\n## 3. The conceptual model\n\n### 3.1 Tenancy and identity\n\n`tenant` is the scoping root: its id is the key every scoped row carries. `app_user` is a **global**\nidentity (a person, an agent or a service), deliberately not tenant-scoped; `membership` joins a\nuser to a tenant and is the row that scopes them. `platform_admin` is a platform-level operator\ngrant, also global. `invite` and `tenant_role_scope` carry onboarding and role scope; `secret` holds\nwrite-only credentials; `host_registry` names the hosts an action may reach (a name a caller can\nuse, never an address a caller can supply).\n\n### 3.2 Programme and delivery\n\nThe delivery spine is `programme` \u2192 `programme_tranche` \u2192 `project` \u2192 `development_project`. A\ntranche review is a `programme_tranche_review`; baselines are `programme_baseline` and\n`project_baseline`; dependencies are `project_dependency`; the register is `project_register_item`.\nThe work breakdown is `wbs_node`, and a unit's proof policy is `proof_policy` with its certificate\n`proof`. `repository` and `project_repository` bind the delivery to its source; `stakeholder_profile`\nis the MSP stakeholder analysis, distinct from `project_stakeholder` (who is involved). `lesson` is\nthe lessons register.\n\n### 3.3 Architecture\n\nThe ADM record is `artifact_type` (the seeded standard), `adm_profile` (the tailored phase/plateau\nrequirement set), `architecture_artifact` with its entries and links, `architecture_contract`,\n`architecture_compliance_review`, `architecture_waiver` and `architecture_maturity`. Models are\n`model`, `model_element`, `model_relationship`, `model_validation_run` and `model_view`; a view's\nconnectors are `view_connection`/`view_object`. `governed_asset` holds requirements, principles and\nADRs under one lifecycle; `revision` is their one history table; `principle_conflict`,\n`quality_evaluation`, `governance_body` and `trace_link` complete the governance web.\n\n### 3.4 Work and execution\n\nA `board` holds `list`s; a `list` holds `card`s of a `card_type`, with labels and custom fields. The\n`card_ledger` is the append-only transition record. Execution is `run` \u2192 `run_step`, against a\n`process` \u2192 `process_step`; `workflow` names the run's workflow. `task`/`task_list` are the\nlightweight checklist; `conversation`/`conversation_turn` hold the interaction with the copilot.\n\n### 3.5 Governance and decisions\n\n`approval` is the gate; `approval_decision` is one person's decision on it; `approval_policy` sets\nthe gate rules. `decision` is the decision ladder's record, with option sets and policy refinements;\n`gate_refusal` records a refused gate. The approval ladder is the only route to a state transition.\n\n### 3.6 Knowledge and procedures\n\n`document` is the authored content attached to cards, projects and artefacts. `authoring_asset` and\n`authoring_intake` carry the authoring pipeline; `knowledge_retrieval` records what was retrieved.\n`procedure` is the SOP a step is judged against \u2014 distinct from `process`, the ordered work a card\nexecutes.\n\n### 3.7 Benefits\n\n`benefit_profile` defines a benefit; `benefit_link` maps it to the delivery that realises it;\n`benefit_measurement` records a measured value against a baseline and target; `benefit_transition`\nrecords the move between measured states.\n\n### 3.8 Inference and tools\n\n`tenant_inference_endpoint` and `laya_inference_config` bind a tenant's model route; `inference_call`\nrecords one routed call. The prompt registry is `prompt` (with its audits and sections); the tool\nestate is `tool`/`toolkit`/`tool_source`/`tool_binding`, and `tool_call` is the broker's ledger entry\nfor one call. `runner_run`/`runner_artefact` record the executor; `capability` with its agent,\nknowledge and relation rows is the configured agent capability.\n\n### 3.9 Improvement and evaluation\n\n`kata` is one improvement cycle, with adoption, candidate, get, measurement, propagation and revert\nrows. `eval` is the evaluation suite: cases, runs, results, grades, metrics, traces and versions.\n`benchmark_*` holds the benchmark suites, cases, instances and runs.\n\n### 3.10 Operations and licensing\n\n`andon_state` is the flow-protection signal; `coach_interruption` and `coach_remedy` are the coach's\nrecords; `feedback` is the feedback intake; `metric_threshold` and `metric_reconciliation` are the\nmeasured-level thresholds and the reconciliation record. `app_licence` and `commercial_price` are the\nlicensing and commercial records.\n\n## 4. The logical model\n\n### 4.1 Keys, scope and versioning\n\n- Every table has a `uuidv7()` primary key unless it is a natural-key table (`tenant.slug`,\n  `artifact_type.key`, `commercial_price.model`).\n- A tenant-scoped row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`, and the RLS\n  policy enforces it. The catalogue's `tenancy` column is the per-table truth.\n- A mutable aggregate carries `version bigint` and is updated with an `If-Match` check; an\n  append-only fact carries `created_at` only (and is never updated in place).\n- A foreign key is the relationship of record: the catalogue's `relationships` are the actual\n  `REFERENCES` edges, resolved through renames, with dropped tables removed.\n\n### 4.2 Cardinalities the schema enforces\n\n- One membership per (tenant, user); one platform-admin grant per user.\n- One published `process` per (tenant, card type, key): the partial unique index is the invariant,\n  not a handler check.\n- One live root `run` per card; one live child run per (parent run, step); run depth is capped at 3.\n- One live `schedule` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or\n  running is a no-op, never a second worker.\n- One governance body membership per (tenant, body, user); one approval decision per gate and user.\n- A `card` may name a parent card; a `wbs_node` may name a parent node; an `architecture_artifact`\n  may supersede another of the same key. These self-references are parent/supersession edges, not\n  second entities, and the ERD draws them as notes rather than loops.\n\n### 4.3 The core ERD\n\n`diagrams/er-canonical.mmd` is generated from the catalogue's `core` entities and their foreign\nkeys. The ERD is the readable backbone \u2014 tenancy, the delivery hierarchy, the work and execution\nmodel, the architecture record, governance, benefits, the tool ledger \u2014 not every table; the full\ntable graph is the catalogue's `relationships` field. It is rendered to light and dark\nSVGs by `docs/design/scripts/build-architecture-diagrams.sh` and shown on the architecture page.\n\n### 4.4 Ownership: the bounded contexts\n\nEach table belongs to exactly one bounded context; the catalogue is grouped by it.\n\n| Context | Owns |\n|---|---|\n| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder |\n| `architecture` | ADM artefacts, models, governance, requirements and their revisions |\n| `delivery` | Programme, tranche, project and unit delivery records |\n| `organisation` | Jobs, departments, positions, authority and decision forums |\n| `work` | Boards, cards, runs, processes and conversations |\n| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval |\n| `inference` | Model providers, prompts, tools, runners and agent capabilities |\n| `benefits` | Benefit profiles, links, measurements and transitions |\n| `kata` | Continuous-improvement cycles and their measurements |\n| `operations` | Andon, coaching, feedback and operational metrics |\n| `benchmark` | Benchmark suites, cases and runs |\n| `eval` | Evaluation cases, runs, grades and traces |\n| `licensing` | App licences and commercial pricing |\n\n## 5. Tenancy and the RLS boundary\n\nEvery tenant-scoped table in the record runs `ALTER TABLE \u2026 ENABLE ROW LEVEL SECURITY` and\n`ALTER TABLE \u2026 FORCE ROW LEVEL SECURITY` with one `tenant_isolation` policy; `FORCE` matters because\nthe table owner is then subject to the policy too. A migration that backfills across tenants\ntemporarily uses `NO FORCE` and restores `FORCE`, the pattern the Phase C artefact seed follows.\n\nFive tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with the\nreason: `tenant` (the root itself \u2014 its id is the scoping key), `app_user` (a global identity; the\ntenant scope is carried by `membership`), `platform_admin` (a platform operator grant),\n`host_registry` (the estate host registry) and `commercial_price` (a global price list). The gate\nrefuses a table with no RLS statement and no reason, and refuses an allowlisted table that does carry\nRLS \u2014 so the boundary cannot drift in either direction.\n\n## 6. Lifecycle, retention and deletion\n\nThe catalogue's `lifecycle` column is the per-table truth, derived from the columns:\n\n| Shape | Derived from | Consequence |\n|---|---|---|\n| Soft delete | `deleted_at` | The row remains; readers filter it out |\n| Mutable aggregate | `updated_at` | In-place update with `version` and `If-Match` |\n| Append-only fact | `created_at` only | Never updated in place; history is the rows |\n| Mutable, no history | neither | A configuration or join row |\n\nRetention follows the record's purpose: `revision` is the single history table for governed assets,\nand a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and\n`event` are the append-only evidence trail and are retained; `message` is written once per send and\nnever edited. A table that needs a different retention is a catalogue `lifecycle`/`notes` change and\na migration, not a query-time convention.\n\n## 7. Invariants the schema holds\n\n- A state transition passes through a gate: `decision` and `approval` are the only route, and the\n  dual-control rule refuses the same person satisfying both sides of a governed asset's approval.\n- An approved `architecture_artifact` that is a diagram carries a document and a viewpoint; a\n  catalogue carries entries (the Phase C completeness gate added with the artefact standard).\n- The outbox `event` is the only fan-out; a consumer that queries another domain's tables is a\n  defect, not an optimisation.\n- Migrations are forward-only: a schema change is a new numbered file, and the migration ledger is\n  checked before every push.\n\n## 8. Lineage and provenance\n\nThe record carries its own evidence chain: `card_ledger` (card transitions), `decision` and\n`approval` (the ladder), `run`/`run_step` and `tool_call` (execution and broker calls), `revision`\n(governed-asset history), `audit_event` (control-plane actions), `eval_trace` (evaluation) and\n`event` (the outbox). `trace_link` is the one many-to-many across governed assets, cards and model\nelements. A provenance question is answered by joining those ledgers, never by a second shadow\nhistory.\n\n## 9. The canonical ERD\n\nThe ERD below is generated from the catalogue's core entities and foreign keys. The source is\n`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by\n`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The\ndiagram changes only when the catalogue's core set or the migrations' foreign keys change.\n\n## 10. Physical catalogue (generated)\n\n<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->\n\n179 tables in 13 bounded contexts; 28 core entities.\n\n| Table | Context | Tenancy | Lifecycle | Created in |\n|---|---|---|---|---|\n| `adm_profile` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_entry` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_link` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_compliance_review` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_contract` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_maturity` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_skill_assessment` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_waiver` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `artifact_type` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governance_body` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governed_asset` | architecture | force | mutable (updated in place) | `0002_domain.sql` |\n| `model` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_element` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_relationship` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_validation_run` | architecture | force | append-only (created, never updated) | `0009_s08_models.sql` |\n| `model_view` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `principle_conflict` | architecture | force | mutable (updated in place) | `0007_requirements.sql` |\n| `quality_evaluation` | architecture | force | append-only (created, never updated) | `0007_requirements.sql` |\n| `revision` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `trace_link` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `view_connection` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `view_object` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `benchmark_case` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_instance` | benchmark | force | append-only (created, never updated) | `0025_s17_benchmark.sql` |\n| `benchmark_run` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_suite` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benefit_link` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_measurement` | benefits | force | mutable | `0089_benefit_measurement.sql` |\n| `benefit_profile` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_transition` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `development_closure` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `development_project` | delivery | force | mutable (updated in place) | `0068_development_project.sql` |\n| `development_step` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `lesson` | delivery | force | mutable (updated in place) | `0056_cadence_tranche.sql` |\n| `programme` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `programme_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_cadence` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_demo_credit` | delivery | force | mutable | `0056_cadence_tranche.sql` |\n| `programme_tranche` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_tranche_review` | delivery | force | mutable | `0051_tranche_review.sql` |\n| `project` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `project_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_dependency` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_register_item` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_repository` | delivery | force | append-only (created, never updated) | `0013_documents.sql` |\n| `project_request` | delivery | force | mutable (updated in place) | `0007_requirements.sql` |\n| `project_stakeholder` | delivery | force | mutable (updated in place) | `0008_s08_portfolio.sql` |\n| `proof` | delivery | force | append-only (created, never updated) | `0076_lean_proof.sql` |\n| `proof_policy` | delivery | force | mutable (updated in place) | `0081_unit_proof_policy.sql` |\n| `repository` | delivery | force | mutable (updated in place) | `0013_documents.sql` |\n| `stakeholder_profile` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `wbs_node` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `work_package_spec` | delivery | force | mutable (updated in place) | `0112_work_package_spec.sql` |\n| `eval` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_attempt_error` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_audit` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_audit_finding` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_case` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_case_result` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_climb` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_grade` | eval | force | mutable (updated in place) | `0036_s19_output_grade.sql` |\n| `eval_metric` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_run` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_trace` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_version` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `capability` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_agent` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_knowledge` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_relation` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `inference_call` | inference | force | append-only (created, never updated) | `0024_s16_inference_audit.sql` |\n| `laya_inference_config` | inference | force | mutable (updated in place) | `0040_organisation.sql` |\n| `prompt` | inference | force | mutable (updated in place) | `0030_prompt_catalogue.sql` |\n| `prompt_audit` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_audit_finding` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_section` | inference | force | append-only (created, never updated) | `0030_prompt_catalogue.sql` |\n| `runner_artefact` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `runner_run` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `tenant_inference_endpoint` | inference | force | mutable (updated in place) | `0043_tenant_inference_endpoint.sql` |\n| `tool` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_binding` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_call` | inference | force | append-only (created, never updated) | `0055_tool_platform.sql` |\n| `tool_promotion` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `tool_source` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `toolkit` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `work_package_memory` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `kata` | kata | force | mutable (updated in place) | `0066_kata.sql` |\n| `kata_adoption` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `kata_candidate` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_get` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_measurement` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_propagation` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_revert` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `authoring_asset` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `authoring_intake` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `document` | knowledge | force | mutable (updated in place) | `0013_documents.sql` |\n| `knowledge_retrieval` | knowledge | force | append-only (created, never updated) | `0104_knowledge_retrieval_ledger.sql` |\n| `procedure` | knowledge | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `app_licence` | licensing | force | mutable (updated in place) | `0001_platform.sql` |\n| `commercial_price` | licensing | none | mutable (updated in place) | `0045_commercial_price.sql` |\n| `andon_state` | operations | force | mutable (updated in place) | `0002_domain.sql` |\n| `coach_interruption` | operations | force | mutable (updated in place) | `0057_coach.sql` |\n| `coach_remedy` | operations | force | append-only (created, never updated) | `0057_coach.sql` |\n| `feedback` | operations | force | mutable (updated in place) | `0080_feedback.sql` |\n| `metric_reconciliation` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `metric_threshold` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `department` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `industry` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `job_authority` | organisation | force | mutable (updated in place) | `0095_job_authority.sql` |\n| `job_binding` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_catalogue` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_department` | organisation | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `job_release` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `meeting` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_agenda_item` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_attendance` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_position` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_type` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `organisation_layer` | organisation | force | mutable (updated in place) | `0074_organisation_layers.sql` |\n| `organisation_layer_setting` | organisation | force | mutable (updated in place) | `0109_release_layers.sql` |\n| `position` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_authority` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_delegation` | organisation | force | append-only (created, never updated) | `0119_organisation_position.sql` |\n| `action_invocation` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `action_registry` | spine | force | mutable (updated in place) | `0003_action_registry.sql` |\n| `app_user` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `approval` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `approval_decision` | spine | force | append-only (created, never updated) | `0002_domain.sql` |\n| `approval_policy` | spine | force | mutable (updated in place) | `0050_approval_policies.sql` |\n| `async_invocation` | spine | force | mutable (updated in place) | `0063_async_invocation.sql` |\n| `audit_event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `catalogue_entry` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `channel_action_grant` | spine | force | mutable (updated in place) | `0038_s06d_connector_standard.sql` |\n| `channel_binding` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `channel_preference` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `decision` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_option` | spine | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `decision_option_entry` | spine | force | append-only (created, never updated) | `0071_ladder_option_sets.sql` |\n| `decision_option_refinement` | spine | force | mutable (updated in place) | `0103_ladder_option_set_union.sql` |\n| `decision_option_set` | spine | force | mutable (updated in place) | `0071_ladder_option_sets.sql` |\n| `decision_policy` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_policy_refinement` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `delivery` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `gate_refusal` | spine | force | append-only (created, never updated) | `0105_gate_refusal_ledger.sql` |\n| `host_registry` | spine | none | mutable (updated in place) | `0048_host_registry.sql` |\n| `idempotency_key` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `interaction_dispatch` | spine | force | append-only (created, never updated) | `0038_s06d_connector_standard.sql` |\n| `invite` | spine | force | append-only (created, never updated) | `0028_rbac_provisioning.sql` |\n| `membership` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `message` | spine | force | append-only (created, never updated) | `0005_control_plane.sql` |\n| `platform_admin` | spine | none | mutable | `0028_rbac_provisioning.sql` |\n| `schedule` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `secret` | spine | force | mutable (updated in place) | `0013_documents.sql` |\n| `tenant` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `tenant_role_scope` | spine | force | mutable (updated in place) | `0028_rbac_provisioning.sql` |\n| `webhook_subscription` | spine | force | mutable (updated in place) | `0004_board.sql` |\n| `board` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `board_membership` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `card` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `card_label` | work | force | append-only (created, never updated) | `0004_board.sql` |\n| `card_ledger` | work | force | append-only (created, never updated) | `0053_card_ledger.sql` |\n| `card_type` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `comment` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `conversation` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `conversation_turn` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `custom_field` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `custom_field_value` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `label` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `list` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `process` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `process_map` | work | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `process_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `run` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `run_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `task` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `task_list` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `workflow` | work | force | mutable (updated in place) | `0019_s13_workflow.sql` |\n\n<!-- END GENERATED: physical-catalogue -->\n\n## 11. External stores (the dissemination view)\n\nThe four applications under `apps/` keep their own databases and their own migrations: the research\nservice, the licensing service, the inference router and the scientific client. They are outside\nthis catalogue by design \u2014 the record DB never joins across them. The conveyor reaches each through\nits typed actions; a data-dissemination view that needs their rows is a Phase C artefact for that\nproject, not a table in this record.\n\n## 12. How this stays true\n\n1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`\n   derives the new table set and fails unless the catalogue documents it, with a context, a tenancy\n   state and a lifecycle note.\n2. `--write` merges the derived facts into `data-entities.json`, preserving every authored field,\n   then regenerates the physical catalogue above and the ERD.\n3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the required\n   `delivery-governance` CI job, which fails the `checks` context \u2014 including on a docs-only PR, so\n   an architecture change cannot merge around it.\n4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the\n   update part of the unit's evidence, not a follow-up.\n\n## Context and boundary\n\nThis document is the TOGAF Phase C data architecture for the conveyor record database, one Postgres database owned by the conveyor server and born-locked to its own user. Its boundary is the tables created by the root `migrations/*.sql`, the authored catalogue `docs/design/architecture/data-entities.json`, and the generated physical catalogue and ERD; the databases of the four `apps/*` services and the cluster-level storage roles, backups and standby are out of scope. It is the High-Level Design data view the PLATFORM project holds, aligned to the artefact standard of `docs/SPEC_V2.md` \u00a78.1 and the T9 architecture plan, and every table fact below is derived by replaying the migrations rather than typed from memory.\n\n## Aggregates, tables and actions\n\nThe record is modelled in \u00a73 (conceptual entities and bounded contexts), \u00a74 (logical tables, keys, tenancy and relationships) and \u00a710 (the generated physical catalogue). The catalogue `docs/design/architecture/data-entities.json` carries one entry per current table with its bounded context, creating migration, tenancy state, lifecycle note, core flag and foreign-key relationships. Writes happen only through the registered action envelope, not through SQL joins across services; `event` is the transactional outbox and the only fan-out source. The table set, row-level-security state and foreign keys are derived from the migrations by `scripts/check-data-architecture.py`, so the picture and the record cannot disagree.\n\n## Decisions\n\nThe architecture fixes four data principles in \u00a72 and their consequence in the invariants of \u00a77. P1 makes one database and one user per service, born-locked, with exchange by typed action and never by join. P2 makes tenant isolation a database policy: every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy on `app_current_tenant()`, and a table without a tenant column is a named global in the catalogue's `tenancy_allowlist` with its reason. P3 makes identity and concurrency explicit through `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`. P4 makes the outbox the only fan-out source. Identity, retention, lineage and the external-store boundary are recorded in \u00a75, \u00a76, \u00a78 and \u00a711.\n\n## Acceptance\n\nA schema change enters only as a new `migrations/*.sql` file, and `python3 -I scripts/check-data-architecture.py --check` derives the new physical table set and fails unless the catalogue documents every table with a context, a tenancy state and a lifecycle note. The `--write` mode merges the derived facts into `data-entities.json`, preserving every authored field, and regenerates the physical catalogue and the ERD. The gate runs in `scripts/ci/design-pack.sh` and in the required `delivery-governance` CI job, which fails the `checks` context even on a docs-only pull request, so an architecture or data change cannot merge around it; the PR template's data-impact row and the Definition of Done make the update part of the unit's evidence.\n\n## Architecture artefacts\n\nThe live record attaches this document as the `document_id` of the draft diagram artefact `01a2317b-bf99-7485-b256-1d2cd45e97bc` (\"Logical Data Diagram \u2014 conveyor's canonical data architecture\", artifact_kind diagram, phase c, plateau hld, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`). Supporting artefacts are the authored catalogue `docs/design/architecture/data-entities.json`, the derived snapshot `docs/design/data/architecture.json` (which is generated and never hand-edited), the generated physical catalogue and ERD, and the PLATFORM architecture design `01a2759a-559c-75e7-b4ee-31aa95a49741`; it sits under the Phase C artefact set of the T9 architecture capability and the PLATFORM project.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:11.962917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-60be-7266-beff-d6c9e7722589",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "document_id": "01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c"
    },
    "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
    "size_bytes": 37340
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 37340,
  "status": "active",
  "title": "conveyor \u2014 the canonical data architecture (Phase C, HLD)",
  "unit": null,
  "updated_at": "2026-12-15T18:39:11.962917Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# Data architecture \u2014 the conveyor record\n\nThe conveyor record is one Postgres database owned by the conveyor server. It is born-locked: every\nservice keeps its own database and its own user, and no service reaches into another's tables. This\ndocument is the TOGAF Phase C data architecture for that record \u2014 its principles, its conceptual and\nlogical model, its tenancy boundary, its lifecycle and its invariants. The machine-readable\ncatalogue is `data-entities.json`; the physical table list below and the canonical ERD are generated\nfrom it, so the picture and the record cannot disagree.\n\n## 1. Scope and sources\n\n| In scope | Out of scope |\n|---|---|\n| The tables created by the root `migrations/*.sql` \u2014 the conveyor record DB | The four `apps/*` services' own databases (the research, licensing, inference-router and scientific stores); see \u00a711 |\n| The catalogue `docs/design/architecture/data-entities.json` | The published snapshot `docs/design/data/architecture.json`, which is generated from the live record and must never be hand-edited |\n| The generated physical catalogue and ERD | Cluster-level storage (Postgres roles, backups, the standby); that is the estate's data runbook, not this record's model |\n\nSources: `docs/SPEC_V2.md` \u00a78.1 (the artefact standard's Phase C data set), the T9 architecture\nplan's artefact standard, and the migrations themselves \u2014 every table fact in this document is\nderived by replaying those files, never typed from memory.\n\nThe catalogue is `docs/design/architecture/data-entities.json`: one entry per current table carrying\nits bounded `context`, its `created_in` migration, its `tenancy` state, its `lifecycle` note, whether\nit is a `core` entity, and its foreign-key `relationships`. `scripts/check-data-architecture.py`\nderives the physical half (the table set, the RLS state, the foreign keys) from the migrations and\nrefuses any disagreement; the authored half is what the SQL cannot say.\n\n## 2. Data principles\n\n- **P1 \u2014 One record database, born-locked.** Every service owns exactly one database and one user.\n  A delivery service never reuses another's credentials and never queries another's tables. Exchange\n  is by typed action, not by join.\n- **P2 \u2014 Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table\n  enables and forces row-level security with a `tenant_isolation` policy keyed on\n  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the\n  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.\n- **P3 \u2014 Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),\n  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a\n  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`\n  and no `version`.\n- **P4 \u2014 The outbox is the only fan-out source.** `event` is the transactional outbox: a state\n  change and its event commit together, and every consumer reads the outbox rather than another\n  domain's tables.\n- **P5 \u2014 Append-only facts are told apart from mutable aggregates.** The catalogue's `lifecycle`\n  column records which shape a table has, derived from its columns: `deleted_at` is a soft delete,\n  `updated_at` is an in-place mutable aggregate, `created_at` alone is append-only, and a table with\n  none of them is mutable without history.\n- **P6 \u2014 Generated artefacts are never hand-edited.** The physical catalogue section of this\n  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.\n  The same rule applies to the published design snapshot, which only the publisher writes.\n\n## 3. The conceptual model\n\n### 3.1 Tenancy and identity\n\n`tenant` is the scoping root: its id is the key every scoped row carries. `app_user` is a **global**\nidentity (a person, an agent or a service), deliberately not tenant-scoped; `membership` joins a\nuser to a tenant and is the row that scopes them. `platform_admin` is a platform-level operator\ngrant, also global. `invite` and `tenant_role_scope` carry onboarding and role scope; `secret` holds\nwrite-only credentials; `host_registry` names the hosts an action may reach (a name a caller can\nuse, never an address a caller can supply).\n\n### 3.2 Programme and delivery\n\nThe delivery spine is `programme` \u2192 `programme_tranche` \u2192 `project` \u2192 `development_project`. A\ntranche review is a `programme_tranche_review`; baselines are `programme_baseline` and\n`project_baseline`; dependencies are `project_dependency`; the register is `project_register_item`.\nThe work breakdown is `wbs_node`, and a unit's proof policy is `proof_policy` with its certificate\n`proof`. `repository` and `project_repository` bind the delivery to its source; `stakeholder_profile`\nis the MSP stakeholder analysis, distinct from `project_stakeholder` (who is involved). `lesson` is\nthe lessons register.\n\n### 3.3 Architecture\n\nThe ADM record is `artifact_type` (the seeded standard), `adm_profile` (the tailored phase/plateau\nrequirement set), `architecture_artifact` with its entries and links, `architecture_contract`,\n`architecture_compliance_review`, `architecture_waiver` and `architecture_maturity`. Models are\n`model`, `model_element`, `model_relationship`, `model_validation_run` and `model_view`; a view's\nconnectors are `view_connection`/`view_object`. `governed_asset` holds requirements, principles and\nADRs under one lifecycle; `revision` is their one history table; `principle_conflict`,\n`quality_evaluation`, `governance_body` and `trace_link` complete the governance web.\n\n### 3.4 Work and execution\n\nA `board` holds `list`s; a `list` holds `card`s of a `card_type`, with labels and custom fields. The\n`card_ledger` is the append-only transition record. Execution is `run` \u2192 `run_step`, against a\n`process` \u2192 `process_step`; `workflow` names the run's workflow. `task`/`task_list` are the\nlightweight checklist; `conversation`/`conversation_turn` hold the interaction with the copilot.\n\n### 3.5 Governance and decisions\n\n`approval` is the gate; `approval_decision` is one person's decision on it; `approval_policy` sets\nthe gate rules. `decision` is the decision ladder's record, with option sets and policy refinements;\n`gate_refusal` records a refused gate. The approval ladder is the only route to a state transition.\n\n### 3.6 Knowledge and procedures\n\n`document` is the authored content attached to cards, projects and artefacts. `authoring_asset` and\n`authoring_intake` carry the authoring pipeline; `knowledge_retrieval` records what was retrieved.\n`procedure` is the SOP a step is judged against \u2014 distinct from `process`, the ordered work a card\nexecutes.\n\n### 3.7 Benefits\n\n`benefit_profile` defines a benefit; `benefit_link` maps it to the delivery that realises it;\n`benefit_measurement` records a measured value against a baseline and target; `benefit_transition`\nrecords the move between measured states.\n\n### 3.8 Inference and tools\n\n`tenant_inference_endpoint` and `laya_inference_config` bind a tenant's model route; `inference_call`\nrecords one routed call. The prompt registry is `prompt` (with its audits and sections); the tool\nestate is `tool`/`toolkit`/`tool_source`/`tool_binding`, and `tool_call` is the broker's ledger entry\nfor one call. `runner_run`/`runner_artefact` record the executor; `capability` with its agent,\nknowledge and relation rows is the configured agent capability.\n\n### 3.9 Improvement and evaluation\n\n`kata` is one improvement cycle, with adoption, candidate, get, measurement, propagation and revert\nrows. `eval` is the evaluation suite: cases, runs, results, grades, metrics, traces and versions.\n`benchmark_*` holds the benchmark suites, cases, instances and runs.\n\n### 3.10 Operations and licensing\n\n`andon_state` is the flow-protection signal; `coach_interruption` and `coach_remedy` are the coach's\nrecords; `feedback` is the feedback intake; `metric_threshold` and `metric_reconciliation` are the\nmeasured-level thresholds and the reconciliation record. `app_licence` and `commercial_price` are the\nlicensing and commercial records.\n\n## 4. The logical model\n\n### 4.1 Keys, scope and versioning\n\n- Every table has a `uuidv7()` primary key unless it is a natural-key table (`tenant.slug`,\n  `artifact_type.key`, `commercial_price.model`).\n- A tenant-scoped row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`, and the RLS\n  policy enforces it. The catalogue's `tenancy` column is the per-table truth.\n- A mutable aggregate carries `version bigint` and is updated with an `If-Match` check; an\n  append-only fact carries `created_at` only (and is never updated in place).\n- A foreign key is the relationship of record: the catalogue's `relationships` are the actual\n  `REFERENCES` edges, resolved through renames, with dropped tables removed.\n\n### 4.2 Cardinalities the schema enforces\n\n- One membership per (tenant, user); one platform-admin grant per user.\n- One published `process` per (tenant, card type, key): the partial unique index is the invariant,\n  not a handler check.\n- One live root `run` per card; one live child run per (parent run, step); run depth is capped at 3.\n- One live `schedule` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or\n  running is a no-op, never a second worker.\n- One governance body membership per (tenant, body, user); one approval decision per gate and user.\n- A `card` may name a parent card; a `wbs_node` may name a parent node; an `architecture_artifact`\n  may supersede another of the same key. These self-references are parent/supersession edges, not\n  second entities, and the ERD draws them as notes rather than loops.\n\n### 4.3 The core ERD\n\n`diagrams/er-canonical.mmd` is generated from the catalogue's `core` entities and their foreign\nkeys. The ERD is the readable backbone \u2014 tenancy, the delivery hierarchy, the work and execution\nmodel, the architecture record, governance, benefits, the tool ledger \u2014 not every table; the full\ntable graph is the catalogue's `relationships` field. It is rendered to light and dark\nSVGs by `docs/design/scripts/build-architecture-diagrams.sh` and shown on the architecture page.\n\n### 4.4 Ownership: the bounded contexts\n\nEach table belongs to exactly one bounded context; the catalogue is grouped by it.\n\n| Context | Owns |\n|---|---|\n| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder |\n| `architecture` | ADM artefacts, models, governance, requirements and their revisions |\n| `delivery` | Programme, tranche, project and unit delivery records |\n| `organisation` | Jobs, departments, positions, authority and decision forums |\n| `work` | Boards, cards, runs, processes and conversations |\n| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval |\n| `inference` | Model providers, prompts, tools, runners and agent capabilities |\n| `benefits` | Benefit profiles, links, measurements and transitions |\n| `kata` | Continuous-improvement cycles and their measurements |\n| `operations` | Andon, coaching, feedback and operational metrics |\n| `benchmark` | Benchmark suites, cases and runs |\n| `eval` | Evaluation cases, runs, grades and traces |\n| `licensing` | App licences and commercial pricing |\n\n## 5. Tenancy and the RLS boundary\n\nEvery tenant-scoped table in the record runs `ALTER TABLE \u2026 ENABLE ROW LEVEL SECURITY` and\n`ALTER TABLE \u2026 FORCE ROW LEVEL SECURITY` with one `tenant_isolation` policy; `FORCE` matters because\nthe table owner is then subject to the policy too. A migration that backfills across tenants\ntemporarily uses `NO FORCE` and restores `FORCE`, the pattern the Phase C artefact seed follows.\n\nFive tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with the\nreason: `tenant` (the root itself \u2014 its id is the scoping key), `app_user` (a global identity; the\ntenant scope is carried by `membership`), `platform_admin` (a platform operator grant),\n`host_registry` (the estate host registry) and `commercial_price` (a global price list). The gate\nrefuses a table with no RLS statement and no reason, and refuses an allowlisted table that does carry\nRLS \u2014 so the boundary cannot drift in either direction.\n\n## 6. Lifecycle, retention and deletion\n\nThe catalogue's `lifecycle` column is the per-table truth, derived from the columns:\n\n| Shape | Derived from | Consequence |\n|---|---|---|\n| Soft delete | `deleted_at` | The row remains; readers filter it out |\n| Mutable aggregate | `updated_at` | In-place update with `version` and `If-Match` |\n| Append-only fact | `created_at` only | Never updated in place; history is the rows |\n| Mutable, no history | neither | A configuration or join row |\n\nRetention follows the record's purpose: `revision` is the single history table for governed assets,\nand a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and\n`event` are the append-only evidence trail and are retained; `message` is written once per send and\nnever edited. A table that needs a different retention is a catalogue `lifecycle`/`notes` change and\na migration, not a query-time convention.\n\n## 7. Invariants the schema holds\n\n- A state transition passes through a gate: `decision` and `approval` are the only route, and the\n  dual-control rule refuses the same person satisfying both sides of a governed asset's approval.\n- An approved `architecture_artifact` that is a diagram carries a document and a viewpoint; a\n  catalogue carries entries (the Phase C completeness gate added with the artefact standard).\n- The outbox `event` is the only fan-out; a consumer that queries another domain's tables is a\n  defect, not an optimisation.\n- Migrations are forward-only: a schema change is a new numbered file, and the migration ledger is\n  checked before every push.\n\n## 8. Lineage and provenance\n\nThe record carries its own evidence chain: `card_ledger` (card transitions), `decision` and\n`approval` (the ladder), `run`/`run_step` and `tool_call` (execution and broker calls), `revision`\n(governed-asset history), `audit_event` (control-plane actions), `eval_trace` (evaluation) and\n`event` (the outbox). `trace_link` is the one many-to-many across governed assets, cards and model\nelements. A provenance question is answered by joining those ledgers, never by a second shadow\nhistory.\n\n## 9. The canonical ERD\n\nThe ERD below is generated from the catalogue's core entities and foreign keys. The source is\n`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by\n`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The\ndiagram changes only when the catalogue's core set or the migrations' foreign keys change.\n\n## 10. Physical catalogue (generated)\n\n<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->\n\n179 tables in 13 bounded contexts; 28 core entities.\n\n| Table | Context | Tenancy | Lifecycle | Created in |\n|---|---|---|---|---|\n| `adm_profile` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_entry` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_link` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_compliance_review` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_contract` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_maturity` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_skill_assessment` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_waiver` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `artifact_type` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governance_body` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governed_asset` | architecture | force | mutable (updated in place) | `0002_domain.sql` |\n| `model` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_element` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_relationship` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_validation_run` | architecture | force | append-only (created, never updated) | `0009_s08_models.sql` |\n| `model_view` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `principle_conflict` | architecture | force | mutable (updated in place) | `0007_requirements.sql` |\n| `quality_evaluation` | architecture | force | append-only (created, never updated) | `0007_requirements.sql` |\n| `revision` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `trace_link` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `view_connection` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `view_object` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `benchmark_case` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_instance` | benchmark | force | append-only (created, never updated) | `0025_s17_benchmark.sql` |\n| `benchmark_run` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_suite` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benefit_link` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_measurement` | benefits | force | mutable | `0089_benefit_measurement.sql` |\n| `benefit_profile` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_transition` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `development_closure` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `development_project` | delivery | force | mutable (updated in place) | `0068_development_project.sql` |\n| `development_step` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `lesson` | delivery | force | mutable (updated in place) | `0056_cadence_tranche.sql` |\n| `programme` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `programme_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_cadence` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_demo_credit` | delivery | force | mutable | `0056_cadence_tranche.sql` |\n| `programme_tranche` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_tranche_review` | delivery | force | mutable | `0051_tranche_review.sql` |\n| `project` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `project_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_dependency` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_register_item` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_repository` | delivery | force | append-only (created, never updated) | `0013_documents.sql` |\n| `project_request` | delivery | force | mutable (updated in place) | `0007_requirements.sql` |\n| `project_stakeholder` | delivery | force | mutable (updated in place) | `0008_s08_portfolio.sql` |\n| `proof` | delivery | force | append-only (created, never updated) | `0076_lean_proof.sql` |\n| `proof_policy` | delivery | force | mutable (updated in place) | `0081_unit_proof_policy.sql` |\n| `repository` | delivery | force | mutable (updated in place) | `0013_documents.sql` |\n| `stakeholder_profile` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `wbs_node` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `work_package_spec` | delivery | force | mutable (updated in place) | `0112_work_package_spec.sql` |\n| `eval` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_attempt_error` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_audit` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_audit_finding` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_case` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_case_result` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_climb` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_grade` | eval | force | mutable (updated in place) | `0036_s19_output_grade.sql` |\n| `eval_metric` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_run` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_trace` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_version` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `capability` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_agent` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_knowledge` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_relation` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `inference_call` | inference | force | append-only (created, never updated) | `0024_s16_inference_audit.sql` |\n| `laya_inference_config` | inference | force | mutable (updated in place) | `0040_organisation.sql` |\n| `prompt` | inference | force | mutable (updated in place) | `0030_prompt_catalogue.sql` |\n| `prompt_audit` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_audit_finding` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_section` | inference | force | append-only (created, never updated) | `0030_prompt_catalogue.sql` |\n| `runner_artefact` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `runner_run` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `tenant_inference_endpoint` | inference | force | mutable (updated in place) | `0043_tenant_inference_endpoint.sql` |\n| `tool` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_binding` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_call` | inference | force | append-only (created, never updated) | `0055_tool_platform.sql` |\n| `tool_promotion` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `tool_source` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `toolkit` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `work_package_memory` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `kata` | kata | force | mutable (updated in place) | `0066_kata.sql` |\n| `kata_adoption` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `kata_candidate` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_get` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_measurement` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_propagation` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_revert` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `authoring_asset` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `authoring_intake` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `document` | knowledge | force | mutable (updated in place) | `0013_documents.sql` |\n| `knowledge_retrieval` | knowledge | force | append-only (created, never updated) | `0104_knowledge_retrieval_ledger.sql` |\n| `procedure` | knowledge | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `app_licence` | licensing | force | mutable (updated in place) | `0001_platform.sql` |\n| `commercial_price` | licensing | none | mutable (updated in place) | `0045_commercial_price.sql` |\n| `andon_state` | operations | force | mutable (updated in place) | `0002_domain.sql` |\n| `coach_interruption` | operations | force | mutable (updated in place) | `0057_coach.sql` |\n| `coach_remedy` | operations | force | append-only (created, never updated) | `0057_coach.sql` |\n| `feedback` | operations | force | mutable (updated in place) | `0080_feedback.sql` |\n| `metric_reconciliation` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `metric_threshold` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `department` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `industry` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `job_authority` | organisation | force | mutable (updated in place) | `0095_job_authority.sql` |\n| `job_binding` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_catalogue` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_department` | organisation | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `job_release` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `meeting` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_agenda_item` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_attendance` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_position` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_type` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `organisation_layer` | organisation | force | mutable (updated in place) | `0074_organisation_layers.sql` |\n| `organisation_layer_setting` | organisation | force | mutable (updated in place) | `0109_release_layers.sql` |\n| `position` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_authority` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_delegation` | organisation | force | append-only (created, never updated) | `0119_organisation_position.sql` |\n| `action_invocation` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `action_registry` | spine | force | mutable (updated in place) | `0003_action_registry.sql` |\n| `app_user` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `approval` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `approval_decision` | spine | force | append-only (created, never updated) | `0002_domain.sql` |\n| `approval_policy` | spine | force | mutable (updated in place) | `0050_approval_policies.sql` |\n| `async_invocation` | spine | force | mutable (updated in place) | `0063_async_invocation.sql` |\n| `audit_event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `catalogue_entry` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `channel_action_grant` | spine | force | mutable (updated in place) | `0038_s06d_connector_standard.sql` |\n| `channel_binding` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `channel_preference` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `decision` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_option` | spine | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `decision_option_entry` | spine | force | append-only (created, never updated) | `0071_ladder_option_sets.sql` |\n| `decision_option_refinement` | spine | force | mutable (updated in place) | `0103_ladder_option_set_union.sql` |\n| `decision_option_set` | spine | force | mutable (updated in place) | `0071_ladder_option_sets.sql` |\n| `decision_policy` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_policy_refinement` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `delivery` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `gate_refusal` | spine | force | append-only (created, never updated) | `0105_gate_refusal_ledger.sql` |\n| `host_registry` | spine | none | mutable (updated in place) | `0048_host_registry.sql` |\n| `idempotency_key` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `interaction_dispatch` | spine | force | append-only (created, never updated) | `0038_s06d_connector_standard.sql` |\n| `invite` | spine | force | append-only (created, never updated) | `0028_rbac_provisioning.sql` |\n| `membership` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `message` | spine | force | append-only (created, never updated) | `0005_control_plane.sql` |\n| `platform_admin` | spine | none | mutable | `0028_rbac_provisioning.sql` |\n| `schedule` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `secret` | spine | force | mutable (updated in place) | `0013_documents.sql` |\n| `tenant` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `tenant_role_scope` | spine | force | mutable (updated in place) | `0028_rbac_provisioning.sql` |\n| `webhook_subscription` | spine | force | mutable (updated in place) | `0004_board.sql` |\n| `board` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `board_membership` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `card` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `card_label` | work | force | append-only (created, never updated) | `0004_board.sql` |\n| `card_ledger` | work | force | append-only (created, never updated) | `0053_card_ledger.sql` |\n| `card_type` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `comment` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `conversation` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `conversation_turn` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `custom_field` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `custom_field_value` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `label` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `list` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `process` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `process_map` | work | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `process_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `run` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `run_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `task` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `task_list` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `workflow` | work | force | mutable (updated in place) | `0019_s13_workflow.sql` |\n\n<!-- END GENERATED: physical-catalogue -->\n\n## 11. External stores (the dissemination view)\n\nThe four applications under `apps/` keep their own databases and their own migrations: the research\nservice, the licensing service, the inference router and the scientific client. They are outside\nthis catalogue by design \u2014 the record DB never joins across them. The conveyor reaches each through\nits typed actions; a data-dissemination view that needs their rows is a Phase C artefact for that\nproject, not a table in this record.\n\n## 12. How this stays true\n\n1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`\n   derives the new table set and fails unless the catalogue documents it, with a context, a tenancy\n   state and a lifecycle note.\n2. `--write` merges the derived facts into `data-entities.json`, preserving every authored field,\n   then regenerates the physical catalogue above and the ERD.\n3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the required\n   `delivery-governance` CI job, which fails the `checks` context \u2014 including on a docs-only PR, so\n   an architecture change cannot merge around it.\n4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the\n   update part of the unit's evidence, not a follow-up.\n\n## Context and boundary\n\nThis document is the TOGAF Phase C data architecture for the conveyor record database, one Postgres database owned by the conveyor server and born-locked to its own user. Its boundary is the tables created by the root `migrations/*.sql`, the authored catalogue `docs/design/architecture/data-entities.json`, and the generated physical catalogue and ERD; the databases of the four `apps/*` services and the cluster-level storage roles, backups and standby are out of scope. It is the High-Level Design data view the PLATFORM project holds, aligned to the artefact standard of `docs/SPEC_V2.md` \u00a78.1 and the T9 architecture plan, and every table fact below is derived by replaying the migrations rather than typed from memory.\n\n## Aggregates, tables and actions\n\nThe record is modelled in \u00a73 (conceptual entities and bounded contexts), \u00a74 (logical tables, keys, tenancy and relationships) and \u00a710 (the generated physical catalogue). The catalogue `docs/design/architecture/data-entities.json` carries one entry per current table with its bounded context, creating migration, tenancy state, lifecycle note, core flag and foreign-key relationships. Writes happen only through the registered action envelope, not through SQL joins across services; `event` is the transactional outbox and the only fan-out source. The table set, row-level-security state and foreign keys are derived from the migrations by `scripts/check-data-architecture.py`, so the picture and the record cannot disagree.\n\n## Decisions\n\nThe architecture fixes four data principles in \u00a72 and their consequence in the invariants of \u00a77. P1 makes one database and one user per service, born-locked, with exchange by typed action and never by join. P2 makes tenant isolation a database policy: every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy on `app_current_tenant()`, and a table without a tenant column is a named global in the catalogue's `tenancy_allowlist` with its reason. P3 makes identity and concurrency explicit through `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`. P4 makes the outbox the only fan-out source. Identity, retention, lineage and the external-store boundary are recorded in \u00a75, \u00a76, \u00a78 and \u00a711.\n\n## Acceptance\n\nA schema change enters only as a new `migrations/*.sql` file, and `python3 -I scripts/check-data-architecture.py --check` derives the new physical table set and fails unless the catalogue documents every table with a context, a tenancy state and a lifecycle note. The `--write` mode merges the derived facts into `data-entities.json`, preserving every authored field, and regenerates the physical catalogue and the ERD. The gate runs in `scripts/ci/design-pack.sh` and in the required `delivery-governance` CI job, which fails the `checks` context even on a docs-only pull request, so an architecture or data change cannot merge around it; the PR template's data-impact row and the Definition of Done make the update part of the unit's evidence.\n\n## Architecture artefacts\n\nThe live record attaches this document as the `document_id` of the draft diagram artefact `01a2317b-bf99-7485-b256-1d2cd45e97bc` (\"Logical Data Diagram \u2014 conveyor's canonical data architecture\", artifact_kind diagram, phase c, plateau hld, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`). Supporting artefacts are the authored catalogue `docs/design/architecture/data-entities.json`, the derived snapshot `docs/design/data/architecture.json` (which is generated and never hand-edited), the generated physical catalogue and ERD, and the PLATFORM architecture design `01a2759a-559c-75e7-b4ee-31aa95a49741`; it sits under the Phase C artefact set of the T9 architecture capability and the PLATFORM project.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:11.962917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-60be-7266-beff-d6c9e7722589",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "document_id": "01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c"
    },
    "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
    "size_bytes": 37340
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:16.892725Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 37340,
  "status": "active",
  "title": "conveyor \u2014 the canonical data architecture (Phase C, HLD)",
  "unit": null,
  "updated_at": "2026-12-15T18:39:16.892725Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# Data architecture \u2014 the conveyor record\n\nThe conveyor record is one Postgres database owned by the conveyor server. It is born-locked: every\nservice keeps its own database and its own user, and no service reaches into another's tables. This\ndocument is the TOGAF Phase C data architecture for that record \u2014 its principles, its conceptual and\nlogical model, its tenancy boundary, its lifecycle and its invariants. The machine-readable\ncatalogue is `data-entities.json`; the physical table list below and the canonical ERD are generated\nfrom it, so the picture and the record cannot disagree.\n\n## 1. Scope and sources\n\n| In scope | Out of scope |\n|---|---|\n| The tables created by the root `migrations/*.sql` \u2014 the conveyor record DB | The four `apps/*` services' own databases (the research, licensing, inference-router and scientific stores); see \u00a711 |\n| The catalogue `docs/design/architecture/data-entities.json` | The published snapshot `docs/design/data/architecture.json`, which is generated from the live record and must never be hand-edited |\n| The generated physical catalogue and ERD | Cluster-level storage (Postgres roles, backups, the standby); that is the estate's data runbook, not this record's model |\n\nSources: `docs/SPEC_V2.md` \u00a78.1 (the artefact standard's Phase C data set), the T9 architecture\nplan's artefact standard, and the migrations themselves \u2014 every table fact in this document is\nderived by replaying those files, never typed from memory.\n\nThe catalogue is `docs/design/architecture/data-entities.json`: one entry per current table carrying\nits bounded `context`, its `created_in` migration, its `tenancy` state, its `lifecycle` note, whether\nit is a `core` entity, and its foreign-key `relationships`. `scripts/check-data-architecture.py`\nderives the physical half (the table set, the RLS state, the foreign keys) from the migrations and\nrefuses any disagreement; the authored half is what the SQL cannot say.\n\n## 2. Data principles\n\n- **P1 \u2014 One record database, born-locked.** Every service owns exactly one database and one user.\n  A delivery service never reuses another's credentials and never queries another's tables. Exchange\n  is by typed action, not by join.\n- **P2 \u2014 Tenant isolation is a database policy, not a query convention.** Every tenant-scoped table\n  enables and forces row-level security with a `tenant_isolation` policy keyed on\n  `app_current_tenant()`. A table without a tenant column is a deliberate global, named in the\n  catalogue's `tenancy_allowlist` with its reason; the gate refuses an un-explained table.\n- **P3 \u2014 Identity and concurrency are explicit.** Rows carry `uuidv7()` primary keys (time-ordered),\n  natural keys where the domain has one (`tenant.slug`, `project.key`, `programme.key`), and a\n  `version` column on mutable aggregates for `If-Match`. An append-only fact carries `created_at`\n  and no `version`.\n- **P4 \u2014 The outbox is the only fan-out source.** `event` is the transactional outbox: a state\n  change and its event commit together, and every consumer reads the outbox rather than another\n  domain's tables.\n- **P5 \u2014 Append-only facts are told apart from mutable aggregates.** The catalogue's `lifecycle`\n  column records which shape a table has, derived from its columns: `deleted_at` is a soft delete,\n  `updated_at` is an in-place mutable aggregate, `created_at` alone is append-only, and a table with\n  none of them is mutable without history.\n- **P6 \u2014 Generated artefacts are never hand-edited.** The physical catalogue section of this\n  document and `diagrams/er-canonical.mmd` are written by `--write`; a hand edit fails `--check`.\n  The same rule applies to the published design snapshot, which only the publisher writes.\n\n## 3. The conceptual model\n\n### 3.1 Tenancy and identity\n\n`tenant` is the scoping root: its id is the key every scoped row carries. `app_user` is a **global**\nidentity (a person, an agent or a service), deliberately not tenant-scoped; `membership` joins a\nuser to a tenant and is the row that scopes them. `platform_admin` is a platform-level operator\ngrant, also global. `invite` and `tenant_role_scope` carry onboarding and role scope; `secret` holds\nwrite-only credentials; `host_registry` names the hosts an action may reach (a name a caller can\nuse, never an address a caller can supply).\n\n### 3.2 Programme and delivery\n\nThe delivery spine is `programme` \u2192 `programme_tranche` \u2192 `project` \u2192 `development_project`. A\ntranche review is a `programme_tranche_review`; baselines are `programme_baseline` and\n`project_baseline`; dependencies are `project_dependency`; the register is `project_register_item`.\nThe work breakdown is `wbs_node`, and a unit's proof policy is `proof_policy` with its certificate\n`proof`. `repository` and `project_repository` bind the delivery to its source; `stakeholder_profile`\nis the MSP stakeholder analysis, distinct from `project_stakeholder` (who is involved). `lesson` is\nthe lessons register.\n\n### 3.3 Architecture\n\nThe ADM record is `artifact_type` (the seeded standard), `adm_profile` (the tailored phase/plateau\nrequirement set), `architecture_artifact` with its entries and links, `architecture_contract`,\n`architecture_compliance_review`, `architecture_waiver` and `architecture_maturity`. Models are\n`model`, `model_element`, `model_relationship`, `model_validation_run` and `model_view`; a view's\nconnectors are `view_connection`/`view_object`. `governed_asset` holds requirements, principles and\nADRs under one lifecycle; `revision` is their one history table; `principle_conflict`,\n`quality_evaluation`, `governance_body` and `trace_link` complete the governance web.\n\n### 3.4 Work and execution\n\nA `board` holds `list`s; a `list` holds `card`s of a `card_type`, with labels and custom fields. The\n`card_ledger` is the append-only transition record. Execution is `run` \u2192 `run_step`, against a\n`process` \u2192 `process_step`; `workflow` names the run's workflow. `task`/`task_list` are the\nlightweight checklist; `conversation`/`conversation_turn` hold the interaction with the copilot.\n\n### 3.5 Governance and decisions\n\n`approval` is the gate; `approval_decision` is one person's decision on it; `approval_policy` sets\nthe gate rules. `decision` is the decision ladder's record, with option sets and policy refinements;\n`gate_refusal` records a refused gate. The approval ladder is the only route to a state transition.\n\n### 3.6 Knowledge and procedures\n\n`document` is the authored content attached to cards, projects and artefacts. `authoring_asset` and\n`authoring_intake` carry the authoring pipeline; `knowledge_retrieval` records what was retrieved.\n`procedure` is the SOP a step is judged against \u2014 distinct from `process`, the ordered work a card\nexecutes.\n\n### 3.7 Benefits\n\n`benefit_profile` defines a benefit; `benefit_link` maps it to the delivery that realises it;\n`benefit_measurement` records a measured value against a baseline and target; `benefit_transition`\nrecords the move between measured states.\n\n### 3.8 Inference and tools\n\n`tenant_inference_endpoint` and `laya_inference_config` bind a tenant's model route; `inference_call`\nrecords one routed call. The prompt registry is `prompt` (with its audits and sections); the tool\nestate is `tool`/`toolkit`/`tool_source`/`tool_binding`, and `tool_call` is the broker's ledger entry\nfor one call. `runner_run`/`runner_artefact` record the executor; `capability` with its agent,\nknowledge and relation rows is the configured agent capability.\n\n### 3.9 Improvement and evaluation\n\n`kata` is one improvement cycle, with adoption, candidate, get, measurement, propagation and revert\nrows. `eval` is the evaluation suite: cases, runs, results, grades, metrics, traces and versions.\n`benchmark_*` holds the benchmark suites, cases, instances and runs.\n\n### 3.10 Operations and licensing\n\n`andon_state` is the flow-protection signal; `coach_interruption` and `coach_remedy` are the coach's\nrecords; `feedback` is the feedback intake; `metric_threshold` and `metric_reconciliation` are the\nmeasured-level thresholds and the reconciliation record. `app_licence` and `commercial_price` are the\nlicensing and commercial records.\n\n## 4. The logical model\n\n### 4.1 Keys, scope and versioning\n\n- Every table has a `uuidv7()` primary key unless it is a natural-key table (`tenant.slug`,\n  `artifact_type.key`, `commercial_price.model`).\n- A tenant-scoped row carries `tenant_id uuid NOT NULL DEFAULT app_current_tenant()`, and the RLS\n  policy enforces it. The catalogue's `tenancy` column is the per-table truth.\n- A mutable aggregate carries `version bigint` and is updated with an `If-Match` check; an\n  append-only fact carries `created_at` only (and is never updated in place).\n- A foreign key is the relationship of record: the catalogue's `relationships` are the actual\n  `REFERENCES` edges, resolved through renames, with dropped tables removed.\n\n### 4.2 Cardinalities the schema enforces\n\n- One membership per (tenant, user); one platform-admin grant per user.\n- One published `process` per (tenant, card type, key): the partial unique index is the invariant,\n  not a handler check.\n- One live root `run` per card; one live child run per (parent run, step); run depth is capped at 3.\n- One live `schedule` row per (tenant, kind, dedupe_key): a re-enqueue while one is pending or\n  running is a no-op, never a second worker.\n- One governance body membership per (tenant, body, user); one approval decision per gate and user.\n- A `card` may name a parent card; a `wbs_node` may name a parent node; an `architecture_artifact`\n  may supersede another of the same key. These self-references are parent/supersession edges, not\n  second entities, and the ERD draws them as notes rather than loops.\n\n### 4.3 The core ERD\n\n`diagrams/er-canonical.mmd` is generated from the catalogue's `core` entities and their foreign\nkeys. The ERD is the readable backbone \u2014 tenancy, the delivery hierarchy, the work and execution\nmodel, the architecture record, governance, benefits, the tool ledger \u2014 not every table; the full\ntable graph is the catalogue's `relationships` field. It is rendered to light and dark\nSVGs by `docs/design/scripts/build-architecture-diagrams.sh` and shown on the architecture page.\n\n### 4.4 Ownership: the bounded contexts\n\nEach table belongs to exactly one bounded context; the catalogue is grouped by it.\n\n| Context | Owns |\n|---|---|\n| `spine` | Tenancy, identity, the control plane, messaging and the approval ladder |\n| `architecture` | ADM artefacts, models, governance, requirements and their revisions |\n| `delivery` | Programme, tranche, project and unit delivery records |\n| `organisation` | Jobs, departments, positions, authority and decision forums |\n| `work` | Boards, cards, runs, processes and conversations |\n| `knowledge` | Documents, authoring, procedures (SOPs) and knowledge retrieval |\n| `inference` | Model providers, prompts, tools, runners and agent capabilities |\n| `benefits` | Benefit profiles, links, measurements and transitions |\n| `kata` | Continuous-improvement cycles and their measurements |\n| `operations` | Andon, coaching, feedback and operational metrics |\n| `benchmark` | Benchmark suites, cases and runs |\n| `eval` | Evaluation cases, runs, grades and traces |\n| `licensing` | App licences and commercial pricing |\n\n## 5. Tenancy and the RLS boundary\n\nEvery tenant-scoped table in the record runs `ALTER TABLE \u2026 ENABLE ROW LEVEL SECURITY` and\n`ALTER TABLE \u2026 FORCE ROW LEVEL SECURITY` with one `tenant_isolation` policy; `FORCE` matters because\nthe table owner is then subject to the policy too. A migration that backfills across tenants\ntemporarily uses `NO FORCE` and restores `FORCE`, the pattern the Phase C artefact seed follows.\n\nFive tables are deliberately global, and the catalogue's `tenancy_allowlist` names them with the\nreason: `tenant` (the root itself \u2014 its id is the scoping key), `app_user` (a global identity; the\ntenant scope is carried by `membership`), `platform_admin` (a platform operator grant),\n`host_registry` (the estate host registry) and `commercial_price` (a global price list). The gate\nrefuses a table with no RLS statement and no reason, and refuses an allowlisted table that does carry\nRLS \u2014 so the boundary cannot drift in either direction.\n\n## 6. Lifecycle, retention and deletion\n\nThe catalogue's `lifecycle` column is the per-table truth, derived from the columns:\n\n| Shape | Derived from | Consequence |\n|---|---|---|\n| Soft delete | `deleted_at` | The row remains; readers filter it out |\n| Mutable aggregate | `updated_at` | In-place update with `version` and `If-Match` |\n| Append-only fact | `created_at` only | Never updated in place; history is the rows |\n| Mutable, no history | neither | A configuration or join row |\n\nRetention follows the record's purpose: `revision` is the single history table for governed assets,\nand a job prunes model revisions to the last 50; `card_ledger`, `tool_call`, `audit_event` and\n`event` are the append-only evidence trail and are retained; `message` is written once per send and\nnever edited. A table that needs a different retention is a catalogue `lifecycle`/`notes` change and\na migration, not a query-time convention.\n\n## 7. Invariants the schema holds\n\n- A state transition passes through a gate: `decision` and `approval` are the only route, and the\n  dual-control rule refuses the same person satisfying both sides of a governed asset's approval.\n- An approved `architecture_artifact` that is a diagram carries a document and a viewpoint; a\n  catalogue carries entries (the Phase C completeness gate added with the artefact standard).\n- The outbox `event` is the only fan-out; a consumer that queries another domain's tables is a\n  defect, not an optimisation.\n- Migrations are forward-only: a schema change is a new numbered file, and the migration ledger is\n  checked before every push.\n\n## 8. Lineage and provenance\n\nThe record carries its own evidence chain: `card_ledger` (card transitions), `decision` and\n`approval` (the ladder), `run`/`run_step` and `tool_call` (execution and broker calls), `revision`\n(governed-asset history), `audit_event` (control-plane actions), `eval_trace` (evaluation) and\n`event` (the outbox). `trace_link` is the one many-to-many across governed assets, cards and model\nelements. A provenance question is answered by joining those ledgers, never by a second shadow\nhistory.\n\n## 9. The canonical ERD\n\nThe ERD below is generated from the catalogue's core entities and foreign keys. The source is\n`diagrams/er-canonical.mmd`; the light and dark SVGs are rendered by\n`docs/design/scripts/build-architecture-diagrams.sh` and the architecture page displays them. The\ndiagram changes only when the catalogue's core set or the migrations' foreign keys change.\n\n## 10. Physical catalogue (generated)\n\n<!-- BEGIN GENERATED: physical-catalogue (scripts/check-data-architecture.py --write) -->\n\n179 tables in 13 bounded contexts; 28 core entities.\n\n| Table | Context | Tenancy | Lifecycle | Created in |\n|---|---|---|---|---|\n| `adm_profile` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_entry` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_artifact_link` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_compliance_review` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_contract` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_maturity` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_skill_assessment` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `architecture_waiver` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `artifact_type` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governance_body` | architecture | force | mutable (updated in place) | `0054_architecture.sql` |\n| `governed_asset` | architecture | force | mutable (updated in place) | `0002_domain.sql` |\n| `model` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_element` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_relationship` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `model_validation_run` | architecture | force | append-only (created, never updated) | `0009_s08_models.sql` |\n| `model_view` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `principle_conflict` | architecture | force | mutable (updated in place) | `0007_requirements.sql` |\n| `quality_evaluation` | architecture | force | append-only (created, never updated) | `0007_requirements.sql` |\n| `revision` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `trace_link` | architecture | force | append-only (created, never updated) | `0002_domain.sql` |\n| `view_connection` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `view_object` | architecture | force | mutable (updated in place) | `0009_s08_models.sql` |\n| `benchmark_case` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_instance` | benchmark | force | append-only (created, never updated) | `0025_s17_benchmark.sql` |\n| `benchmark_run` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benchmark_suite` | benchmark | force | mutable (updated in place) | `0025_s17_benchmark.sql` |\n| `benefit_link` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_measurement` | benefits | force | mutable | `0089_benefit_measurement.sql` |\n| `benefit_profile` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `benefit_transition` | benefits | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `development_closure` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `development_project` | delivery | force | mutable (updated in place) | `0068_development_project.sql` |\n| `development_step` | delivery | force | append-only (created, never updated) | `0068_development_project.sql` |\n| `lesson` | delivery | force | mutable (updated in place) | `0056_cadence_tranche.sql` |\n| `programme` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `programme_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_cadence` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_demo_credit` | delivery | force | mutable | `0056_cadence_tranche.sql` |\n| `programme_tranche` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `programme_tranche_review` | delivery | force | mutable | `0051_tranche_review.sql` |\n| `project` | delivery | force | mutable (updated in place) | `0002_domain.sql` |\n| `project_baseline` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_dependency` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_register_item` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `project_repository` | delivery | force | append-only (created, never updated) | `0013_documents.sql` |\n| `project_request` | delivery | force | mutable (updated in place) | `0007_requirements.sql` |\n| `project_stakeholder` | delivery | force | mutable (updated in place) | `0008_s08_portfolio.sql` |\n| `proof` | delivery | force | append-only (created, never updated) | `0076_lean_proof.sql` |\n| `proof_policy` | delivery | force | mutable (updated in place) | `0081_unit_proof_policy.sql` |\n| `repository` | delivery | force | mutable (updated in place) | `0013_documents.sql` |\n| `stakeholder_profile` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `wbs_node` | delivery | force | mutable (updated in place) | `0044_plan_spine.sql` |\n| `work_package_spec` | delivery | force | mutable (updated in place) | `0112_work_package_spec.sql` |\n| `eval` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_attempt_error` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_audit` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_audit_finding` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_case` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_case_result` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_climb` | eval | force | mutable (updated in place) | `0026_s19_eval.sql` |\n| `eval_grade` | eval | force | mutable (updated in place) | `0036_s19_output_grade.sql` |\n| `eval_metric` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_run` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_trace` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `eval_version` | eval | force | append-only (created, never updated) | `0026_s19_eval.sql` |\n| `capability` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_agent` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_knowledge` | inference | force | mutable (updated in place) | `0020_capability.sql` |\n| `capability_relation` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `inference_call` | inference | force | append-only (created, never updated) | `0024_s16_inference_audit.sql` |\n| `laya_inference_config` | inference | force | mutable (updated in place) | `0040_organisation.sql` |\n| `prompt` | inference | force | mutable (updated in place) | `0030_prompt_catalogue.sql` |\n| `prompt_audit` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_audit_finding` | inference | force | mutable (updated in place) | `0024_s16_inference_audit.sql` |\n| `prompt_section` | inference | force | append-only (created, never updated) | `0030_prompt_catalogue.sql` |\n| `runner_artefact` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `runner_run` | inference | force | append-only (created, never updated) | `0041_runner.sql` |\n| `tenant_inference_endpoint` | inference | force | mutable (updated in place) | `0043_tenant_inference_endpoint.sql` |\n| `tool` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_binding` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `tool_call` | inference | force | append-only (created, never updated) | `0055_tool_platform.sql` |\n| `tool_promotion` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `tool_source` | inference | force | mutable (updated in place) | `0070_tool_authoring.sql` |\n| `toolkit` | inference | force | mutable (updated in place) | `0055_tool_platform.sql` |\n| `work_package_memory` | inference | force | append-only (created, never updated) | `0020_capability.sql` |\n| `kata` | kata | force | mutable (updated in place) | `0066_kata.sql` |\n| `kata_adoption` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `kata_candidate` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_get` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_measurement` | kata | force | append-only (created, never updated) | `0066_kata.sql` |\n| `kata_propagation` | kata | force | mutable (updated in place) | `0094_kata_union.sql` |\n| `kata_revert` | kata | force | append-only (created, never updated) | `0067_kata_gate.sql` |\n| `authoring_asset` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `authoring_intake` | knowledge | force | mutable (updated in place) | `0064_authoring.sql` |\n| `document` | knowledge | force | mutable (updated in place) | `0013_documents.sql` |\n| `knowledge_retrieval` | knowledge | force | append-only (created, never updated) | `0104_knowledge_retrieval_ledger.sql` |\n| `procedure` | knowledge | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `app_licence` | licensing | force | mutable (updated in place) | `0001_platform.sql` |\n| `commercial_price` | licensing | none | mutable (updated in place) | `0045_commercial_price.sql` |\n| `andon_state` | operations | force | mutable (updated in place) | `0002_domain.sql` |\n| `coach_interruption` | operations | force | mutable (updated in place) | `0057_coach.sql` |\n| `coach_remedy` | operations | force | append-only (created, never updated) | `0057_coach.sql` |\n| `feedback` | operations | force | mutable (updated in place) | `0080_feedback.sql` |\n| `metric_reconciliation` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `metric_threshold` | operations | force | append-only (created, never updated) | `0059_metrics.sql` |\n| `department` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `industry` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job` | organisation | force | mutable (updated in place) | `0001_platform.sql` |\n| `job_authority` | organisation | force | mutable (updated in place) | `0095_job_authority.sql` |\n| `job_binding` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_catalogue` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `job_department` | organisation | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `job_release` | organisation | force | mutable (updated in place) | `0040_organisation.sql` |\n| `meeting` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_agenda_item` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_attendance` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_position` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `meeting_type` | organisation | force | mutable (updated in place) | `0065_meetings.sql` |\n| `organisation_layer` | organisation | force | mutable (updated in place) | `0074_organisation_layers.sql` |\n| `organisation_layer_setting` | organisation | force | mutable (updated in place) | `0109_release_layers.sql` |\n| `position` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_authority` | organisation | force | mutable (updated in place) | `0119_organisation_position.sql` |\n| `position_delegation` | organisation | force | append-only (created, never updated) | `0119_organisation_position.sql` |\n| `action_invocation` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `action_registry` | spine | force | mutable (updated in place) | `0003_action_registry.sql` |\n| `app_user` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `approval` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `approval_decision` | spine | force | append-only (created, never updated) | `0002_domain.sql` |\n| `approval_policy` | spine | force | mutable (updated in place) | `0050_approval_policies.sql` |\n| `async_invocation` | spine | force | mutable (updated in place) | `0063_async_invocation.sql` |\n| `audit_event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `catalogue_entry` | spine | force | mutable (updated in place) | `0002_domain.sql` |\n| `channel_action_grant` | spine | force | mutable (updated in place) | `0038_s06d_connector_standard.sql` |\n| `channel_binding` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `channel_preference` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `decision` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_option` | spine | force | append-only (created, never updated) | `0040_organisation.sql` |\n| `decision_option_entry` | spine | force | append-only (created, never updated) | `0071_ladder_option_sets.sql` |\n| `decision_option_refinement` | spine | force | mutable (updated in place) | `0103_ladder_option_set_union.sql` |\n| `decision_option_set` | spine | force | mutable (updated in place) | `0071_ladder_option_sets.sql` |\n| `decision_policy` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `decision_policy_refinement` | spine | force | mutable (updated in place) | `0040_organisation.sql` |\n| `delivery` | spine | force | mutable (updated in place) | `0005_control_plane.sql` |\n| `event` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `gate_refusal` | spine | force | append-only (created, never updated) | `0105_gate_refusal_ledger.sql` |\n| `host_registry` | spine | none | mutable (updated in place) | `0048_host_registry.sql` |\n| `idempotency_key` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `interaction_dispatch` | spine | force | append-only (created, never updated) | `0038_s06d_connector_standard.sql` |\n| `invite` | spine | force | append-only (created, never updated) | `0028_rbac_provisioning.sql` |\n| `membership` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `message` | spine | force | append-only (created, never updated) | `0005_control_plane.sql` |\n| `platform_admin` | spine | none | mutable | `0028_rbac_provisioning.sql` |\n| `schedule` | spine | force | mutable (updated in place) | `0001_platform.sql` |\n| `secret` | spine | force | mutable (updated in place) | `0013_documents.sql` |\n| `tenant` | spine | none | mutable (updated in place) | `0001_platform.sql` |\n| `tenant_role_scope` | spine | force | mutable (updated in place) | `0028_rbac_provisioning.sql` |\n| `webhook_subscription` | spine | force | mutable (updated in place) | `0004_board.sql` |\n| `board` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `board_membership` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `card` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `card_label` | work | force | append-only (created, never updated) | `0004_board.sql` |\n| `card_ledger` | work | force | append-only (created, never updated) | `0053_card_ledger.sql` |\n| `card_type` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `comment` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `conversation` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `conversation_turn` | work | force | mutable (updated in place) | `0018_copilot.sql` |\n| `custom_field` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `custom_field_value` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `label` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `list` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `process` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `process_map` | work | force | mutable (updated in place) | `0035_process_tree.sql` |\n| `process_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `run` | work | force | mutable (updated in place) | `0002_domain.sql` |\n| `run_step` | work | force | mutable (updated in place) | `0015_s11_procedure.sql` |\n| `task` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `task_list` | work | force | mutable (updated in place) | `0004_board.sql` |\n| `workflow` | work | force | mutable (updated in place) | `0019_s13_workflow.sql` |\n\n<!-- END GENERATED: physical-catalogue -->\n\n## 11. External stores (the dissemination view)\n\nThe four applications under `apps/` keep their own databases and their own migrations: the research\nservice, the licensing service, the inference router and the scientific client. They are outside\nthis catalogue by design \u2014 the record DB never joins across them. The conveyor reaches each through\nits typed actions; a data-dissemination view that needs their rows is a Phase C artefact for that\nproject, not a table in this record.\n\n## 12. How this stays true\n\n1. A schema change is a new `migrations/*.sql` file. `scripts/check-data-architecture.py --check`\n   derives the new table set and fails unless the catalogue documents it, with a context, a tenancy\n   state and a lifecycle note.\n2. `--write` merges the derived facts into `data-entities.json`, preserving every authored field,\n   then regenerates the physical catalogue above and the ERD.\n3. The gate runs in `scripts/ci/design-pack.sh` (the one local/CI command list) and in the required\n   `delivery-governance` CI job, which fails the `checks` context \u2014 including on a docs-only PR, so\n   an architecture change cannot merge around it.\n4. The PR template's architecture/data-impact row and `issue-deliver`'s Definition of Done make the\n   update part of the unit's evidence, not a follow-up.\n\n## Context and boundary\n\nThis document is the TOGAF Phase C data architecture for the conveyor record database, one Postgres database owned by the conveyor server and born-locked to its own user. Its boundary is the tables created by the root `migrations/*.sql`, the authored catalogue `docs/design/architecture/data-entities.json`, and the generated physical catalogue and ERD; the databases of the four `apps/*` services and the cluster-level storage roles, backups and standby are out of scope. It is the High-Level Design data view the PLATFORM project holds, aligned to the artefact standard of `docs/SPEC_V2.md` \u00a78.1 and the T9 architecture plan, and every table fact below is derived by replaying the migrations rather than typed from memory.\n\n## Aggregates, tables and actions\n\nThe record is modelled in \u00a73 (conceptual entities and bounded contexts), \u00a74 (logical tables, keys, tenancy and relationships) and \u00a710 (the generated physical catalogue). The catalogue `docs/design/architecture/data-entities.json` carries one entry per current table with its bounded context, creating migration, tenancy state, lifecycle note, core flag and foreign-key relationships. Writes happen only through the registered action envelope, not through SQL joins across services; `event` is the transactional outbox and the only fan-out source. The table set, row-level-security state and foreign keys are derived from the migrations by `scripts/check-data-architecture.py`, so the picture and the record cannot disagree.\n\n## Decisions\n\nThe architecture fixes four data principles in \u00a72 and their consequence in the invariants of \u00a77. P1 makes one database and one user per service, born-locked, with exchange by typed action and never by join. P2 makes tenant isolation a database policy: every tenant-scoped table enables and forces row-level security with a `tenant_isolation` policy on `app_current_tenant()`, and a table without a tenant column is a named global in the catalogue's `tenancy_allowlist` with its reason. P3 makes identity and concurrency explicit through `uuidv7()` primary keys, natural keys where the domain has one, and a `version` column on mutable aggregates for `If-Match`. P4 makes the outbox the only fan-out source. Identity, retention, lineage and the external-store boundary are recorded in \u00a75, \u00a76, \u00a78 and \u00a711.\n\n## Acceptance\n\nA schema change enters only as a new `migrations/*.sql` file, and `python3 -I scripts/check-data-architecture.py --check` derives the new physical table set and fails unless the catalogue documents every table with a context, a tenancy state and a lifecycle note. The `--write` mode merges the derived facts into `data-entities.json`, preserving every authored field, and regenerates the physical catalogue and the ERD. The gate runs in `scripts/ci/design-pack.sh` and in the required `delivery-governance` CI job, which fails the `checks` context even on a docs-only pull request, so an architecture or data change cannot merge around it; the PR template's data-impact row and the Definition of Done make the update part of the unit's evidence.\n\n## Architecture artefacts\n\nThe live record attaches this document as the `document_id` of the draft diagram artefact `01a2317b-bf99-7485-b256-1d2cd45e97bc` (\"Logical Data Diagram \u2014 conveyor's canonical data architecture\", artifact_kind diagram, phase c, plateau hld, project PLATFORM, project id `01a1d039-0d39-79ce-84b6-1173b94bc67f`). Supporting artefacts are the authored catalogue `docs/design/architecture/data-entities.json`, the derived snapshot `docs/design/data/architecture.json` (which is generated and never hand-edited), the generated physical catalogue and ERD, and the PLATFORM architecture design `01a2759a-559c-75e7-b4ee-31aa95a49741`; it sits under the Phase C artefact set of the T9 architecture capability and the PLATFORM project.\n",
  "card_id": null,
  "category": "architecture-design",
  "content_hash": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:11.962917Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-60be-7266-beff-d6c9e7722589",
  "kind": "document",
  "meta": {
    "category": "architecture-design",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-design",
      "claim_id": "output:01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "document_id": "01a2317b-92a9-776a-87d7-ad6d67bf8d6c",
      "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c"
    },
    "sha256": "e6099391a49241474364753e77ce88ab8639f241c6c8f0fbaf5d75682d49469c",
    "size_bytes": 37340
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:16.892725Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 37340,
  "status": "active",
  "title": "conveyor \u2014 the canonical data architecture (Phase C, HLD)",
  "unit": null,
  "updated_at": "2026-12-15T18:39:16.892725Z",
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
  "created_at": "2026-12-15T18:39:21.041726Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2317b-92a9-776a-87d7-ad6d67bf8d6c as a new version with the same body (sha256 e6099391a492), then publish 01a27b00-60be-7266-beff-d6c9e7722589 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-84d5-77ca-b737-08001e4d2bb4",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-60be-7266-beff-d6c9e7722589",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-60be-7266-beff-d6c9e7722589",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:39:21.041726Z",
  "decisions": [],
  "description": "Re-author the architecture-design output 01a2317b-92a9-776a-87d7-ad6d67bf8d6c as a new version with the same body (sha256 e6099391a492), then publish 01a27b00-60be-7266-beff-d6c9e7722589 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-84d5-77ca-b737-08001e4d2bb4",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-60be-7266-beff-d6c9e7722589",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-60be-7266-beff-d6c9e7722589",
  "version": 1
}
```

```
== write: documents.compose ==
{
  "body": "# The programme's model record \u2014 what was chosen, what was built, and the gaps between\n\nProgramme-wide synthesis \u00b7 unit conveyor#1327 \u00b7 measured 2026-12-03 against the live record\n(tenant `nonagentic`) and the committed register `docs/plans/asset-authoring.md`.\n\nEvery finding below cites a model or artefact id, a register row, or a design section. The\nper-project matrix is in the register; this document reads it against the live record.\n\n## Current state\n\n**The diagram record is complete.** The completion gate\n(`python3 -I scripts/model-artefacts.py --coverage --complete`) exits 0: **119 approved diagram\nrows are model-backed, evidenced and verified live; 0 are outstanding; 0 legacy null-type rows\nremain; 51 projects carry a recorded UML/BPMN determination** (0 missing; S06a, archived with no\napproved rows, is the one named exception, and 2 approved rows belong to no project). At this\nlane's start the same gate failed on 74 outstanding rows and 48 missing determinations.\n\n**The document-backed record is complete too.** The new\n`--coverage --non-diagram --check` reads every approved catalogue, matrix and principles row and\nasserts its type against the adopted standard's `artifact_requirements` and its document's\npublication: **300 approved document-backed rows (catalog=239, matrix=59, principles_catalog=2)\nacross 51 projects, 0 anomalies**. The adopted standard names their types as mandatory but owes a\ndocument, not a model; every one is a published, active document.\n\n**What was built where.** 34 projects were authored and applied on this lane (S02\u2013S04, S06b\u2013S06d,\nS07\u2013S13, S16, S20, SPEC-V2, T0, T1, T10\u2013T16, T19, T2\u2013T9), each with `--verify` OK for every key,\na second apply `writes=0`, and its diagram renders published; P0 (#1321) and S00/S01 preceded it.\nTen of them name a role-executed process of their own and carry a published `process_flow`\nartefact (S13, S20, T3, T5, T6, T10, T12, T15, T16 and SPEC-V2's three cited delivery processes).\n\n**The record half that is not a model.** P0's retrospective unit authored six catalogue/matrix\ntypes the adopted profile does not name (`architecture_requirement`,\n`architecture_change_request`, `compliance_review`, `implementation_migration_plan`,\n`candidate_solutions`, `gap_analysis` \u2014 24 rows). They are document-backed and published; the\ncheck records them in `docs/plans/asset-authoring-exceptions.json` rather than accepting them\nsilently.\n\n## Options considered\n\n**One lane versus one unit per project.** 34 projects \u00d7 one issue/branch/PR each would have cost\n34 CI runs and 34 merges for one programme-wide record repair. The owner chose one issue\n(#1327), one branch and one PR, with each project a verified slice (commit + evidence) on it.\nThe trade-off is a large PR; the per-slice live verification is what makes it safe, and the\nper-project DoD rows in the issue carry each slice's proof.\n\n**Sources first, then applies.** The owner chose to author every project's offline source first\n(30 projects in waves of parallel agents, each `--check`-green by the parent), then run the live\napplies serially. This front-loaded the reviewable design work and kept the ~5 s/act live\ntransport busy without authoring stalls. The cost \u2014 30 sources unverified by a live apply \u2014 was\ncovered by the parent's own `--check` on every project and a fresh `validator-deep` audit before\nthe first apply; that audit found one real defect (SPEC-V2's required `notation.bpmn` had no\nreason), now fixed, and one instrument gap (below).\n\n**The catalogue/matrix family.** The owner added it to the lane's scope. The measurement showed\nit is programme-wide (300 rows, not the ~20 earlier notes counted) and document-backed; the\noptions were to re-model them (not the standard's requirement), to record a determination\n(named), or to ignore them (not the owner's ask). The check + the exceptions file is the recorded\nmiddle.\n\n**How a process artefact publishes.** Every source-backed `process_flow` stops at the human\n`procedures.publish` gate. The option of a standing waiver was rejected: each process was\napproved individually by the designated `conveyor-approver` under the owner's 2026-11-30\ndirective, with the approval id in its evidence.\n\n## Risks\n\nEach risk is a measured finding with the check that now holds it.\n\n1. **The record drifts to prose when delivery outpaces authoring.** Measured: 74 approved diagram\n   rows with no model and 48 missing determinations at the lane's start. The check is\n   `--coverage --complete` (exit 0 required) and `--coverage --check` (the register matches the\n   record); `docs/plans/asset-authoring.md` rows 1\u201352 are the live matrix.\n2. **The published pack lags the live record.** The register's `backed` column follows the\n   committed pack (2026-12-03T07:25:41Z); the live record ran ahead of it throughout the lane.\n   The check is `--verify --project <K>` per project and the live `--coverage --live` read; the\n   pack refresh is the separate pack lane, named in every evidence README.\n3. **The byte-backed render was not publishable at all.** Every model-backed document created\n   before #1352 (2026-12-03T07:53Z) stayed unpublished because the engine published text-bodied\n   outputs only. The fix is #1352's document heal; this lane's `--publish-documents` run then\n   published the 22 stored documents of S00\u2013S09, and every later apply publishes in-line. The\n   evidence addenda in `docs/evidence/asset-authoring/` name the change.\n4. **A deployment rollout kills a running apply.** Measured twice on S10 (transport exit 137);\n   a kill mid-view leaves a view partially placed, which the harness refuses to rebuild silently.\n   The check is `kubectl -n conveyor rollout status deploy/conveyor` and the pod age before a\n   10\u201320 minute apply; the remedy is the gated `model_views.delete` (approval\n   `01a23b1a-7a40-7ea6-81c5-bc14b21982d9`, evidence-waived, then the re-apply).\n5. **The harness's own gates have gaps.** A required `notation` block without a `reason`\n   false-greened `--check` (found by the independent audit; `scripts/model-artefacts.py` enforces\n   a reason only when `required` is false \u2014 recorded here, not patched mid-lane); and\n   `docs/design/scripts/check-docs.cjs` died with `ENOBUFS` once the tree passed ~9.6k tracked\n   files (fixed in this lane, commit `e76018b5a`, with the measurement in the code comment).\n6. **Out-of-profile types can enter the record.** P0's six extra catalogue types are recorded in\n   `docs/plans/asset-authoring-exceptions.json`; `--coverage --non-diagram --check` refuses any\n   future out-of-profile type that is not recorded.\n7. **Named structural exceptions stay exceptions.** S06a (archived, no approved rows), the 2\n   project-less rows, and the 24 out-of-profile P0 rows are named in the register, the\n   exceptions file and this document \u2014 never silently dropped.\n\n## Dependency map\n\n- **The record depends on the operator transport.** Every live act goes through\n  `scripts/programme-record.py` (ssh \u2192 `kubectl exec deploy/conveyor -- conveyor admin action\n  invoke`); a deployment rollout invalidates an in-flight batch, so a apply must start inside a\n  stable rollout window (risk 4).\n- **The register depends on the harness, and the harness on the standard.** `--coverage` reads\n  the deployed standard's profile (`architecture.profile_get`) and the pack; a standard change\n  re-shapes the register, so the harness and the standard must be read together at any boundary.\n- **The process artefacts depend on two human gates.** `procedures.review_source` (the designated\n  seat) and `procedures.publish` (the human publication gate) \u2014 10 projects' process_flow\n  artefacts each carry their approval id in evidence.\n- **The published pack depends on the pack lane.** The register's `backed` column, the served\n  standards and the output pages follow the committed pack, not the live record; this lane's\n  publications appear there only at the pack refresh.\n- **The analysis page depends on this document and the register.** It is generated from the\n  coverage data (`--coverage --report --format html`) and links back here.\n\n## Decisions\n\n- The owner's 2026-12-03 decisions \u2014 one lane/one PR, sources first, the catalogue/matrix\n  addition, the document + analysis page, findings filed after merge \u2014 are the frame this\n  document reports against.\n- Every process_flow publication is a recorded approval, never a waiver.\n- No platform fix rides this lane except the two instrument gaps it measured (the check-docs\n  buffer, and the non-diagram mode it needed); every other finding becomes an issue after merge.\n\n## Artefacts\n\n- The register: `docs/plans/asset-authoring.md` (119 satisfied rows, 51 determinations).\n- The exceptions: `docs/plans/asset-authoring-exceptions.json` (six P0 types, 24 rows).\n- The evidence: `docs/evidence/asset-authoring/<project>/<UTC>/README.md` per project, and\n  `docs/evidence/asset-authoring/catalogs-matrices/20261203T123539Z/` for the document-backed\n  family.\n- The analysis page: `docs/design/output-retrofit-analysis.html`, generated by\n  `python3 -I scripts/model-artefacts.py --coverage --report --format html`.\n- The instrument: `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`,\n  `--coverage --non-diagram`, `--publish-documents`).\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:26.896054Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a23bea-d044-732e-bdfa-c20a9486ac40",
      "document_id": "01a23bea-d044-732e-bdfa-c20a9486ac40",
      "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360"
    },
    "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
    "size_bytes": 9318,
    "unit": "PLATFORM"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 9318,
  "status": "active",
  "title": "The programme's model record \u2014 what was chosen, what was built, and the gaps between",
  "unit": "PLATFORM",
  "updated_at": "2026-12-15T18:39:26.896054Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# The programme's model record \u2014 what was chosen, what was built, and the gaps between\n\nProgramme-wide synthesis \u00b7 unit conveyor#1327 \u00b7 measured 2026-12-03 against the live record\n(tenant `nonagentic`) and the committed register `docs/plans/asset-authoring.md`.\n\nEvery finding below cites a model or artefact id, a register row, or a design section. The\nper-project matrix is in the register; this document reads it against the live record.\n\n## Current state\n\n**The diagram record is complete.** The completion gate\n(`python3 -I scripts/model-artefacts.py --coverage --complete`) exits 0: **119 approved diagram\nrows are model-backed, evidenced and verified live; 0 are outstanding; 0 legacy null-type rows\nremain; 51 projects carry a recorded UML/BPMN determination** (0 missing; S06a, archived with no\napproved rows, is the one named exception, and 2 approved rows belong to no project). At this\nlane's start the same gate failed on 74 outstanding rows and 48 missing determinations.\n\n**The document-backed record is complete too.** The new\n`--coverage --non-diagram --check` reads every approved catalogue, matrix and principles row and\nasserts its type against the adopted standard's `artifact_requirements` and its document's\npublication: **300 approved document-backed rows (catalog=239, matrix=59, principles_catalog=2)\nacross 51 projects, 0 anomalies**. The adopted standard names their types as mandatory but owes a\ndocument, not a model; every one is a published, active document.\n\n**What was built where.** 34 projects were authored and applied on this lane (S02\u2013S04, S06b\u2013S06d,\nS07\u2013S13, S16, S20, SPEC-V2, T0, T1, T10\u2013T16, T19, T2\u2013T9), each with `--verify` OK for every key,\na second apply `writes=0`, and its diagram renders published; P0 (#1321) and S00/S01 preceded it.\nTen of them name a role-executed process of their own and carry a published `process_flow`\nartefact (S13, S20, T3, T5, T6, T10, T12, T15, T16 and SPEC-V2's three cited delivery processes).\n\n**The record half that is not a model.** P0's retrospective unit authored six catalogue/matrix\ntypes the adopted profile does not name (`architecture_requirement`,\n`architecture_change_request`, `compliance_review`, `implementation_migration_plan`,\n`candidate_solutions`, `gap_analysis` \u2014 24 rows). They are document-backed and published; the\ncheck records them in `docs/plans/asset-authoring-exceptions.json` rather than accepting them\nsilently.\n\n## Options considered\n\n**One lane versus one unit per project.** 34 projects \u00d7 one issue/branch/PR each would have cost\n34 CI runs and 34 merges for one programme-wide record repair. The owner chose one issue\n(#1327), one branch and one PR, with each project a verified slice (commit + evidence) on it.\nThe trade-off is a large PR; the per-slice live verification is what makes it safe, and the\nper-project DoD rows in the issue carry each slice's proof.\n\n**Sources first, then applies.** The owner chose to author every project's offline source first\n(30 projects in waves of parallel agents, each `--check`-green by the parent), then run the live\napplies serially. This front-loaded the reviewable design work and kept the ~5 s/act live\ntransport busy without authoring stalls. The cost \u2014 30 sources unverified by a live apply \u2014 was\ncovered by the parent's own `--check` on every project and a fresh `validator-deep` audit before\nthe first apply; that audit found one real defect (SPEC-V2's required `notation.bpmn` had no\nreason), now fixed, and one instrument gap (below).\n\n**The catalogue/matrix family.** The owner added it to the lane's scope. The measurement showed\nit is programme-wide (300 rows, not the ~20 earlier notes counted) and document-backed; the\noptions were to re-model them (not the standard's requirement), to record a determination\n(named), or to ignore them (not the owner's ask). The check + the exceptions file is the recorded\nmiddle.\n\n**How a process artefact publishes.** Every source-backed `process_flow` stops at the human\n`procedures.publish` gate. The option of a standing waiver was rejected: each process was\napproved individually by the designated `conveyor-approver` under the owner's 2026-11-30\ndirective, with the approval id in its evidence.\n\n## Risks\n\nEach risk is a measured finding with the check that now holds it.\n\n1. **The record drifts to prose when delivery outpaces authoring.** Measured: 74 approved diagram\n   rows with no model and 48 missing determinations at the lane's start. The check is\n   `--coverage --complete` (exit 0 required) and `--coverage --check` (the register matches the\n   record); `docs/plans/asset-authoring.md` rows 1\u201352 are the live matrix.\n2. **The published pack lags the live record.** The register's `backed` column follows the\n   committed pack (2026-12-03T07:25:41Z); the live record ran ahead of it throughout the lane.\n   The check is `--verify --project <K>` per project and the live `--coverage --live` read; the\n   pack refresh is the separate pack lane, named in every evidence README.\n3. **The byte-backed render was not publishable at all.** Every model-backed document created\n   before #1352 (2026-12-03T07:53Z) stayed unpublished because the engine published text-bodied\n   outputs only. The fix is #1352's document heal; this lane's `--publish-documents` run then\n   published the 22 stored documents of S00\u2013S09, and every later apply publishes in-line. The\n   evidence addenda in `docs/evidence/asset-authoring/` name the change.\n4. **A deployment rollout kills a running apply.** Measured twice on S10 (transport exit 137);\n   a kill mid-view leaves a view partially placed, which the harness refuses to rebuild silently.\n   The check is `kubectl -n conveyor rollout status deploy/conveyor` and the pod age before a\n   10\u201320 minute apply; the remedy is the gated `model_views.delete` (approval\n   `01a23b1a-7a40-7ea6-81c5-bc14b21982d9`, evidence-waived, then the re-apply).\n5. **The harness's own gates have gaps.** A required `notation` block without a `reason`\n   false-greened `--check` (found by the independent audit; `scripts/model-artefacts.py` enforces\n   a reason only when `required` is false \u2014 recorded here, not patched mid-lane); and\n   `docs/design/scripts/check-docs.cjs` died with `ENOBUFS` once the tree passed ~9.6k tracked\n   files (fixed in this lane, commit `e76018b5a`, with the measurement in the code comment).\n6. **Out-of-profile types can enter the record.** P0's six extra catalogue types are recorded in\n   `docs/plans/asset-authoring-exceptions.json`; `--coverage --non-diagram --check` refuses any\n   future out-of-profile type that is not recorded.\n7. **Named structural exceptions stay exceptions.** S06a (archived, no approved rows), the 2\n   project-less rows, and the 24 out-of-profile P0 rows are named in the register, the\n   exceptions file and this document \u2014 never silently dropped.\n\n## Dependency map\n\n- **The record depends on the operator transport.** Every live act goes through\n  `scripts/programme-record.py` (ssh \u2192 `kubectl exec deploy/conveyor -- conveyor admin action\n  invoke`); a deployment rollout invalidates an in-flight batch, so a apply must start inside a\n  stable rollout window (risk 4).\n- **The register depends on the harness, and the harness on the standard.** `--coverage` reads\n  the deployed standard's profile (`architecture.profile_get`) and the pack; a standard change\n  re-shapes the register, so the harness and the standard must be read together at any boundary.\n- **The process artefacts depend on two human gates.** `procedures.review_source` (the designated\n  seat) and `procedures.publish` (the human publication gate) \u2014 10 projects' process_flow\n  artefacts each carry their approval id in evidence.\n- **The published pack depends on the pack lane.** The register's `backed` column, the served\n  standards and the output pages follow the committed pack, not the live record; this lane's\n  publications appear there only at the pack refresh.\n- **The analysis page depends on this document and the register.** It is generated from the\n  coverage data (`--coverage --report --format html`) and links back here.\n\n## Decisions\n\n- The owner's 2026-12-03 decisions \u2014 one lane/one PR, sources first, the catalogue/matrix\n  addition, the document + analysis page, findings filed after merge \u2014 are the frame this\n  document reports against.\n- Every process_flow publication is a recorded approval, never a waiver.\n- No platform fix rides this lane except the two instrument gaps it measured (the check-docs\n  buffer, and the non-diagram mode it needed); every other finding becomes an issue after merge.\n\n## Artefacts\n\n- The register: `docs/plans/asset-authoring.md` (119 satisfied rows, 51 determinations).\n- The exceptions: `docs/plans/asset-authoring-exceptions.json` (six P0 types, 24 rows).\n- The evidence: `docs/evidence/asset-authoring/<project>/<UTC>/README.md` per project, and\n  `docs/evidence/asset-authoring/catalogs-matrices/20261203T123539Z/` for the document-backed\n  family.\n- The analysis page: `docs/design/output-retrofit-analysis.html`, generated by\n  `python3 -I scripts/model-artefacts.py --coverage --report --format html`.\n- The instrument: `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`,\n  `--coverage --non-diagram`, `--publish-documents`).\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:26.896054Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a23bea-d044-732e-bdfa-c20a9486ac40",
      "document_id": "01a23bea-d044-732e-bdfa-c20a9486ac40",
      "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360"
    },
    "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
    "size_bytes": 9318,
    "unit": "PLATFORM"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": null,
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 9318,
  "status": "active",
  "title": "The programme's model record \u2014 what was chosen, what was built, and the gaps between",
  "unit": "PLATFORM",
  "updated_at": "2026-12-15T18:39:26.896054Z",
  "updated_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "updated_by_name": "georgiedekker",
  "version": 1
}
```

```
== write: documents.request_publish ==
{
  "body": "# The programme's model record \u2014 what was chosen, what was built, and the gaps between\n\nProgramme-wide synthesis \u00b7 unit conveyor#1327 \u00b7 measured 2026-12-03 against the live record\n(tenant `nonagentic`) and the committed register `docs/plans/asset-authoring.md`.\n\nEvery finding below cites a model or artefact id, a register row, or a design section. The\nper-project matrix is in the register; this document reads it against the live record.\n\n## Current state\n\n**The diagram record is complete.** The completion gate\n(`python3 -I scripts/model-artefacts.py --coverage --complete`) exits 0: **119 approved diagram\nrows are model-backed, evidenced and verified live; 0 are outstanding; 0 legacy null-type rows\nremain; 51 projects carry a recorded UML/BPMN determination** (0 missing; S06a, archived with no\napproved rows, is the one named exception, and 2 approved rows belong to no project). At this\nlane's start the same gate failed on 74 outstanding rows and 48 missing determinations.\n\n**The document-backed record is complete too.** The new\n`--coverage --non-diagram --check` reads every approved catalogue, matrix and principles row and\nasserts its type against the adopted standard's `artifact_requirements` and its document's\npublication: **300 approved document-backed rows (catalog=239, matrix=59, principles_catalog=2)\nacross 51 projects, 0 anomalies**. The adopted standard names their types as mandatory but owes a\ndocument, not a model; every one is a published, active document.\n\n**What was built where.** 34 projects were authored and applied on this lane (S02\u2013S04, S06b\u2013S06d,\nS07\u2013S13, S16, S20, SPEC-V2, T0, T1, T10\u2013T16, T19, T2\u2013T9), each with `--verify` OK for every key,\na second apply `writes=0`, and its diagram renders published; P0 (#1321) and S00/S01 preceded it.\nTen of them name a role-executed process of their own and carry a published `process_flow`\nartefact (S13, S20, T3, T5, T6, T10, T12, T15, T16 and SPEC-V2's three cited delivery processes).\n\n**The record half that is not a model.** P0's retrospective unit authored six catalogue/matrix\ntypes the adopted profile does not name (`architecture_requirement`,\n`architecture_change_request`, `compliance_review`, `implementation_migration_plan`,\n`candidate_solutions`, `gap_analysis` \u2014 24 rows). They are document-backed and published; the\ncheck records them in `docs/plans/asset-authoring-exceptions.json` rather than accepting them\nsilently.\n\n## Options considered\n\n**One lane versus one unit per project.** 34 projects \u00d7 one issue/branch/PR each would have cost\n34 CI runs and 34 merges for one programme-wide record repair. The owner chose one issue\n(#1327), one branch and one PR, with each project a verified slice (commit + evidence) on it.\nThe trade-off is a large PR; the per-slice live verification is what makes it safe, and the\nper-project DoD rows in the issue carry each slice's proof.\n\n**Sources first, then applies.** The owner chose to author every project's offline source first\n(30 projects in waves of parallel agents, each `--check`-green by the parent), then run the live\napplies serially. This front-loaded the reviewable design work and kept the ~5 s/act live\ntransport busy without authoring stalls. The cost \u2014 30 sources unverified by a live apply \u2014 was\ncovered by the parent's own `--check` on every project and a fresh `validator-deep` audit before\nthe first apply; that audit found one real defect (SPEC-V2's required `notation.bpmn` had no\nreason), now fixed, and one instrument gap (below).\n\n**The catalogue/matrix family.** The owner added it to the lane's scope. The measurement showed\nit is programme-wide (300 rows, not the ~20 earlier notes counted) and document-backed; the\noptions were to re-model them (not the standard's requirement), to record a determination\n(named), or to ignore them (not the owner's ask). The check + the exceptions file is the recorded\nmiddle.\n\n**How a process artefact publishes.** Every source-backed `process_flow` stops at the human\n`procedures.publish` gate. The option of a standing waiver was rejected: each process was\napproved individually by the designated `conveyor-approver` under the owner's 2026-11-30\ndirective, with the approval id in its evidence.\n\n## Risks\n\nEach risk is a measured finding with the check that now holds it.\n\n1. **The record drifts to prose when delivery outpaces authoring.** Measured: 74 approved diagram\n   rows with no model and 48 missing determinations at the lane's start. The check is\n   `--coverage --complete` (exit 0 required) and `--coverage --check` (the register matches the\n   record); `docs/plans/asset-authoring.md` rows 1\u201352 are the live matrix.\n2. **The published pack lags the live record.** The register's `backed` column follows the\n   committed pack (2026-12-03T07:25:41Z); the live record ran ahead of it throughout the lane.\n   The check is `--verify --project <K>` per project and the live `--coverage --live` read; the\n   pack refresh is the separate pack lane, named in every evidence README.\n3. **The byte-backed render was not publishable at all.** Every model-backed document created\n   before #1352 (2026-12-03T07:53Z) stayed unpublished because the engine published text-bodied\n   outputs only. The fix is #1352's document heal; this lane's `--publish-documents` run then\n   published the 22 stored documents of S00\u2013S09, and every later apply publishes in-line. The\n   evidence addenda in `docs/evidence/asset-authoring/` name the change.\n4. **A deployment rollout kills a running apply.** Measured twice on S10 (transport exit 137);\n   a kill mid-view leaves a view partially placed, which the harness refuses to rebuild silently.\n   The check is `kubectl -n conveyor rollout status deploy/conveyor` and the pod age before a\n   10\u201320 minute apply; the remedy is the gated `model_views.delete` (approval\n   `01a23b1a-7a40-7ea6-81c5-bc14b21982d9`, evidence-waived, then the re-apply).\n5. **The harness's own gates have gaps.** A required `notation` block without a `reason`\n   false-greened `--check` (found by the independent audit; `scripts/model-artefacts.py` enforces\n   a reason only when `required` is false \u2014 recorded here, not patched mid-lane); and\n   `docs/design/scripts/check-docs.cjs` died with `ENOBUFS` once the tree passed ~9.6k tracked\n   files (fixed in this lane, commit `e76018b5a`, with the measurement in the code comment).\n6. **Out-of-profile types can enter the record.** P0's six extra catalogue types are recorded in\n   `docs/plans/asset-authoring-exceptions.json`; `--coverage --non-diagram --check` refuses any\n   future out-of-profile type that is not recorded.\n7. **Named structural exceptions stay exceptions.** S06a (archived, no approved rows), the 2\n   project-less rows, and the 24 out-of-profile P0 rows are named in the register, the\n   exceptions file and this document \u2014 never silently dropped.\n\n## Dependency map\n\n- **The record depends on the operator transport.** Every live act goes through\n  `scripts/programme-record.py` (ssh \u2192 `kubectl exec deploy/conveyor -- conveyor admin action\n  invoke`); a deployment rollout invalidates an in-flight batch, so a apply must start inside a\n  stable rollout window (risk 4).\n- **The register depends on the harness, and the harness on the standard.** `--coverage` reads\n  the deployed standard's profile (`architecture.profile_get`) and the pack; a standard change\n  re-shapes the register, so the harness and the standard must be read together at any boundary.\n- **The process artefacts depend on two human gates.** `procedures.review_source` (the designated\n  seat) and `procedures.publish` (the human publication gate) \u2014 10 projects' process_flow\n  artefacts each carry their approval id in evidence.\n- **The published pack depends on the pack lane.** The register's `backed` column, the served\n  standards and the output pages follow the committed pack, not the live record; this lane's\n  publications appear there only at the pack refresh.\n- **The analysis page depends on this document and the register.** It is generated from the\n  coverage data (`--coverage --report --format html`) and links back here.\n\n## Decisions\n\n- The owner's 2026-12-03 decisions \u2014 one lane/one PR, sources first, the catalogue/matrix\n  addition, the document + analysis page, findings filed after merge \u2014 are the frame this\n  document reports against.\n- Every process_flow publication is a recorded approval, never a waiver.\n- No platform fix rides this lane except the two instrument gaps it measured (the check-docs\n  buffer, and the non-diagram mode it needed); every other finding becomes an issue after merge.\n\n## Artefacts\n\n- The register: `docs/plans/asset-authoring.md` (119 satisfied rows, 51 determinations).\n- The exceptions: `docs/plans/asset-authoring-exceptions.json` (six P0 types, 24 rows).\n- The evidence: `docs/evidence/asset-authoring/<project>/<UTC>/README.md` per project, and\n  `docs/evidence/asset-authoring/catalogs-matrices/20261203T123539Z/` for the document-backed\n  family.\n- The analysis page: `docs/design/output-retrofit-analysis.html`, generated by\n  `python3 -I scripts/model-artefacts.py --coverage --report --format html`.\n- The instrument: `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`,\n  `--coverage --non-diagram`, `--publish-documents`).\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:26.896054Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a23bea-d044-732e-bdfa-c20a9486ac40",
      "document_id": "01a23bea-d044-732e-bdfa-c20a9486ac40",
      "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360"
    },
    "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
    "size_bytes": 9318,
    "unit": "PLATFORM"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:30.625237Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 9318,
  "status": "active",
  "title": "The programme's model record \u2014 what was chosen, what was built, and the gaps between",
  "unit": "PLATFORM",
  "updated_at": "2026-12-15T18:39:30.625237Z",
  "updated_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "updated_by_name": "FR Test",
  "version": 1
}
== read-back: documents.get ==
{
  "body": "# The programme's model record \u2014 what was chosen, what was built, and the gaps between\n\nProgramme-wide synthesis \u00b7 unit conveyor#1327 \u00b7 measured 2026-12-03 against the live record\n(tenant `nonagentic`) and the committed register `docs/plans/asset-authoring.md`.\n\nEvery finding below cites a model or artefact id, a register row, or a design section. The\nper-project matrix is in the register; this document reads it against the live record.\n\n## Current state\n\n**The diagram record is complete.** The completion gate\n(`python3 -I scripts/model-artefacts.py --coverage --complete`) exits 0: **119 approved diagram\nrows are model-backed, evidenced and verified live; 0 are outstanding; 0 legacy null-type rows\nremain; 51 projects carry a recorded UML/BPMN determination** (0 missing; S06a, archived with no\napproved rows, is the one named exception, and 2 approved rows belong to no project). At this\nlane's start the same gate failed on 74 outstanding rows and 48 missing determinations.\n\n**The document-backed record is complete too.** The new\n`--coverage --non-diagram --check` reads every approved catalogue, matrix and principles row and\nasserts its type against the adopted standard's `artifact_requirements` and its document's\npublication: **300 approved document-backed rows (catalog=239, matrix=59, principles_catalog=2)\nacross 51 projects, 0 anomalies**. The adopted standard names their types as mandatory but owes a\ndocument, not a model; every one is a published, active document.\n\n**What was built where.** 34 projects were authored and applied on this lane (S02\u2013S04, S06b\u2013S06d,\nS07\u2013S13, S16, S20, SPEC-V2, T0, T1, T10\u2013T16, T19, T2\u2013T9), each with `--verify` OK for every key,\na second apply `writes=0`, and its diagram renders published; P0 (#1321) and S00/S01 preceded it.\nTen of them name a role-executed process of their own and carry a published `process_flow`\nartefact (S13, S20, T3, T5, T6, T10, T12, T15, T16 and SPEC-V2's three cited delivery processes).\n\n**The record half that is not a model.** P0's retrospective unit authored six catalogue/matrix\ntypes the adopted profile does not name (`architecture_requirement`,\n`architecture_change_request`, `compliance_review`, `implementation_migration_plan`,\n`candidate_solutions`, `gap_analysis` \u2014 24 rows). They are document-backed and published; the\ncheck records them in `docs/plans/asset-authoring-exceptions.json` rather than accepting them\nsilently.\n\n## Options considered\n\n**One lane versus one unit per project.** 34 projects \u00d7 one issue/branch/PR each would have cost\n34 CI runs and 34 merges for one programme-wide record repair. The owner chose one issue\n(#1327), one branch and one PR, with each project a verified slice (commit + evidence) on it.\nThe trade-off is a large PR; the per-slice live verification is what makes it safe, and the\nper-project DoD rows in the issue carry each slice's proof.\n\n**Sources first, then applies.** The owner chose to author every project's offline source first\n(30 projects in waves of parallel agents, each `--check`-green by the parent), then run the live\napplies serially. This front-loaded the reviewable design work and kept the ~5 s/act live\ntransport busy without authoring stalls. The cost \u2014 30 sources unverified by a live apply \u2014 was\ncovered by the parent's own `--check` on every project and a fresh `validator-deep` audit before\nthe first apply; that audit found one real defect (SPEC-V2's required `notation.bpmn` had no\nreason), now fixed, and one instrument gap (below).\n\n**The catalogue/matrix family.** The owner added it to the lane's scope. The measurement showed\nit is programme-wide (300 rows, not the ~20 earlier notes counted) and document-backed; the\noptions were to re-model them (not the standard's requirement), to record a determination\n(named), or to ignore them (not the owner's ask). The check + the exceptions file is the recorded\nmiddle.\n\n**How a process artefact publishes.** Every source-backed `process_flow` stops at the human\n`procedures.publish` gate. The option of a standing waiver was rejected: each process was\napproved individually by the designated `conveyor-approver` under the owner's 2026-11-30\ndirective, with the approval id in its evidence.\n\n## Risks\n\nEach risk is a measured finding with the check that now holds it.\n\n1. **The record drifts to prose when delivery outpaces authoring.** Measured: 74 approved diagram\n   rows with no model and 48 missing determinations at the lane's start. The check is\n   `--coverage --complete` (exit 0 required) and `--coverage --check` (the register matches the\n   record); `docs/plans/asset-authoring.md` rows 1\u201352 are the live matrix.\n2. **The published pack lags the live record.** The register's `backed` column follows the\n   committed pack (2026-12-03T07:25:41Z); the live record ran ahead of it throughout the lane.\n   The check is `--verify --project <K>` per project and the live `--coverage --live` read; the\n   pack refresh is the separate pack lane, named in every evidence README.\n3. **The byte-backed render was not publishable at all.** Every model-backed document created\n   before #1352 (2026-12-03T07:53Z) stayed unpublished because the engine published text-bodied\n   outputs only. The fix is #1352's document heal; this lane's `--publish-documents` run then\n   published the 22 stored documents of S00\u2013S09, and every later apply publishes in-line. The\n   evidence addenda in `docs/evidence/asset-authoring/` name the change.\n4. **A deployment rollout kills a running apply.** Measured twice on S10 (transport exit 137);\n   a kill mid-view leaves a view partially placed, which the harness refuses to rebuild silently.\n   The check is `kubectl -n conveyor rollout status deploy/conveyor` and the pod age before a\n   10\u201320 minute apply; the remedy is the gated `model_views.delete` (approval\n   `01a23b1a-7a40-7ea6-81c5-bc14b21982d9`, evidence-waived, then the re-apply).\n5. **The harness's own gates have gaps.** A required `notation` block without a `reason`\n   false-greened `--check` (found by the independent audit; `scripts/model-artefacts.py` enforces\n   a reason only when `required` is false \u2014 recorded here, not patched mid-lane); and\n   `docs/design/scripts/check-docs.cjs` died with `ENOBUFS` once the tree passed ~9.6k tracked\n   files (fixed in this lane, commit `e76018b5a`, with the measurement in the code comment).\n6. **Out-of-profile types can enter the record.** P0's six extra catalogue types are recorded in\n   `docs/plans/asset-authoring-exceptions.json`; `--coverage --non-diagram --check` refuses any\n   future out-of-profile type that is not recorded.\n7. **Named structural exceptions stay exceptions.** S06a (archived, no approved rows), the 2\n   project-less rows, and the 24 out-of-profile P0 rows are named in the register, the\n   exceptions file and this document \u2014 never silently dropped.\n\n## Dependency map\n\n- **The record depends on the operator transport.** Every live act goes through\n  `scripts/programme-record.py` (ssh \u2192 `kubectl exec deploy/conveyor -- conveyor admin action\n  invoke`); a deployment rollout invalidates an in-flight batch, so a apply must start inside a\n  stable rollout window (risk 4).\n- **The register depends on the harness, and the harness on the standard.** `--coverage` reads\n  the deployed standard's profile (`architecture.profile_get`) and the pack; a standard change\n  re-shapes the register, so the harness and the standard must be read together at any boundary.\n- **The process artefacts depend on two human gates.** `procedures.review_source` (the designated\n  seat) and `procedures.publish` (the human publication gate) \u2014 10 projects' process_flow\n  artefacts each carry their approval id in evidence.\n- **The published pack depends on the pack lane.** The register's `backed` column, the served\n  standards and the output pages follow the committed pack, not the live record; this lane's\n  publications appear there only at the pack refresh.\n- **The analysis page depends on this document and the register.** It is generated from the\n  coverage data (`--coverage --report --format html`) and links back here.\n\n## Decisions\n\n- The owner's 2026-12-03 decisions \u2014 one lane/one PR, sources first, the catalogue/matrix\n  addition, the document + analysis page, findings filed after merge \u2014 are the frame this\n  document reports against.\n- Every process_flow publication is a recorded approval, never a waiver.\n- No platform fix rides this lane except the two instrument gaps it measured (the check-docs\n  buffer, and the non-diagram mode it needed); every other finding becomes an issue after merge.\n\n## Artefacts\n\n- The register: `docs/plans/asset-authoring.md` (119 satisfied rows, 51 determinations).\n- The exceptions: `docs/plans/asset-authoring-exceptions.json` (six P0 types, 24 rows).\n- The evidence: `docs/evidence/asset-authoring/<project>/<UTC>/README.md` per project, and\n  `docs/evidence/asset-authoring/catalogs-matrices/20261203T123539Z/` for the document-backed\n  family.\n- The analysis page: `docs/design/output-retrofit-analysis.html`, generated by\n  `python3 -I scripts/model-artefacts.py --coverage --report --format html`.\n- The instrument: `scripts/model-artefacts.py` (`--coverage --complete`, `--coverage --live`,\n  `--coverage --non-diagram`, `--publish-documents`).\n",
  "card_id": null,
  "category": "architecture-analysis",
  "content_hash": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
  "content_type": "text/markdown",
  "created_at": "2026-12-15T18:39:26.896054Z",
  "created_by": "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
  "created_by_name": "georgiedekker",
  "external_ref": null,
  "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
  "kind": "document",
  "meta": {
    "category": "architecture-analysis",
    "content_type": "text/markdown",
    "reauthor_of": {
      "category": "architecture-analysis",
      "claim_id": "output:01a23bea-d044-732e-bdfa-c20a9486ac40",
      "document_id": "01a23bea-d044-732e-bdfa-c20a9486ac40",
      "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360"
    },
    "sha256": "6a8d30ac852d84890a77f99685fc1f719e109a30c40952e12ede99f966302360",
    "size_bytes": 9318,
    "unit": "PLATFORM"
  },
  "parent_document_id": null,
  "project_id": "01a1d039-0d39-79ce-84b6-1173b94bc67f",
  "publish_requested_at": "2026-12-15T18:39:30.625237Z",
  "publishable": false,
  "published_at": null,
  "published_by": null,
  "published_by_name": null,
  "size_bytes": 9318,
  "status": "active",
  "title": "The programme's model record \u2014 what was chosen, what was built, and the gaps between",
  "unit": "PLATFORM",
  "updated_at": "2026-12-15T18:39:30.625237Z",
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
  "created_at": "2026-12-15T18:39:34.116346Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a23bea-d044-732e-bdfa-c20a9486ac40 as a new version with the same body (sha256 6a8d30ac852d), then publish 01a27b00-9b23-7535-9397-0c0d619c78b2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-b7df-7aac-8c6a-0f19b02a602d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-9b23-7535-9397-0c0d619c78b2",
  "version": 1
}
== read-back: approvals.list ==
{
  "approvals": 0,
  "card_id": null,
  "created_at": "2026-12-15T18:39:34.116346Z",
  "decisions": [],
  "description": "Re-author the architecture-analysis output 01a23bea-d044-732e-bdfa-c20a9486ac40 as a new version with the same body (sha256 6a8d30ac852d), then publish 01a27b00-9b23-7535-9397-0c0d619c78b2 under this gate.",
  "expires_at": null,
  "gate": "documents.publish",
  "id": "01a27b00-b7df-7aac-8c6a-0f19b02a602d",
  "kind": "gate",
  "project_id": null,
  "proposed_input": {
    "id": "01a27b00-9b23-7535-9397-0c0d619c78b2",
    "publish": true
  },
  "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "requested_by_label": "FR Test",
  "required_decisions": 1,
  "requires_answer": false,
  "run_id": null,
  "status": "pending",
  "target": "document/01a27b00-9b23-7535-9397-0c0d619c78b2",
  "version": 1
}
```
