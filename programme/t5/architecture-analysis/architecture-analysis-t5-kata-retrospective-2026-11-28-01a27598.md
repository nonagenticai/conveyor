---
document_id: "01a27598-2ba8-7263-a2a8-5cfc6a604bc7"
version: 1
title: "Architecture Analysis — T5 Kata (retrospective, 2026-11-28)"
project: "T5"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:42:22.099402+00:00"
---

# Architecture and analysis pack

## Current state

The kata capability exists: migrations 0066 and 0067 create the kata, candidate, measurement and gate rows; the `kata.*` action family is registered and served; the test suites kata_open, kata_measure, kata_revert, kata_adopt, kata_gets, kata_union and kata_benchmark exercise the loop. The instrument is reused from S19: eval_version pins a drawn split and eval_run carries a variant and a change patch. The approvals surface is the shared row and policy.
## Options considered

The alternative to a kata aggregate was a benchmark-only improvement path, which cannot express a held-out adoption decision for an eval instrument; a second metric store was refused because the instrument is S16–S20's. Storing the instrument digest on the run row was chosen over minting a version on every edit because the run must identify what it measured even after the instrument moves.
## Risks

The inherited risk is that a measurement names an instrument that has since changed: R6's digest closes it. A systemic kata running inside the coached tenant is a cross-tenant risk: R7 closes it. A schema drift with no instrument is a silent patch risk: R8 closes it. Each risk has a test as its check, not a waiver.
## Dependency map

T5 depends on P0 (the programme and its tranches), T2 (the decision ladder), S16 (the inference ledger and prompt audit), S17 (the benchmark harness), S18 (the kata improvement loop), S19 (the eval builder) and S20 (the eval hillclimb). The edges are `needs` edges in the project row; none is open construction except S19's remaining lane.
