# Definition of ready — S05 Board (retrospective, 2026-11-28)

## Independent

The slice's dependencies are S03, S04; no other unit's files are touched. The 2026-11-28 rework changes only S05's content pack, `acceptance/programme/S05.toml` and S05's record rows on the #854 lane.

## Negotiable

The outcome is fixed by the gate in `acceptance/programme/S05.toml` and `docs/plans/slices/S05-board.md`; the pack's prose and the sequence of record acts were settled at delivery and are recorded rather than renegotiated here.

## Valuable

The rework removes the 13 live v4 packages that name S05 Board: closed_without_closure_review, std-delivery-acceptance-criteria-s05, std-delivery-definition-of-done-s05, std-delivery-definition-of-ready-s05, std-delivery-user-stories-s05, std-pmp-change-control-s05, std-pmp-project-baseline-s05, std-pmp-project-registers-s05, std-pmp-project-wbs-s05, std-togaf-architecture-artifact-s05, std-togaf-compliance-review-s05, std-togaf-delivery-contract-s05, std-togaf-phase-g-s05-g. It makes the slice's claim auditable: every clause in the gate is carried by a named gate check, and the close or active state is decided by the instrument rather than by a status field.

## Estimable

The baseline is `main@e9628d61a`; the acceptance instrument is `acceptance/programme/S05.toml`; the work is the 13 packages the live audit derives. The WSJF inputs are business value 10, time criticality 8, risk reduction 10, job size 5, recorded in the tranche-4 refinement cadence.

## Small

One project, one content pack, one slice of the #854 lane. The other tranche-4 members, the two code findings and the tranche review remain outside this slice.

## Testable

Every criterion in the acceptance-criteria document carries a verify: the 15 checks of `verify-project.py --project S05`, the content checker, and the live snapshot. None is a prose assertion.

## Dependencies

- blocked-by: S03 — project, board, list, card, card_type and catalogue_entry, `domain::board::may_move` and `card.version`.
- blocked-by: S04 — the ActionSpec derive, the registry and `POST /api/actions/{name}/invocations` with the OpenAPI and MCP projection.
- blocked-by: S02 — event, job, audit_event and `/api/events` SSE with `Last-Event-ID` replay.
- blocks: S12's declared board and card-cockpit surface; S06's control-plane writes over the board (claims).
