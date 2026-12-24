---
document_id: "01a275b4-2c52-750d-8fa7-3cb10d2e8cf0"
version: 1
title: "Statement Of Intent — Eval builder"
project: "S19"
unit: "artefact:S19:statement-of-intent:1ba49d82d477f6df"
category: "statement-of-intent"
published_at: "2026-12-14T18:02:19.373869+00:00"
---

# Statement Of Intent — Eval builder

## Intended use

S19 turns the `build-eval` and `eval-audit` methods into an ordinary product surface: a person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report from rows. It gives "did this prompt, model or procedure change help?" a number with a confidence interval, a per-case transcript and a health audit.

This statement is recorded on the live `statement_of_intent` contract `01a23f94-ef4c-7c60-9b93-09d1e5796a5d` titled "Statement of Intent — S19" at phase `a`, version 2, for project `01a1d039-0d31-77b6-80e2-1c7205d63f99`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` on 2026-12-04T05:44:18.953178+00:00; the record was created at 2026-12-04T05:44:14.791193+00:00 and last updated at 2026-12-04T05:44:18.953178+00:00, with status `live` and approval id not recorded. The live meta gate for this record is `01a26900-e33e-7b27-8849-2ab4c6cbd8bc`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-e33e-7b27-8849-2ab4c6cbd8bc`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:18.953178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S19 turns the `build-eval` and `eval-audit` methods into an ordinary product surface: a person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report from rows. It gives \"did this prompt, model or procedure change help?\" a number with a confidence interval, a per-case transcript and a health audit.",
        "Measures of effectiveness": "`docs/plans/slices/S19-eval-builder.md` \u00a77: ten tables are RLS-forced and migration 0026 is in `_sqlx_migrations`; the `eval_id` partial sign-off index refuses a second pending sign-off; no run occurs without both sign-offs and an edit voids one; `subject_input_carries_no_expected_bytes`; an agent reads the instrument but never the held-out half; a failed attempt cannot occupy the `(case, rep)` slot; no eval table has a cost column; the controls give oracle \u2248100% and null \u22480%; variant grammar, grade-object shape and label length are DB invariants; no answer-key or sign-off action is machine-reachable; `--check-lock` and the full gate pass.",
        "Ownership": "S19 is the owning programme project (issues #23, #46). Building is not signing: `evals:approve` is held by owner/admin only and deliberately not by the machine-only `kata_executor`; the answer key is structurally unreachable; cost is derived from `inference_call`, never stored."
      },
      "created_at": "2026-12-04T05:44:14.791193+00:00",
      "enacting_actions": [],
      "id": "01a23f94-ef4c-7c60-9b93-09d1e5796a5d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S19",
      "updated_at": "2026-12-04T05:44:18.953178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Ownership

S19 is the owning programme project (issues #23, #46). Building is not signing: `evals:approve` is held by owner/admin only and deliberately not by the machine-only `kata_executor`; the answer key is structurally unreachable; cost is derived from `inference_call`, never stored.

Ownership of this intent is recorded against contract `01a23f94-ef4c-7c60-9b93-09d1e5796a5d` ("Statement of Intent — S19", status `live`, phase `a`, version 2, project `01a1d039-0d31-77b6-80e2-1c7205d63f99`). The requesting principal is `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and the approving actor is `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at 2026-12-04T05:44:18.953178+00:00; the record was created at 2026-12-04T05:44:14.791193+00:00 and updated at 2026-12-04T05:44:18.953178+00:00. The live meta gate for this record is `01a26900-e33e-7b27-8849-2ab4c6cbd8bc`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:18.953178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S19 turns the `build-eval` and `eval-audit` methods into an ordinary product surface: a person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report from rows. It gives \"did this prompt, model or procedure change help?\" a number with a confidence interval, a per-case transcript and a health audit.",
        "Measures of effectiveness": "`docs/plans/slices/S19-eval-builder.md` \u00a77: ten tables are RLS-forced and migration 0026 is in `_sqlx_migrations`; the `eval_id` partial sign-off index refuses a second pending sign-off; no run occurs without both sign-offs and an edit voids one; `subject_input_carries_no_expected_bytes`; an agent reads the instrument but never the held-out half; a failed attempt cannot occupy the `(case, rep)` slot; no eval table has a cost column; the controls give oracle \u2248100% and null \u22480%; variant grammar, grade-object shape and label length are DB invariants; no answer-key or sign-off action is machine-reachable; `--check-lock` and the full gate pass.",
        "Ownership": "S19 is the owning programme project (issues #23, #46). Building is not signing: `evals:approve` is held by owner/admin only and deliberately not by the machine-only `kata_executor`; the answer key is structurally unreachable; cost is derived from `inference_call`, never stored."
      },
      "created_at": "2026-12-04T05:44:14.791193+00:00",
      "enacting_actions": [],
      "id": "01a23f94-ef4c-7c60-9b93-09d1e5796a5d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S19",
      "updated_at": "2026-12-04T05:44:18.953178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```

## Measures of effectiveness

`docs/plans/slices/S19-eval-builder.md` §7: ten tables are RLS-forced and migration 0026 is in `_sqlx_migrations`; the `eval_id` partial sign-off index refuses a second pending sign-off; no run occurs without both sign-offs and an edit voids one; `subject_input_carries_no_expected_bytes`; an agent reads the instrument but never the held-out half; a failed attempt cannot occupy the `(case, rep)` slot; no eval table has a cost column; the controls give oracle ≈100% and null ≈0%; variant grammar, grade-object shape and label length are DB invariants; no answer-key or sign-off action is machine-reachable; `--check-lock` and the full gate pass.

These measures are attached to the same contract `01a23f94-ef4c-7c60-9b93-09d1e5796a5d` in status `live` at version 2 and phase `a`. Supersession is recorded as `supersedes_id` null and `superseded_by_id` null; links are {} and meta is {}. The terminal reason is null. Enacting actions are [] (empty list). The live meta gate for this record is `01a26900-e33e-7b27-8849-2ab4c6cbd8bc`.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:44:18.953178+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S19 turns the `build-eval` and `eval-audit` methods into an ordinary product surface: a person defines one flow, builds an input set, signs off the inputs, chooses metrics and a grader, signs off the grading, runs a pilot and then a baseline, and reads a report from rows. It gives \"did this prompt, model or procedure change help?\" a number with a confidence interval, a per-case transcript and a health audit.",
        "Measures of effectiveness": "`docs/plans/slices/S19-eval-builder.md` \u00a77: ten tables are RLS-forced and migration 0026 is in `_sqlx_migrations`; the `eval_id` partial sign-off index refuses a second pending sign-off; no run occurs without both sign-offs and an edit voids one; `subject_input_carries_no_expected_bytes`; an agent reads the instrument but never the held-out half; a failed attempt cannot occupy the `(case, rep)` slot; no eval table has a cost column; the controls give oracle \u2248100% and null \u22480%; variant grammar, grade-object shape and label length are DB invariants; no answer-key or sign-off action is machine-reachable; `--check-lock` and the full gate pass.",
        "Ownership": "S19 is the owning programme project (issues #23, #46). Building is not signing: `evals:approve` is held by owner/admin only and deliberately not by the machine-only `kata_executor`; the answer key is structurally unreachable; cost is derived from `inference_call`, never stored."
      },
      "created_at": "2026-12-04T05:44:14.791193+00:00",
      "enacting_actions": [],
      "id": "01a23f94-ef4c-7c60-9b93-09d1e5796a5d",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d31-77b6-80e2-1c7205d63f99",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S19",
      "updated_at": "2026-12-04T05:44:18.953178+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
