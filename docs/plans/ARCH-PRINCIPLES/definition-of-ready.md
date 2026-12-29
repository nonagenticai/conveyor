---
document: ARCH-PRINCIPLES/definition-of-ready
version: 1
status: draft
project: ARCH-PRINCIPLES
category: definition-of-ready
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Definition of Ready (INVEST)

The INVEST readiness of the project's delivery items (the four scenarios of
`acceptance/programme/ARCH-PRINCIPLES.toml`), with the evidence for each criterion. The project
closed on 2026-12-29; the three work-package anchors #3873, #3874 and #3875 were discharged and
the Definition of Ready below records the readiness evidence of the behavioural proof and the
accepted work packages.

## Scenario ARCHPRINCIPLES.1 — PF-1 v5 catalogue agrees with snapshot and SPEC §3

| Criterion | Evidence |
|---|---|
| Independent | Reads committed files only (`catalogue.v5.json`, `docs/SPEC_V2.md`); no network, no database. |
| Negotiable | The outcome is fixed (AP-01…AP-33, one sequence); the harness internals are settled at delivery. |
| Valuable | The measured defect: two conflicting catalogues and ambiguous `P4` citations (`principles-v5-reissue.md`). |
| Estimable | Harness exists: `scripts/ci/tests/arch_pf1_v5.sh PU1.1`; snapshot sha256 recorded. |
| Small | One scenario, one harness filter. |
| Testable | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1` (exit 0). |

## Scenario ARCHPRINCIPLES.2 — Every entry derived and realized

| Criterion | Evidence |
|---|---|
| Independent | Reads the snapshot and the authored views; no network, no database. |
| Negotiable | Outcome fixed (derivation edge + realization path per entry); the view wiring is delivery detail. |
| Valuable | A principle without derivation or realization is not evidence (PU3.1/PU3.2). |
| Estimable | Harness exists: `scripts/ci/tests/arch_principles_derivation.sh PU3.1`. |
| Small | One scenario, one harness filter. |
| Testable | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2` (exit 0). |

## Scenario ARCHPRINCIPLES.3 — Dual control on the artefact gate

| Criterion | Evidence |
|---|---|
| Independent | The Rust test `a_distinct_approver_approves_the_artefact` in `crates/actions/tests/architecture_artifact_approval.rs`. |
| Negotiable | Outcome fixed (distinct approver; `409 requester_is_approver`); test fixture detail is delivery. |
| Valuable | RQ-06: approver != assignee/executor. |
| Estimable | Test is defined and not `#[ignore]`d; the harness asserts it statically and CI compiles/runs it. |
| Small | One test function. |
| Testable | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3` (exit 0). |

## Scenario ARCHPRINCIPLES.4 — Validated trace link to the operational record

| Criterion | Evidence |
|---|---|
| Independent | Reads the committed trace-link test and harness; no network. |
| Negotiable | Outcome fixed (model_element → benefit_profile `realises`, one outgoing edge). |
| Valuable | RQ-04: requirements, principles and ADRs are governed assets with `trace_link`. |
| Estimable | Harness exists: `scripts/ci/tests/arch_trace_ends.sh CU2.1`; test in `crates/actions/tests/trace_link_ends.rs`. |
| Small | One scenario, one harness filter. |
| Testable | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4` (exit 0). |

## Work-package anchors

| Anchor | Work package | State | DoR note |
|---|---|---|---|
| #3873 | WP0 architecture contract and scope baseline (`71698e8a-99bd-5a04-bd9b-f84d7def3e99`) | discharged 2026-12-29 | scope baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851` approved, snapshot frozen |
| #3874 | WP1 Requirements Catalog types and trace links (RQ-04) (`3c1bb130-52d0-52fc-949e-c2232956ec78`) | discharged 2026-12-29 | proof scenarios `.2` and `.4` pass |
| #3875 | WP2 Dual control on gates (RQ-06) (`1676f572-7613-55ae-8a13-6ee9cf522c5a`) | discharged 2026-12-29 | proof scenario `.3` passes |

The project closed on 2026-12-29 (version 6, `measured_status: built`); the programme-wide
standards-audit packages (product, artefact-standard 6, rework 6, gate, closed-on-red) remain open
audit packages.

## Links

- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- User stories: `docs/plans/ARCH-PRINCIPLES/user-stories.md`
- Definition of done: `docs/plans/ARCH-PRINCIPLES/definition-of-done.md`
