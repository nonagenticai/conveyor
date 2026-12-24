---
document_id: "01a2757c-891f-71a4-a8c1-9b04eed2523a"
version: 1
title: "Evidence — S15 Capability, knowledge and memory"
project: "S15"
unit: "S15"
category: "evidence"
published_at: "2026-12-14T17:02:53.404269+00:00"
---

# Evidence — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)

## Claim

S15 delivers a capability aggregate that a card's run resolves and readiness-checks before its first step, with a versioned knowledge binding for grounded retrieval and a memory record that consolidates and is recalled by `source_id`.

## Evidence

Migration 0020 with its five tables and forced row-level security, 0027's run foreign keys, `seed/capability.json`, `domain::capability`, `store::capability` and `Parent::Capability`; the suites `capability`, `memory`, `memory_consolidate`, `capability_readiness`, `registry`, `parity_http_mcp` and `strata_live`; and the receipt `docs/evidence/rework/S15.json` read at the 2026-11-28 snapshot.

## Verification

`python3 scripts/verify-project.py --project S15 --snapshot <pinned>/data` reproduces the receipt, and `cargo test -p conveyor-store --test memory` reproduces the hot-row checks. Every libtest filter in the manifest is listed before it is run, because a filter that selects zero tests exits 0.

## Links

`docs/plans/slices/S15-capability-knowledge-memory.md`, `acceptance/programme/S15.toml`, the Phase A–D artefacts in this pack's index document, and the tranche-7 exit record.

## Gap

Step 5's seven actions are unbuilt, so the action surface the gate names is partly absent. Pack-bound retrieval and the run-transactional memory write are unproved: the `strata_live` proof is marked ignored and has not been run. The build record's step-4 grep exclusion was corrected after it excluded the very file the step creates.
