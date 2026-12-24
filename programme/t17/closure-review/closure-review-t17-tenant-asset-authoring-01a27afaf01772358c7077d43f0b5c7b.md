---
document_id: "01a27afa-f017-7235-8c70-77d43f0b5c7b"
version: 1
title: "Closure review — T17 Tenant asset authoring"
project: "T17"
unit: "T17"
category: "closure-review"
published_at: "2026-12-15T18:35:34.213084+00:00"
---

---
document: T17/closure-review
version: 1
status: published
project: T17
category: closure-review
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-11-25
artifact_kind: closure-review
phase: G
plateau: capability
---

# T17 — Tenant asset authoring: closure review

Whether the project delivered its acceptance, on its evidence, and the decision that follows.

## Outcome vs acceptance

| Acceptance criterion | Evidence | Result |
|---|---|---|
| A short brief plus documents drafts a catalogue of departments and jobs | `crates/actions/tests/authoring.rs::a_chat_brief_drafts_the_org_and_job_catalogue` | pass |
| Documents yield linked procedure and policy drafts | `authoring.rs::documents_yield_linked_procedure_and_policy_drafts`; `authoring.rs::a_draft_that_references_an_unpublished_asset_is_refused` | pass |
| A reviewed catalogue publishes with its decisions | `authoring.rs::a_reviewed_catalogue_publishes_with_its_decisions`; `crates/actions/tests/authoring_standard.rs`; `apps/web/e2e/authoring.spec.ts` | pass |
| No asset publishes itself | `crates/actions/tests/asset_review.rs::the_authoring_job_cannot_publish_its_own_asset`, `::a_non_human_decision_cannot_complete_an_asset_gate` | pass |
| No asset widens a tool grant | `asset_review.rs::an_asset_never_widens_a_tool_grant` | pass |
| The delivery is on main and gated | issues #87 (PR #632, `c29c7f52`), #629 (PR #659, `38334552`), #655 (PR #687, `ca392a97`); `actions:authoring` = `exists` (`v2-coverage.md`) | pass |

## Evidence

- Delivery merges: `c29c7f52d939` (PR #632), `38334552e9b8` (PR #659), `ca392a97d7d8` (PR #687).
- Behaviour: the `authoring.rs`, `authoring_standard.rs` and `asset_review.rs` scenarios; the
  real-app authoring E2E.
- Dependencies: T3 (#74) and T16 (#85) are closed; the live procedure/policy ingestion is T16's
  capability, and this project's tests prove the linked drafts and the refused dependency order.
- The inception set: `docs/plans/inception/T17/`.

## Open items

None. No open rework items remain: all six acceptance criteria pass on the recorded merges (PR #632 `c29c7f52d939`, PR #659 `38334552e9b8`, PR #687 `ca392a97d7d8`) and the checked-in scenarios; dependencies T3 (#74) and T16 (#85) are closed; the publish-time dependency check is delivered in `crates/store/src/authoring.rs::asset_publish_tx` with `scripts/check-claims.py --publish-order`; and the live T17 row reads `status: closed` under the tranche-5 authorisation recorded 2026-11-28 (read-back `docs/evidence/receipts/2237/programme-live-readback.md`).

## Decision

Close. Acceptance is met on the evidence above; the listed items are recorded as scoped refusals or
another unit's capability, and no tranche authorisation is manufactured.

## Record

- Recorded 2026-12-14, #2592: the earlier bullets are delivered — the publish-time dependency check
  is `crates/store/src/authoring.rs::asset_publish_tx` + `scripts/check-claims.py --publish-order`;
  #655/PR #687 is cited; the T17 gate command is `bash scripts/ci/tests/t17_gate.sh`.
- Recorded 2026-12-15, #2237: the tranche-5 authorisation is recorded live — tranche 5 row
  `01a1e9e0-fe45-77e0-993a-d571fecc5ec1` authorised `2026-11-28T21:46:39Z` by the tranche-4
  `continue` review `01a2241f-e3dd-7079-b4c6-40cbed252f8b`; T17 reads `status: closed`. Read-back:
  `docs/evidence/receipts/2237/programme-live-readback.md`.
