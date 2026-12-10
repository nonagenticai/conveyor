# 0033 — Seed catalogue decisions (#2115 package C, absorbed unit #2098)

**Status:** Accepted · Date: 2026-12-10
- **Delivery:** the #2115 delivery; the live halves remain gated and are never claimed
- **Scope:** the open questions and named gaps of absorbed unit #2098 (S11, S13, S16, S17)
- **Checks:** `scripts/ci/check_seed_workflows.py` and `scripts/ci/tests/seed_workflows.sh`;
  `tools/seed-benchmark/reproduce.py`

## Context

#2098 bundles five asserted-closure gaps: the unshipped workflow catalogue, the laya/bus/map open
questions, the seed reproduction and sandbox gaps, the two missing prune schedule rows, and the
procedure defaults and record items. The workflow catalogue now ships (`seed/processes/workflows/
catalogue.yaml`, four workflows) and the `v1-s13-1` row carries its commit, tests and evidence. The
remaining items are decided here so no plan default or standing delegation alone carries them.

## Decisions

### D-CAT-1 — a map node does not carry live status (S13 §10 Q1)

The UI derives a process's live status per card from `process_maps.get` plus the existing run reads.
There is no second status store and no node-level status field.

### D-CAT-2 — laya's request shape (S13 §10 Q2)

The conveyor side sends the `laya.invoke` action envelope (`{"action":"laya.invoke","output":{...}}`).
The provider wire shape is pinned only by the first live call, whose request/response receipt is
written under `docs/evidence/seed-workflows/`. `seed_workflows.sh --laya` exits 2 without
`CONVEYOR_SESSION`; until a receipt exists the stub fixes the conveyor side and no live call is claimed.

### D-CAT-3 — the tenant map node (S13 §10 Q3)

A `process_map` node refs a process or a capability. A tenant-authored process needs no dedicated node;
the capability node can reach it.

### D-SEED-1 — the pinned parquet is absent; the reproduction validates the JSON locks

No `*.parquet` is committed in this tree (S17 named gap `v1-s17-1`). The accepted absence is recorded
here so `tools/seed-benchmark/reproduce.py --byte-compare` validates the committed locks
`seed/benchmark/images-verified50-v1.lock.json` and `seed/benchmark/verified50-v1.json`, hashes them,
and writes `docs/evidence/seed-workflows/seed-reproduce-receipt.json`. The receipt states
`byte_compare: false` and the reason; a byte comparison is never claimed. If a pinned parquet is later
committed, the check refuses until the byte comparison is pinned.

### D-SEED-2 — the live sandbox proof is carried, never claimed (SEED.9)

At this baseline `apps/server/tests/sandbox_live.rs` exists but is deployment-gated (`#[ignore]`,
requires `SANDBOX_LIVE_IMAGE`, `SANDBOX_NAMESPACE` and the driver credential), and no grading node is
recorded. The gap is tracked by the findings row `v1-s17-1` and this decision: no live run, no exit-0
receipt, and the check `--sandbox` exits non-zero if a live receipt or an ungated test appears without a
re-decision.

### D-SEED-3 — the default procedure seed is zero

Under George's 2026-11-09 decision, `migrate --seed` writes no procedures (`seed/procedures.json` is
absent). The count is 0 by decision; the derivation path remains S11 §5.6.

### D-SEED-4 — the §7 two-process gate is not executed; it is tracked by S11-R1

The S11 §7 gate is the live acceptance (process sequence plus its SOP). It is not executed at this
baseline: risk `S11-R1` (`docs/evidence/register-1483-apply.jsonl:36`) records the response — run the
block against `dev-a` at the tranche-6 review (`review_at` 2026-12-11), retain the run id and the three
succeeded `run_step` rows. `check_seed_workflows.py --procedure-defaults` refuses until that receipt is
recorded. The static drift half is closed: the plan's refusal slugs now match the tree
(`process.template_unresolved`, `process.action_unknown`) and migration `0015_s11_procedure.sql` exists.

### D-SEED-5 — the S15 executor-scoping arm stays unresolved by design

The arm (`S11-R3`, D22/CONTRACT §17) is S15's; S11 changes no behaviour and adds no executor scope.

### D-SEED-6 — Tranche 6's authorisation lives in the delegation and the tranche review

It is not a tranche-approval row in the record. This decision records where the authorisation lives; it
creates no approval row and claims no signature.

### D-SEED-7 — the live prerequisites for SEED.3 and SEED.6

`seed_workflows.sh --laya` requires `CONVEYOR_SESSION` (optional `CONVEYOR_ACTIONS_URL`).
`seed_workflows.sh --router-rehearsal` requires `CONVEYOR_ROUTER_URL`, `CONVEYOR_ROUTER_TOKEN` and
`CONVEYOR_ROUTER_MODEL`. Each exits 2 naming the missing prerequisite and writes its receipt only after
a successful call.

## Consequences

- The two ninety-day prune rows (`inference_call.prune`, `prompt_audit.prune`) are enabled in
  `seed/tenant-install.json`; the jobs are implemented and tested in `apps/server/tests/prune.rs`.
- The bus proof beside the build is the committed test `crates/actions/tests/bus_delivery.rs`, with its
  receipt note at `docs/evidence/seed-workflows/bus-proof.md`; CI still runs it.
- No decision here claims a live run, an approval signature or a grading node.
