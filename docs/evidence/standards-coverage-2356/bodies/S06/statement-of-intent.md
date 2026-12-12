# Statement Of Intent — Control plane — claims, runs, approvals, andon, comms and notifications

## Intended use

The record the section derives from, or an explicit absence.

```json
{
  "category": "statement-of-intent",
  "count": 1,
  "rows": [
    {
      "approval_id": null,
      "approved_at": "2026-12-04T05:42:24.657279+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06 turns claims, runs, approvals, andon and notifications into one durable control plane: one conditional `UPDATE` per claim, one `job` row per period, one `message` plus N `delivery` rows per notification, and Telegram as the first channel.",
        "Measures of effectiveness": "`docs/plans/slices/S06-control-plane.md` \u00a77: `golden_path` proves card\u2192claim\u2192run\u2192gate\u2192decide\u2192done with one run, one approval and one `audit_event`/`action_invocation`/`event` each; `approval_dual` proves required_decisions=2 with a refused same-approver repeat; `run_retry` proves `kill -9` \u2192 reaped `crashed` \u2192 attempt 2 with never two live; `andon` proves 409 and a 60 s park; `delivery_retry` proves `attempts=5`, `state='failed'`; `rg 'setInterval' crates apps` is empty; `decided_by_kind` distinguishes human and agent. Gate targets include `claim_race`, `notifications`, `sse_control`, `channel_inbound`, `approval_expire`.",
        "Ownership": "S06 is the owning programme project (issues #14). The claim stays on the card row with `claim_fence` as the ABA witness; the andon state is a row and only a person releases it; every cadence is a `schedule` row rather than a timer."
      },
      "created_at": "2026-12-04T05:42:20.263121+00:00",
      "enacting_actions": [],
      "id": "01a23f93-2fea-7f71-ad44-9d9bba6fe912",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06",
      "updated_at": "2026-12-04T05:42:24.657279+00:00",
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
      "approved_at": "2026-12-04T05:42:24.657279+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06 turns claims, runs, approvals, andon and notifications into one durable control plane: one conditional `UPDATE` per claim, one `job` row per period, one `message` plus N `delivery` rows per notification, and Telegram as the first channel.",
        "Measures of effectiveness": "`docs/plans/slices/S06-control-plane.md` \u00a77: `golden_path` proves card\u2192claim\u2192run\u2192gate\u2192decide\u2192done with one run, one approval and one `audit_event`/`action_invocation`/`event` each; `approval_dual` proves required_decisions=2 with a refused same-approver repeat; `run_retry` proves `kill -9` \u2192 reaped `crashed` \u2192 attempt 2 with never two live; `andon` proves 409 and a 60 s park; `delivery_retry` proves `attempts=5`, `state='failed'`; `rg 'setInterval' crates apps` is empty; `decided_by_kind` distinguishes human and agent. Gate targets include `claim_race`, `notifications`, `sse_control`, `channel_inbound`, `approval_expire`.",
        "Ownership": "S06 is the owning programme project (issues #14). The claim stays on the card row with `claim_fence` as the ABA witness; the andon state is a row and only a person releases it; every cadence is a `schedule` row rather than a timer."
      },
      "created_at": "2026-12-04T05:42:20.263121+00:00",
      "enacting_actions": [],
      "id": "01a23f93-2fea-7f71-ad44-9d9bba6fe912",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06",
      "updated_at": "2026-12-04T05:42:24.657279+00:00",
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
      "approved_at": "2026-12-04T05:42:24.657279+00:00",
      "approved_by": "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
      "body": {
        "Intended use": "S06 turns claims, runs, approvals, andon and notifications into one durable control plane: one conditional `UPDATE` per claim, one `job` row per period, one `message` plus N `delivery` rows per notification, and Telegram as the first channel.",
        "Measures of effectiveness": "`docs/plans/slices/S06-control-plane.md` \u00a77: `golden_path` proves card\u2192claim\u2192run\u2192gate\u2192decide\u2192done with one run, one approval and one `audit_event`/`action_invocation`/`event` each; `approval_dual` proves required_decisions=2 with a refused same-approver repeat; `run_retry` proves `kill -9` \u2192 reaped `crashed` \u2192 attempt 2 with never two live; `andon` proves 409 and a 60 s park; `delivery_retry` proves `attempts=5`, `state='failed'`; `rg 'setInterval' crates apps` is empty; `decided_by_kind` distinguishes human and agent. Gate targets include `claim_race`, `notifications`, `sse_control`, `channel_inbound`, `approval_expire`.",
        "Ownership": "S06 is the owning programme project (issues #14). The claim stays on the card row with `claim_fence` as the ABA witness; the andon state is a row and only a person releases it; every cadence is a `schedule` row rather than a timer."
      },
      "created_at": "2026-12-04T05:42:20.263121+00:00",
      "enacting_actions": [],
      "id": "01a23f93-2fea-7f71-ad44-9d9bba6fe912",
      "kind": "statement_of_intent",
      "links": {},
      "meta": {},
      "phase_code": "a",
      "project_id": "01a1d039-0d2a-7007-bcd8-29bb24f36b54",
      "requested_by": "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
      "status": "live",
      "superseded_by_id": null,
      "supersedes_id": null,
      "terminal_reason": null,
      "title": "Statement of Intent \u2014 S06",
      "updated_at": "2026-12-04T05:42:24.657279+00:00",
      "version": 2
    }
  ],
  "source": "architecture.json#/contracts"
}
```
