---
document_id: "01a2757c-da7a-75b6-91c1-abfea77f245e"
version: 1
title: "Inception Analysis — T4 Kanban coach (retrospective, 2026-11-28)"
project: "T4"
unit: "T4"
category: "inception-analysis"
published_at: "2026-12-14T17:03:13.433950+00:00"
---

# Inception Analysis — T4 Kanban coach (retrospective, 2026-11-28)

## Current state

The live row at the 2026-11-28 snapshot: `closed` at version 12, track `v2`, ADM phase `G`, plateau `capability`, tranche 4. Interruption capture, classification, remedy execution, escalation, recursion containment, systemic learning, human decision gates and conformance evidence. The v4 audit derives 13 open packages: std-delivery-acceptance-criteria-t4, std-delivery-definition-of-done-t4, std-delivery-definition-of-ready-t4, std-delivery-user-stories-t4, std-pmp-project-registers-t4, std-togaf-architecture-artifact-instance-01a2028c-33a0-76d6-acd6-57365a79dd10, std-togaf-architecture-artifact-instance-01a2028c-6415-7dbb-bb08-ef2baa58aaa4, std-togaf-architecture-artifact-instance-01a2028c-94d6-7e50-9d94-9e94feda14aa, std-togaf-architecture-artifact-instance-01a2028c-c575-749c-a0c8-82c44effa477, std-togaf-architecture-artifact-instance-01a2028c-f584-75ea-90cd-b929dd945aa4, std-togaf-architecture-artifact-instance-01a2028d-27ab-7464-918c-e0e07c1a43dc, std-togaf-architecture-artifact-instance-01a2028d-57ed-7267-ab06-1a3585f3acd8, std-togaf-architecture-artifact-t4.

## Reuse sources

The board card, the process run and the approval primitive from P0; the failed-run provenance from T3, on which the dependency line places T4; the action registry and its HTTP/MCP parity; the policy ladder, reused for coach.window; and the kata action family in `crates/actions/src/kata.rs`, which supplies the systemic-learning hand-off. The gate instrument reuses the repository's evidence convention: a sha-bound JSON run under `docs/evidence/rework/`.

## Build vs reuse

Out of scope: the kata lifecycle after open — observe, analyse, hypothesise, propose, measure, adopt — which belongs to T5 (issue #77); the board UI, which belongs to S12; card writes outside the action registry; and any second board, comment or membership store. The coach opens a kata but never adopts one: adoption is a human decision carrying evals:approve. The Phase-G review records the level `consistent` for the contract this pack requests; its finding names the historical record set as the gap the rework closes rather than claiming a gate pass.

## Risks

- T4-R1: No sha-bound green run of the coach gate exists, so T4's acceptance is unproven — The pack names the twelve tests and the executable instrument scripts/check-t4-coach-gate.py, but the 2026-11-24 snapshot contains no docs/evidence/rework/T4-coach-gate.json run bound to HEAD, and docs/evidence/rework/T4.json is red on T4-charter, T4-review, T4-artefact-standard and T4-rework. Until a sha-bound run is recorded under the repository's CI route, the four SPEC_V2 §12 clauses remain named rather than demonstrated and this retrospective cannot claim acceptance.
- T4-R2: The acceptance run cannot reach the charter transport, so the governance gate fails at its first check — docs/evidence/rework/T4.json fails T4-charter because CONVEYOR_SSH_KEY is not set in the 2026-11-24 run environment; the failure is the transport, not a missing charter asset. While the transport is unset no run can evidence the charter, and the manifest gate aggregates the failure on every pass.
