---
document_id: "01a275b3-f7e4-708e-b7d7-4bebb90ea4d7"
version: 1
title: "Statement Of Intent — Skeleton — workspace, tenancy, auth, jobs, SSE"
project: "S02"
unit: "artefact:S02:statement-of-intent:6a8ce6a970b37a43"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:00.090993+00:00"
---

# Statement Of Intent — Skeleton — workspace, tenancy, auth, jobs, SSE

## Intended use

S02 builds the ten-member workspace and the single binary (`serve | migrate | worker | admin`) over Postgres 18: eleven platform tables, forced RLS, OIDC/dev auth, a fail-closed licence gate, a fenced job runner, a replaying SSE stream, and the compose stack with the same port inside and outside.

This statement is recorded on the live `statement_of_intent` contract `01a23f92-a685-77f9-916b-ffe7399b2a51` titled "Statement of Intent — S02" at phase `a`, version 2, for project `01a1d039-0d27-7b45-abb5-bf851a4c3d4a`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:41:49.211992+00:00; the record was created at 2026-12-04T05:41:45.089571+00:00 and last updated at 2026-12-04T05:41:49.211992+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-c065-72da-8e41-0d0fc0aa39b7`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c065-72da-8e41-0d0fc0aa39b7`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:49.211992+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S02 builds the ten-member workspace and the single binary (`serve | migrate | worker | admin`) over Postgres 18: eleven platform tables, forced RLS, OIDC/dev auth, a fail-closed licence gate, a fenced job runner, a replaying SSE stream, and the compose stack with the same port inside and outside.",
        "Measures of effectiveness": "`docs/plans/slices/S02-skeleton.md` \u00a77: two tenants are isolated including RLS (runtime role sees 0 of the other tenant; a forged `tenant_id` fails `WITH CHECK`; the owner also sees 0, proving `FORCE`; the superuser sees both); login works (`Bearer dev:alice` \u2192 200 `/api/me`, production exits non-zero); a job survives `kill -9` and is reclaimed on lease expiry with the stale token writing nothing; SSE replays e2, e3 once each in `seq` order; `UPDATE audit_event` is permission-denied; no licence row or unknown status is 403. The gate runs fmt, clippy `-D warnings`, the workspace tests, `--print-openapi`, `migrate`, and `docker compose up -d --build` then `/health/ready`.",
        "Ownership": "S02 is the owning programme project (issues #12) and a fresh session is its executor. The database roles are `conveyor_migrate` (owner, superuser-created) and `conveyor_runtime` (NOSUPERUSER NOBYPASSRLS); `migrate` asserts `rolsuper = false AND rolbypassrls = false` and aborts otherwise."
      },
      "created_at": "2026-12-04T05:41:45.089571+00:00",
      "enacting_actions": [],
      "id": "01a23f92-a685-77f9-916b-ffe7399b2a51",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S02",
      "updated_at": "2026-12-04T05:41:49.211992+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S02 is the owning programme project (issues #12) and a fresh session is its executor. The database roles are `conveyor_migrate` (owner, superuser-created) and `conveyor_runtime` (NOSUPERUSER NOBYPASSRLS); `migrate` asserts `rolsuper = false AND rolbypassrls = false` and aborts otherwise.

