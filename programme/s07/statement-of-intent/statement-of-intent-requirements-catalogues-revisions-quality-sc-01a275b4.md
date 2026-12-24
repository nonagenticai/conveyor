---
document_id: "01a275b4-022d-70df-a96d-ebd178f2a54b"
version: 1
title: "Statement Of Intent — Requirements, catalogues, revisions, quality scoring, search"
project: "S07"
unit: "artefact:S07:statement-of-intent:aa302a5b9eb1b213"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:03.135816+00:00"
---

# Statement Of Intent — Requirements, catalogues, revisions, quality scoring, search

## Intended use

S07 lands RM's requirement surface on S03's `governed_asset`/`revision`/`catalogue_entry`/`trace_link`: one lifecycle for requirements, principles and ADRs, one `revision` per mutation with a working `compare`, read-only quality scoring, and FTS plus trigram search. It is the requirements editor, revisions and search surface S12 declares.

This statement is recorded on the live `statement_of_intent` contract `01a23f93-b9bb-7ed5-9416-38264ba86384` titled "Statement of Intent — S07" at phase `a`, version 2, for project `01a1d039-0d2c-7322-b2f9-4dd041153894`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:42:59.711216+00:00; the record was created at 2026-12-04T05:42:55.546154+00:00 and last updated at 2026-12-04T05:42:59.711216+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-cfef-7671-9b74-2d58d1020792`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-cfef-7671-9b74-2d58d1020792`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:59.711216+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S07 lands RM's requirement surface on S03's `governed_asset`/`revision`/`catalogue_entry`/`trace_link`: one lifecycle for requirements, principles and ADRs, one `revision` per mutation with a working `compare`, read-only quality scoring, and FTS plus trigram search. It is the requirements editor, revisions and search surface S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S07-requirements-search.md` \u00a77: the 40-query eval (`tests/eval/search_queries.json`, \u22656 per intent) must reach B \u22650.75 recall@5 and \u22650.60 MRR and beat or tie baseline C (a loss >0.05 ships arm D); a 3-revision asset has `count(*)=3`, `max(seq)=3` and `compare 1..3` shows the status change; a second seed run is `{0,0,N}`; both GINs are used by name under `enable_seqscan=off`; trace links resolve both ways with cross-tenant 0; quality scoring leaves `version`/`status` untouched and writes no row in the asset transaction. Targets: `search_index`, `s07_assets`, `s07_requests`, `s07_store`, `s07_seed`, `s07_governance`, `search_eval`.",
        "Ownership": "S07 is the owning programme project and a fresh session is its executor. Three resource groups share one handler, `kind` is fixed by the action name and never by input, and `trace_links.*` is the single writer of `trace_link`."
      },
      "created_at": "2026-12-04T05:42:55.546154+00:00",
      "enacting_actions": [],
      "id": "01a23f93-b9bb-7ed5-9416-38264ba86384",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S07",
      "updated_at": "2026-12-04T05:42:59.711216+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S07 is the owning programme project and a fresh session is its executor. Three resource groups share one handler, `kind` is fixed by the action name and never by input, and `trace_links.*` is the single writer of `trace_link`.

Ownership of this intent is recorded against contract `01a23f93-b9bb-7ed5-9416-38264ba86384` ("Statement of Intent — S07", status `live`, phase `a`, version 2, project `01a1d039-0d2c-7322-b2f9-4dd041153894`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:42:59.711216+00:00; the record was created at 2026-12-04T05:42:55.546154+00:00 and updated at 2026-12-04T05:42:59.711216+00:00. The live meta gate for this record is `01a26900-cfef-7671-9b74-2d58d1020792`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:59.711216+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S07 lands RM's requirement surface on S03's `governed_asset`/`revision`/`catalogue_entry`/`trace_link`: one lifecycle for requirements, principles and ADRs, one `revision` per mutation with a working `compare`, read-only quality scoring, and FTS plus trigram search. It is the requirements editor, revisions and search surface S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S07-requirements-search.md` \u00a77: the 40-query eval (`tests/eval/search_queries.json`, \u22656 per intent) must reach B \u22650.75 recall@5 and \u22650.60 MRR and beat or tie baseline C (a loss >0.05 ships arm D); a 3-revision asset has `count(*)=3`, `max(seq)=3` and `compare 1..3` shows the status change; a second seed run is `{0,0,N}`; both GINs are used by name under `enable_seqscan=off`; trace links resolve both ways with cross-tenant 0; quality scoring leaves `version`/`status` untouched and writes no row in the asset transaction. Targets: `search_index`, `s07_assets`, `s07_requests`, `s07_store`, `s07_seed`, `s07_governance`, `search_eval`.",
        "Ownership": "S07 is the owning programme project and a fresh session is its executor. Three resource groups share one handler, `kind` is fixed by the action name and never by input, and `trace_links.*` is the single writer of `trace_link`."
      },
      "created_at": "2026-12-04T05:42:55.546154+00:00",
      "enacting_actions": [],
      "id": "01a23f93-b9bb-7ed5-9416-38264ba86384",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S07",
      "updated_at": "2026-12-04T05:42:59.711216+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S07-requirements-search.md` §7: the 40-query eval (`tests/eval/search_queries.json`, ≥6 per intent) must reach B ≥0.75 recall@5 and ≥0.60 MRR and beat or tie baseline C (a loss >0.05 ships arm D); a 3-revision asset has `count(*)=3`, `max(seq)=3` and `compare 1..3` shows the status change; a second seed run is `{0,0,N}`; both GINs are used by name under `enable_seqscan=off`; trace links resolve both ways with cross-tenant 0; quality scoring leaves `version`/`status` untouched and writes no row in the asset transaction. Targets: `search_index`, `s07_assets`, `s07_requests`, `s07_store`, `s07_seed`, `s07_governance`, `search_eval`.

These measures are attached to the same contract `01a23f93-b9bb-7ed5-9416-38264ba86384` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-cfef-7671-9b74-2d58d1020792`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:59.711216+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S07 lands RM's requirement surface on S03's `governed_asset`/`revision`/`catalogue_entry`/`trace_link`: one lifecycle for requirements, principles and ADRs, one `revision` per mutation with a working `compare`, read-only quality scoring, and FTS plus trigram search. It is the requirements editor, revisions and search surface S12 declares.",
        "Measures of effectiveness": "`docs/plans/slices/S07-requirements-search.md` \u00a77: the 40-query eval (`tests/eval/search_queries.json`, \u22656 per intent) must reach B \u22650.75 recall@5 and \u22650.60 MRR and beat or tie baseline C (a loss >0.05 ships arm D); a 3-revision asset has `count(*)=3`, `max(seq)=3` and `compare 1..3` shows the status change; a second seed run is `{0,0,N}`; both GINs are used by name under `enable_seqscan=off`; trace links resolve both ways with cross-tenant 0; quality scoring leaves `version`/`status` untouched and writes no row in the asset transaction. Targets: `search_index`, `s07_assets`, `s07_requests`, `s07_store`, `s07_seed`, `s07_governance`, `search_eval`.",
        "Ownership": "S07 is the owning programme project and a fresh session is its executor. Three resource groups share one handler, `kind` is fixed by the action name and never by input, and `trace_links.*` is the single writer of `trace_link`."
      },
      "created_at": "2026-12-04T05:42:55.546154+00:00",
      "enacting_actions": [],
      "id": "01a23f93-b9bb-7ed5-9416-38264ba86384",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2c-7322-b2f9-4dd041153894",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S07",
      "updated_at": "2026-12-04T05:42:59.711216+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
