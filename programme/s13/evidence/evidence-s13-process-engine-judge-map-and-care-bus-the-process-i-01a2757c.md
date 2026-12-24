---
document_id: "01a2757c-62d2-72b7-91ba-7ac2541c8620"
version: 1
title: "Evidence — S13 Process engine, judge, map and care-bus — the process is the executor, the DAG retained as the tool-sequence engine, the 348 flows re-authored"
project: "S13"
unit: "S13"
category: "evidence"
published_at: "2026-12-14T17:02:43.027526+00:00"
---

# Evidence — S13 Process Engine, Judge, Map and Care-Bus (retrospective, 2026-11-28)

## Claim

S13 delivers the process executor: a process of agent, computed, gate and call steps with an SOP and an inspection; a judge that reruns a rejected output with the reason at most twice and then blocks, while an outage waits; a run tree with a root-only live index and depth at most 3; the care-bus with groups, a dead-letter stream and replay from Postgres; the 280-process default catalogue; and the 348-row dispositions ledger with no delta row.

## Evidence

The test binaries the plan names: `process_step`, `project_start`, `computed_set`, `judge`, `process_tree`, `bus_delivery`, `n8n_migration`, `agent_run_resolved`, `call_step`, `process_catalogue`, `capability_readiness` and `upstream_tokens`. The generated files: `seed/processes/manifest.yaml` at 280 type processes and `parity/n8n-dispositions.tsv` at 348 rows, 333 distinct targets, 3 absorbed rows and 12 n8n-retire rows. The record: `docs/evidence/S13-ENGINE.md` and the project's 17-check manifest.

## Verification

The commands are the §7 block, from `cargo test -p conveyor-actions --test process_step` through `cargo test -p conveyor-server --test upstream_tokens`, with the catalogue count and the ledger checks in the same block. `bus_delivery` runs in CI because the build host has no Docker and no reachable Redis, and it fails closed rather than skipping; `capability_readiness` carries one ignored test that needs the real strata; `judge` uses a stub laya, so the live call remains the gate. The record side is the manifest at the pinned snapshot.

## Links

`docs/plans/slices/S13-n8n-engine.md`, `acceptance/programme/S13.toml`, `docs/evidence/S13-ENGINE.md`, `seed/processes/manifest.yaml`, `parity/n8n-dispositions.tsv`, and the Phase A-D artefacts in this pack's index document. The record also carries the project's PI cadence, PI plan and objectives, and the tranche-8 rework package set.

## Gap

Two gaps are named and not absorbed. `v1-s13-1`: `seed/processes/workflows/` is not shipped, so the call step's workflow limb has no catalogue path outside hand-created rows; the route is a minimal catalogue with a test or a withdrawn built claim, and the ledger entry resolves only with commit, test and evidence. The first live laya call has not been made, so the judge's request shape is fixed by the stub and the response margin is unproved live. The bus proof is CI-only locally. The map's live-status source and the tenant map node remain open questions with defaults.
