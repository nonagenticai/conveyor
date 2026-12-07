# T20 — Requirements catalog

Action `architecture.artifacts_create` for project T20, type `requirements_catalog` (a/psa, catalog).
Entries from docs/plans/T20/architecture-design.md; the act is delegated by the published standing delegation 01a1fb9f-ac2d-732d-b274-1079be3dd2b3.


```
== write: architecture.artifacts_create ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-1421-7aa2-9f15-39948d9a84ab",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "entries": [
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R1",
      "axis_b": "condition",
      "id": "01a25031-a2bf-7098-b39e-e5f6b2e2568f",
      "position": 0,
      "value": "A position is a seat, not a person: one command parent, chain \u2208 line|change, six scope kinds.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R2",
      "axis_b": "constraint",
      "id": "01a25031-a2dd-716c-8a6b-4f6cd9629daf",
      "position": 1,
      "value": "A parent is in the same chain at the same or a broader scope (422 position_scope_violation); a loop is 422 position_cycle.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R3",
      "axis_b": "condition",
      "id": "01a25031-a2fb-76d1-a45d-2bf2c2af9d34",
      "position": 2,
      "value": "The line chain is tenant \u2192 department \u2192 job; the change chain is tenant (the portfolio root) \u2192 programme \u2192 project \u2192 work package.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R4",
      "axis_b": "condition",
      "id": "01a25031-a31b-70f1-8210-c4511d81742c",
      "position": 3,
      "value": "Whole-organisation, programme, project and work-package charts are one read; line seats holding a RACI letter over the scope are overlaid.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R5",
      "axis_b": "constraint",
      "id": "01a25031-a339-7684-9782-93d64d4044cc",
      "position": 4,
      "value": "Exactly one A per subject (409 accountable_exists); at least one R (422 responsible_required).",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R6",
      "axis_b": "constraint",
      "id": "01a25031-a359-73b2-aadf-cbf08fe3d1b8",
      "position": 5,
      "value": "One seat is never both A and R (422 dual_control_same_holder); two seats held by one person only when the tenant has exactly one active human member.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R7",
      "axis_b": "constraint",
      "id": "01a25031-a379-7aac-a0ad-d72660757809",
      "position": 6,
      "value": "A position grant withholds, never adds, to the meta-role default (409 authority_escalation_denied).",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R8",
      "axis_b": "condition",
      "id": "01a25031-a398-7409-a7a1-f0645565c705",
      "position": 7,
      "value": "A vacant seat keeps its authority and loses its vote (409 position_vacant); it may not decide or be addressed.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R9",
      "axis_b": "constraint",
      "id": "01a25031-a3b6-7712-ace9-3655e74c0f3d",
      "position": 8,
      "value": "Escalation resolves to the lowest ancestor holding the class, or 409 no_authority_in_chain naming the class and the root.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R10",
      "axis_b": "constraint",
      "id": "01a25031-a3d4-7275-9375-ba643a4f88d6",
      "position": 9,
      "value": "A delegation is time-boxed (ends_at mandatory); a lapsed row is ignored by the resolver, never swept.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R11",
      "axis_b": "constraint",
      "id": "01a25031-a4ce-7030-a97e-f3e179aadcf2",
      "position": 10,
      "value": "A note never moves a card; a thread resolves into a card or an approval, never a decision store.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R12",
      "axis_b": "condition",
      "id": "01a25031-a4f1-7b96-8582-241c02fd4771",
      "position": 11,
      "value": "A handoff is still a card; consultation, review and co-assignment are structured requests; a consultation writes a C row.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R13",
      "axis_b": "condition",
      "id": "01a25031-a526-7a88-8cdb-b0ed98e75b77",
      "position": 12,
      "value": "The three queues are computed over card, run and lease; no stored surface.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R14",
      "axis_b": "condition",
      "id": "01a25031-a547-75c3-a64d-c5db2073e169",
      "position": 13,
      "value": "A benefit resolves to the A over its governing subject, else the change chain's lowest approve seat; vacant 409 position_vacant, none 409 no_authority_in_chain.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R15",
      "axis_b": "delta",
      "id": "01a25031-a567-77d8-8996-fa13fd90e0c0",
      "position": 14,
      "value": "development_project.implementer_id becomes the project-scoped R \u2260 A instance and carries the sole-holder exception.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R16",
      "axis_b": "assumption",
      "id": "01a25031-a586-7438-8c50-288c4bd4f703",
      "position": 15,
      "value": "meeting_attendance.delegated_from is the delegation vocabulary; T20 reuses it.",
      "version": 1
    },
    {
      "artifact_id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
      "axis_a": "R17",
      "axis_b": "constraint",
      "id": "01a25031-a5aa-7b95-bda6-1ce4414f0175",
      "position": 16,
      "value": "T20 touches neither organisation_layer, tenancy, the compiled role matrix, nor the four units.",
      "version": 1
    }
  ],
  "id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The typed conditions, constraints, assumptions and deltas the design satisfies.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A2 of the T20 architecture design; docs/SPEC_V2.md \u00a74.7 and \u00a715.1 D70\u2013D76.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Requirements catalog",
  "version": 1
}
== read-back: architecture.artifacts_get ==
{
  "artifact_kind": "catalog",
  "artifact_type_id": "01a1f2c1-1421-7aa2-9f15-39948d9a84ab",
  "artifact_version": 1,
  "author_id": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
  "change_initiative": "",
  "contract_id": null,
  "document_id": null,
  "id": "01a25031-a276-7687-b3a0-c0ca52f1de96",
  "meta": {},
  "phase_code": "a",
  "plateau": "psa",
  "project_id": "01a249bc-6380-7de8-bf09-8367397aa880",
  "purpose": "The typed conditions, constraints, assumptions and deltas the design satisfies.",
  "reviewed_at": null,
  "reviewer_id": null,
  "scope": "\u00a7A2 of the T20 architecture design; docs/SPEC_V2.md \u00a74.7 and \u00a715.1 D70\u2013D76.",
  "stakeholders": [],
  "status": "draft",
  "superseded_by_id": null,
  "supersedes_id": null,
  "title": "T20 \u2014 Requirements catalog",
  "version": 1
}
```
