---
document: ARCH-PRINCIPLES/delivery-contract
version: 1
status: draft
project: ARCH-PRINCIPLES
category: delivery-contract
phase: F
plateau: HLD
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Delivery contract

> Approved (2026-12-29). The live contract is the delivery contract
> `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` and
> reviewed in the Phase-G compliance review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level
> consistent). The draft `statement_of_architecture_work`
> `01a2b65a-cf52-71c9-8c50-31e84489f43a` remains a draft row.

## 1. Record and assignment

**Live project.** `development_projects` row `01a29282-42d1-725f-b781-b520b50b6b6b` — key
`ARCH-PRINCIPLES`, status `closed`, version 6, tranche 0, ADM phase `preliminary`,
`measured_status` `built`, capability C-19, requirements RQ-04 and RQ-06.

**Assignment.** This contract derives from the ARCH-PRINCIPLES Statement of Architecture Work
(`docs/plans/ARCH-PRINCIPLES/statement-of-architecture-work.md`; live contract request
`01a2b65a-cf52-71c9-8c50-31e84489f43a`, draft) and from the manifest gate
(`acceptance/programme/ARCH-PRINCIPLES.toml`). It commits the delivery to the four acceptance
scenarios and to the three work packages anchored at #3873, #3874 and #3875.

## 2. Delivery commitments

### 2.1 The project gate

The project is accepted when the manifest gate holds: "PF-1 v5 is the adopted principles catalogue
(AP-01…AP-33) with a derivation and a realization for every principle, and a gate cannot be
decided by the principal that requested it".

### 2.2 The scenarios

| Scenario | Commitment | Proof |
|---|---|---|
| ARCHPRINCIPLES.1 | the adopted principles catalogue is PF-1 v5 (AP-01…AP-33); snapshot, SPEC §3 and the artefact agree | `arch_pf1_v5.sh PU1.1` |
| ARCHPRINCIPLES.2 | every AP-01…AP-33 entry has a derivation edge and an existing realization path | `arch_principles_derivation.sh PU3.1` |
| ARCHPRINCIPLES.3 | dual control: a distinct approver decides the artefact gate the requester opened | `crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact` |
| ARCHPRINCIPLES.4 | a model element carries a validated trace link to the operational record it governs | `arch_trace_ends.sh CU2.1` |

### 2.3 The work packages (A3 plan nodes)

- **WP0 #3873** — `71698e8a-99bd-5a04-bd9b-f84d7def3e99` architecture contract and scope baseline:
  records the approved scope baseline and delivery contract, and the 18 declared outputs.
- **WP1 #3874** — `3c1bb130-52d0-52fc-949e-c2232956ec78` Requirements Catalog types and trace links
  (RQ-04): the trace-link work behind ARCHPRINCIPLES.2 and ARCHPRINCIPLES.4.
- **WP2 #3875** — `1676f572-7613-55ae-8a13-6ee9cf522c5a` Dual control on gates (RQ-06): the
  distinct-approver gate behind ARCHPRINCIPLES.3.

### 2.4 Evidence

Evidence is `docs/plans/ARCH-PRINCIPLES/evidence.md` and the receipt
`docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` (schema `scenario-runs/v1`, source sha
`1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, recorded 2026-12-29T07:29:21Z, snapshot
`5271e6eaa0…`). A row is written only from a real run; the four scenarios each record
`status: passed`, `exit: 0`.

## 3. Delivery method

- One work package = one anchor issue = one branch `wp/ARCH-PRINCIPLES-<wp8>-<slug>` = exactly one
  non-draft PR (ADR 0043); task issues nest under the anchor and never get their own PR.
- Work in a worktree; never commit in the shared root checkout.
- Local gate: `bash scripts/ci/gate-affected.sh` green at the exact head before the PR opens.
- CI budget: one `ci-public` PR run, one `merge_group` run, at most one fix run after a red.
- No local Rust compile; `preflight.yml` / CI is the compile and test verdict.
- Separation of duties: the builder never certifies its own gate; the Board approves the contract
  through a distinct approver.

## 4. Compliance method

1. The Phase-G review reads the live delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d`,
   not the SoAW.
2. Exactly one level per delivery project from the closed set (`irrelevant`, `consistent`,
   `compliant`, `conformant`, `fully_conformant`, `non_conformant`).
3. Each commitment is measured against cited evidence; a clause without evidence is a finding.
4. A deviation is a waiver with an accepting owner and reassessment date; none is recorded
   (`ARCH-PRINCIPLES-waivers` PASS).
5. The live review row and verdict are recorded: `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level
   consistent).

## 5. Definition of done

`docs/plans/ARCH-PRINCIPLES/definition-of-done.md`: one row per scenario with the command and the
result. A unit is done only when its DoD rows are green on a real run.

## 6. Change rule

A scope change is a change request plus a new contract version (`change-control.md`); the approved
body is immutable and a new version re-opens its gate.

## 7. Closed state

- Delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d` approved by Board decision
  `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`; Phase-G compliance review
  `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` recorded (consistent).
- Scope baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851` approved, snapshot frozen; 3 work
  packages accepted and the deliverable `01a2c09e-3016-7a6e-9997-5e5af66c1107` accepted with
  demo credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa`.
- Project closed on 2026-12-29 (version 6, `measured_status: built`) through closure gate
  `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` and `projects.close` approval
  `01a2c0b2-96f3-749a-af9c-d8909a53a505`.
- The re-probed receipt remains red on the programme-wide standards-audit packages (product,
  artefact-standard 6, rework 6, gate, closed-on-red). The author does not certify this contract.

## Links

- SoAW: `docs/plans/ARCH-PRINCIPLES/statement-of-architecture-work.md`; contract request `01a2b65a-cf52-71c9-8c50-31e84489f43a`
- Acceptance manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`; `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
