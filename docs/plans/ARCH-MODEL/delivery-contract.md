---
document: ARCH-MODEL/delivery-contract
version: 1
status: draft
project: ARCH-MODEL
category: delivery-contract
phase: A
plateau: PSA
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-MODEL — Delivery contract

> Approved (2026-12-29). The live contract is the delivery contract
> `01a2bdce-d5a1-78f8-9833-0d2bd545c344` (v2, declaring `architecture.*` enacting actions),
> approved by the Architecture Board decision `01a2bdce-e4ac-77cd-b6d3-e533754150fb` and
> reviewed in the Phase-G compliance review `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level
> consistent). The draft `statement_of_architecture_work`
> `01a2b65a-a979-74f9-9901-3c96b2186b61` remains a draft row.

## 1. Record and assignment

**Live project.** `01a29282-86e1-788b-8aaf-0b0dae1aa37d` — ARCH-MODEL, closed, version 6,
tranche 0, ADM phase `a`, plateau `psa`, `measured_status: built`, owner
`01a1cf1e-09dd-7580-99cc-de395f3e86cc`, programme `01a1d039-0d24-7d16-ae52-4841e96ccfac`,
portfolio `01a2377d-6a8b-7035-a6e1-2ffd1524c337`. Plan:
`docs/conveyor-strategy-architecture-2026-12-19/UNITS.md`.

**Assignment.** The contract derives from the Statement of Architecture Work
(`docs/plans/ARCH-MODEL/statement-of-architecture-work.md`) and commits the delivery to capability
C-18 under requirements RQ-04 and RQ-12. It authorises no work outside the contract body's
boundary.

## 2. Delivery commitments

### 2.1 The aggregate acceptance

The gate sentence in `acceptance/programme/ARCH-MODEL.toml` (evidence_class behavioural):

"the programme Motivation/Strategy model core validates structurally, its published mirror binds
by content hash, strategy sets and campaigns join the programme by tenant-composite keys, and
benefits.trace reads the motivation-to-benefit path"

Six scenarios carry it, each bound to a harness command:

| Scenario | Command | Proves |
|---|---|---|
| ARCHMODEL.1 | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHMODEL.1` | the programme Motivation/Strategy model core validates structurally (`arch_programme_model_core.sh CU9.1`) |
| ARCHMODEL.2 | same, `ARCHMODEL.2` | the published mirror binds the model revision by content hash (`arch_programme_model_bindings.sh CU6.1`) |
| ARCHMODEL.3 | same, `ARCHMODEL.3` | strategy sets and campaigns join by tenant-composite keys (`arch_strategy_join.sh CU4.1`) |
| ARCHMODEL.4 | same, `ARCHMODEL.4` | `benefits.trace` reads the motivation-to-benefit path as a tenant read (`arch_benefits_trace.sh CU5.1`) |
| ARCHMODEL.5 | same, `ARCHMODEL.5` | the `strategy-architect` allowlist holds only machine-grantable actions and not `strategy.claim.approve` (`arch_strategy_architect.sh CU7.1`) |
| ARCHMODEL.6 | same, `ARCHMODEL.6` | a model element traces to the operational record it governs (`arch_trace_ends.sh CU2.1`) |

### 2.2 The work packages

The A3 re-baseline (`docs/plans/architecture/a3-remediation-plan.json`, measured 2026-12-27) names
three work packages, each with a GitHub anchor issue (discharged on 2026-12-29):

| Anchor | Work package | wp uuid | Branch | Output | Requirement |
|---|---|---|---|---|---|
| #3868 | architecture contract and scope baseline | `d0cac381-d29d-5c8a-b1d8-5ec11fb91223` | `wp/ARCH-MODEL-d0cac381-architecture-contract-and-scope-baseline` | `ARCH-MODEL:architecture-design` | RQ-04 |
| #3869 | Requirements Catalog types and trace links (RQ-04) | `37224e68-b927-58c9-aa46-c726de7e23c8` | `wp/ARCH-MODEL-37224e68-requirements-catalog-types-and-trace-links-rq-04` | `ARCH-MODEL:project-brief` | RQ-04 |
| #3870 | Strategy claim evidence and person approval (M8) (RQ-12) | `14c49271-ff54-580b-bff4-5e7418191ee1` | `wp/ARCH-MODEL-14c49271-strategy-claim-evidence-and-person-approval-m8-r` | `ARCH-MODEL:inception-analysis` | RQ-12 |

