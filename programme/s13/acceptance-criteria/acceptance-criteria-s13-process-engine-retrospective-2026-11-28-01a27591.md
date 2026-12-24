---
document_id: "01a27591-b7f3-7371-977e-9a542d5290a5"
version: 1
title: "Acceptance Criteria — S13 Process Engine (retrospective, 2026-11-28)"
project: "S13"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:38:33.374915+00:00"
---

# Acceptance Criteria — S13 Process Engine (retrospective, 2026-11-28)

## Scenarios

- The process limb: a four-step process with a gate, a retry, a judged step and a coach child runs on the parent's card; the gate parks and resumes. @verify=S13-AC-1
- The judge: accept, reject with the reason, two rejects to BLOCKED and an outage wait. @verify=S13-AC-2
- The run tree: a second live root is refused; a child is allowed; depth four is refused; cancel cascades. @verify=S13-AC-3
- The bus: duplicate delivery yields one outcome; a killed consumer re-delivers; a poison message dead-letters. @verify=S13-AC-4
- The catalogue: the manifest is exactly 280 type processes and the import is 333 processes (280 card-type plus 53 named) with 403 SOPs and 3 maps. @verify=S13-AC-5
- The dispositions: 348 rows, every old node mapped, no delta row. @verify=S13-AC-6
- The Postgres-only limb: with Redis stopped the process tests still pass. @verify=S13-AC-7

## Verify commands

The commands are the plan's §7 block: `cargo test -p conveyor-actions --test process_step`, `cargo test -p conveyor-api --test project_start`, `cargo test -p conveyor-api --test computed_set`, `cargo test -p conveyor-actions --test judge`, `cargo test -p conveyor-store process_tree`, `cargo test -p conveyor-actions --test bus_delivery`, `cargo test -p conveyor-actions --test n8n_migration`, `cargo test -p conveyor-actions --test agent_run_resolved`, `cargo test -p conveyor-actions --test call_step`, `cargo test -p conveyor-actions --test process_catalogue`, `cargo test -p conveyor-api --test capability_readiness`, `cargo test -p conveyor-server --test upstream_tokens`, the manifest count `yq -r '.processes | length' seed/processes/manifest.yaml` equal to 280, the absence of `delta:` in `parity/n8n-dispositions.tsv`, and its 348-line count.

## Results

The plan records the process, judge, run-tree, catalogue, dispositions, trace and session-2 checks as green at 2026-11-10. The bus delivery test is CI-only in this environment because the build host has no Docker and no reachable Redis, and it fails closed rather than skipping. `capability_readiness` carries one ignored test that needs the real strata, and the judge's local proof uses a stub laya, so the first live call remains the gate for the external action's wire shape.

## Status

The gate areas are recorded as passed except where a proof is CI-only, stub-backed or requires the live strata; those exceptions are named above. One build-order item remains open: `seed/processes/workflows/` is not shipped, carried as `v1-s13-1` with the route "ship a minimal catalogue or withdraw the built claim". The project is re-closed on the record set with that code finding explicitly open, and the ledger entry resolves only by a commit, test and evidence that this pack does not fabricate.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #7 — S13 — the stage editor and the retirement-gate cleanup (W4/W5 done)
  - #136 — bus_delivery: the Redis-loss test wipes its siblings' streams (flaky checks)
  - #179 — engine: err.card must not coach a coach — cap the recursion and skip closed projects
  - #198 — engine: the laya judge request does not match the service contract (422)
  - #620 — fix: completions.create accepts the null replay content an OpenAI client sends
  - … and 2 more in the issue registry.
- This document's published page: `docs/design/docs/output-01a22937-c00d-73a6-b4ca-ae54beb5e3b7.html`.
