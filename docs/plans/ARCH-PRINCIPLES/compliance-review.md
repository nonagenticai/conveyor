---
document: ARCH-PRINCIPLES/compliance-review
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: compliance-review
artifact_kind: compliance-review
phase: G
plateau: capability
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Phase-G compliance review (recorded 2026-12-29)

> **Recorded.** The live record carries the Phase-G compliance review
> `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level consistent) against the approved delivery
> contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d`, approved by Board decision
> `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`. The re-probed receipt
> `docs/evidence/rework/ARCH-PRINCIPLES.json` at snapshot `5271e6eaa0…` records
> `ARCH-PRINCIPLES-contract` and `ARCH-PRINCIPLES-review` PASS. The project is closed (2026-12-29,
> version 6, `measured_status: built`).

## 1. Subject

The subject is the **live delivery contract** `01a2bdcf-21a3-783b-9ab5-6234bb79332d` (v2,
declaring `architecture.*` enacting actions), approved by the Architecture Board decision
`01a2bdcf-30ed-7617-aebc-db19fd78ed1f`. The earlier draft contract request
`01a2b65a-cf52-71c9-8c50-31e84489f43a` (`statement_of_architecture_work`, phase `preliminary`,
version 1) remains a draft row.

- **Live project:** `development_projects` `01a29282-42d1-725f-b781-b520b50b6b6b`, `closed`,
  version 6, tranche 0, ADM phase `preliminary`, `measured_status` `built`.
- **Mandatory artefacts (preliminary / psa):** `principles_catalog`, `principle_derivation`,
  `principle_realization` (contract request `body.mandatory_artefacts`).
- **Declared outputs:** 18 (contract request `body.declared_outputs`); closure output
  `closure-review`.
- **Closure recorded:** scope baseline `01a2bbb7-fc26-7930-a601-bf5c3e547851` (schedule
  `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost `01a2bbb8-2512-7cf4-a91c-627c2bb6b697`), charter
  asset `01a2bbb7-c28a-7424-8506-02f34b1adbff`, closure gate
  `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved, `projects.close` approval
  `01a2c0b2-96f3-749a-af9c-d8909a53a505`.

## 2. Evidence assembled

The 18 register rows of `docs/plans/ARCH-PRINCIPLES/artifact-register.md` with their live
references, the four acceptance scenarios and the receipt, the two approved architecture artefacts,
the approved principles catalogue, and the per-clause measurements in
`docs/plans/ARCH-PRINCIPLES/evidence.md`.

## 3. Evidence available (measured 2026-12-29)

| Item | Live / committed reference | Status |
|---|---|---|
| Principles catalogue PF-1 v5 | `architecture_artifact` `01a29265-dc42-7a32-9421-fda93f18518e` (document `01a2757c-9199-7578-9358-31365340f499`) | approved 2026-12-20 (catalogue.v5.json) |
| Snapshot and projection | `docs/architecture/principles/catalogue.v5.json`; `docs/SPEC_V2.md` §3 | agree; `check-principles.py` passes (ARCHPRINCIPLES.1) |
| Principle derivation diagram | `architecture_artifact` `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` | approved 2026-12-25 |
| Principle realization diagram | `architecture_artifact` `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` | approved 2026-12-25 |
| Acceptance proof | `acceptance/programme/ARCH-PRINCIPLES.toml`; `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` | 4/4 scenarios passed at snapshot `5271e6eaa0…` |
| Delivery contract | `01a2bdcf-21a3-783b-9ab5-6234bb79332d` | approved by board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f` |
| Scope baseline | `01a2bbb7-fc26-7930-a601-bf5c3e547851` | approved, snapshot frozen |
| Phase-G review | `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` | level consistent |

## 4. Level determination

**Level consistent.** The Phase-G compliance review `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad`
records one level from the closed set (`irrelevant`, `consistent`, `compliant`, `conformant`,
`fully_conformant`, `non_conformant`) against the live delivery contract. The principles
catalogue and the two mandatory diagrams exist and are approved; the snapshot, SPEC §3 and the
artefact agree; every AP-01…AP-33 entry has a derivation edge and an existing realization path;
dual control on the artefact gate and the trace-link behaviour are proved. The closure chain
accepted the 3 work packages and closed the project on 2026-12-29.

## 5. Residual open audit packages

The re-probed receipt remains red on the programme-wide standards-audit packages:

1. `ARCH-PRINCIPLES-product` — 1 open P0 package
   `wbs_accepted_without_verified_dod:ARCH-PRINCIPLES`.
2. `ARCH-PRINCIPLES-artefact-standard` — 6 mandatory artefact packages open.
3. `ARCH-PRINCIPLES-rework` — 6 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

These remain open audit packages; they are not compliance-level findings.

## 6. What this document does not decide

- No waiver (none requested, none accepted).
- No owner, Board or SRO signature is manufactured here; the human approver closed the project
  through the closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6`.
- The project closed on 2026-12-29; the closure review records Open items: None.

## 7. Sign-off

| Role | Act | Decision | Live reference |
|---|---|---|---|
| programme-architect (preparer) | prepared the evidence set; does not approve | prepared | this document; `docs/plans/ARCH-PRINCIPLES/evidence.md` |
| Architecture Board (reviewer) | contract approved; compliance review recorded | consistent | `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`; `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` |
| Human approver | closure gate approved; `projects.close` approved | approved | `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6`; `01a2c0b2-96f3-749a-af9c-d8909a53a505` |

## 8. Links

- Register: `docs/plans/ARCH-PRINCIPLES/artifact-register.md`
- Contract: `docs/plans/ARCH-PRINCIPLES/delivery-contract.md`
- Evidence: `docs/plans/ARCH-PRINCIPLES/evidence.md`
- Closure review: `docs/plans/ARCH-PRINCIPLES/closure-review.md`
- Closure acts: `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/`
