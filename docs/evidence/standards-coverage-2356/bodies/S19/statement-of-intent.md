# Statement Of Intent — Eval builder

## Intended use

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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

The record the section derives from, or an explicit absence.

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
