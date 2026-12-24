---
document_id: "01a2757f-2280-7649-b591-91eaf27a5f2c"
version: 1
title: "T13 — Closure review (rework, 2026-11-22)"
project: "T13"
unit: "T13"
category: "closure-review"
published_at: "2026-12-14T17:05:41.701085+00:00"
---

# T13 — Closure review (rework, 2026-11-22)

Project: T13 — Tool platform · Tranche 3 · Plan: SPEC_V2 §12 · Issue #76
Reopened under the owner's 2026-11-21 scope change; reworked through the full lifecycle and
reviewed at the tr3 record.

## Outcome vs acceptance

| Clause | Evidence | Verdict |
|---|---|---|
| A development job calls coding through the broker (not `nonagenticai_mcp_server`) | `tool_platform.rs::a_bound_job_calls_coding_through_the_broker`; `tools.call` → `broker` | pass |
| One `tool_call` ledger row per call | `tool_platform.rs::one_call_is_one_ledger_row` | pass |
| A destructive call without the tenant's approvals is refused before the destination | `tool_platform.rs::a_destructive_call_without_approvals_is_refused`; `a_binding_ceiling_cannot_be_raised_at_run_time` | pass |
| Schema-invalid input is refused before the backend call | `tool_platform.rs::a_closed_schema_refuses_before_the_call` (422, zero hits) | pass |
| A tenant-prefixed object round-trips; the compiled prompt carries no S3 key | `tool_platform.rs::a_job_round_trips_a_tenant_prefixed_object`, `::the_compiled_prompt_carries_no_s3_key`; `storage.put`/`storage.get` tests | pass |
| The binding writer, release grant, redaction and long operations | `v1-p111-1`, `v1-p111-2`, `v1-p111-3`, `v1-w4a-5` implemented with named tests | pass |

## Evidence

- Snapshot `/tmp/conveyor-t13-closure-snap/data` (manifest `bb38b11e…`) from the live copy at
  migration 75, recorded with the `94f090b4` binary.
- `acceptance/programme/T13.toml`: 14 of 16 checks pass at the snapshot; the two remaining are the
  closure gate this request opens and the aggregate gate line it discharges.
- Named tests: `tool_platform.rs` (17/17 at the rework head), the storage action tests, the
  long-operation pending/resume test, and the release-grant unit tests.
- Phase-G review `01a2027a-6502-72a6-9ef8-4c1582dbdf36` (compliant) against the live contract;
  tr3 review `01a2051c-97df…` (continue).

## Rework record

- Reopened with a recorded decision; charter; Statement of Architecture Work; the seven A–D
  artefacts; delivery contract; approved scope baseline `01a20279`; the WBS deliverable accepted
  with change `01a202c2`; Phase-G review `01a2027a` (compliant) against the live contract.
- Change control: the WBS accept and the B2 baseline change (`01a204d7`) approved by rule under the
  standing delegation; the change-control artefact `01a204d8` published and evidenced.
- SAFe tr3: PI plan v2 (gate `01a2051a`), PI objectives, system demo, inspect-and-adapt, retro
  lessons k1–k5, the demo credit `01a202c3`, refinement; the tr3 review `01a2051c` (continue) with
  baselines, benefit status, risk register and snapshot evidence; tranche 4 authorised from it.
- Benefits: B2's baseline recorded under the change above; B2/B4/B5 profiles active with measured
  baselines.

## Open items

These are not satisfied and not waived:

- **`v1-w4a-6`** — the BYO tool publication surface is T15's mechanism.
- **`v1-p119-1`, kata half** — the schema-drift kata is re-anchored to T5 by the programme
  approver: T5 must add a contract-test instrument class before it can open that kata.
- **`v1-u5a-tool-idempotency-publish-1`** and **`v1-p118-2`** — two P2s remain open.

The programme gate stays red until these clear. This closure records the project's own acceptance
and names the open items; it is not a programme-wide green and it waives nothing.

## Decision

At the tr3 snapshot (manifest `bb38b11e`), 14 of 16 T13 checks pass; the two remaining are the
closure gate this request opens and the aggregate gate line it discharges. The closure request is
decided by an approver distinct from its requester and closed through `projects.close`.
