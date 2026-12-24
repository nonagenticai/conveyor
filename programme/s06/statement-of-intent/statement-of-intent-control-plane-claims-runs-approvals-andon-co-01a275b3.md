---
document_id: "01a275b3-f91b-7557-a85a-c72c5c0f3758"
version: 1
title: "Statement Of Intent — Control plane — claims, runs, approvals, andon, comms and notifications"
project: "S06"
unit: "artefact:S06:statement-of-intent:bd4c965f91b9f44d"
category: "statement-of-intent"
published_at: "2026-12-14T18:01:49.483749+00:00"
---

# Statement Of Intent — Control plane — claims, runs, approvals, andon, comms and notifications

## Intended use

The statement of intent records the intended use of the work as follows: S06 turns claims, runs, approvals, andon and notifications into one durable control plane: one conditional `UPDATE` per claim, one `job` row per period, one `message` plus N `delivery` rows per notification, and Telegram as the first channel. The statement is recorded in `architecture.json#/contracts` as contract `01a23f93-2fea-7f71-ad44-9d9bba6fe912` (titled "Statement of Intent — S06", kind `statement_of_intent`, phase code `a`, status `live`, version 2) for project `01a1d039-0d2a-7007-bcd8-29bb24f36b54`. It was requested by `01a1cf1e-09dd-7580-99cc-de395f3e86cc` and approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:42:24.657279+00:00`.

## Ownership

The statement records ownership as follows: S06 is the owning programme project (issues #14). The claim stays on the card row with `claim_fence` as the ABA witness; the andon state is a row and only a person releases it; every cadence is a `schedule` row rather than a timer. The contract record for this statement has `approval_id` `null`, `enacting_actions` `[]`, `links` `{}`, and `meta` `{}`. It was created at `2026-12-04T05:42:20.263121+00:00` and updated at `2026-12-04T05:42:24.657279+00:00`, with `superseded_by_id` `null`, `supersedes_id` `null` and `terminal_reason` `null`. The gate recorded for this statement in its metadata is `01a26900-c819-7d71-b5e7-5bf52c7c172f`. The live record fields are reproduced verbatim below:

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

The statement's measures of effectiveness are: `docs/plans/slices/S06-control-plane.md` §7: `golden_path` proves card→claim→run→gate→decide→done with one run, one approval and one `audit_event`/`action_invocation`/`event` each; `approval_dual` proves required_decisions=2 with a refused same-approver repeat; `run_retry` proves `kill -9` → reaped `crashed` → attempt 2 with never two live; `andon` proves 409 and a 60 s park; `delivery_retry` proves `attempts=5`, `state='failed'`; `rg 'setInterval' crates apps` is empty; `decided_by_kind` distinguishes human and agent. Gate targets include `claim_race`, `notifications`, `sse_control`, `channel_inbound`, `approval_expire`. The statement is the Phase `a` contract `01a23f93-2fea-7f71-ad44-9d9bba6fe912` for project `01a1d039-0d2a-7007-bcd8-29bb24f36b54`, approved by `01a1e8a7-8b23-76a9-9114-aafb95f7a545` at `2026-12-04T05:42:24.657279+00:00`; it is `live` at version 2 and its source is `architecture.json#/contracts`.
