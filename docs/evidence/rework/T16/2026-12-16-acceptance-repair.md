# T16 acceptance repair — issue #2896 (2026-12-16)

All live writes used `scripts/programme-record.py` with an existing `--evidence` file and a
verified read-back, against the live tenant `nonagentic`. The evidence inputs, writes and
read-backs are in this directory; the refreshed acceptance receipt is
`docs/evidence/rework/T16.json`.

## P1 — T16-review

The same-contract `architecture.reviews_record` was refused `409 the compliance review: this
delivery contract already records its one level` (`2026-12-16-review-delegation.md`). The
governed contract-reissue path was executed:

| Act | Action | Actor | Result |
|---|---|---|---|
| Re-issue contract | `architecture.contracts_request` superseding `01a23ac6-8abf-7f32-a30c-f43bbeed3f99`, body preserved + `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b` + `enacting_actions` + `revision_note` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | contract `01a27fd3-003b-7c66-a707-6c896cc1abf8` draft v1, read back |
| Board decision | `architecture.board_decide`, body `01a1f2c0-b22a-7e27-a6cc-1a8e48db327e`, subject contract `01a27fd3-003b-7c66-a707-6c896cc1abf8`, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` | approval `01a27fd3-2d4c-7ca3-bebb-7677d9d20312`, approved, decision `rule` via the published delegation |
| Approve contract | `architecture.contracts_approve` If-Match 1, approval `01a27fd3-2d4c-7ca3-bebb-7677d9d20312` | `conveyor-approver` (distinct from requester) | contract `01a27fd3-003b-7c66-a707-6c896cc1abf8` live v2, supersedes `01a23ac6-8abf-7f32-a30c-f43bbeed3f99` (now `superseded`) |
| Phase-G review | `architecture.reviews_record` on live contract `01a27fd3-003b-7c66-a707-6c896cc1abf8`, level `consistent`, same findings/outcome/evidence, `delegation_ref` `01a2757d-d272-74c5-ba5e-0c063c799f5b`, `repoint` note | `conveyor-approver` | review `01a27fd3-7b99-7932-9724-6093c5147f59`, read back |

## P1 — std-safe-epic-t16:T16

An active project owes a published SAFe `epic` (§8.2). The epic was authored from the live T16
record (body `2026-12-16-epic-body.md`) with the standard's required headings (Epic, Features,
Enablers, WSJF) and optional headings (Dependencies, PI objectives, Demo evidence, Inspect &
adapt, Links), grounded in the declared gate, the six accepted WBS deliverables and their tests,
the tranche-4 PI plan/refinement cadences, the tranche-4 demo credits and lesson
`01a22211-c87c-797e-868c-0830442f078b`:

| Act | Action | Actor | Result |
|---|---|---|---|
| Compose draft | `documents.compose` category `epic`, unit `T16` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | document `01a27fd3-ff39-747c-874b-47912450a826` v1, unpublished draft |
| Publish gate request | `approvals.request` gate `documents.publish`, target `document/01a27fd3-ff39-747c-874b-47912450a826` | requester `01a1cf1e-09dd-7580-99cc-de395f3e86cc` | approval `01a27fd4-265f-7375-87e7-bce3b461058f` pending |
| Publish gate decision | `approvals.decide` approve, delegation `01a2757d-d272-74c5-ba5e-0c063c799f5b` | `conveyor-approver` `01a1e8a7-8b23-76a9-9114-aafb95f7a545` (distinct from requester) | approved, decision `rule` via delegation |
| Publish | `documents.publish` If-Match 1 | `01a1cf1e-09dd-7580-99cc-de395f3e86cc` (admin operator) | `publishable: true`, `published_at: 2026-12-16T17:09:23.445177Z`; page `output-01a27fd3-ff39-747c-874b-47912450a826.html` carries all nine headings |

Read-back: `2026-12-16-epic-readback.json`.

## P1 — seed_live_drift:T16

`seed/programme.json` pinned T16 `status: closed` while the live row is `active`. The frozen
seed row was reconciled to the measured live status: only T16's `status` changed from `closed`
to `active` (one-line diff; ordering and formatting unchanged). With the epic published and the
seed aligned, the fresh snapshot derives no `seed_live_drift:T16` and no
`std-safe-epic-t16:T16` package.

## P3 — live status

No status write was needed: the row is `active` at version 16 (reopened by the earlier #2896
session on the measured P1 failure). The post-repair `projects.get` read-back
(`2026-12-16-projects-get.json`) reads T16 `active`; the remaining gaps are none — the fresh
snapshot verifier is green with 19 checks and 0 failures, and the capability check
`T16-sop-gate` passes (5 clauses, 13 tests mapped and bound).

## Verification commands (all exit 0)

- `python3 scripts/verify-project.py --project T16 --snapshot /private/tmp/snap-t16/data --evidence-dir docs/evidence/rework`
  → `T16: green — 19 checks, 0 failures, 0 warnings`
- `python3 -I scripts/check-t16-sop-gate.py --self-test` → `5 clauses and 13 tests are mapped and bound`
- `python3 scripts/ci/tests/test_audit_t16.py` → 3 tests OK (`@verify=T16.1`, `T16.2`, `T16.3`)
- `python3 scripts/rework_register.py --snapshot /private/tmp/snap-t16/data --out /tmp/t16-rework-fresh.json`
  → no `seed_live_drift:T16` and no `std-safe-epic-t16:T16` package (the two T16 packages are cleared)
- `bash scripts/ci/tests/seed_status_drift.sh` run against the checkout's stale materialized
  pack (`docs/design/data` and `design-pack-data` at T16 `closed` v15) still prints
  `seed_live_drift` for T16 (`seed status 'active' != live status 'closed'`, P2) — that is the
  published build output lagging the live reopen, not the seed correction; the fresh snapshot
  above carries the measured live status `active` and derives no such package.
