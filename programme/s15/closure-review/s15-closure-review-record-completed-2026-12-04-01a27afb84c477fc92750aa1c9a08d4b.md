---
document_id: "01a27afb-84c4-77fc-9275-0aa1c9a08d4b"
version: 1
title: "S15 — Closure review (record completed, 2026-12-04)"
project: "S15"
unit: ""
category: "closure-review"
published_at: "2026-12-15T18:36:24.457328+00:00"
---

# Closure Review — S15 Capability, knowledge and memory

## Outcome vs acceptance

| Acceptance gate | Outcome | Evidence |
|---|---|---|
| (a) Domain knowledge hit carries `pack` and `layer` | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::a_document_is_ingested_queried_and_pruned_for_one_source` and `deployed_registry_serves_documents_ingest`; receipt `docs/evidence/receipts/2237/RESL.md` (STRATA.5/6) |
| (b) Pinned version does not change the pinned hits | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`); receipt `docs/evidence/receipts/2237/RESL.md` |
| (c) Unreachable required pack fails `knowledge_degraded` | Met in the delivered head's CI | `crates/api/tests/knowledge_degraded.rs::unreachable_pack_after_start_reports_degraded` (`@verify=STRATA.3`) |
| (d) Hot memory, two writers and two transactions | Met in the delivered head's CI | `crates/actions/tests/process_step.rs` memory tests; `crates/store/src/run.rs:record_run_memory` |
| (e) Cold memory digest by `source_ids` | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |
| (f) Dedupe: two cards, two documents | Met live (2026-12-15) | `crates/actions/tests/strata_live.rs::two_cards_yield_two_documents` (`@verify=STRATA.2`); receipt `docs/evidence/receipts/2237/RESL.md` |
| (g) Consolidation replay is idempotent | Met in the delivered head's CI | `apps/server/tests/memory_consolidate.rs` |
| (h) Run binding and `allowed_actions` refusal | Met in the delivered head's CI | `crates/actions/tests/run_capability.rs` |
| (i) No second vector store | Met by the standing CI gate | `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`), wired into the design-pack CI list (#2592) |
| (j) Readiness blocks before the run | Met in the delivered head's CI | `crates/api/tests/capability_readiness.rs` |
| (k) Caps and prompt validated at write | Met in the delivered head's CI | `crates/actions/tests/capability.rs` |
| (l) The executor config is the only source | Met in the delivered head's CI | `crates/actions/tests/agent_run_resolved.rs` |

The aggregate is present at the head: the five tables, the four forward-reference columns, the ten
actions, the two events, the consolidation job and the one `strata_rag` client. The live register
carries no open rework package for S15.

## Evidence

- `migrations/0020_capability.sql`, `migrations/0027_run_capability_fks.sql`,
  `seed/capability.json`, `crates/domain/src/{capability,memory}.rs`,
  `crates/store/src/{capability,memory}.rs`, `crates/store/src/jobs/memory_consolidate.rs`,
  `crates/actions/src/capability/*` and `crates/api/src/knowledge/*` — present at the head.
- The checked-in test targets above; the live strata targets are `#[ignore]`d by default.
- Statement of Architecture Work and Delivery Contract — live, board-approved; Phase-G compliance
  reviews recorded; scope, schedule and cost baselines approved; zero waivers; zero open rework
  packages.

## Open items

None. Former open item 1 (the live strata proof) is delivered: the ignored live suite ran against the deployed `strata-rag` at revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` with `4 passed; 0 failed` (ingest/query/prune for one source, `two_cards_yield_two_documents` `@verify=STRATA.2`/`STRATA.5`, `pinned_version_does_not_change_pinned_hits` `@verify=STRATA.1`, `deployed_registry_serves_documents_ingest` `@verify=STRATA.6`; receipt `docs/evidence/receipts/2237/RESL.md`). Former open items 2 and 3 are delivered by `crates/api/tests/knowledge_degraded.rs` (`@verify=STRATA.3`, non-ignored in CI) and `scripts/ci/tests/no_second_vector_store.sh` (`@verify=STRATA.4`, standing CI gate in the design-pack list, #2592). No open item remains for S15.


## Decision

Close the S15 rework project. The CI-resident tests prove the memory, binding, readiness, caps and
executor-config properties; the architecture contracts and Phase-G review are live; the rework
register is zero. The live strata receipts and the stale no-vector-store grep are recorded as open
items, not fabricated as passes.

Decision owner: the programme's delegated approver (SRO delegation, 2026-11-30). Recorded 2026-12-04.

## Evidence added 2026-12-14

- Former open item 2 (runtime `knowledge_degraded`) is delivered: `crates/api/tests/knowledge_degraded.rs`
  (`@verify=STRATA.3`) runs non-ignored in CI.
- Former open item 3 (no-second-vector-store gate) is delivered: `scripts/ci/tests/no_second_vector_store.sh`
  (`@verify=STRATA.4`) scans SQL/migrations with a fixture self-test and is now a standing CI gate
  in the design-pack list (#2592).
- Open item 1 remains: the live strata proof (a) needs a reachable `strata_rag`; (b) and (f) targets
  exist but are `#[ignore]`d, and no run receipt (`receipts/2237/RESL.md`) is on main — owned by #2237 P8.

## Evidence added 2026-12-15

- Open item 1 is delivered: the ignored live strata suite ran against the deployed `strata-rag` at
  revision `fa3f6da2fb350f00c7049eccaa9f2069f14ff692` — `test result: ok. 4 passed; 0 failed;
  0 ignored; 0 measured; 0 filtered out`
  (`cargo-guard.py test -p conveyor-actions --test strata_live -- --ignored --nocapture`), with
  the owner token and tenant supplied through `CONVEYOR_STRATA_RAG_TOKEN` /
  `CONVEYOR_STRATA_RAG_TENANT` (never printed or committed):
  - `a_document_is_ingested_queried_and_pruned_for_one_source` — ingest, query and prune one
    source, keeping the run named by `except_run`;
  - `two_cards_yield_two_documents` (`@verify=STRATA.2`, `STRATA.5`) — two cards with the same
    body produce two documents with distinct source ids; after card A's run-2 ingest, pruning
    card A's source leaves both card headers and does not delete card B's shared body;
  - `pinned_version_does_not_change_pinned_hits` (`@verify=STRATA.1`) — receipt
    `{"hit_count":1,"leaf_count":1,"pack":"s15-pinned-…@1","pinned_hits_unchanged":true}`;
  - `deployed_registry_serves_documents_ingest` (`@verify=STRATA.6`) — the deployed registry
    serves `documents.ingest`.
  Receipt: `docs/evidence/receipts/2237/RESL.md`.
