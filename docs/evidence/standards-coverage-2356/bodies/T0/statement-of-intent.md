# Statement Of Intent — Model and contracts

## Intended use

The record the section derives from, or an explicit absence.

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

## Ownership

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
