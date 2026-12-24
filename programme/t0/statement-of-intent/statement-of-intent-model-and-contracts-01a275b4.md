---
document_id: "01a275b4-3092-7428-ad24-2738f4e1ac9a"
version: 1
title: "Statement Of Intent — Model and contracts"
project: "T0"
unit: "artefact:T0:statement-of-intent:e9d3c39dc5a127cb"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:19.572412+00:00"
---

# Statement Of Intent — Model and contracts

## Intended use

The statement of intent records the intended use of the work as follows: T0 approves V2 and builds its model and contracts: the ownership matrix, `industry`/`department`/`job_catalogue`/`job_release`/`job_binding`, the decision-ladder types, and the internal `Executor` contract with two live kinds and an extensible `executor_kind`. It is the organisation spine the rest of the delivery plan builds on. The statement is recorded in `architecture.json#/contracts` as contract `01a23f95-33fe-7fad-81fe-a864c8256aae` (titled "Statement of Intent — T0", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d32-7734-98da-fb7f1e2386c7`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:36.668552+00:00`.

## Ownership

The statement records ownership as follows: T0 is the owning V2 delivery project. The ownership matrix (§10.1) makes the conveyor the system of record for each fact it lists, and the executor seam is internal: adding a kind is a new implementation plus one enum value, never an edit to the run loop (D61). The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:44:32.381413+00:00` and updated at `2026-12-04T05:44:36.668552+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-e6d5-7ecd-97b6-dbd7e0259c60`. The live record fields are reproduced verbatim below:

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:36.668552+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "T0 approves V2 and builds its model and contracts: the ownership matrix, `industry`/`department`/`job_catalogue`/`job_release`/`job_binding`, the decision-ladder types, and the internal `Executor` contract with two live kinds and an extensible `executor_kind`. It is the organisation spine the rest of the delivery plan builds on.",
        "Measures of effectiveness": "`docs/SPEC_V2.md` \u00a712 T0 gate: a job is created in the conveyor, a release is published, a binding pins its hash, and a run on a retired binding refuses `409 job_binding_stale`; no concept has two stores; a test-only third executor kind registers without editing the run path.",
        "Ownership": "T0 is the owning V2 delivery project. The ownership matrix (\u00a710.1) makes the conveyor the system of record for each fact it lists, and the executor seam is internal: adding a kind is a new implementation plus one enum value, never an edit to the run loop (D61)."
      },
      "created_at": "2026-12-04T05:44:32.381413+00:00",
      "enacting_actions": [],
      "id": "01a23f95-33fe-7fad-81fe-a864c8256aae",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d32-7734-98da-fb7f1e2386c7",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 T0",
      "updated_at": "2026-12-04T05:44:36.668552+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

The statement's measures of effectiveness are: `docs/SPEC_V2.md` §12 T0 gate: a job is created in the conveyor, a release is published, a binding pins its hash, and a run on a retired binding refuses `409 job_binding_stale`; no concept has two stores; a test-only third executor kind registers without editing the run path. The statement is the Phase `a` contract `01a23f95-33fe-7fad-81fe-a864c8256aae` for project `01a1d039-0d32-7734-98da-fb7f1e2386c7`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:44:36.668552+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
