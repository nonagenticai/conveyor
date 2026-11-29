# Inception Analysis — T19 Decision forums (meetings) (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 2, track `v2`, ADM phase `G`, plateau `capability`, tranche 4.  The v4 audit derives 15 open packages: std-delivery-acceptance-criteria-t19, std-delivery-definition-of-done-t19, std-delivery-definition-of-ready-t19, std-delivery-user-stories-t19, std-pmp-change-control-t19, std-pmp-project-baseline-t19, std-pmp-project-registers-t19, std-pmp-project-wbs-t19, std-togaf-architecture-artifact-instance-01a20cdd-e71f-7d06-8ca5-701ff6b7d69e, std-togaf-architecture-artifact-instance-01a20cde-0f97-7f74-afd8-7cd74e0990e3, std-togaf-architecture-artifact-instance-01a20cde-371c-7d85-ae2d-780453958bef, std-togaf-architecture-artifact-instance-01a20cde-5f86-7720-9a16-36a964ef255d, std-togaf-architecture-artifact-instance-01a20cde-86d7-7257-a45e-b4731ab423a4, std-togaf-architecture-artifact-instance-01a20cde-adbf-7626-9b2b-58faf7164755, std-togaf-architecture-artifact-instance-01a20cde-d6bd-7cfe-88ad-42a1e6db30a7.

## Reuse sources

- SPEC_V2 §6.8 (Meetings — the decision forum), the T19 row at §12 and decision D66, with the gate at `acceptance/programme/T19.toml`.
- The slice plan `docs/plans/T19-decision-forums.md`: its D1–D8 deliverables, §6 data model and §7 actions.
- The existing approval and approval_decision primitives with the P4 conflict exclusion; the card and its DoD; the run and governed-asset standards; the event and job outbox.
- T9's `governance_body` and T10's `programme_cadence` as declared consumers, not rebuilt here.
- The SvelteKit console with `apps/web/e2e/meetings.spec.ts`, the MCP agent front end and the Telegram surface.

## Build vs reuse

Out of scope: any chat, transcript store or AV product; a calendar dependency (an ICS feed is a read of attendance); an LLM that selects items, decides, infers a position or marks attendance; a second decision store; a rebuild of the approval primitive beyond the participant extension; a rebuild of T9's board or T10's cadence; the T18 UI lane; and ArchiMate-style rendering of minutes. The slice must not fork the approval, card, governed-asset or dependency primitives, and it must not let a position row stand in for a decision. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- T19-R1: The eight meetings suites and meetings.spec.ts have no rework-time run, so the closed record is unproven — The charter, the delivery contract's compliance clause and the evidence gap all state that the 2026-11-24 snapshot holds no rework-time execution of acceptance/programme/T19.toml, the eight meetings suites meetings_policy, meetings_agenda, meetings_attendance, meetings_decision, meetings_outcomes, meetings_human_seat, meetings_metering and meetings_console, or apps/web/e2e/meetings.spec.ts. meta.measured_status says built and the row says closed, but a built status is a record claim, not a gate pass; until the gate runs at a rework head the built claim rests on the snapshot, the CLOSED issues #605 and #606 and the two conformant contract reviews.
- T19-R2: A meeting_position row could be read as a decision, creating the second decision store R-12 forbids — The data entity catalog and the solution concept both fix that meeting_position is rationale, conditions and commitment, never a decision: the only decision rows are approval_decision records on the linked approval, written once per qualifying seat with via='meeting'. The risk is that the web room, the asynchronous queue, the Telegram surface or the MCP front end answers an item from positions, so a meeting appears to decide without close_item and without the stricter-wins arithmetic over quorum, required departments, dual control, evidence and the P4 conflict exclusion.
