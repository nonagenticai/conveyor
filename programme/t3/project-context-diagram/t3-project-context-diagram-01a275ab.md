---
document_id: "01a275ab-23c8-7391-a9ed-44fb4a30a158"
version: 1
title: "T3 — Project context diagram"
project: "T3"
unit: "T3"
category: "project-context-diagram"
published_at: "2026-12-14T17:51:36.303916+00:00"
---

# T3 — Project context diagram

## Context

The PM job sits between the sponsor (programme owner), the approver job and the projects it runs: it consumes the spine's primitives and writes the project's own rows. In the T3 context diagram the PM job is placed between the sponsor (the programme owner), the approver job and the projects it runs, consuming the spine's primitives and writing the project's own rows.

## Affected organisation

The programme manager, the approver and the architect; the PM job is the only requester of the gates it runs. Those three roles are the affected organisation named for T3, and the PM job is recorded as the only requester of the gates it runs.

## Affected systems

The action registry, the approval ledger, the spine store's baseline and change tables, the document store (for the outputs) and the snapshot projection — all reused unchanged. These five systems are affected by T3 and every one of them is reused unchanged.
