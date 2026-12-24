---
document_id: "01a2661a-3235-71de-b581-647b22a754dd"
version: 1
title: "Statement of Architecture Work — T18 The real V2 UI (retrospective, 2026-11-28)"
project: "T18"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-11T18:00:22.434585+00:00"
---

# Statement of Architecture Work — T18 The real V2 UI (retrospective, 2026-11-28)

## Assignment

Rework the V2 delivery slice T18 (SPEC_V2 §10.5 and §12 T18) by the reconstituted TOGAF/MSP lifecycle: author and publish the seven mandatory Phase A–D artefacts, the charter, the Statement of Architecture Work and the delivery contract, take the scope baseline with the one WBS deliverable, record the retrospective Phase-G compliance review, publish the expected outputs project-brief, inception-analysis and architecture-design plus the evidence output, and leave the project active because T18-4 and T18-5 are not delivered. The work is retrospective: it reconstructs the governance record from the project row, the plan, the route table and the issue registry, and it attests no contemporaneous intent.

## Scope

the shell, route registry and navigation; the ten V2 destinations of SPEC_V2 §10.5 and the execution room; the L1–L4 delivery view; one Playwright spec per destination; the V2 coverage instrument measured from apps/web/src/app.rs and the named specs; and the T12 organisation loop as the final acceptance. Out of scope: new tables, actions, events or ports; SSR, a second router or frontend, or a mobile app; retiring or rebuilding the design pack; the V1 routes, which are linked rather than re-implemented; and any production fixture or live tenant write inside the retrospective.

## Responsibilities

The T18 lane under the programme architect (conveyor-e2e) is responsible for the route table, the screen modules, the specs and the coverage instrument. The Architecture Board (conveyor-architecture-board) approves the Phase A–D artefacts and the delivery contract. The sponsoring group is accountable for the tranche-4 authorisation and for keeping the project active. The owning slices T4, T5, T7, T9, T10, T11, T13, T16 and T17 are responsible for the actions each destination calls, and T12 owns the final organisation loop.

## Acceptance criteria

The SPEC_V2 §12 T18 gate, judged by the fifteen checks of acceptance/programme/T18.toml: every destination route exists with its spec, each spec asserts empty, error, happy and one refusal, the coverage record reports exists only from a real route and a present spec with a *Gate reported as extend naming its owner, no production screen renders a fixture, and a signed-in tenant drives portfolio → programme → project → work package, organisation → release → binding, procedures intake → publish, tools call → ledger, improve → kata → adoption, operations incident → postmortem and the ADM phase rail from the app, with the T12 loop as the final spec.

## Contract

The delivery contract for T18 is the live row this rework requests and the Board approves (kind `delivery_contract`, phase F); its Phase-G review is recorded against that contract at level `consistent`. The contract is approved retrospectively by the Architecture Board under the standing delegation 01a1ff1f-e4ba-72dc-9c1a-13049933cf14 when scripts/rework-project.py requests and approves it. No contemporaneous board approval exists in the snapshot; the historical absence of a live contract is one of the failed checks the rework records. The approval is not a waiver of any check and does not close
