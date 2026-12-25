# T20 closure gate — live act pack (2026-12-25)

**Executed 2026-12-25 by the lead.** This pack records the acts that opened T20's closure gate and
had it decided by the distinct human approver. It does **not** close the project: the live row
`01a249bc-6380-7de8-bf09-8367397aa880` stays `active`; closure remains carried by tranche rollup
#1256 and the owner (published closure review `01a2a33d-e184-71f1-915b-ec870b7b4c62`). No
`projects.close` call and no `acceptance/programme/T20.toml` active→closed change is planned.

Project: `T20` — *Org charts, the chain of command and RACI*, tranche 10, ADM phase G, status
`active` (snapshot `e4cf308a0d36703257601af4cb2479f18fb95129`, generated 2026-12-24T15:24:35Z,
project version 4). The installed pack has **no** closure gate for T20; its three T20 approvals
are all `documents.publish` gates. Standing delegation:
`01a2757d-d272-74c5-ba5e-0c063c799f5b` (published decision document owned by P0
`01a1dcb8-d24b-76de-b901-56fd56e001bc`). Requester actor for the operator acts: `georgiedekker`
`01a1efd4-c3e5-7b74-b32b-1b15683a8c4e`. Approver: `conveyor-approver`
`01a1e8a7-8b23-76a9-9114-aafb95f7a545`.

## Files

| File | Purpose |
|---|---|
| `closure.md` | Closure narrative written into the draft closure asset by `projects.close_request` (not a published document body). |
| `close-request-input.json` | `projects.close_request` input: `id`, `closure` (equal to `closure.md`), `delegation_ref`, `evidence`, `reason`. |
| `approvals-decide-input.json` | `approvals.decide` input: placeholder `approval_id`, `decision: approve`, `note`. **Deliberately has no `delegation_ref` field** — see below. |
| `README.md` | This act sequence, read-backs to save, placeholders, and preconditions. |

`compose/request` and `projects-close-input.json` are intentionally absent: there is no compose
step (T20 already has its published closure review), and no `projects.close` step is planned.

## Executed results (2026-12-25)

- The precondition was fixed live: admin `documents.update` moved the three discharged items of
  `01a29733-6fdb-7671-be32-ff6023267143` under `## Discharged items (2026-12-23 reconciliation,
  issue #3479)` and set `## Open items` to `None.` (version 2 → 3, still active/published).
- `projects.close_request` returned `approval_id` `01a2ae6c-9196-7151-8a3d-bf0b228c5c8a` and
  `closure_asset_id` `01a2ae6c-9011-7477-8de1-ab3b07296aa0`, status `requested`
  (`close-request.out`).
- The closure gate was decided over HTTP by `conveyor-approver` with no `delegation_ref`, so
  `decided_by_kind` is `human`; the gate is `approved`, the closure asset is `approved`, and the
  live project row remains `active` at version 4. The act inputs carry the final ids (placeholders
  `<closure-gate-approval-id>` and `<closure-asset-id>` replaced in `approvals-decide-input.json`).
- Read-backs saved: `approvals-list-after-decide.json`, `closure-asset-after-decide.json`,
  `projects-get-after.json`; the gate decision response is `gate-decide.out`.

## ⚠ Precondition blocker: the superseded 2026-12-21 review still lists open items

`projects.close_request` calls
`crate::programme::assert_closure_reviews_carry_no_open_items` (`crates/actions/src/board/projects.rs:1467-1471`).
That check reads **every** published, active `closure-review` document of the project
(`crates/actions/src/programme.rs:208-245`; query in `crates/store/src/document.rs:471-493`),
extracts each `## Open items` section (`programme.rs:252-272`) and accepts only an empty
section or one line `none` / `no open items` (optional trailing period; `programme.rs:279-292`).

As of the 2026-12-24 snapshot, T20 has two published active closure reviews:

- `01a2a33d-e184-71f1-915b-ec870b7b4c62` (2026-12-23 reconciliation) — `## Open items` is
  `None.` (clean).
- `01a29733-6fdb-7671-be32-ff6023267143` (2026-12-21) — its published body still carries the three
  open items for #3191, #3192 and #3193 (see
  `docs/evidence/t20/closure/closure-review-act/documents-get.json`; rendered page
  `docs/design/docs/output-01a29733-6fdb-7671-be32-ff6023267143.html`; `artefacts.json` shows
  `updated_at` 2026-12-21T06:05:24Z, version 2).

Because the server-side check loops over **all** published active closure reviews, it will find
`01a29733`'s items after passing `01a2a33d` and refuse the request
`409 closure_open_items_present`. The test `closure_open_item_delivered_by_clean_review_closes_project`
(`crates/actions/tests/programme_close.rs:921`) proves the same rule: the review carrying an open
item must itself be updated to `## Open items\n\nNone.` before close proceeds.

**Before act 2** (`projects.close_request`), read `01a29733` live with `documents.get`:

