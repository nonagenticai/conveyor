---
document_id: "01a2759c-7034-7579-8387-98c10a839f28"
version: 1
title: "Epic — T3 the PM job"
project: "T3"
unit: "T3"
category: "epic"
published_at: "2026-12-14T17:47:56.487501+00:00"
---

# Epic — T3 the PM job

## Epic

A request is chartered, planned as a WBS with a baseline, staffed, routed through its gates and
closed — with the separation of duties intact: the PM cannot approve its own gate, and a baseline
change requires an approved change request. The outcome is observable end to end: the PM runs a
request from intake to closure, and the record shows each gate decided by a principal other than
the requester.

## Features

| Feature | Acceptance |
|---|---|
| Charter | a project is created with its charter gate open and the charter recorded |
| Plan | a WBS whose work packages carry acceptance criteria, and a baseline taken from it |
| Staff | roles and assignments resolve to members of the tenant |
| Gate routing | each gate is decided by a principal other than the requester; a self-decision is refused |
| Baseline change | a mutation after an approved baseline needs an approved change request |
| Closure | closure evidence is recorded and independently reviewed |

## Enablers

- The T0/T1/T2 spine: the programme model, the tenancy and the aggregates it plans over.
- The delivery contract (`docs/plans/03-DELIVERY.md`) and the issue content contract.
- `pm.plan`, `wbs.*`, `changes.request`, `approvals.*` and the gate policies.

## WSJF

| Input | Value |
|---|---|
| Business value | 13 |
| Time criticality | 8 |
| Risk reduction / opportunity enablement | 13 |
| Job size | 8 |
| **WSJF** | **(13 + 8 + 13) / 8 = 4.25** |

Ordering: T0–T3 are the first three months of work (SPEC_V2 §8.2); T3 follows T0–T2 and precedes
T4, T9/T10 and T17.
