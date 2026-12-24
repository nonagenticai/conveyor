---
document_id: "01a2662a-dd41-7597-8e7d-4b248a4ba7a3"
version: 1
title: "Closure review — T12 (retrospective, 2026-11-30)"
project: "T12"
unit: ""
category: "closure-review"
published_at: "2026-12-11T18:08:00.620687+00:00"
---

# Closure review — T12 One organisation loop (retrospective, 2026-11-28)

## Outcome vs acceptance

The gate is `SPEC_V2` §12 T12: one tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, all audited, within budget; one benefit is baselined before its transition and measured after it, with the delta attributable to the operational area. The harness `apps/server/tests/organisation_loop.rs` carries twelve scenarios mapped to P1–P12, PR #670 merged as `64f3d6e`, and the deployed P6 service answered `GET /health` 200 at digest `sha256:84c75723…` on 2026-11-24T21:00:07Z. The outcome is therefore constructed and partially proved, not fully accepted.

## Evidence

The harness file family and its twelve scenarios; PR #670 (merge `64f3d6ec370da089cefa46b4d8b6b80092ac98ad`, head `e65552f0`); the health probe at tag `sha-64f3d6e`; the audit writer `crates/store/src/audit.rs:177`; the call ledger `migrations/0024_s16_inference_audit.sql:10`; and this pack's artefacts, documents, registers, WBS deliverable and delivery contract, read at the 2026-11-28 snapshot under the standing delegation.

## Open items

Four items are open and carried, not resolved. First, P7's live half was not exercised (owner ruling 2026-11-24). Second, the rollback exercise was not run. Third, the budget binding is an open question — tenant, programme or job binding, with tenant defaults and per-binding defaults — and the observed refusal is the inference router's `429 budget_exceeded`, not a conveyor-side spend gate. Fourth, no live benefit delta is claimed; `architecture_and_benefits_acceptance` is a harness test.

## Decision

The record set is consistent with the delivered tree and the record, and this review records the level consistent: it does not claim the acceptance met while the four items above are open. The replay row is closed at version 12 with `updated_at` 2026-11-27T03:02:59Z and `meta.measured_status` built, and this closure review is its declared closure output. The timestamp predates today's record, so the row arrived with the record copy taken at 2026-11-28T17:04:57.486Z: this copy's audit holds no `projects.close` for T12 at any date, and the state discontinuity proves a replacement rather than an act — the pre-reset copy had tranches 0–6 closed and 7 authorised, while the present copy has 0–3 closed, 4 authorised and 5–13 planned, which no forward-only action can produce. The closure is taken on the delivered capability and the recorded gaps. The SRO's continue, pause or stop decision at the tranche-13 review remains the sponsoring group's, not this document's.