Ownership of this intent is recorded against contract `01a23f92-a685-77f9-916b-ffe7399b2a51` ("Statement of Intent — S02", status `live`, phase `a`, version 2, project `01a1d039-0d27-7b45-abb5-bf851a4c3d4a`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:41:49.211992+00:00; the record was created at 2026-12-04T05:41:45.089571+00:00 and updated at 2026-12-04T05:41:49.211992+00:00. The live meta gate for this record is `01a26900-c065-72da-8e41-0d0fc0aa39b7`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:49.211992+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S02 builds the ten-member workspace and the single binary (`serve | migrate | worker | admin`) over Postgres 18: eleven platform tables, forced RLS, OIDC/dev auth, a fail-closed licence gate, a fenced job runner, a replaying SSE stream, and the compose stack with the same port inside and outside.",
        "Measures of effectiveness": "`docs/plans/slices/S02-skeleton.md` \u00a77: two tenants are isolated including RLS (runtime role sees 0 of the other tenant; a forged `tenant_id` fails `WITH CHECK`; the owner also sees 0, proving `FORCE`; the superuser sees both); login works (`Bearer dev:alice` \u2192 200 `/api/me`, production exits non-zero); a job survives `kill -9` and is reclaimed on lease expiry with the stale token writing nothing; SSE replays e2, e3 once each in `seq` order; `UPDATE audit_event` is permission-denied; no licence row or unknown status is 403. The gate runs fmt, clippy `-D warnings`, the workspace tests, `--print-openapi`, `migrate`, and `docker compose up -d --build` then `/health/ready`.",
        "Ownership": "S02 is the owning programme project (issues #12) and a fresh session is its executor. The database roles are `conveyor_migrate` (owner, superuser-created) and `conveyor_runtime` (NOSUPERUSER NOBYPASSRLS); `migrate` asserts `rolsuper = false AND rolbypassrls = false` and aborts otherwise."
      },
      "created_at": "2026-12-04T05:41:45.089571+00:00",
      "enacting_actions": [],
      "id": "01a23f92-a685-77f9-916b-ffe7399b2a51",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S02",
      "updated_at": "2026-12-04T05:41:49.211992+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S02-skeleton.md` §7: two tenants are isolated including RLS (runtime role sees 0 of the other tenant; a forged `tenant_id` fails `WITH CHECK`; the owner also sees 0, proving `FORCE`; the superuser sees both); login works (`Bearer dev:alice` → 200 `/api/me`, production exits non-zero); a job survives `kill -9` and is reclaimed on lease expiry with the stale token writing nothing; SSE replays e2, e3 once each in `seq` order; `UPDATE audit_event` is permission-denied; no licence row or unknown status is 403. The gate runs fmt, clippy `-D warnings`, the workspace tests, `--print-openapi`, `migrate`, and `docker compose up -d --build` then `/health/ready`.

These measures are attached to the same contract `01a23f92-a685-77f9-916b-ffe7399b2a51` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-c065-72da-8e41-0d0fc0aa39b7`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:41:49.211992+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S02 builds the ten-member workspace and the single binary (`serve | migrate | worker | admin`) over Postgres 18: eleven platform tables, forced RLS, OIDC/dev auth, a fail-closed licence gate, a fenced job runner, a replaying SSE stream, and the compose stack with the same port inside and outside.",
        "Measures of effectiveness": "`docs/plans/slices/S02-skeleton.md` \u00a77: two tenants are isolated including RLS (runtime role sees 0 of the other tenant; a forged `tenant_id` fails `WITH CHECK`; the owner also sees 0, proving `FORCE`; the superuser sees both); login works (`Bearer dev:alice` \u2192 200 `/api/me`, production exits non-zero); a job survives `kill -9` and is reclaimed on lease expiry with the stale token writing nothing; SSE replays e2, e3 once each in `seq` order; `UPDATE audit_event` is permission-denied; no licence row or unknown status is 403. The gate runs fmt, clippy `-D warnings`, the workspace tests, `--print-openapi`, `migrate`, and `docker compose up -d --build` then `/health/ready`.",
        "Ownership": "S02 is the owning programme project (issues #12) and a fresh session is its executor. The database roles are `conveyor_migrate` (owner, superuser-created) and `conveyor_runtime` (NOSUPERUSER NOBYPASSRLS); `migrate` asserts `rolsuper = false AND rolbypassrls = false` and aborts otherwise."
      },
      "created_at": "2026-12-04T05:41:45.089571+00:00",
      "enacting_actions": [],
      "id": "01a23f92-a685-77f9-916b-ffe7399b2a51",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d27-7b45-abb5-bf851a4c3d4a",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S02",
      "updated_at": "2026-12-04T05:41:49.211992+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
