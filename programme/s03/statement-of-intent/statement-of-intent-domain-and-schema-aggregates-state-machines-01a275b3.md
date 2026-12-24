---
document_id: "01a275b3-f477-770b-a232-b021452fbfdf"
version: 1
title: "Statement Of Intent — Domain and schema — aggregates, state machines, baseline domain migration"
project: "S03"
unit: "artefact:S03:statement-of-intent:47642b65ab3201fb"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:47.417902+00:00"
---

# Statement Of Intent — Domain and schema — aggregates, state machines, baseline domain migration

## Intended use

The statement of intent records the intended use of the work as follows: S03 writes the 14 aggregates as total Rust functions and the one migration that stores them, so no later slice invents a table. It fixes list-as-state (there is no `card.state`/`status`), the run/approval/asset state machines, the project-type matrix row, and the `catalogue_entry` vocabulary. The statement is recorded in `architecture.json#/contracts` as contract `01a23f92-c9de-735b-bf88-a78d55b2ccb4` (titled "Statement of Intent — S03", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d28-743b-86c7-0d0698ed69c1`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:41:58.512527+00:00`.

## Ownership

The statement records ownership as follows: S03 is the owning programme project and a fresh session is its executor; a second reader performs the schema review line by line against §2.3/§2.4. The migration is the one write path for the 14 tables, and `crates/domain` holds the machines while `crates/store` holds the SQL. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:41:54.13972+00:00` and updated at `2026-12-04T05:41:58.512527+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-c250-7872-b97e-3b2e636a1232`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:58.512527+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S03 writes the 14 aggregates as total Rust functions and the one migration that stores them, so no later slice invents a table. It fixes list-as-state (there is no `card.state`/`status`), the run/approval/asset state machines, the project-type matrix row, and the `catalogue_entry` vocabulary.",
        "Measures of effectiveness": "`docs/plans/slices/S03-domain-schema.md` \u00a77: proptests over transitions (\u2265256 cases) prove no contradictory `list.kind`/`archived_at`; 32 distinct users race one card and exactly one claim is granted; 16 concurrent approval inserts yield one `Ok` and fifteen `ApprovalConflict`; a terminal run rejects every transition; `revision.seq` is dense; RLS holds for all 14 tables; a fresh database applies two migrations and a second run is a no-op; `information_schema` returns zero `card` columns named `state` or `status`, and `0002_domain.sql` has 14 `FORCE ROW LEVEL SECURITY` clauses.",
        "Ownership": "S03 is the owning programme project and a fresh session is its executor; a second reader performs the schema review line by line against \u00a72.3/\u00a72.4. The migration is the one write path for the 14 tables, and `crates/domain` holds the machines while `crates/store` holds the SQL."
      },
      "created_at": "2026-12-04T05:41:54.13972+00:00",
      "enacting_actions": [],
      "id": "01a23f92-c9de-735b-bf88-a78d55b2ccb4",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d28-743b-86c7-0d0698ed69c1",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S03",
      "updated_at": "2026-12-04T05:41:58.512527+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/plans/slices/S03-domain-schema.md` §7: proptests over transitions (≥256 cases) prove no contradictory `list.kind`/`archived_at`; 32 distinct users race one card and exactly one claim is granted; 16 concurrent approval inserts yield one `Ok` and fifteen `ApprovalConflict`; a terminal run rejects every transition; `revision.seq` is dense; RLS holds for all 14 tables; a fresh database applies two migrations and a second run is a no-op; `information_schema` returns zero `card` columns named `state` or `status`, and `0002_domain.sql` has 14 `FORCE ROW LEVEL SECURITY` clauses. The statement is the Phase `a` contract `01a23f92-c9de-735b-bf88-a78d55b2ccb4` for project `01a1d039-0d28-743b-86c7-0d0698ed69c1`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:41:58.512527+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
