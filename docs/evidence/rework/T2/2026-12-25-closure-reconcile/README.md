# T2 closure-review reconciliation — live act pack (issue #3724, executed 2026-12-25)

Superseding `closure-review` output for project T2 (`01a1d039-0d33-7282-b7b0-6dde32c38ab1`),
"Closure review — T2 Decision ladder (record reconciled, 2026-12-25)". **Executed 2026-12-25:**
composed document `01a2ae71-eb66-7113-8549-93fa1ab85827`, gate approval
`01a2ae72-0a52-7004-beec-2da46cb73f6a` approved (`rule` under delegation `01a2757d-…`, approver
`conveyor-approver` distinct from requester), and `documents.publish` recorded it `active`,
`publishable: true`, published `2026-12-25T18:24:08.436901Z`. The inputs carry the final ids.

Supersedes the published closure review `01a2757e-3843-73f6-942d-0952b75ec198` (2026-12-14), page
`docs/design/docs/output-01a2757e-3843-73f6-942d-0952b75ec198.html`, and discharges its three
open items (`v1-t2-3`, `v1-t2-6`, `v1-t2-5`). The `## Open items` section of the body is exactly
`None.`.

## Acts to execute (in order)

| # | Act | Action | Input | Actor / gate |
|---|---|---|---|---|
| 1 | Compose draft | `documents.compose` | `compose-input.json` (title, `project_id`, category `closure-review`, unit `T2`, body equals `closure-review.md`; no `publishable` key) | requester `georgiedekker` `01a1efd4-c3e5-7b74-b32b-1b15683a8c4e` |
| 2 | Request publish | `documents.request_publish` | `request-publish-input.json` (`id: <compose-id>`) | requester |
| 3 | Publish gate | `approvals.request`, gate `documents.publish`, kind `document.publish`, target `document/<compose-id>` | `gate-request-input.json` (substitute `<compose-id>`) | requester |
| 4 | Gate decision | `approvals.decide` | `gate-decide-input.json` (substitute `<approval-id>`), delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) |
| 5 | Publish | `documents.publish` | `publish-input.json` (`id: <compose-id>`, `publish: true`) | after the gate is approved |
| 6 | Read back | `documents.get` | `{"id": "<compose-id>"}` | record body, category, unit, gate and publication fields |

`compose-input.json` omits `publishable`: `documents.compose` refuses `publishable: true` with 409
`publish_requires_gate`; the approved `documents.publish` act sets the published state.

## Offline checks performed (2026-12-25, read-only)

- `bash scripts/ci/tests/closure_t2_decision_ladder.sh` exits 0:
  - `ok: CLOWN.T2.1 v1-t2-3 is carried by OPEN #3065 and the refinement publish-gate witnesses are present (T2 gate self-test exit 0)`
  - `ok: CLOWN.T2.2 v1-t2-6 is carried by OPEN #3065 and the human-decision gate-binding witnesses are present`
- `python3 -I scripts/check-t2-decision-ladder-gate.py --self-test` exits 0:
  `t2-decision-ladder-gate: 4 clauses and 22 tests are mapped`.
- `python3 -I scripts/check-t2-decision-ladder-gate.py --check` exits 0:
  `t2-decision-ladder-gate: evidence at c2977284dd93fe52cc710bef05943ab61231fd38 covers all 22 named tests`.
- `docs/evidence/rework/T2-gate.json`: `exit: 0`, 22 filters, 22 tests passed,
  `ran_at: 2026-12-25T00:46:02.823820+00:00`.
- `docs/evidence/rework/T2.json`: green, 19 checks, 0 failures.
- T2 closure gate `01a20060-baee-70c8-babc-9a959e21fb82`: approval decision
  `01a20060-cf0f-739b-955e-ea49005273da` by `conveyor-approver` in
  `docs/design/data/work.json`; T2 project row `closed`, version 15 in
  `docs/design/data/programme.json`.

## Prior review and pack

- Prior review: `01a2757e-3843-73f6-942d-0952b75ec198` (2026-12-14), page
  `docs/design/docs/output-01a2757e-3843-73f6-942d-0952b75ec198.html`.
- Historical T2 rework pack: `docs/evidence/rework/T2/` contains `acts.md`, `content.json` and
  `transcript.jsonl`; the successor pointer naming both reviews is
  `docs/evidence/rework/T2/README.md`. This directory is the successor act pack.

## Measured gaps and uncertainties (reported, not hidden)

- `docs/evidence/rework/T2.json` was re-probed green (19 checks, 0 failures) on the fresh
  snapshot: `generated_at` `2026-12-25T18:33:53.999527+00:00`, snapshot `generated_at:
  2026-12-25T18:25:06.822182+00:00`, `git_sha:
  3d38a377cf71c0afb8c06846e83e67f083e7143f`; the gate self-test at that snapshot maps 22 tests.
  The accepted T2 project-risk row `01a2ae6c-0c4e-7bbe-b687-d7dd522d6e30` makes
  `T2-artefact-standard` pass.
- `docs/evidence/closure-open-items.json` records the three T2 item rows under review key
  `output-01a2660d-e03f-7139-85e0-8cf31674417a` (identical title); the review key
  `output-01a2757e-3843-73f6-942d-0952b75ec198` has `items: []` in that ledger. The harness matches
  the item rows to OPEN #3065 and exits 0. The closure-review body cites both facts.
- Issue `#2254`: it is not present as an issue row in `docs/design/data/issues.json` (snapshot
  provenance `2026-12-25T03:05:54Z`, 1868 issues), and git history records `#2254` as PR `#2254`
  (`25c3730c21`, "#2233 closure residue: T9/T10/T13, S06/S18 and T19/S16 items are delivered"),
  which is not the v1-t2-5 change. The v1-t2-5 source comment in
  `crates/actions/tests/tool_platform.rs:861` cites `(#2254)`; the recorded resolution is the SPEC
  §7.5 amendment commit `624abeb4f5` and `docs/evidence/v1-conformance-findings.json` `resolved_by`
  commit `fa0ba44ac`, test `crates/actions/tests/tool_budget.rs`.
## Files

- `closure-review.md` — the published body (`## Open items` `None.`).
- `compose-input.json` — `documents.compose` payload; `body` equals `closure-review.md`.
- `request-publish-input.json`, `gate-request-input.json`, `gate-decide-input.json`,
  `publish-input.json` — executed act inputs carrying document
  `01a2ae71-eb66-7113-8549-93fa1ab85827` and gate approval
  `01a2ae72-0a52-7004-beec-2da46cb73f6a`.
- `compose.out`, `request-publish.out`, `gate-request.out`, `gate-decide.out`,
  `gate-readback.json`, `publish.out`, `documents-get.json` — live outputs and read-backs.
- `risk-create-input.json`, `risk-create-evidence.md`, `risk-create.out` — the accepted T2
  project risk register row `01a2ae6c-0c4e-7bbe-b687-d7dd522d6e30` created before the receipt.

## 2026-12-26 U3.1/U3.3 re-probe note

The receipt `docs/evidence/rework/T2.json` was re-probed at the same installed snapshot
(`git_sha 3d38a377cf71c0afb8c06846e83e67f083e7143f`) after `acceptance/programme/T2.toml`
gained the behavioural declared-rules harness checks, `[[scenario]]`/`[[scope]]` coverage and
fresh keyed `docs/evidence/rework/T2/scenario-runs.json` receipts. It is green with 23 checks
and 0 failures; the published closure-review body remains immutable.
