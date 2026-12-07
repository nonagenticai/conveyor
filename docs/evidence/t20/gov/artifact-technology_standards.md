# T20 — Technology standards

Action `architecture.artifacts_create` for project T20, type `technology_standards` (d/hld, catalog).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-148a-7b2a-8f3e-77e7d910fcc2",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "PostgreSQL 19",
      "axis_b": "storage",
      "id": "01a25034-f241-78fa-bca3-7af9f5525673",
      "position": 0,
      "value": "ENABLE/FORCE ROW LEVEL SECURITY with tenant_isolation on every new table; the security_invoker recursive view carries the tenant predicate inside the recursion.",
      "version": 1
    },
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "Rust action registry",
      "axis_b": "interface",
      "id": "01a25034-f25f-7c4d-b845-f330fcf40fbc",
      "position": 1,
      "value": "Every action is one ActionSpec \u2192 HTTP + MCP + OpenAPI + generated client; no new event kind.",
      "version": 1
    },
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "Leptos console",
      "axis_b": "presentation",
      "id": "01a25034-f27d-7b24-af7e-a61ca80cbec6",
      "position": 2,
      "value": "The existing CSR/WASM console on the same binary and port serves /organisation/chart, /organisation/raci and /organisation/positions/:id.",
      "version": 1
    },
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "Walk client",
      "axis_b": "presentation",
      "id": "01a25034-f29c-7c38-87ca-2bb8719af673",
      "position": 3,
      "value": "The same read routes and action registry; a seat is a view preset, never a privilege.",
      "version": 1
    },
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "Forward-only migrations",
      "axis_b": "build",
      "id": "01a25034-f2bb-7dd6-aa30-5a62a8a68735",
      "position": 4,
      "value": "0119, 0121 and 0122 carry their ledger rows; application on the live Postgres is to record.",
      "version": 1
    },
    {
      "artifact_id": "01a25034-f203-76fa-bdaf-31380cda2858",
      "axis_a": "Exclusions",
      "axis_b": "constraint",
      "id": "01a25034-f2da-7cf9-b729-51af1e6e9e17",
      "position": 5,
      "value": "No Redis, no new port, no hosted model, no graph or chat service, no second frontend, no stored chart, queue or metric.",
      "version": 1
    }
  ],
  "id": "01a25034-f203-76fa-bdaf-31380cda2858",
  "meta": {},
  "phase_code": "d",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The platform the command structure runs on and what it deliberately does not add.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7D1 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Technology standards",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-148a-7b2a-8f3e-77e7d910fcc2",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25034-f203-76fa-bdaf-31380cda2858",
  "meta": {},
  "phase_code": "d",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The platform the command structure runs on and what it deliberately does not add.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7D1 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Technology standards",
  "version": 1
}
```
