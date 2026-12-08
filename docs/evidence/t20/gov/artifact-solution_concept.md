# T20 — Solution concept

Action `architecture.artifacts_create` for project T20, type `solution_concept` (a/psa, diagram).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "position",
      "axis_b": "aggregate root",
      "id": "01a25031-ca96-7f10-965a-4d77c4f3e345",
      "position": 0,
      "value": "A seat with at most one command parent, chain \u2208 line|change, and one scope of tenant, department, programme, project, work_package or capability.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "position_authority",
      "axis_b": "aggregate member",
      "id": "01a25031-cab7-76f3-b35d-c2861dbe9e04",
      "position": 1,
      "value": "position_authority(action, decision_class, allowed, max_effect); allowed=false is a withholding row and a grant never adds to the meta-role.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "position_delegation",
      "axis_b": "aggregate member",
      "id": "01a25031-cad7-791d-8970-5f391c4b4803",
      "position": 2,
      "value": "to_user, authority_class, starts_at, ends_at; a lapsed row is ignored by the resolver, never swept.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "raci_assignment",
      "axis_b": "assignment",
      "id": "01a25031-caf7-7fd3-bbd6-a63d4d7b0054",
      "position": 3,
      "value": "subject_kind and subject_id, letter \u2208 R|A|C|I, position_id; a row names a position, never a user, so a letter cannot escape the chain.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "collaboration_request",
      "axis_b": "structured request",
      "id": "01a25031-cb16-7f9c-8573-361a09606dda",
      "position": 4,
      "value": "kind \u2208 consultation|review|handoff|co_assignment; a handoff names its card; a consultation writes the addressee's C row.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "message_thread + message",
      "axis_b": "messaging",
      "id": "01a25031-cb38-796d-9713-bf5b14e89b95",
      "position": 5,
      "value": "The thread's subject is a card or an approval and resolution_kind is card|approval; thread_id is the sole membership; a note never decides.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "chain_of_command",
      "axis_b": "read model",
      "id": "01a25031-cb68-7cd3-b779-e45d21923f6a",
      "position": 6,
      "value": "(position_id, ancestor_id, depth): the one ancestry read over parent_position_id, security_invoker with the tenant predicate inside the recursion.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "positions.chart",
      "axis_b": "read model",
      "id": "01a25031-cb89-7e60-bc49-adc1eb5b95d7",
      "position": 7,
      "value": "The whole-organisation, programme, project and work-package charts are one graph filtered at scope with the line seats' RACI letters overlaid; no chart is authored.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "position_queue | working_set | team_queue",
      "axis_b": "computed read",
      "id": "01a25031-cbaa-7576-95c6-5a0ef2d09b49",
      "position": 8,
      "value": "Pure joins over card, board, list, lease and run; the surface is derived, so it cannot disagree with the work; no table.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "authority resolver at precheck",
      "axis_b": "gate step",
      "id": "01a25031-cbc7-7c7d-8b26-1382a148d11c",
      "position": 9,
      "value": "position grant or live delegation \u2192 meta-role default \u2192 compiled scope \u2192 refuse; a vacant deciding seat is 409 position_vacant.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "positions.escalate_for",
      "axis_b": "resolution",
      "id": "01a25031-cbea-75a2-a980-6d48a6225d7d",
      "position": 10,
      "value": "The lowest ancestor holding the class, honouring a live delegation; else 409 no_authority_in_chain naming the class and the root.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "benefits.accountable_seat",
      "axis_b": "resolution",
      "id": "01a25031-cc0e-7370-b9cf-8627f5ec24aa",
      "position": 11,
      "value": "The A over the project (else programme), else the change chain's lowest approve seat; vacant is 409 position_vacant.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-ca55-7cf3-b474-c57522374436",
      "axis_a": "approval",
      "axis_b": "the only decision",
      "id": "01a25031-cc2c-7427-a41b-d4bfc6a6c6a8",
      "position": 12,
      "value": "A note and a RACI letter are never a decision; only an approval row decides.",
      "version": 1
    }
  ],
  "id": "01a25031-ca55-7cf3-b474-c57522374436",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The elements of the command structure and how one graph becomes four projections.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A4 and \u00a7C1\u2013C6 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Solution concept",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25031-ca55-7cf3-b474-c57522374436",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The elements of the command structure and how one graph becomes four projections.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A4 and \u00a7C1\u2013C6 of the T20 architecture design.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Solution concept",
  "version": 1
}
```
