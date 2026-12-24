---
document_id: "01a275ab-3083-7533-9600-2cfd9e602991"
version: 1
title: "Definition of Ready — T3 PM job"
project: "T3"
unit: "T3"
category: "definition-of-ready"
published_at: "2026-12-14T17:51:40.766448+00:00"
---

# Definition of Ready — T3 PM job

## Independent

The PM request-to-plan path ships alone: `pm.plan`, the four PM gates, the change path and the
closure. Project creation and the board surfaces (S05) are a declared boundary, not a
dependency.
The PM request-to-plan path ships alone: pm.plan, the four PM gates, the change path and closure are all inside the unit. Project creation and the board surfaces (S05) are a declared boundary rather than a dependency, so the job can be delivered without waiting on the UI.

## Negotiable

The scope is SPEC_V2 §12 T3's three clauses; the implementation shape of each gate is the
PM job's, and the manifest — not this document — is the gate.
The scope is fixed by SPEC_V2 §12 T3's three clauses, while the implementation shape of each gate belongs to the PM job. The manifest — not this document — is the gate, so the agreed acceptance can stay stable while the internals are settled during delivery.

## Valuable

A governed project lifecycle: a request becomes a planned, baselined project; every gate is
dual-controlled; a change travels as a change request; a project closes only on its record.
The outcome is a governed project lifecycle, with every gate dual-controlled and every change travelling as a change request, so the value lands as one traceable path from request to closure.

## Estimable

Bounded by `acceptance/programme/T3.toml`'s checks (project, baseline, charter, closure outputs,
contract, review, closure gate, waivers, PI cadence/plan/objectives, WSJF, demo credits,
lessons, product, artefact standard, rework).
The checks named in the manifest bound the work, and the baselines and charter gate named under Dependencies are the inputs the plan counts on, so each clause of the PM job has a known test surface before work starts.

## Small

One project, one path, one manifest; the programme surfaces and the slice's UI are out of scope.
One project, one path and one manifest bound the unit: the programme surfaces and the slice's UI are explicitly out of scope. There is a single cohesive change to the PM job and no second slice hidden inside it.

## Testable

Every clause names its proof: the manifest checks, `crates/actions/tests/spine_gates.rs`,
`programme_baseline.rs`, `closure_gate.rs`, `pm_gate_proof.rs`.
Every clause names its proof in the manifest checks and in the named integration files: crates/actions/tests/spine_gates.rs, programme_baseline.rs, closure_gate.rs and pm_gate_proof.rs. A clause with no named proof is not accepted as done.

## Dependencies

issue #74; tranche 3 authorised; the delivery contract and its Phase-G review (this unit); the
frozen scope baseline `01a2052e-061f-7570-b780-d94101449bef`, the schedule and cost baselines,
and the charter gate. The B3 benefit profile's T6 dependency is recorded on the programme
benefit evaluation — it is not T3's.
The dependency list is a readiness condition: issue #74, tranche 3 authorisation, the delivery contract and its Phase-G review, the frozen scope baseline 01a2052e-061f-7570-b780-d94101449bef, the schedule and cost baselines, and the charter gate all sit ahead of the work. The B3 benefit profile's T6 dependency is recorded on the programme benefit evaluation and is not T3's.

## Notes

- This document records no project-specific readiness rule beyond the six INVEST tests in `docs/plans/03-DELIVERY.md`.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
The document applies only the six INVEST tests in docs/plans/03-DELIVERY.md and records no project-specific readiness rule; the Notes section was added from the standard's optional set on 2026-12-04 (#1491).
