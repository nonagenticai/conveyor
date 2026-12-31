---
document: ARCH-PRINCIPLES/user-stories
version: 1
status: draft
project: ARCH-PRINCIPLES
category: user-stories
phase: G
plateau: capability
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — User stories

The delivery-item stories for the ARCH-PRINCIPLES project, one per acceptance scenario in
`acceptance/programme/ARCH-PRINCIPLES.toml`. The scenarios are the behavioural proofs that
discharge the project gate; their `@verify` ids are the manifest's four ids. The work-package
anchors #3873 (WP0), #3874 (WP1) and #3875 (WP2) were discharged on 2026-12-29 and the project
closed at version 6 with `measured_status: built`.

## US-1 — One authoritative principles catalogue

**As** the Architecture Board, **I want** the adopted principles catalogue to be PF-1 v5
(AP-01…AP-33) with the snapshot, `docs/SPEC_V2.md` §3 and the approved artefact agreeing, **so
that** every principle citation resolves to one authoritative catalogue instead of two conflicting
series.

- Requirement: RQ-06 (scope map: `ARCHPRINCIPLES.1`).
- `@verify=ARCHPRINCIPLES.1`
- Proof: `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1`
  (`arch_pf1_v5.sh PU1.1`).
- Anchors: #3873 (WP0), #3874 (WP1).

## US-2 — Every principle derived and realized

**As** an architecture practitioner, **I want** every AP-01…AP-33 entry to carry a derivation edge
(B1–B6) and an existing realization path at HEAD, **so that** each principle is traceable to a
goal and to a realization and an unevidenced principle is refused.

- Requirement: RQ-04 (scope map: `ARCHPRINCIPLES.2`).
- `@verify=ARCHPRINCIPLES.2`
- Proof: `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2`
  (`arch_principles_derivation.sh PU3.1`).
- Anchors: #3874 (WP1).

## US-3 — Dual control on the artefact gate

**As** a gate owner, **I want** a distinct approver to decide the artefact gate the requester
opened, **so that** the requester cannot approve their own artefact and dual control holds on
every gate (RQ-06).

- Requirement: RQ-06 (scope map: `ARCHPRINCIPLES.3`).
- `@verify=ARCHPRINCIPLES.3`
- Proof: `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3`
  (`crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact`).
- Anchors: #3875 (WP2).

## US-4 — Validated trace links

**As** a governance engineer, **I want** a model element to carry a validated trace link to the
operational record it governs, **so that** the model and the record cannot drift apart (RQ-04).

- Requirement: RQ-04 (scope map: `ARCHPRINCIPLES.4`).
- `@verify=ARCHPRINCIPLES.4`
- Proof: `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4`
  (`arch_trace_ends.sh CU2.1`).
- Anchors: #3874 (WP1).

## Scope map (from the manifest)

| Requirement | Scenarios |
|---|---|
| RQ-04 | `ARCHPRINCIPLES.2`, `ARCHPRINCIPLES.4` |
| RQ-06 | `ARCHPRINCIPLES.3`, `ARCHPRINCIPLES.1` |

## Links

- Acceptance criteria: `docs/plans/ARCH-PRINCIPLES/acceptance-criteria.md`
- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
