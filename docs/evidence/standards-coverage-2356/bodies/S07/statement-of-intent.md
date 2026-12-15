# Statement Of Intent — Requirements, catalogues, revisions, quality scoring, search

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