All three have no `needs` prerequisite in the A3 plan. #3868 sits under the phase "ARCH-MODEL —
Architecture and contract (ADM a, psa)" (`d900aeca-a176-5b57-b154-70248c9d98ce`); #3869 and #3870
sit under "ARCH-MODEL — Delivery and closure" (`e5304885-9720-5ffa-818e-6d7fe66cd46a`).

### 2.3 Evidence

The evidence is `docs/plans/ARCH-MODEL/evidence.md` (ARCH-MODEL-A1): the live read-back table,
the scenario receipt and the gate-check state. The receipt
`docs/evidence/rework/ARCH-MODEL/scenario-runs.json` records six runs passed (exit 0), snapshot
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`, source_sha
`1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, and the manifest and proof-harness digests at HEAD.

## 3. Delivery method

- One work package = one branch = one PR (ADR 0043/0044). The anchor issue is closed by the PR
  body; task issues nest under the anchor and never own a branch.
- `wbs.update status=accepted` requires the merged work-package PR, its merge SHA and a passing
  receipt for every `@verify` scenario at that SHA.
- The CI budget is one `ci-public` PR run, one `merge_group` run and at most one fix run per
  work-package PR; preflight is the compile/lint loop.
- No local Rust compile: `preflight.yml` is the compile verdict.
- Separation of duties: the builder never certifies its own gate.

## 4. Compliance method

1. The Phase-G review reads the **live, approved delivery contract**
   `01a2bdce-d5a1-78f8-9833-0d2bd545c344`.
2. Exactly one level per review from the closed set (`irrelevant`, `consistent`, `compliant`,
   `conformant`, `fully_conformant`, `non_conformant`).
3. Each commitment is measured against cited evidence; a clause without evidence is a finding.
4. A deviation is a waiver with an owner and a reassessment date; none is recorded
   (`architecture.waivers_list` → `items: []`; `ARCH-MODEL-waivers` PASS).
5. The live review row and verdict are recorded: `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` (level
   consistent).

## 5. Definition of done

The reference is `docs/plans/ARCH-MODEL/definition-of-done.md`: one row per scenario with the
command and its measured result, from the receipt. A scenario without a command and a result is
not done; a passing scenario is not project closure.

## 6. Change rule

A scope change is a change request plus a new contract version; an approved body is superseded,
never edited in place. See `docs/plans/ARCH-MODEL/change-control.md`.

## 7. Closed state

- Delivery contract `01a2bdce-d5a1-78f8-9833-0d2bd545c344` approved by Board decision
  `01a2bdce-e4ac-77cd-b6d3-e533754150fb`; Phase-G compliance review
  `01a2bdcf-0dff-7726-a3ec-945f831d1cb5` recorded (consistent).
- Scope baseline `01a2bbb5-e770-776e-acc0-33ba7eff8c23` approved, snapshot frozen; 4 profile
  artefacts approved in the closure chain.
- Project closed on 2026-12-29 (version 6, `measured_status: built`) through closure gate
  `01a2c0b1-a6c2-7c99-8ef1-8235e9d8c9e9` and `projects.close` approval
  `01a2c0b1-cc84-7281-9407-5b2371e83142`.
- No benefit is recorded (`benefits: []`). The re-probed receipt remains red on the
  programme-wide standards-audit packages (product, artefact-standard 8, rework 10, gate,
  closed-on-red).

## Links

- Manifest: `acceptance/programme/ARCH-MODEL.toml`
- Receipt: `docs/evidence/rework/ARCH-MODEL/scenario-runs.json`
- SoAW: `docs/plans/ARCH-MODEL/statement-of-architecture-work.md`
- Register: `docs/plans/ARCH-MODEL/artifact-register.md`
- Anchors: #3868, #3869, #3870
