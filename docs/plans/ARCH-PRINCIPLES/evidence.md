---
document: ARCH-PRINCIPLES/evidence
version: 1
status: prepared
project: ARCH-PRINCIPLES
category: evidence
artifact_kind: evidence
phase: G
plateau: capability
owner: programme-manager
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Implementation evidence

## Claim

This is the evidence register for ARCH-PRINCIPLES (the `evidence` output of the project). It is
grounded in the live record read through `conveyor-ctl` and in committed repository files read for
this pack. Three status words are used in this exact sense:

- **recorded** — the named file, row or id exists in the tree or in the live record and was read.
- **passed** — the named command was executed and exited 0, or the receipt records it passing.
- **NOT MET** — the live record does not carry the fact.

## Scenario evidence

| Scenario | Proof | Result |
|---|---|---|
| ARCHPRINCIPLES.1 | `arch_pf1_v5.sh PU1.1` via `arch_projects_acceptance_proof.sh` | passed, exit 0 |
| ARCHPRINCIPLES.2 | `arch_principles_derivation.sh PU3.1` via `arch_projects_acceptance_proof.sh` | passed, exit 0 |
| ARCHPRINCIPLES.3 | `crates/actions/tests/architecture_artifact_approval.rs::a_distinct_approver_approves_the_artefact` (defined, not ignored) | passed, exit 0 |
| ARCHPRINCIPLES.4 | `arch_trace_ends.sh CU2.1` via `arch_projects_acceptance_proof.sh` | passed, exit 0 |

Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json` — schema `scenario-runs/v1`,
project `ARCH-PRINCIPLES`, snapshot `git_sha` `5271e6eaa0fe7e0dcdc8d9f02dfcdbdf705279c5`, source
sha `1fe01dd21f3ef3e9c4af53e76908e5ffe1694d11`, recorded 2026-12-29T07:29:21Z. Its
`scenario_files` digests match the committed files at this HEAD (verified with `sha256sum`):
`acceptance/programme/ARCH-PRINCIPLES.toml`
`sha256:39418c4c3032e9b266ce296300e12e1259bf45b57bd36cc5bdee1fbeb7c9146d`;
`scripts/ci/tests/arch_projects_acceptance_proof.sh`
`sha256:e3b82b06a0826d5f29ada54785961fb8f626ed0b496c31737e08e1a0758184b0`.

## Live record read-back (closed 2026-12-29)

| Fact | Value | Read from |
|---|---|---|
| Project row | `01a29282-42d1-725f-b781-b520b50b6b6b` — key `ARCH-PRINCIPLES`, status `closed`, version 6, tranche 0, ADM phase `preliminary`, `measured_status` `built` | `projects.get` |
| Contract | delivery contract `01a2bdcf-21a3-783b-9ab5-6234bb79332d` approved by board decision `01a2bdcf-30ed-7617-aebc-db19fd78ed1f`; draft contract request `01a2b65a-cf52-71c9-8c50-31e84489f43a` remains a draft row | `architecture.contracts_list` |
| Approved architecture artefacts | `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` (principle realization diagram), `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (principle derivation diagram) | `architecture.artifacts_list` |
| Reviews | `01a2bdcf-5e1f-7d6f-aee4-50588f4698ad` (level consistent) | `architecture.reviews_list` |
| Baselines | scope `01a2bbb7-fc26-7930-a601-bf5c3e547851`, schedule `01a2bbb8-100b-7bf0-a9d0-9c427a59b3cf`, cost `01a2bbb8-2512-7cf4-a91c-627c2bb6b697` — approved, snapshot frozen; closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved | `baselines.list`, `pm.get` |
| WBS | 14 nodes (9 phase, 2 milestone, 3 work_package); 3 work packages accepted | `wbs.list` |
| Closure | closure gate `01a2c0b2-6fb8-710d-a1dc-4f24ad4965c6` approved; `projects.close` approval `01a2c0b2-96f3-749a-af9c-d8909a53a505`; deliverable `01a2c09e-3016-7a6e-9997-5e5af66c1107` accepted; demo credit `01a2c09e-cdc4-7ea3-9c23-6a822fb3fdfa` | `docs/evidence/architecture-buildout/arch-closure-2026-12-29/ARCH-PRINCIPLES/` |

## Committed repository evidence (read for this pack)

| File | What it records |
|---|---|
| `docs/architecture/principles/catalogue.v5.json` | PF-1 v5 snapshot: `01a29265-dc42-7a32-9421-fda93f18518e`, 33 entries AP-01…AP-33, sha256 `fa01db2eb8efc0519da27ffe33fe43989f9bb67c1b88aadeaf1b202885bde238`, supersedes v4 `01a26a20-e88e-71d6-87b4-8aaacace8015` |
| `docs/evidence/architecture-links/principles-v5-reissue.md` | the live re-issue acts and measurements (approval 2026-12-20; derivation link `01a29266-239f-7392-a020-3f4e66ee4d76`) |
| `docs/architecture/arch-principles/manifest.json` | `model-artefacts/v1`, `project_key` ARCH-PRINCIPLES, model and the two artefacts |
| `docs/architecture/arch-principles/artefacts/principle_derivation.json`, `principle_realization.json` | the authored derivation and realization artefacts |
| `docs/SPEC_V2.md` §3 | the checked projection of the snapshot (33 rows) |
| `docs/plans/architecture/a3-remediation-plan.json` | the project's 18 declared outputs, 6 WBS nodes, scenario inventory |
| `scripts/ci/tests/arch_pf1_v5.sh`, `arch_principles_derivation.sh`, `arch_trace_ends.sh` | the offline harnesses behind ARCHPRINCIPLES.1, .2, .4 |
| `crates/actions/tests/architecture_artifact_approval.rs` | the dual-control Rust test behind ARCHPRINCIPLES.3 |

## Residual open audit packages

The closure chain is complete (scope baseline, delivery contract, Phase-G review, 3 work packages
accepted, deliverable accepted, demo credit, 4 mandatory documents published, closure gate and
`projects.close`). The re-probed receipt `docs/evidence/rework/ARCH-PRINCIPLES.json` at snapshot
`5271e6eaa0…` is red on the programme-wide standards-audit packages:

1. `ARCH-PRINCIPLES-product` — 1 open P0 package
   `wbs_accepted_without_verified_dod:ARCH-PRINCIPLES`.
2. `ARCH-PRINCIPLES-artefact-standard` — 6 mandatory artefact packages open.
3. `ARCH-PRINCIPLES-rework` — 6 unresolved P0/P1 packages.
4. `gate` — product, artefact-standard and rework checks did not pass.
5. `closed-on-red` — the project is closed on a red manifest.

The project closed on 2026-12-29 (version 6, `measured_status: built`).

## Verification

```bash
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3
bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4
```

All four commands exited 0 at this pack's HEAD.

## Links

- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Receipt: `docs/evidence/rework/ARCH-PRINCIPLES/scenario-runs.json`
- Closure review: `docs/plans/ARCH-PRINCIPLES/closure-review.md`
- Work-package anchors: #3873, #3874, #3875 (discharged 2026-12-29)
