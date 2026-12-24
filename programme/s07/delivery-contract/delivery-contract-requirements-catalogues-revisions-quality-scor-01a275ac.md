---
document_id: "01a275ac-e5db-7128-bce2-361b6a702f1a"
version: 1
title: "Delivery Contract — Requirements, catalogues, revisions, quality scoring, search"
project: "S07"
unit: "artefact:S07:delivery-contract:ff4158d8222b258f"
category: "delivery-contract"
published_at: "2026-12-14T17:53:32.056632+00:00"
---

# Delivery Contract — Requirements, catalogues, revisions, quality scoring, search

## Commitments

This document is the governed delivery contract `artefact:S07:delivery-contract:ff4158d8222b258f` in category `delivery-contract`, recorded under unit `artefact:S07:delivery-contract:ff4158d8222b258f`. Its contract of record is `01a223ec-7d3f-74fe-8dbe-92b8606d44bc`, titled “Delivery contract — S07 Requirements and search (retrospective, 2026-11-24)”, at version 2 with status `live` and phase code `f`, held for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. The record attributes the request to `01a1e607-17d9-77d3-98d3-a43a87c4633d` and the approval to `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T20:50:33.824166+00:00`, with creation at `2026-11-28T20:50:30.846044+00:00` and last update at `2026-11-28T20:50:33.824166+00:00`.

| Record field | Value |
|---|---|
| Category | `delivery-contract` |
| Natural key | `artefact:S07:delivery-contract:ff4158d8222b258f` |
| Unit | `artefact:S07:delivery-contract:ff4158d8222b258f` |
| Contract id | `01a223ec-7d3f-74fe-8dbe-92b8606d44bc` |
| Contract title | Delivery contract — S07 Requirements and search (retrospective, 2026-11-24) |
| Status | `live` |
| Version | 2 |
| Phase code | `f` |
| Project id | `01a1d039-0d2c-7322-b2f9-4dd041153894` |
| Requested by | `01a1e607-17d9-77d3-98d3-a43a87c4633d` |
| Approved by | `01a1e8a7-8b23-76a9-9114-aafb95f7a545` |
| Approved at | `2026-11-28T20:50:33.824166+00:00` |
| Created at | `2026-11-28T20:50:30.846044+00:00` |
| Updated at | `2026-11-28T20:50:33.824166+00:00` |

**Commitments.** S07 commits to carrying RM's requirement surface onto S07's governed_asset, revision, catalogue_entry and trace_link: one lifecycle for requirements, principles and ADRs instead of RM's 57 domain tables, one revision per mutation with a working Rust compare, read-only quality scoring on immutable revisions, FTS plus trigram search measured against an agreed baseline, and traceability in both directions with zero cross-tenant rows.

**Retrospective basis.** `true`

**Record evidence.** The verbatim records this section reads from are:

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

Compliance is recorded for contract `01a223ec-7d3f-74fe-8dbe-92b8606d44bc` (version 2, status `live`, phase code `f`). The contract's compliance field and its supporting acceptance, manifest and instrument statements are set out below exactly as the live record holds them for the project `01a1d039-0d2c-7322-b2f9-4dd041153894`.

**Compliance.** S07 is assessed clause by clause against SPEC §8 S7 and plan §7. The seven properties are: (a) three revisions with max(seq)=3 and a compare that shows the status change; (b) an idempotent seed returning {0,0,N}; (c) both GIN indexes used under enable_seqscan=off with idx_scan rising on a 50k-row load; (d) relevance where B meets §5.6's recall@5 ≥ 0.75, MRR ≥ 0.60 and B ≥ C, with pgvector shipped only when the loss exceeds 0.05 or C is unreachable and B fails A + 0.20; (e) traceability in both directions with zero cross-tenant rows; (f) quality scoring read-only with version and status untouched; (g) no orphan over RM's 28 modules. Each property is carried by a named target (search_index, s07_assets, s07_requests, s07_store, s07_seed, s07_governance, search_eval) or the EXPLAIN block. The snapshot records no Phase-G review and no run of these properties; this rework supplies the seven artefacts, this contract, the Phase-G review and the closure review, records the level consistent, and re-closes on the 15 P0 checks of acceptance/programme/S07.toml. The close gate is decided by an approver other than its requester under the standing delegation.

**Acceptance snapshot.** the live record at the 2026-11-24 rework snapshot: the project row is closed at version 7 with the row last updated 2026-11-21T01:06:16Z, and tranche 4 was authorised 2026-11-24T17:04:34Z by the tranche-3 review 01a22231-474d-7ce9-bc57-8bb7c99c2dbb.

**Manifest.** acceptance/programme/S07.toml

The contract carries the category `delivery-contract` with natural key `artefact:S07:delivery-contract:ff4158d8222b258f`; the compliance evidence above is the clause-by-clause record named by the contract, and any limitation stated inside it is reproduced verbatim rather than upgraded.

**Record evidence.** The verbatim records this section reads from are:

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

The approval of contract `01a223ec-7d3f-74fe-8dbe-92b8606d44bc` is recorded in the contract's approval field and in its linked `contract_approval` row. The contract row shows `requested_by` `01a1e607-17d9-77d3-98d3-a43a87c4633d`, `approved_by` `01a1e8a7-8b23-76a9-9114-aafb95f7a545`, `approved_at` `2026-11-28T20:50:33.824166+00:00`, `status` `live` and `version` 2.

**Approval.** At the 2026-11-24 snapshot S07 has no charter, Statement of Architecture Work, delivery contract, Phase A-D artefact set or Phase-G review; this retrospective contract is the contract of record, approved through the rework's Architecture Board path under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14, the consistent Phase-G level is recorded, and the close gate is decided by an approver other than the requester against acceptance/programme/S07.toml.

**Delegation reference.** `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

The `contract_approval` record linked to this contract is `01a223ec-826e-7106-9e8e-2fdf8d9035f6` — “approval 01a223ec-826e-7106-9e8e-2fdf8d9035f6 — approved” — of kind `contract_approval` with status `approved`. It was requested by `01a1e607-17d9-77d3-98d3-a43a87c4633d` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-11-28T20:50:33.824166+00:00`.

The live contract row `01a223ec-7d3f-74fe-8dbe-92b8606d44bc` retains status `live` at version 2 under phase code `f` for project `01a1d039-0d2c-7322-b2f9-4dd041153894`; the approval record above is reproduced from the governance record without alteration.

**Record evidence.** The verbatim records this section reads from are:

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
