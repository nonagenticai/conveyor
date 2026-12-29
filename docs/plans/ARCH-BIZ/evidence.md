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
2026-12-29 through `conveyor-ctl`; the acceptance receipt is
`docs/evidence/rework/ARCH-BIZ/scenario-runs.json`; the manifest is
`acceptance/programme/ARCH-BIZ.toml`.

## Live read-back (2026-12-29)

| Fact | Value | Command |
|---|---|---|
| Project row | `01a29282-a9f9-7212-8798-0311e8be4fc7`, closed, v6, ADM phase b, tranche 0, `measured_status` built | `projects.get` |
| Baselines | scope `01a2bbb2-f30c-7f18-8cc7-ec43f4377f5a`, schedule `01a2bbb3-2216-7086-b11d-a9407d33d2a3`, cost `01a2bbb3-4567-7de8-aecd-10f9d61191f4` — approved; charter asset `01a2bbb2-a707-7947-bf35-5502973ef2c1`; closure gate `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` | `pm.get` |
| Architecture contract | delivery contract `01a2bdd2-ff8d-7d06-859c-d35fb3459b3f` approved by board decision `01a2bdd3-0d2a-7f88-97b3-78c534df8801` | `architecture.contracts_list` |
| Typed artefacts | 5 approved: business_capability_map `01a2ac6a-f663-793b-9315-e2577f130dbf`, business_footprint `01a2ac6b-3c66-7bcf-b920-7f5e6453b8a9`, functional_decomposition `01a2ac6b-822e-7e03-bdd1-5b394368086c`, value_stream_stages `01a2ac6b-cb23-70cb-af8d-105dd2f4e7d1`, implementation_migration_plan `01a2ab4e-2e80-7f56-b458-6ebe592b8ca8`; plus 4 profile artefacts approved in the closure chain | `architecture.artifacts_list` |
| Compliance reviews | review `01a2bdd3-3057-701f-9b0c-ff44dcc4bc72` (consistent) | `architecture.reviews_list` |
| Baselines list | 3 approved rows, snapshot frozen | `baselines.list` |
| WBS | 18 nodes (9 phase, 7 work_package, 2 milestone); 7 work packages accepted | `wbs.list` |
| Closure | closure gate `01a2c0b0-15e6-7b8d-b8fa-241c895d5405` approved; `projects.close` approval `01a2c0b0-454c-7395-9221-2226e241f4b0`; deliverable `01a2c09b-2c72-7256-8787-7b512dfe6311` accepted; demo credit `01a2c09e-6792-789d-aea7-edc14dc32b6b` | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-BIZ/` |

## Scenario evidence

| Scenario | Proof harness | Receipt result | Proof harness at HEAD |
|---|---|---|---|
| ARCHBIZ.1 | `business_layer_extension.sh BA1.1` | passed, exit 0 | exits 0 (ARCM.2) |
| ARCHBIZ.2 | `arch_model_artefacts.sh CU3.2` | passed, exit 0 | exits 0 (ARCM.2) |
| ARCHBIZ.3 | `arch_capability_catalogue.sh CU1.1` | passed, exit 0 | exits 0 (ARCM.2) |
| ARCHBIZ.4 | `adm_phase_coverage.sh ADMC.1` | passed, exit 0 | exits 0 (ARCM.2) |

Receipt binding: the manifest and harness sha256 digests match HEAD (ARCP.2); the receipt's
snapshot and source sha are the receipt's own fields.

## Gate evidence

`python3 scripts/verify-project.py --project ARCH-BIZ` re-probed at snapshot
`5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`: 14 checks, 9 pass (project, baseline, contract,
review, waivers, pi-cadence, wsjf, demo-credits, scope-coverage) and 5 fail (product,
artefact-standard, rework, gate, closed-on-red). `docs/evidence/rework/ARCH-BIZ.json` records the
same 14-check measurement.

## Residual open audit packages

The closure acts are complete (baseline, contract, Phase-G review, WBS acceptance, closure gate,
demo credit, fresh scenario-run receipt at the merge snapshot). The re-probed receipt remains red
on the programme-wide standards-audit packages:

1. `ARCH-BIZ-product` — 1 open P0 package `wbs_accepted_without_verified_dod:ARCH-BIZ`.
2. `ARCH-BIZ-artefact-standard` — 13 mandatory artefact packages open.
3. `ARCH-BIZ-rework` — 10 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

## Verification commands

```bash
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.1
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.2
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.3
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHBIZ.4
python3 scripts/verify-project.py --project ARCH-BIZ
```
