---
document_id: "01a2757e-6d4f-735c-8e92-62dfde61a200"
version: 1
title: "Project Brief — T4 (retrospective, 2026-11-22)"
project: "T4"
unit: ""
category: "project-brief"
published_at: "2026-12-14T17:04:51.062930+00:00"
---

# Project brief — T4 Kanban coach (retrospective, 2026-11-24)

## Outcome

T4 is the kanban coach of the conveyor: an injected failure becomes exactly one coach card, one triage from a closed five-term set, and at most one remedy from a closed six-term set. A repeat signature inside the coach.window escalates through coach.escalation instead of opening a second card; a failed coach run never opens a coach card, so the coach chain settles at one card; and a systemic class opens one measured kata while a transient class opens none. The record claims the slice built (`meta.measured_status: built`) and issue #75 is closed, but the 2026-11-24 acceptance run is red on governance checks and this retrospective does not upgrade the claim to accepted.

## Boundary

Out of scope: the kata lifecycle after open — observe, analyse, hypothesise, propose, measure, adopt — which belongs to T5 (issue #77); the board UI, which belongs to S12; card writes outside the action registry; and any second board, comment or membership store. The coach opens a kata but never adopts one: adoption is a human decision carrying evals:approve.

## Reuse sources

The board card, the process run and the approval primitive from P0; the failed-run provenance from T3, on which the dependency line places T4; the action registry and its HTTP/MCP parity; the policy ladder, reused for coach.window; and the kata action family in `crates/actions/src/kata.rs`, which supplies the systemic-learning hand-off. The gate instrument reuses the repository's evidence convention: a sha-bound JSON run under `docs/evidence/rework/`.

## Inception units

This retrospective is the inception record. It carries the charter, the Statement of Architecture Work 01a2028b-dde6-7ed4-9e47-6e582f2341d8, the seven mandatory Phase A–D artefacts 01a2028c-33a0-76d6-acd6-57365a79dd10, 01a2028c-6415-7dbb-bb08-ef2baa58aaa4, 01a2028c-94d6-7e50-9d94-9e94feda14aa, 01a2028c-c575-749c-a0c8-82c44effa477, 01a2028c-f584-75ea-90cd-b929dd945aa4, 01a2028d-27ab-7464-918c-e0e07c1a43dc and 01a2028d-57ed-7267-ab06-1a3585f3acd8, the delivery contract 01a2028d-942b-759a-ad59-ab9c38629977 and the one WBS deliverable whose WSJF inputs are 10, 8, 9 and 13.

## Dependencies

T4 depends on T3 for the failed-run provenance that supplies the interruption signature, and on P0 for the board card, the process spine, the action registry and the approval primitive. It hands systemic classes to T5. Governance dependencies are the approved scope baseline 01a2028d-e17b-793d-9ea2-fe4f7f8e2b72, the tranche-4 authorisation 01a22231-474d-7ce9-bc57-8bb7c99c2dbb and the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14.

## Acceptance

SPEC_V2 §12's four clauses, bound to twelve named tests by `scripts/check-t4-coach-gate.py`: one card, one triage and one remedy per interruption; repeat escalation without retry; no coach card about a coach card; and one measured kata for a systemic class, with escalation when no instrument is pinned and no kata for a transient class. The acceptance instrument is `acceptance/programme/T4.toml`. At the snapshot the gate is red: `docs/evidence/rework/T4.json` fails the charter check on the missing transport, the review on its delegation reference, the artefact standard on fifteen open packages and the rework check on the P1 package `std-togaf-phase-g-t4-g:T4`.

## Capabilities

Eight capabilities: interruption capture, closed triage, remedy execution, repeat-signature escalation, recursion containment, systemic learning through one measured kata, human decision gates for escalation, ask and adoption, and conformance evidence through the sha-bound gate instrument. Each is declared built with a named code or test carrier; none is recorded as accepted at this snapshot.

## Plan

The retrospective proceeds in the order the rework runner applies: publish the charter and Statement of Architecture Work, create the seven A–D artefacts with their exact titles, record the delivery contract and the WBS deliverable, record the Phase-G review at non_conformant, and publish this brief and the evidence output. It then stops. It does not reissue the closure review, does not take a closure gate, and leaves the project active so the live governance failures can be fixed and the coach gate run under the repository's CI route.
