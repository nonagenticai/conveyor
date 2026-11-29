# Delivery Contract — Requirements, catalogues, revisions, quality scoring, search

## Commitments

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223ec-7d3f-74fe-8dbe-92b8606d44bc",
      "field": "commitments",
      "kind": "contract_field",
      "title": "commitments: S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows.",
      "value": "S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223ec-826e-7106-9e8e-2fdf8d9035f6",
      "approved_at": "2026-11-28T20:50:33.824166+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: the project row is closed at version 7 with the row last updated 2026-11-21T01:06:16Z, and tranche 4 was authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.",
        "approval": "At the 2026-11-24 snapshot S07 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the consistent Phase-G level is recorded, and the close gate is decided by an approver other than the requester against acceptance/programme/S07.toml.",
        "commitments": "S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows.",
        "compliance": "S07 is assessed clause by clause against SPEC \u00a78 S7 and plan \u00a77. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets \u00a75.6's recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S07.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:50:30.846044+00:00",
      "id": "01a223ec-7d3f-74fe-8dbe-92b8606d44bc",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S07 Requirements and search (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:50:33.824166+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Compliance method

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "contract_id": "01a223ec-7d3f-74fe-8dbe-92b8606d44bc",
      "field": "compliance",
      "kind": "contract_field",
      "title": "compliance: S07 is assessed clause by clause against SPEC \u00a78 S7 and plan \u00a77. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets \u00a75.6's recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation.",
      "value": "S07 is assessed clause by clause against SPEC \u00a78 S7 and plan \u00a77. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets \u00a75.6's recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation."
    }
  ],
  "source": "computed:contract_field"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223ec-826e-7106-9e8e-2fdf8d9035f6",
      "approved_at": "2026-11-28T20:50:33.824166+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: the project row is closed at version 7 with the row last updated 2026-11-21T01:06:16Z, and tranche 4 was authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.",
        "approval": "At the 2026-11-24 snapshot S07 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the consistent Phase-G level is recorded, and the close gate is decided by an approver other than the requester against acceptance/programme/S07.toml.",
        "commitments": "S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows.",
        "compliance": "S07 is assessed clause by clause against SPEC \u00a78 S7 and plan \u00a77. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets \u00a75.6's recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S07.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:50:30.846044+00:00",
      "id": "01a223ec-7d3f-74fe-8dbe-92b8606d44bc",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S07 Requirements and search (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:50:33.824166+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Approval

The record the section derives from, or an explicit absence.

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approved_at": "2026-11-28T20:50:33.824166+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "id": "01a223ec-826e-7106-9e8e-2fdf8d9035f6",
      "kind": "contract_approval",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "approved",
      "title": "approval 01a223ec-826e-7106-9e8e-2fdf8d9035f6 \u2014 approved"
    }
  ],
  "source": "computed:contract_approval"
}
```

```json
{
  "category": "delivery-contract",
  "count": 1,
  "rows": [
    {
      "approval_id": "01a223ec-826e-7106-9e8e-2fdf8d9035f6",
      "approved_at": "2026-11-28T20:50:33.824166+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "acceptance_at": "the live record at the 2026-11-24 rework snapshot: the project row is closed at version 7 with the row last updated 2026-11-21T01:06:16Z, and tranche 4 was authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.",
        "approval": "At the 2026-11-24 snapshot S07 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the consistent Phase-G level is recorded, and the close gate is decided by an approver other than the requester against acceptance/programme/S07.toml.",
        "commitments": "S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows.",
        "compliance": "S07 is assessed clause by clause against SPEC \u00a78 S7 and plan \u00a77. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets \u00a75.6's recall@5 \u2265 0.75, MRR \u2265 0.60 and B \u2265 C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation.",
        "delegation_ref": "01a1ff1f-e4ba-72dc-9c1a-13049933cf14",
        "manifest": "acceptance/programme/S07.toml",
        "retrospective": true
      },
      "created_at": "2026-11-28T20:50:30.846044+00:00",
      "id": "01a223ec-7d3f-74fe-8dbe-92b8606d44bc",
      "kind": "delivery_contract",
      "links": {},
      "meta": {},
      "phase_code": "f",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1e607-17d9-77d3-98d3-a43a87c4633d",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "title": "Delivery contract \u2014 S07 Requirements and search (retrospective, 2026-11-24)",
      "updated_at": "2026-11-28T20:50:33.824166+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
