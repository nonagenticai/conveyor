---
document_id: "01a27598-7906-743c-8cf5-eb2ca031097d"
version: 1
title: "Architecture Analysis — S14 Cutover (retrospective, 2026-11-28)"
project: "S14"
unit: ""
category: "architecture-analysis"
published_at: "2026-12-14T17:42:46.078982+00:00"
---

# Architecture Analysis — S14 Cutover (retrospective, 2026-11-28)

## Current state

The estate ran two conveyor surfaces during the window: the legacy fr/RM/Planka chain behind n8n, and the new single service. The analysis had to answer three questions — how to switch the agent's registration without a split brain, how to prove the new surface against the old contract, and how to leave no path to the old one.

## Options considered

- Port the legacy data: refused by D7, because the programme's model is different and a row-by-row port would carry the old schema's debts.
- Re-point the old host: refused by D16, because a DNS switch creates a split brain and no way to prove which writer served a request.
- Switch at the agent's conveyor registration and decommission by object absence: chosen, because the agent is the one client whose registration is explicit, and absence is measurable.

## Risks

The largest risk is an unrehearsed rollback; the second is a hidden path still reaching the old system after the decommission is claimed. Both are answered by instruments rather than assertions: a timed runbook, and cluster object-absence reads rather than a traffic sample.

## Dependency map

S00 supplies the contract and the native map; S06b the agent task surface; S12 the UI that exercises it; S13 the flow dispositions that made the legacy flows retire-able. The cutover cannot close before those are delivered, and its own remaining unit is #29.
