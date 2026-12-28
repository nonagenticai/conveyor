---
document: ARCH-BIZ/evidence
version: 1
status: draft
project: ARCH-BIZ
category: evidence
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
artifact_kind: evidence
phase: b
plateau: hld
---

# ARCH-BIZ — Implementation evidence

## Claim

This is the evidence register for ARCH-BIZ. Every live id below was read back from the record on
2026-12-28 through `conveyor-ctl`; the acceptance receipt is
`docs/evidence/rework/ARCH-BIZ/scenario-runs.json`; the manifest is
`acceptance/programme/ARCH-BIZ.toml`.

## Live read-back (2026-12-28)

| Fact | Value | Command |
|---|---|---|
| Project row | `01a29282-a9f9-7212-8798-0311e8be4fc7`, active, v4, ADM phase b, tranche 0 | `projects.get` |
| Baselines | [] ; `charter_asset_id` null; `gates` [] | `pm.get` |
| Architecture contract | 1 draft `statement_of_architecture_work` `01a2b65a-76f8-77e2-9f3b-baf83ce988de` | `architecture.contracts_list` |
| Typed artefacts | 5 approved: business_capability_map `01a2ac6a-f663-793b-9315-e2577f130dbf`, business_footprint `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9`, functional_decomposition `01a2ac6b-822e-7e03-bdd1-5b394368086c`, value_stream_stages `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1`, implementation_migration_plan `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8` | `architecture.artifacts_list` |
| Compliance reviews | 0 rows | `architecture.reviews_list` |
| Baselines list | 0 rows | `baselines.list` |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone), all open | `wbs.list` |

## Scenario evidence

| Scenario | Proof harness | Receipt result | Re-run at HEAD |
|---|---|---|---|
| ARCHBIZ.1 | `business_layer_extension.sh BA1.1` | passed, exit 0 | ok |
| ARCHBIZ.2 | `arch_model_artefacts.sh CU3.2` | passed, exit 0 | ok |
| ARCHBIZ.3 | `arch_capability_catalogue.sh CU1.1` | passed, exit 0 | ok |
| ARCHBIZ.4 | `adm_phase_coverage.sh ADMC.1` | passed, exit 0 | ok |

Receipt binding: the manifest and harness sha256 digests match HEAD; the receipt snapshot is
`0233ef455da561b144e34d4ec137709d4d5d0cf8`, and the current snapshot is
`3d38a377cf71c0afb8c06846e83e67f083e7143f`, so `ARCH-BIZ-scope-coverage` reports it stale.

## Gate evidence

`python3 scripts/verify-project.py --project ARCH-BIZ`: 13 checks, 9 failures. Passing: project,
waivers, pi-cadence, product. Failing: baseline, contract, review, wsjf, demo-credits,
artefact-standard, rework, scope-coverage, gate. `docs/evidence/rework/ARCH-BIZ.json` records the
same 13-check measurement.

## What evidence is still missing for closure

1. An approved scope baseline (`projects.baseline`, distinct approver).
2. A live board-approved delivery contract (no `delivery_contract` row exists).
3. A Phase-G compliance review against that contract (`architecture.reviews_list` is empty).
4. WBS acceptance: 18 open nodes, all acceptance criteria `met: false`.
5. A closure gate (`pm.get` `gates` []).
6. WSJF inputs on 9 nodes; 8 mandatory artefact packages; 8 unresolved P0/P1 rework packages.
7. A fresh scenario-run receipt at the merge snapshot.

## Verification commands

```bash
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.1
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.2
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.3
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.4
python3 scripts/verify-project.py --project ARCH-BIZ
```