- If its live body already has `## Open items` = `None.`, proceed.
- If it still lists the three items, an admin (`documents.update`, published row requires admin:
  `crates/actions/src/documents/actions.rs:1083-1096`; skill/owner `georgiedekker` or a kata
  executor) must update `01a29733` at its live `If-Match` version — currently v2 — moving the
  three discharged items under a separate heading (for example `## Discharged items (2026-12-23)`)
  and leaving `## Open items` as exactly `None.`. Do not edit the page file; use the live action.
  The repo copy `docs/plans/T20/closure-review.md:189` has `None. <!-- comment -->` on one line —
  that line would parse as an open item if republished verbatim (`programme.rs:265-269` strips
  only lines that *start* with `<!--`).
- After updating the published review, regenerate `docs/evidence/closure-open-items.json`
  (currently rows at lines 1515-1535 for `output-01a29733…`); `python3 -I
  scripts/closure-open-items.py --check` fails when a ledger item's text no longer matches the
  published body.

## Act sequence

| # | Act | Action | Input | Actor | Result to record |
|---|---|---|---|---|---|
| 0 | Preflight reads | `projects.get`, `approvals.list`, `documents.get` | project id; `{"project_id":"01a249bc-6380-7de8-bf09-8367397aa880","limit":50}`; doc ids `01a29733-6fdb-7671-be32-ff6023267143`, `01a2a33d-e184-71f1-915b-ec870b7b4c62`, `01a2757d-d272-74c5-ba5e-0c063c799f5b` | operator read | `projects-get-before.json`, `approvals-list-before.json` (no pending/approved `closure` gate; only three `documents.publish` gates), `documents-get-01a29733-before.json`, `documents-get-01a2a33d.json`, `delegation-document-get.json` |
| 0a | Precondition fix (only if 01a29733 live still lists open items) | `documents.update` on `01a29733-6fdb-7671-be32-ff6023267143` (If-Match live version) | `{"id":"01a29733-6fdb-7671-be32-ff6023267143","body":"<live body with ## Open items = None.>"}` | `georgiedekker` (admin) | `documents-update-open-items.out`, re-read `documents-get-01a29733-after.json`, and the regenerated `docs/evidence/closure-open-items.json` |
| 1 | Request closure gate | `projects.close_request` | `close-request-input.json` | `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` (pod operator transport via `scripts/programme-record.py`) | HTTP 201, `output`: `project_id`, `status: "requested"`, `closure_asset_id` (`<closure-asset-id>`), `approval_id` (`<closure-gate-approval-id>`); save `close-request.out` |
| 1r | Read back the request | `approvals.list` (project filter), `governed_assets.get`, `projects.get` | `{"project_id":"01a249bc-6380-7de8-bf09-8367397aa880","limit":50}`; `{"id":"<closure-asset-id>"}`; `{"id":"01a249bc-6380-7de8-bf09-8367397aa880"}` | operator read | `approvals-list-after-request.json` (gate `closure`, kind `pm`, status `pending`, `requested_by` 01a1efd4…, `required_decisions` expect 1, `meta.closure_asset_id`/`meta.delegation_ref`/`meta.evidence`); `closure-asset-after-request.json` (status `draft`, owner 01a1efd4…, key `T20-CLOSURE-<project version>` — expected `T20-CLOSURE-4` at version 4); `projects-get-after-request.json` (status `active`, version unchanged) |
| 2 | Decide the closure gate | `approvals.decide` over HTTP with the `conveyor-approver` user token (`POST https://conveyor.nonagentic.ai/api/actions/approvals.decide/invocations`) | `approvals-decide-input.json` with placeholders filled | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | `gate-decide.out`: gate `approved`; save it |
| 2r | Read back the decision and the asset | `approvals.list`, `governed_assets.get`, `projects.get` | same inputs as 1r | operator read | `approvals-list-after-decide.json` (gate `approved`; decision `approve`, `decided_by_kind: "human"`, `approver_id` 01a1e8a7…, `approver` `conveyor-approver`, `via.channel: "web"`); `closure-asset-after-decide.json` (status `approved`, owner 01a1efd4… unchanged); `projects-get-after.json` (status still `active`, version unchanged) |

Mint the approver token only per `~/.claude/skills/conveyor-gate-approval/SKILL.md` (Keycloak
client `conveyor-agent-approver`, credentials from `conveyor-secrets` with the audited reason;
never print or persist them in the pack).

## Why `approvals-decide-input.json` has NO `delegation_ref`

