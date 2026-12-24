---
document_id: "01a275b4-0be8-7565-95e6-0d7cd4005064"
version: 1
title: "Statement Of Intent — Documents, repositories, secrets, workers UI, reports/metrics, billing display"
project: "S09"
unit: "artefact:S09:statement-of-intent:8b87dcc79e68341c"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:04.127059+00:00"
---

# Statement Of Intent — Documents, repositories, secrets, workers UI, reports/metrics, billing display

## Intended use

S09 ships four tables and a boundary: bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, and nine adjacent services reached only as declared actions with timeout and breaker — never a second worker manager, billing engine or KAG. Documents, repositories, secrets and the read-only workers/reports/billing displays are the admin surface.

This statement is recorded on the live `statement_of_intent` contract `01a23f93-fcd6-7bb3-8c27-e48942b63c77` titled "Statement of Intent — S09" at phase `a`, version 2, for project `01a1d039-0d2d-71f1-a403-c9abe52c1888`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:43:16.88894+00:00; the record was created at 2026-12-04T05:43:12.724738+00:00 and last updated at 2026-12-04T05:43:16.88894+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-d4e6-79c6-b8ec-e9c76731946c`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-d4e6-79c6-b8ec-e9c76731946c`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:16.88894+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S09 ships four tables and a boundary: bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, and nine adjacent services reached only as declared actions with timeout and breaker \u2014 never a second worker manager, billing engine or KAG. Documents, repositories, secrets and the read-only workers/reports/billing displays are the admin surface.",
        "Measures of effectiveness": "`docs/plans/slices/S09-documents-integrations.md` \u00a77: a 1 MiB upload\u2192list\u2192download round-trips with SHA-256 equal to `content_hash`, delete returns 404 and the object key is gone (`object_store::head` \u2192 NotFound); a 10 MiB upload is 413 and 10 MiB\u22121 accepted; a rotated secret returns no plaintext and the row is write-only; workers render live rows and a stopped service shows a banner; each report number equals its SQL count; every external has `timeout_ms` and `python3 scripts/check-egress.py --check` passes (40 declared transports over 767 source files); billing has no write action. Targets: `documents_roundtrip`, `documents_limits`, `documents_ingest`, `secrets_never_revealed`, `externals_declared`, `reports_match_sql`, `repositories_crud`, `s07_requests`.",
        "Ownership": "S09 is the owning programme project and a fresh session is its executor. The conveyor is the sole authorizer of bytes (no presigned URLs); there is no secret reveal action; every external call is a declared action; reports are live queries plus a document row."
      },
      "created_at": "2026-12-04T05:43:12.724738+00:00",
      "enacting_actions": [],
      "id": "01a23f93-fcd6-7bb3-8c27-e48942b63c77",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S09",
      "updated_at": "2026-12-04T05:43:16.88894+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S09 is the owning programme project and a fresh session is its executor. The conveyor is the sole authorizer of bytes (no presigned URLs); there is no secret reveal action; every external call is a declared action; reports are live queries plus a document row.

Ownership of this intent is recorded against contract `01a23f93-fcd6-7bb3-8c27-e48942b63c77` ("Statement of Intent — S09", status `live`, phase `a`, version 2, project `01a1d039-0d2d-71f1-a403-c9abe52c1888`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:43:16.88894+00:00; the record was created at 2026-12-04T05:43:12.724738+00:00 and updated at 2026-12-04T05:43:16.88894+00:00. The live meta gate for this record is `01a26900-d4e6-79c6-b8ec-e9c76731946c`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:16.88894+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S09 ships four tables and a boundary: bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, and nine adjacent services reached only as declared actions with timeout and breaker \u2014 never a second worker manager, billing engine or KAG. Documents, repositories, secrets and the read-only workers/reports/billing displays are the admin surface.",
        "Measures of effectiveness": "`docs/plans/slices/S09-documents-integrations.md` \u00a77: a 1 MiB upload\u2192list\u2192download round-trips with SHA-256 equal to `content_hash`, delete returns 404 and the object key is gone (`object_store::head` \u2192 NotFound); a 10 MiB upload is 413 and 10 MiB\u22121 accepted; a rotated secret returns no plaintext and the row is write-only; workers render live rows and a stopped service shows a banner; each report number equals its SQL count; every external has `timeout_ms` and `python3 scripts/check-egress.py --check` passes (40 declared transports over 767 source files); billing has no write action. Targets: `documents_roundtrip`, `documents_limits`, `documents_ingest`, `secrets_never_revealed`, `externals_declared`, `reports_match_sql`, `repositories_crud`, `s07_requests`.",
        "Ownership": "S09 is the owning programme project and a fresh session is its executor. The conveyor is the sole authorizer of bytes (no presigned URLs); there is no secret reveal action; every external call is a declared action; reports are live queries plus a document row."
      },
      "created_at": "2026-12-04T05:43:12.724738+00:00",
      "enacting_actions": [],
      "id": "01a23f93-fcd6-7bb3-8c27-e48942b63c77",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S09",
      "updated_at": "2026-12-04T05:43:16.88894+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S09-documents-integrations.md` §7: a 1 MiB upload→list→download round-trips with SHA-256 equal to `content_hash`, delete returns 404 and the object key is gone (`object_store::head` → NotFound); a 10 MiB upload is 413 and 10 MiB−1 accepted; a rotated secret returns no plaintext and the row is write-only; workers render live rows and a stopped service shows a banner; each report number equals its SQL count; every external has `timeout_ms` and `python3 scripts/check-egress.py --check` passes (40 declared transports over 767 source files); billing has no write action. Targets: `documents_roundtrip`, `documents_limits`, `documents_ingest`, `secrets_never_revealed`, `externals_declared`, `reports_match_sql`, `repositories_crud`, `s07_requests`.

These measures are attached to the same contract `01a23f93-fcd6-7bb3-8c27-e48942b63c77` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-d4e6-79c6-b8ec-e9c76731946c`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:16.88894+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S09 ships four tables and a boundary: bytes in MinIO behind an authorized stream, write-only secrets, repositories as references, and nine adjacent services reached only as declared actions with timeout and breaker \u2014 never a second worker manager, billing engine or KAG. Documents, repositories, secrets and the read-only workers/reports/billing displays are the admin surface.",
        "Measures of effectiveness": "`docs/plans/slices/S09-documents-integrations.md` \u00a77: a 1 MiB upload\u2192list\u2192download round-trips with SHA-256 equal to `content_hash`, delete returns 404 and the object key is gone (`object_store::head` \u2192 NotFound); a 10 MiB upload is 413 and 10 MiB\u22121 accepted; a rotated secret returns no plaintext and the row is write-only; workers render live rows and a stopped service shows a banner; each report number equals its SQL count; every external has `timeout_ms` and `python3 scripts/check-egress.py --check` passes (40 declared transports over 767 source files); billing has no write action. Targets: `documents_roundtrip`, `documents_limits`, `documents_ingest`, `secrets_never_revealed`, `externals_declared`, `reports_match_sql`, `repositories_crud`, `s07_requests`.",
        "Ownership": "S09 is the owning programme project and a fresh session is its executor. The conveyor is the sole authorizer of bytes (no presigned URLs); there is no secret reveal action; every external call is a declared action; reports are live queries plus a document row."
      },
      "created_at": "2026-12-04T05:43:12.724738+00:00",
      "enacting_actions": [],
      "id": "01a23f93-fcd6-7bb3-8c27-e48942b63c77",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-71f1-a403-c9abe52c1888",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S09",
      "updated_at": "2026-12-04T05:43:16.88894+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
