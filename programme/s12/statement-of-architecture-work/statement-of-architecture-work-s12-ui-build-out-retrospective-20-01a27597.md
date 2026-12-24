---
document_id: "01a27597-e8a8-724a-9a9d-8f5d137a0fe2"
version: 1
title: "Statement of Architecture Work — S12 UI Build-out (retrospective, 2026-11-28)"
project: "S12"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:42:03.687965+00:00"
---

# Statement of Architecture Work

## Assignment

Deliver the web app for the declared screen set: every screen a route over the served actions, its states honest, and its suite on the real binary. The assignment is retrospective: the app shipped on its slice lanes and this statement records the architecture that shipped, at the 2026-11-28 snapshot.
## Scope

The shell, the 22 declared screens and their screen modules, the action client, the SSE subscriptions and the Playwright suite; and the seven A–D artefacts. Out of scope: the workflow editor (S13), the V2 destinations (T18), the cutover (S14) and the read models themselves (their declaring slices).
## Responsibilities

The UI owner builds the screens and the suite; each declaring slice owns the read model and action a screen renders; the accessibility reviewer runs the one pass after the last screen; the cutover owner reuses the same suite; the programme owner decides the tranche. No role signs its own gate.
## Acceptance criteria

The acceptance is A1–A5 of the acceptance document, plus the closure review's outcome-vs-acceptance table. All five are met at `9ef678e0f`: A2, the gate, is repaired by #965 (PR #973). The statement claims no tranche authority.
## Contract

The delivery contract carries the commitments, the compliance method and the approval. This statement is its architecture half; the two are published together so the close gate reads one consistent record, and the closure review is authored in this pack.
