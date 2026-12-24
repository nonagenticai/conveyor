---
document_id: "01a27597-7669-7572-9f82-e33cbafca829"
version: 1
title: "GEMBA-WALK — Benefits diagram"
project: "GEMBA-WALK"
unit: ""
category: "benefits-diagram"
published_at: "2026-12-14T17:41:33.500244+00:00"
---

# GEMBA-WALK — Benefits diagram

## Goals and outcomes

The programme goals are G1 — every operator task is reachable in the walk through the existing
contract — and G2 — the contract's UI-independence is proven by a second client, not asserted. The
operational outcome is O-WALK-1: the primary UI can change without a backend change, and governance
tasks complete in the walk with the same gates and refusals as `apps/web`. The outcome is measured
by a seat completing the five named decision tasks (find the item, read its evidence, record the
decision) in the walk in the same or less time than in the operator UI, with the same refusals.

## Measures

The measures are the scripted-task completion time for the five decision flows, the count of
actions reachable and schema-rendered in the census, the count of destinations with a green spec,
and the first-contentful paint and interaction latency per destination. The baseline is `unmeasured`
until the same scripted tasks are timed in `apps/web`; it is reported as unmeasured, never as zero.
The target is fixed at the first measured cycle; the P6 gate requires no regression, and the owner's
primacy decision weighs the delta. The census instrument reads the committed record, not a live
manifest.

## Benefits and sub-benefits

The benefit is B-WALK-1: faster, contract-faithful governance tasks in the operator surface, owned
by the BCM and realised by the programme architect and delivery sessions. Its sub-benefits are
earlier visibility of a contract break (the second client fails first), a reversible primacy path
(the walk can be promoted or retired without a backend change), and a measured accessibility and
performance floor for any future client. The disbenefit is D-WALK-1: two clients to maintain, which
the one-contract rule and the trace-parity tests bound. The benefit is enabling and carries no
direct financial value; it also carries no token-spend KPI (owner decision 2026-11-25).
