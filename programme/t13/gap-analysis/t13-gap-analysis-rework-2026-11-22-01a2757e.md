---
document_id: "01a2757e-8dfc-7470-aa38-c3483690cdff"
version: 1
title: "T13 — Gap analysis (rework, 2026-11-22)"
project: "T13"
unit: "T13"
category: "gap-analysis"
published_at: "2026-12-14T17:04:56.691114+00:00"
---

# Gap Analysis — T13 Tool platform

The gap is measured against the T13 gate in SPEC_V2 §12, the architecture design and the
programme's mandatory artefact standard. The baseline is dated: the pre-T13 estate and the
2026-11-22 truth board.

## Baseline

**Before T13 (the inception analysis's current state).**

- A job reaches a backend only through V1's eight external actions — direct dispatch with no
  binding, no pinned version, no effect ceiling and no call ledger.
- No `tool`, `toolkit`, `tool_binding` or `tool_call` table exists; no `tools.*` action family.
- Effect classes are declared but barely gated; input validation has no `pattern`, numeric or
  length bounds and no `422 tool_input_invalid`.
- Object storage exists for documents only; no job-facing operation and no project/run prefix in
  the key.

**At the 2026-11-22 W1 snapshot (the rework record).**

- The tool spine is built to the design: the four tables, the `tools.*` family, the seven broker
  steps, the effect ceiling, the closed-schema refusal, the ledger and the tenant-prefixed MinIO
  adapter; the scenario table is the acceptance.
- T13's manifest is **11 of 16 checks green**. The five reds are the tranche-3 PI plan, PI
  objectives and retro lesson (the peer's tr3 batch) and the closure gate (the project is `active`
  after its rework; closure is not yet requested).
- The change-control artefact is evidenced (two approved changes, their decisions and a published
  document). The remaining mandatory artefact sections are partial: project registers (risks,
  assumptions, dependencies, benefits), the artefact links/documents for the A–D instances, and the
  phase-E documents (benefits diagram, candidate solutions, project context diagram, gap analysis).
  The on-demand waiver, statement-of-intent and request-for-architecture-work are not required by
  this project's profile and are not fabricated.

## Target

- **The T13 gate.** A bound job calls coding through the broker with a pinned version and no direct
  handler; one call is one ledger row with an input hash and no credential; a destructive call
  without the tenant's approvals is refused before the destination and a binding cannot raise its
  ceiling at run time; an undeclared property or bound is refused `422 tool_input_invalid` with zero
  requests; a job round-trips a tenant-prefixed object and the compiled prompt carries no S3 key.
- **The record.** Every mandatory artefact for T13 evidenced by a row and a published document; the
  tr3 PI plan, objectives and retro lesson recorded; the Phase-G review compliant at the snapshot;
  the closure requested and decided by an approver distinct from the requester, then closed through
  `projects.close`; the declared closure output published.
- **The benefit.** B2's baseline measured against the live tool-call ledger before its transition;
  the census names every service a job uses and every toolkit with no calls in a cycle.

## Gaps and work packages

- **Closed in the T13 batch:** the binding writer (`v1-p111-1`), the release tool grant
  (`v1-p111-2`), redaction (`v1-p111-3`), the job-storage path (`v1-p1110-1`), zero-use retirement
  (`v1-p119-1`) and long operations (`v1-w4a-5`).
- **T5:** the schema-drift kata (contract-test instrument class).
- **T15:** the BYO tool publication surface (`v1-w4a-6`).
- **P2s:** tool idempotency publish policy (`v1-u5a-tool-idempotency-publish-1`) and
  `tool.output_schema` persistence (`v1-p118-2`).
