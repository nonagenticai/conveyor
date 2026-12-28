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
project `ARCH-PRINCIPLES`, snapshot `git_sha` `0233ef455da561b144e34d4ec137709d4d5d0cf8`, source
sha `843619a91a910b3b93a50eab876e2c3a9826dd12`, recorded 2026-12-28T07:19:36Z. Its
`scenario_files` digests match the committed files at this HEAD (verified with `sha256sum`):
`acceptance/programme/ARCH-PRINCIPLES.toml`
`sha256:39418c4c3032e9b266ce296300e12e1259bf45b57bd36cc5bdee1fbeb7c9146d`;
`scripts/ci/tests/arch_projects_acceptance_proof.sh`
`sha256:e3b82b06a0826d5f29ada54785961fb8f626ed0b496c31737e08e1a0758184b0`.

## Live record read-back (measured)

| Fact | Value | Read from |
|---|---|---|
| Project row | `01a29282-42d1-725f-b781-b520b50b6b6b` — key `ARCH-PRINCIPLES`, status `active`, version 4, tranche 0, ADM phase `preliminary`, `measured_status` `proposed` | `projects.get` |
| Contract request | `01a2b65a-cf52-71c9-8c50-31e84489f43a` — `statement_of_architecture_work`, phase `preliminary`, status `draft`, version 1, `approval_id: null` | `architecture.contracts_list` |
| Approved architecture artefacts | `01a2ab50-8e67-7ca7-8439-1eedcecf84ec` (principle realization diagram), `01a2ab50-41e3-7fe5-a97d-e6d6b4cdfa86` (principle derivation diagram) | `architecture.artifacts_list` |
| Reviews | `items: []` | `architecture.reviews_list` |
| Baselines | `items: []`; `pm.get` `baselines: []`, `charter_asset_id: null`, `gates: []` | `baselines.list`, `pm.get` |
| WBS | 14 nodes (9 phase, 2 milestone, 3 work_package), all `open` | `wbs.list` |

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

## What is still missing for closure

1. **Approved scope baseline** — `pm.get` `baselines: []`; `baselines.list` `items: []` (anchor #3873).
2. **Approved delivery contract** — only the draft SoAW `01a2b65a-…` exists (anchor #3873).
3. **Phase-G compliance review** — `architecture.reviews_list` `items: []`.
4. **WBS accepted** — all 14 live nodes and the A3 WBS nodes are `open`; WSJF inputs are zero.
5. **Work-package anchors open** — #3873 (WP0), #3874 (WP1), #3875 (WP2).
6. **Outputs not published as live documents** — the 18 outputs exist as this pack, not as live
   published documents.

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
- Open anchors: #3873, #3874, #3875
