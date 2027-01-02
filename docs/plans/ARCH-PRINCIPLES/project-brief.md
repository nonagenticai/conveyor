---
document: ARCH-PRINCIPLES/project-brief
version: 1
status: draft
project: ARCH-PRINCIPLES
category: project-brief
artifact_kind: project-brief
phase: Preliminary
plateau: definition
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — PF-1 v5 principles and citation truth: project brief

## Outcome

One authoritative PF-1 v5 architecture-principles catalogue (AP-01…AP-33, 20 core plus 13 data
principles in one sequence), an AP-## namespace migration and citation lint, a derivation and a
realization for every principle with evidence truth enforced on the phase gate, and the
compliance-review citation refactor. The live project record states the desired outcome as: "PF-1
v5 is the single governed principles catalogue; every citation, derivation and compliance review
resolves to the AP-## vocabulary and evidence truth is enforced on the phase gate."

## Business problem

The live project record's `problem_statement` is: "Two conflicting principle catalogues and legacy
P# citations leave principle authority, derivation and compliance evidence ambiguous." The defect is
recorded in `docs/evidence/architecture-links/principles-v5-reissue.md`: `SPEC_V2 §3` carried
the retired SPEC numbering while PF-1 v4 carried its own retired numbering with different meanings and the data architecture carried a
separate `P1–P6` / `P7–P13` series, so a `P4` citation meant either dual control or publication and
the data principles were not in the governed catalogue.

## Boundary

**In:** the PF-1 v5 catalogue `architecture_artifact(type='principles_catalog')`
`01a29265-dc42-7a32-9421-fda93f18518e` (approved 2026-12-20, adoption date 2026-12-19, superseding
v4 `01a26a20-e88e-71d6-87b4-8aaacace8015`); the hash-bound snapshot
`docs/architecture/principles/catalogue.v5.json`; `docs/SPEC_V2.md` §3 as a checked projection;
`scripts/ci/check-principles.py` citation lint; the derivation and realization artefacts
(`docs/architecture/arch-principles/`); the phase-gate refusal and evidence truth; the
compliance-review citation refactor (R-03); dual control on gates (RQ-06) and trace links (RQ-04).

**Out, deliberately:** no waiver for a live compliance review citing a retired principle id; no
second principles catalogue; no edit of a superseded artefact (an approved artefact is superseded,
never edited in place); no private infrastructure in a published output.

## Capability and requirements

The live contract request (`architecture.contracts_list`, contract
`01a2b65a-cf52-71c9-8c50-31e84489f43a`) records capability **C-19 Architecture governance and
compliance**, requirements **RQ-04** (Requirements Catalog types and trace links: requirements typed
condition|constraint|assumption|delta; requirements, principles and ADRs are governed assets with
`trace_link`) and **RQ-06** (dual control on gates: approver != assignee/executor, D77 sole-holder
exception recorded on the decision), plateau **psa**, ADM phase **preliminary**, and mandatory
artefacts `principle_derivation`, `principle_realization`, `principles_catalog`.

## Stakeholders

| Role | Interest |
|---|---|
| Architecture Board | the single catalogue, its derivation/realization, phase-G compliance evidence |
| programme office / programme manager | the project row, its 18 declared outputs, the work-package anchors |
| programme architect | the principles catalogue, the AP-## namespace and the citation lint |
| delivery teams and agent sessions | one citation vocabulary that resolves to AP-01…AP-33 |
| quality manager | evidence truth on the phase gate and the acceptance receipt |

## Governance

The live `development_projects` row is `01a29282-42d1-725f-b781-b520b50b6b6b`: key
`ARCH-PRINCIPLES`, status `closed`, version 6, tranche 0, track `architecture`, ADM phase
`preliminary`, `measured_status` `built`, plan `docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`,
programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`, portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`.
Its 18 declared outputs are catalogued in `docs/plans/ARCH-PRINCIPLES/artifact-register.md`; the
closure output is `closure-review`. The live record carries the approved scope baseline
`01a2bbb7-fc26-7930-a601-bf5c3e547851`, the charter asset `01a2bbb7-c28a-7424-8506-02f34b1adbff`,
the closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` and the Phase-G compliance review
`01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level consistent). The project closed on 2026-12-29;
separation of duties holds.

## Acceptance

The gate is the manifest gate string (`acceptance/programme/ARCH-PRINCIPLES.toml`): "PF-1 v5 is the
adopted principles catalogue (AP-01…AP-33) with a derivation and a realization for every principle,
and a gate cannot be decided by the principal that requested it". Four behavioural scenarios
`ARCHPRINCIPLES.1`–`ARCHPRINCIPLES.4` prove it; the receipt
`docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` records all four passing at snapshot
`5271e6eaa0…`, source sha `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`. The re-probed receipt
passes 9 of 14 checks and remains red on the programme-wide standards-audit packages (product,
artefact-standard 6, rework 6, gate, closed-on-red).

## Risks

| Risk | Posture |
|---|---|
| Legacy principle citations remain after the re-key | `scripts/ci/check-principles.py` refuses a legacy citation naming file:line (PU1.5) |
| A principle has no derivation or realization | PU3.1/PU3.2 refuse an entry without a B1–B6 derivation edge or an existing realization path |
| A requester approves its own artefact | `architecture.artifacts_approve` refuses the author (`409 requester_is_approver`); the distinct-approver test is `a_distinct_approver_approves_the_artefact` |
| Compliance reviews still cite retired P# ids | R-03 refactors them into GitHub issues #3299–#3316 under #3120, no waiver (PU3.6) |

## Links

- Live project: `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b`
- Contract request: `architecture_contract` `01a2b65a-cf52-71c9-8c50-31e84489f43a` (draft SoAW)
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Snapshot: `docs/architecture/principles/catalogue.v5.json`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
