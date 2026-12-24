---
document_id: "01a27598-c73f-72a1-a357-9bc66c5cfd7f"
version: 1
title: "Statement of Architecture Work — T6 Development project (retrospective, 2026-11-28)"
project: "T6"
unit: ""
category: "statement-of-architecture-work"
published_at: "2026-12-14T17:43:02.859915+00:00"
---

# Statement of Architecture Work — T6 Development project (retrospective, 2026-11-28)

## Assignment

The sponsoring group assigns T6 the governance of the conveyor's own development: every delivery is a project row, every step is recorded, every gate is decided by a seat distinct from the builder, and every deploy is reversible. The architect answers to the SRO and the Architecture Board.

## Scope

In scope: the development-project aggregate, its transitions, the gate refusals, the rollback record and the tenant auto-merge policy. Out of scope: the CI system, the deploy applier's implementation, the kata loop that reads the record (T5), and the programme definition (P0).

## Responsibilities

The programme architect owns this statement and the Phase-G review; the implementer runs lanes and decides no gate that judges it; the release manager proves a deployed digest; the SRO is accountable for the capability. The sponsoring group decides the close.

## Acceptance criteria

The six scenarios pass: the step record, the red-CI refusal, the distinct-approver refusals, the rollback refusal and record, the auto-merge default, and the coverage agreement. The live rollback record is the end-to-end evidence for the deploy columns.

## Contract

This statement is the architecture contract the Phase-G review reads. It binds the project to the estate's CI, approval and deploy primitives and forbids the two shortcuts the analysis refused: a second CI and a second approval store.
