---
document_id: "01a26648-f654-77eb-9192-6e4e1be15317"
version: 1
title: "Closure review — SPEC-V2 (retrospective, 2026-11-21)"
project: "SPEC-V2"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:16:26.154134+00:00"
---

# Closure review — SPEC-V2 (retrospective, 2026-11-21)

## Outcome vs acceptance

The expected output is the spec: `docs/SPEC_V2.md` (2026-11-11, amended 2026-11-19), decisions D28–D63 — 36 decisions plus the retained V1 set D1–D27, with D14 and D22 amended. It is delivered and published in the repository.

The acceptance gate is the manifest's: *the closure review exists and every declared closure output is published; the project re-closes through the one gate.* This document is that closure review. The 2026-11-17 close met neither half — there was no closure review and no declared closure output (`closed_without_closure_review`, `closure_outputs_undeclared`) — so the retrospective rework charters the project, declares `evidence` and `closure-review`, publishes both, takes an approved scope baseline, accepts one WBS deliverable with evidence, and re-closes through the gate.

## Evidence

- `acceptance/programme/SPEC-V2.toml` — result **green**. Its eleven P0 checks: project closed; approved project baseline; charter asset with an approved gate; the declared closure outputs published; a live board-approved delivery contract; the Phase-G review citing a published standing delegation; a closure gate decided by an approver other than its requester; no active waiver expired or owned by its reviewer; PI and backlog-refinement cadence rows for tranche 0; WSJF inputs on every WBS deliverable; a demo credit per accepted deliverable.
- Closure outputs published: `closure-review` (this document) and `evidence`.
- Contracts: a Statement of Architecture Work (phase A) and a delivery contract (phase F), both live, both approved by the Architecture Board by an approver other than their requester.
- Artefacts, all approved: Stakeholder map, Driver/goal/objective catalog, Requirements catalog and Solution concept (phase A, PSA); Business capability map (phase B); Data entity/data component catalog (phase C); Technology standards catalog (phase D).
- Phase-G compliance review: level `compliant`, findings recorded, citing the published delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; no waiver.
- The accepted WBS deliverable carries `acceptance/programme/SPEC-V2.toml`, `docs/evidence/rework/SPEC-V2.json` and `docs/evidence/rework/tranche-0/acts.md`, and the system demo credits it.
- Tranche 0 (`01a1e9e0-ced2-7769-b12f-f6fba0997914`, closed, reviewed 2026-11-17, decision `continue`) names this project in its exit criteria.

## Open items

- §15.2 open questions: #6 the first job set; #14 the tenant-asset authoring first wave; #15 the w2v migration order; #16 programme shared-config keys; #18 the `mlx-api` consolidation; #20 the `discovery` :8807 build slice; #21 the runtime split until D61 is accepted.
- D61 is proposed, not accepted; D62 and D63 are proposed 2026-11-16. The document is complied against as written, including their status.
- B1's baseline is `not measured - no instrument exists (recorded as a kata on the kata project)`; the benefit profile's operational area is empty, and no improvement is claimed.
- Not recoverable: who closed the project on 2026-11-17 and why (no approval row or closure asset); the contemporaneous WSJF inputs; B1's baseline value; any contemporaneous Statement of Architecture Work or compliance review (neither was recorded).

## Decision

Closed. The two P1 findings of 2026-11-17 are resolved by this retrospective — the closure review exists, the declared closure outputs (`evidence`, `closure-review`) are published, and the project re-closes through the one gate. Requested by `conveyor-e2e` (programme architect) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; decided by `conveyor-approver`, distinct from the requester, on the manifest and the evidence above. Retrospective, dated 2026-11-21.
