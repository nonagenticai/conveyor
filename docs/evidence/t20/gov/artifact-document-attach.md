# T20 — Solution concept — attach the published document

Action `architecture.artifacts_update` for artefact 01a25031-ca55-7cf3-b474-c57522374436, If-Match 1: the engine refuses a diagram artefact's approval until `document_id` is set (`409 the diagram artefact is incomplete`); the architecture-artifact document it cites is 01a25037-b0b2-73e5-a452-c0f871c6a97f.


```
== write: architecture.artifacts_update ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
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
  "version": 2
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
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
  "version": 2
}
```

```
== write: architecture.artifacts_update ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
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
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Solution Concept"
  },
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
  "version": 3
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-143c-73a5-8820-83771e8602ca",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "id": "01a25031-ca55-7cf3-b474-c57522374436",
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Solution Concept"
  },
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
  "version": 3
}
```

```
== write: architecture.artifacts_update ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-1456-7505-bb5b-5b8656aa8a1b",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "entries": [
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Command structure",
      "axis_b": "positions",
      "id": "01a25034-d417-7da5-b088-a0ada6d09bd6",
      "position": 0,
      "value": {
        "realisation": "A seat with a parent, an authority set and a holder; the four charts are projections of the one graph (D70, D71)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Authority resolution",
      "axis_b": "authority",
      "id": "01a25034-d43b-75fb-aab1-0b77aa660af2",
      "position": 1,
      "value": {
        "realisation": "The precheck resolver and positions.escalate_for; a grant withholds, never adds (D73, D76)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Accountable assignment",
      "axis_b": "raci",
      "id": "01a25034-d459-7efa-ac8c-d0a9b114a740",
      "position": 2,
      "value": {
        "realisation": "raci.matrix over the five subject kinds; exactly one A per subject; the sole-holder exception is visible (D72)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Structured collaboration",
      "axis_b": "collaboration",
      "id": "01a25034-d479-7804-93e3-84c2a07fb59b",
      "position": 3,
      "value": {
        "realisation": "consultation, review, handoff and co-assignment requests; a handoff is still a card."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Recorded messaging",
      "axis_b": "messages",
      "id": "01a25034-d4a0-795e-b037-8aceea84cae4",
      "position": 4,
      "value": {
        "realisation": "message_thread and message; a thread resolves into a card or an approval, never a decision (D75)."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Computed work surface",
      "axis_b": "queues",
      "id": "01a25034-d4bf-7412-842e-b12a51e0aedf",
      "position": 5,
      "value": {
        "realisation": "position_queue, working_set and team_queue over card, run and lease; no stored surface."
      },
      "version": 1
    },
    {
      "artifact_id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
      "axis_a": "Accountable benefit ownership",
      "axis_b": "benefits",
      "id": "01a25034-d4df-7679-a58e-b7fad5b545ec",
      "position": 6,
      "value": {
        "realisation": "benefits.accountable_seat resolves the A over the project (else programme), else the change chain's approve seat."
      },
      "version": 1
    }
  ],
  "id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Capability Map"
  },
  "phase_code": "b",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The capabilities the command structure provides, their action families and rules.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7B1 of the T20 architecture design; the context boundary.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Business capability map",
  "version": 2
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "diagram",
  "artifact_type_id": "01a1f2c1-1456-7505-bb5b-5b8656aa8a1b",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": "01a25037-b0b2-73e5-a452-c0f871c6a97f",
  "id": "01a25034-d3c5-7b7d-bd0e-b6331fd116b7",
  "meta": {
    "metamodel": "ArchiMate 3.2",
    "notation": "ArchiMate 3.2",
    "viewpoint": "Capability Map"
  },
  "phase_code": "b",
  "plateau": "hld",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The capabilities the command structure provides, their action families and rules.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7B1 of the T20 architecture design; the context boundary.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Business capability map",
  "version": 2
}
```