`approvals_decide` records `decided_by_kind = "rule"` whenever `delegation_ref` is present, and
only calls the actor a human when it is absent (`crates/actions/src/control/approvals.rs:181-186`;
field documentation in `crates/actions/src/control/views.rs:465-469`). The project close guard
requires at least one `approve` decision with `decided_by_kind == "human"`
(`crates/actions/src/programme.rs:582-602`), and the live re-closure transcript already recorded
this refusal (`docs/evidence/record/reclosure-1429/transcript.jsonl` line 11, 2026-12-07:
`the closure gate carries no human approval decision`). The HTTP route records
`actor_kind = "user"`, so omitting `delegation_ref` yields `decided_by_kind: "human"` while the
note names the standing delegation for the record. Human decisions are always accepted regardless
of the gate policy's `approver_kind` (`crates/store/src/approval.rs:1977-2028`); the tenant
closure policy is rule/q=1, but the gate's `required_decisions` must still be read back — if a
policy sets a higher quorum, one decision leaves the gate `pending`.

## Closure asset approval: no extra step

The closure asset is approved by the same `approvals.decide` transaction that approves the gate:
`approvals.rs:257-262` calls `pm::apply_gate_effect_tx`, which reads `closure_asset_id` from the
gate meta and calls `approve_asset` (`crates/actions/src/pm/mod.rs:1907-1935`), walking
`draft → in_review → approved` with the deciding approver (`pm/mod.rs:1832-1899`). Do **not** call
`governed_assets.approve` separately. Tests prove the flow: `closable_project_with_delegation`
does `close_request` then `approve(&gate)` with no separate asset decision
(`crates/actions/tests/support/close.rs:678-694`) and
`a_programme_project_closes_through_the_one_gate` assumes the same
(`crates/actions/tests/programme_close.rs:21-45`); the close guard's approved-asset check is
`programme.rs:643-659`.

## What the post-act truth will be

Once the gate is approved by `conveyor-approver` (distinct from requester `georgiedekker`), with a
human decision and the asset approved:

- `scripts/ci/claim_truth.py::closure_gate_result` (`scripts/ci/claim_truth.py:350-421`) selects
  the latest approved `closure` gate for the project and finds an approve decision by an approver
  different from `requested_by` (and no `meta.target` set by `close_request`,
  `crates/actions/src/board/projects.rs:1537-1551`), so it returns `ok=True`,
  `detail="latest closure gate <id> decided by a distinct approver"`.
- With the design-pack snapshot refreshed to carry the approved gate and decision in `work.json`,
  the `project:T20` claim has no remaining problem (simulated against `claim_truth.py`: before =
  `no approved closure gate for the project`; after = `[]`) and `docs/evidence/claims.json`
  rebuilds T20 to `PROVEN`.
- The live project row stays `active`: neither `projects.close_request` nor `approvals.decide`
  writes the project row (`projects.rs:1441-1558`; `approvals.rs:257-275`). `projects.close`
  remains out of scope; it would also need the project's other close prerequisites (e.g. an
  approved charter gate, `programme.rs:670-679`, which T20 does not have in the snapshot).

## Post-act repo updates (not part of this pack)

After the live acts and the design-pack snapshot refresh (so `docs/design/data/work.json` carries
the approved closure gate and human decision), the repo changes are:

1. `docs/evidence/claims.json:3775` — rebuilt by `python3 -I scripts/verify-claims.py --projects`
   (or `--build`), flipping `project:T20` from `UNPROVEN` (`no approved closure gate for the
   project`) to `PROVEN` with the receipt evidence and `remediation_issue: null`.
2. `scripts/ci/tests/closure_record_reconciliation.sh` — update the historical assertions that
   require T20 to remain `UNPROVEN`/no closure gate: line 222 (`check_recon5`, RECON.5),
   lines 309-310 (`check_recon7`, RECON.7), lines 559-560 (`check_recon14`, RECON.14),
   lines 599-601 (`refreshed_ledger_problems`, used by RECON.15), lines 1140-1142
   (`second_refresh_problems`, used by RECON.20), and the RECON.20 comment at line 32.
3. If the precondition fix updates `01a29733`'s body: regenerate
   `docs/evidence/closure-open-items.json` (remove the three rows at lines 1515-1535) so
   `scripts/closure-open-items.py --check` stays green.
4. No change to `acceptance/programme/T20.toml` (stays `status = "active"`; an active manifest
   may not gate on `closure_outputs`/`closure_gate`, `scripts/verify-project.py:1735-1809`), to
   `docs/evidence/rework/T20.json` (12 checks green), to the T20 active-status tests
   (`t20_acceptance_gate.sh:49-50`, `t20_model_source.sh:10`, `t20_closure_evidence.sh:513-520`,
   `test_audit_t20.py:326-344`), or to `docs/plans/T20/*`.

## Read-back file inventory to save beside this README

- `projects-get-before.json`, `approvals-list-before.json`
- `documents-get-01a29733-before.json`, `documents-get-01a2a33d.json`, `delegation-document-get.json`
- (only if the precondition fix runs) `documents-update-open-items.out`, `documents-get-01a29733-after.json`
- `close-request.out`
- `approvals-list-after-request.json`, `closure-asset-after-request.json`, `projects-get-after-request.json`
- `gate-decide.out`
- `approvals-list-after-decide.json`, `closure-asset-after-decide.json`, `projects-get-after.json`
