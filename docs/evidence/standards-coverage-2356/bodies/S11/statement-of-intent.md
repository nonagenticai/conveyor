# Statement Of Intent — Processes, steps and SOPs — executable documentation

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:43:34.923974+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S11 makes a published procedure drive one card: an ordered sequence of steps, each a registry action with a resolved input template and an optional approval gate, run as a `run` plus one immutable `run_step` per attempt. The 280 card-type \u00d7 list flows become vocabulary data plus a few procedures, not flows.",
        "Measures of effectiveness": "`docs/plans/slices/S11-procedures.md` \u00a77: author\u2192publish\u2192execute yields three succeeded `run_step` rows with non-empty input/output, a succeeded run and one approval; an unresolved `{{run.inputs.nope}}` is 422 `procedure.template_unresolved`; an unknown action makes publish 422 `procedure.action_unknown`; a retry appends an attempt while the earlier position keeps one row. Gate targets include `process_step`, `process_start`, `process_cancel`, and the publish path freezes a `revision` while flipping the previous published row to retired.",
        "Ownership": "S11 is the owning programme project (issues #15) and was built; the 2026-11-09 amendment renames the sequence to a process and makes a procedure the SOP attached to a step. `procedures:write` is held by owner/admin/member and by the machine-only `kata_executor`; publish validates against the live manifest, the gate catalogue and a legal template."
      },
      "created_at": "2026-12-04T05:43:30.163425+00:00",
      "enacting_actions": [],
      "id": "01a23f94-40ff-76e2-b679-f5f3f90d6d20",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S11",
      "updated_at": "2026-12-04T05:43:34.923974+00:00",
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
      "approved_at": "2026-12-04T05:43:34.923974+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S11 makes a published procedure drive one card: an ordered sequence of steps, each a registry action with a resolved input template and an optional approval gate, run as a `run` plus one immutable `run_step` per attempt. The 280 card-type \u00d7 list flows become vocabulary data plus a few procedures, not flows.",
        "Measures of effectiveness": "`docs/plans/slices/S11-procedures.md` \u00a77: author\u2192publish\u2192execute yields three succeeded `run_step` rows with non-empty input/output, a succeeded run and one approval; an unresolved `{{run.inputs.nope}}` is 422 `procedure.template_unresolved`; an unknown action makes publish 422 `procedure.action_unknown`; a retry appends an attempt while the earlier position keeps one row. Gate targets include `process_step`, `process_start`, `process_cancel`, and the publish path freezes a `revision` while flipping the previous published row to retired.",
        "Ownership": "S11 is the owning programme project (issues #15) and was built; the 2026-11-09 amendment renames the sequence to a process and makes a procedure the SOP attached to a step. `procedures:write` is held by owner/admin/member and by the machine-only `kata_executor`; publish validates against the live manifest, the gate catalogue and a legal template."
      },
      "created_at": "2026-12-04T05:43:30.163425+00:00",
      "enacting_actions": [],
      "id": "01a23f94-40ff-76e2-b679-f5f3f90d6d20",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S11",
      "updated_at": "2026-12-04T05:43:34.923974+00:00",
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
      "approved_at": "2026-12-04T05:43:34.923974+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S11 makes a published procedure drive one card: an ordered sequence of steps, each a registry action with a resolved input template and an optional approval gate, run as a `run` plus one immutable `run_step` per attempt. The 280 card-type \u00d7 list flows become vocabulary data plus a few procedures, not flows.",
        "Measures of effectiveness": "`docs/plans/slices/S11-procedures.md` \u00a77: author\u2192publish\u2192execute yields three succeeded `run_step` rows with non-empty input/output, a succeeded run and one approval; an unresolved `{{run.inputs.nope}}` is 422 `procedure.template_unresolved`; an unknown action makes publish 422 `procedure.action_unknown`; a retry appends an attempt while the earlier position keeps one row. Gate targets include `process_step`, `process_start`, `process_cancel`, and the publish path freezes a `revision` while flipping the previous published row to retired.",
        "Ownership": "S11 is the owning programme project (issues #15) and was built; the 2026-11-09 amendment renames the sequence to a process and makes a procedure the SOP attached to a step. `procedures:write` is held by owner/admin/member and by the machine-only `kata_executor`; publish validates against the live manifest, the gate catalogue and a legal template."
      },
      "created_at": "2026-12-04T05:43:30.163425+00:00",
      "enacting_actions": [],
      "id": "01a23f94-40ff-76e2-b679-f5f3f90d6d20",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2d-7ec6-aef0-4096ea66e7a4",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S11",
      "updated_at": "2026-12-04T05:43:34.923974+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
