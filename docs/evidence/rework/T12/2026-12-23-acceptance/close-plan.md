# T12 conditional close plan (NOT admissible on the 2026-12-23 verdict)

This file describes the sanctioned live acts the lead runs **only if** a later T12 re-measure
discharges both residuals and publishes a superseding closure review whose `## Open items`
section is exactly `None.`. On the measured 2026-12-23 verdict the acceptance remains open on two
residuals (see `closure-review.md`), so **none of these acts may run now**:
`projects.close_request` refuses `409 closure_open_items_present` when the project's latest
published `closure-review` document records an open item, and `projects.close` calls the same
guard (`crates/actions/src/programme.rs::assert_closure_reviews_carry_no_open_items`). Do not
execute this plan against the current record.

## Preconditions to measure live before the close request

Read `projects.get`, `pm.get`, and the approval/baseline/snapshot read-backs first; every one of
these must hold (`crates/actions/src/programme.rs::assert_project_can_close`):

- the T12 project row `01a1d039-0d36-7de8-891c-4d3dcf110cf5` is `active` (only an open project
  can request a close);
- the latest published `closure-review` output for T12 has `## Open items` exactly `None.`;
- `acceptance/programme/T12.toml` has `acceptance_open = []` and `docs/evidence/rework/T12.json`
  is green (regenerated with `scripts/verify-project.py --project T12`), so the claim can read
  PROVEN;
- the charter gate is approved; the scope, schedule and cost baselines are approved; the risk,
  issue, assumption and dependency registers are live; the live board-approved delivery contract
  carries a `consistent` Phase-G compliance review (or an active waiver); at least one WBS
  deliverable is accepted; tranche 13 is authorised; the declared closure output
  (`closure-review`) is published; the rework register derives zero open packages; T12 owns no
  open P0.

## Sanctioned acts, in order (2026-12-08 S18 closure precedent, `docs/evidence/record/closure-1876/`)

Each write is one `scripts/programme-record.py` call with its read-back, except the two human
decisions, which go through the `conveyor-approver` user token over HTTP so each records
`decided_by_kind = human`.

### 1. Request the close — `projects.close_request`

Input (`close-request-input.json` prepared at that time):

```json
{
  "id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
  "closure": "<closure narrative: the published superseding closure review id, the discharged residuals and the evidence>",
  "delegation_ref": "01a2757d-d272-74c5-ba5e-0c063c799f5b",
  "evidence": [
    {"kind": "document", "id": "<published superseding closure-review id>"}
  ],
  "reason": "T12 closes on its published closure review after both residuals were discharged"
}
```

The action writes the draft closure asset (`AssetKind::Closure`, key `T12-CLOSURE-<version>`) and
opens the `closure` gate (`kind: pm`); returns `{project_id, status: "requested",
closure_asset_id, approval_id}`. Read back with `projects.get` / `approvals.list`. Its
`delegation_ref` must name the published decision document
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (`assert_delegation_ref`).

### 2. Decide the closure gate — `approvals.decide` (human)

By the designated human approver `conveyor-approver`
(`01a1e8a7-8b23-76a9-9114-aafb95f7a545`), distinct from the requester, over HTTP:

```json
{
  "approval_id": "<approval_id returned by projects.close_request>",
  "decision": "approve",
  "note": "Approve the closure of T12 after its published closure review <id>; the designated human approver decides, distinct from the requester."
}
```

Do **not** pass `delegation_ref` on this decision: `assert_project_can_close` requires at least
one `approve` decision with `decided_by_kind = human` (`409 closure_human_decision_required`),
and a rule/delegate-only approval deadlocks the close (the S05 case, recovered via #1830 in
`docs/evidence/record/reclosure-1429/acts.md`). The deciding approver also approves the draft
closure asset (`closure_asset_not_approved` / `closure_self_approved` otherwise).

### 3. Open the destructive close gate — `approvals.request`

```json
{
  "project_id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
  "gate": "projects.close",
  "kind": "action",
  "action": "projects.close",
  "input": {"id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5"},
  "proposed_input": {
    "id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
    "reason": "<same reason as the close request>"
  },
  "description": "Close T12 after its published closure review <id>",
  "evidence": [
    {"kind": "governed_asset", "id": "<closure_asset_id from projects.close_request>"}
  ]
}
```

The gate opens with target `project/01a1d039-0d36-7de8-891c-4d3dcf110cf5/close`
(`target_projects_close`). Returns the destructive gate `approval_id`.

### 4. Decide the destructive close gate — `approvals.decide` (human)

Same HTTP approver path as step 2, with the destructive gate's `approval_id`, `decision:
"approve"`, and a note naming the published closure review and the distinct human approver.

### 5. Close — `projects.close`

```json
{
  "id": "01a1d039-0d36-7de8-891c-4d3dcf110cf5",
  "reason": "<same reason as the close request>"
}
```

Invoked with `--approval-id <destructive approval_id>` (the action's approval target is
`project/01a1d039-0d36-7de8-891c-4d3dcf110cf5/close`). Read back `projects.get`: the row must
answer `status: closed` with the incremented version. `projects.close` is a status-guarded
transition; a closed or archived row answers `409 conflict`.

### 6. After the close (lead)

- Refresh the design-pack snapshot and regenerate the derived records (`verify-project`,
  `verify-claims`, `closure-open-items`, `build-programme-progress`) from the refreshed snapshot.
- If `seed/programme.json` still reads `active` for T12, record the seed reconciliation as a
  follow-up after a live snapshot publish (the S18 precedent: flipping the seed before a live
  pack publish raises `seed_live_drift`).
- Record every act's input and read-back in this directory (`close-request-input.json`,
  `closure-decide-input.json`, `close-gate-request-input.json`, `close-gate-decide-input.json`,
  `close-input.json`, and their `.out` read-backs), as the 2026-12-20 pack recorded its acts.

## Why this is not run on 2026-12-23

The 2026-12-23 re-measure keeps two residuals open: the production rollback exercise through the
deployment repository and GitOps remains GATED (`docs/evidence/receipts/2094/P4-runtime-rollback.md`,
`p42: applier`), and no T12/BCM acceptance verdict on the live benefit delta is recorded (the
B-LOOP live row still carries the withdrawn 10.0 h baseline, and post 34.51 h misses the 15 h
target). The T12 row stays `active`; no close act is admissible.
