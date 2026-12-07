# T20 — Data entity catalog

Action `architecture.artifacts_create` for project T20, type `data_entity_catalog` (c/hld, catalog).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-1470-71d6-a5a8-2e7d0d615178",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "position",
      "axis_b": "tenant, chain, scope_kind, five typed scope FKs, job_id?, parent_position_id?, holder_user_id?, binding_id?, status, version",
      "id": "01a25034-e30f-7c65-ac74-6d97fbba7e81",
      "position": 0,
      "value": {
        "relationships": "1\u2192* position_authority, position_delegation; self-parent CHECK; unique (tenant, chain, scope, five FKs, job_id, parent) NULLS NOT DISTINCT; RLS FORCE"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "position_authority",
      "axis_b": "position, action, decision_class, allowed, max_effect",
      "id": "01a25034-e32e-7a0e-8558-1fa4bb16dcff",
      "position": 1,
      "value": {
        "relationships": "PK (position_id, action, decision_class); allowed=false withholds"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "position_delegation",
      "axis_b": "position, from/to user, authority_class, starts_at, ends_at, revoked_at",
      "id": "01a25034-e34d-74c3-b36d-48ff9aee14b5",
      "position": 2,
      "value": {
        "relationships": "CHECK ends_at > starts_at; live index WHERE revoked_at IS NULL; lapses, never swept"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "raci_assignment",
      "axis_b": "tenant, subject_kind \u2208 capability|department|programme|project|work_package, subject_id, letter \u2208 R|A|C|I, position_id, version",
      "id": "01a25034-e36c-7346-a946-b85b8264819f",
      "position": 3,
      "value": {
        "relationships": "partial unique uq_raci_accountable WHERE letter='A'; unique uq_raci_cell; RLS FORCE"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "collaboration_request",
      "axis_b": "kind \u2208 consultation|review|handoff|co_assignment, from/to seat, subject kind/id, verdict, card_id",
      "id": "01a25034-e38c-73aa-8733-cdf351f47993",
      "position": 4,
      "value": {
        "relationships": "a handoff names its card (CHECK); one verdict per request"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "message_thread",
      "axis_b": "subject card|approval + id, position_id, status, resolution_kind \u2208 card|approval, resolution_id, resolved_by_position_id",
      "id": "01a25034-e3ba-7a32-a08f-0218a3f0acae",
      "position": 5,
      "value": {
        "relationships": "the subject and resolution CHECKs; a decision store cannot occupy a thread"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "message (extended)",
      "axis_b": "nullable from_position_id, to_position_id, thread_id, intent \u2208 inform|ask|answer|notify",
      "id": "01a25034-e3d9-7c76-9666-180e74f4745f",
      "position": 6,
      "value": {
        "relationships": "thread_id is the sole message\u2192thread membership; free refs stay in meta; delivery rows unchanged"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "chain_of_command (view)",
      "axis_b": "(position_id, ancestor_id, depth) \u2014 the one ancestry read",
      "id": "01a25034-e3f8-72a2-8583-d9bdaba4a2b1",
      "position": 7,
      "value": {
        "relationships": "security_invoker = true; the tenant predicate sits inside the recursion"
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
      "axis_a": "position_queue | working_set | team_queue (computed reads)",
      "axis_b": "ordered card rows over card, board, list, lease, run and chain descendants",
      "id": "01a25034-e418-7651-a150-48c509eeef1f",
      "position": 8,
      "value": {
        "relationships": "pure joins; never stored; orderings and exclusions per the design's C5"
      },
      "version": 1
    }
  ],
  "id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
  "meta": {},
  "phase_code": "c",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The seven table-shaped stores, the ancestry view and the computed queue reads.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7C1 of the T20 architecture design; migrations 0119, 0121 and 0122.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Data entity catalog",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-1470-71d6-a5a8-2e7d0d615178",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25034-e2d0-7740-9f2e-85a75831a7a5",
  "meta": {},
  "phase_code": "c",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The seven table-shaped stores, the ancestry view and the computed queue reads.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7C1 of the T20 architecture design; migrations 0119, 0121 and 0122.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Data entity catalog",
  "version": 1
}
```
