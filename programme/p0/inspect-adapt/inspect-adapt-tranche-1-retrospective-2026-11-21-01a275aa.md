---
document_id: "01a275aa-2c8e-7631-a5d1-7ccff6793060"
version: 1
title: "Inspect Adapt — tranche 1 (retrospective, 2026-11-21)"
project: "P0"
unit: "tranche-1"
category: "inspect-adapt"
published_at: "2026-12-14T17:50:31.433172+00:00"
---

# Inspect and adapt — tranche 1 (retrospective, 2026-11-21)

The retro record for the increment: what the evidence showed, the lessons it produced and the
actions it set.

## What went well

The tranche-1 record lists three things that went well: the batch refused to record S02 as accepted without issue #2's proof and landed the missing test, the audit caught three instrument defects before they reached another project, and every act was written through an action and read back.

- The batch refused to record S02 as accepted while issue #2's proof did not exist, and landed the
  missing test instead of granting a waiver.
- The audit caught three instrument defects before they reached another project: the SoAW-vs-
  delivery-contract review rule, the stale-output skip, and the missing artefact type binding.
- Every act was written through an action and read back; the resumed runs converged to one closed
  state per project.

## What did not

The record lists four points that did not go well in the increment: the S02 acceptance gap stayed invisible until checked against the issue, the rework runner skipped an existing published output, created artefacts carried no standard key, and T1 and T11 have no contemporaneous governance record.

- S02 carried an acceptance issue whose central proof had never been written, while the project was
  recorded active; the gap was invisible to the manifest until it was checked against the issue.
- The rework runner skipped an existing published output, so a stale claim could survive a closure;
  the corrected path is unpublish → update → publish with the heading gate re-run.
- Created artefacts carried no standard key, so the conformance audit could not see them.
- T1 and T11 have no contemporaneous governance record; the retrospective records are honest about
  what is not recoverable.

## Lessons

Five lessons are recorded for the tranche-1 retro, each with its own identifier: T1's missing governance record, T11's missing calibrated C0–C5 threshold row, a named Verify with no test, a rework correcting stale public claims, and a list read-back needing its own input and an id match.

- `01a1ff82-cc70-7b18-bb12-6501ac4239e4` — T1 has no contemporaneous governance record.
- `01a1ff82-e836-7867-981f-4bdfcfa860f0` — T11 has no calibrated C0–C5 threshold row.
- `01a1ff83-06d1-7ff1-84c4-1f0d7957efc7` — a named Verify with no test is a finding, not a waiver.
- `01a1ff83-23de-713d-8099-d3e9ec8d74ea` — a rework must correct stale public claims.
- `01a1ff83-3f5c-7734-830a-c8bb6c45024f` — a list read-back needs its own input and an id match.

## Actions

The tranche-1 actions set the benefit instruments, the next tranche's starting baseline, the product conformance audit, the S02 proof and the recorded P2 drift. They also carry the U6 benefit ownership and the token-spend KPI, tranche 2's start from conformance baseline v5 (182 P0/P1 entries), the product conformance audit as the next unit, the S02 proof in the PR's test shards, and the P2 `seed_live_drift` record for S02.

- U6 owns the six benefit instruments and the token-spend KPI; no benefit is claimed realized
  before the measurement.
- Tranche 2 (S03, T2) starts from conformance baseline v5 (182 P0/P1 entries).
- The product conformance audit is the next unit: verified findings become WSJF-scored work
  packages that change the code, not prose.
- The S02 proof runs in the PR's test shards; issue #2 closes with that PR.
- The P2 `seed_live_drift` for S02 is recorded: the definition seed still says active.

## Kata candidates

The tranche-1 retro records no separately named kata candidate. The systemic work its lessons set out is carried in the actions above: U6 owns the six benefit instruments and the token-spend KPI, tranche 2 (S03, T2) starts from conformance baseline v5 (182 P0/P1 entries), the product conformance audit is the next unit whose verified findings become WSJF-scored work packages that change the code rather than prose, and the S02 proof runs in the PR's test shards. Each of these is tracked through the named unit or issue, so tranche 1 records no kata id of its own.
