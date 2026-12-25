# Closure follow-up #18 — audit contradictions reconciled and docs checks evidenced

Issue #3361 (closure follow-up of #18 — #18 was reopened 2026-12-22T10:23:16Z and is OPEN, with
`stateReason: REOPENED`; its Definition of done rows are lines 89, 90 and 91 of the issue body, not
the lines 86–88 cited by #3361, whose body belongs to the owner). This file records the row-by-row
disposition of the 13 contradiction rows in
[`docs/evidence/2026-11-10-plan-audit.md`](2026-11-10-plan-audit.md) § "Contradictions to
reconcile", the stale-count and applied-migration checks on
[`docs/plans/00-INDEX.md`](../plans/00-INDEX.md), and the relative-link and whitespace checks.

Verified 2026-12-22 at worktree head `3bc0a4164b119834d162f6614f25879282798b50` (on
`lane/self-development`, based on `origin/main` `a3c41e2c1cc8982dae8f04174cf97742ca4cc728` plus
this lane's local commits) and this unit's working-tree diff (the delivery PR lands on this tree). The audit file now carries a
`Disposition (2026-12-22)` column; every row names a resolution doc, and any residual sentence in
a file outside this unit's owned files is explicitly deferred with its reason and owner.

## P1 — row-by-row disposition (CF-18.1, #18 DoD line 89)

The 13 rows of `docs/evidence/2026-11-10-plan-audit.md` § "Contradictions to reconcile":

| # | Contradiction (short) | Disposition | Resolution doc / deferral |
|---|---|---|---|
| 1 | SPEC D8/§8/§9 and S14 replacement, old-engine rehearsals and decommission | resolved in the S14 rewrite; residual SPEC D8/§9/R9 wording deferred | `docs/plans/slices/S14-cutover.md` §1/§3/§4/§5 (rewritten 2026-11-29, #29) and `docs/SPEC.md` D16/§8 S14 carry independent deployment and coexistence; residual `docs/SPEC.md` D8/§9/R9 old-cutover wording — deferred: reason: `docs/SPEC.md` is outside this unit's owned files; owner: programme architect (George) |
| 2 | S13 couples native runtime completion to reauthoring/retiring old flows | resolved | `docs/plans/slices/S13-n8n-engine.md` §5.9/§7 Scope correction (old-flow retirement is not a launch gate; the n8n fixtures stay as the engine's regression test) and `docs/SPEC.md` §8 S13 |
| 3 | Signed old inventory/S15 ownership become a mandatory ledger migration | resolved | `docs/plans/slices/S15-capability-knowledge-memory.md` §7 gate (no ledger/import step) and `docs/plans/slices/S14-cutover.md` §3 OUT (the old card ledger excluded); `docs/SPEC.md` §4 (never imports it and never gates on the old system stopping) |
| 4 | S14 HMAC/gateway settings and `mcp_server` approval wording contradict D19 | resolved | `docs/plans/slices/S14-cutover.md` §5 agent seam (D19: direct `/mcp` + tenant licence; old `mcp_server` untouched) and `docs/SPEC.md` D19 |
| 5 | D27 means both compiled prompts and multi-tenant identity | resolved | `docs/SPEC.md` D27 (compiled prompts) and D32 (one identity, many tenants; split 2026-11-12, distinct from D27) |
| 6 | SPEC startup migrations contradict explicit code/compose `migrate` | resolved | `docs/SPEC.md` §5.3 (migrations run before rollout as the separate `migrate` subcommand with `DATABASE_MIGRATE_URL`; `serve` never migrates implicitly) |
| 7 | Blanket version checks contradict guarded status/quorum transition exemptions | resolved | `docs/plans/01-CONTRACT.md` §3 (state transitions are status-guarded, not version-guarded), `docs/SPEC.md` §2 and `docs/plans/02-DATA-ARCHITECTURE.md` |
| 8 | Old one-membership prose contradicts active-tenant selection | resolved | `docs/SPEC.md` D32/§5.4 (one identity, many tenants; `X-Active-Tenant`) and `docs/plans/00-INDEX.md` (several without `X-Active-Tenant` is 400) |
| 9 | D23 completeness contradicts optional/best-effort capture; prompt identities differ | resolved | `docs/SPEC.md` D23 amended 2026-11-12 (capture failure is logged and continues; the ledger never claims a row it did not write; `prompt_ref` + version + rendered-prompt SHA-256) |
| 10 | D25 ledger-derived cost contradicts hillclimb prose/code | resolved | `docs/SPEC.md` D25 and §6 (cost derived from `inference_call` at read time, never stored; spend is derived from the same ledger model, W12) and `docs/plans/slices/S20-eval-hillclimb.md` (spend is `sum` over the `inference_call` ledger via `ledger_spend_tx`; never a result-row column) |
| 11 | S20 evidence says retire special `AGENT_TOOLS`; invocation still uses it | resolved | `docs/SPEC.md` D25 (one machine-channel grant set; `AGENT_TOOLS` allowlist, renamed — not retired) and `docs/plans/00-INDEX.md` S20 row (grant set stays one contract, no retirement; role matrix is its S06d floor) |
| 12 | R12 says no grading node chosen; index records the grading node | resolved; residual DATA-ARCH sentence deferred | `docs/SPEC.md` R12 (grading node recorded, never silently repointed), `docs/plans/00-INDEX.md` Decision register grading-node row (`SANDBOX_NODE_SELECTOR=conveyor.ai/grading=compute-1` live run; the grading-node relay deployment) and `docs/evidence/S17-CORE.md`; residual `docs/plans/02-DATA-ARCHITECTURE.md` §8 sentence — deferred: reason: outside owned files; owner: programme architect |
| 13 | Frontmatter/counts/early remaining paragraphs/UI hints lag later build records | resolved | `docs/plans/00-INDEX.md` (Current disposition column; stale counts and early remaining notes corrected; counts are inventory, not backlog; applied migrations preserved) |

Deferred residuals are named above with their reason and owner. Historical evidence files
(`docs/evidence/S20.md`, whose line 151 records the historical `AGENT_TOOLS` retirement note) are
preserved, not rewritten; the reconciled contract is `docs/SPEC.md` D25 and `docs/plans/00-INDEX.md`.

## P2 — no stale count presented as current; applied migrations preserved (CF-18.2, #18 DoD line 90)

`docs/plans/00-INDEX.md` reconciled:

- Every slice row in the § Slices table (26 rows: `S00`–`S21` including `S06a`–`S06d`) carries a
  `Current disposition (2026-12-22)` cell naming an issue (`#N`) or a closed/archived-with-evidence
  state. S04 is `active` at `#3, #812` per `seed/programme.json`; the controlled slices are closed
  with the issues or evidence docs named in each row.
- Stale counts and early remaining claims corrected to current disposition/evidence:
  - "Do not read all nineteen plans." → "Do not read every plan."
  - "19 slice plans" snapshot marked historical (`2026-11-07`).
  - Contract-delta register totals labelled **Inventory snapshot 2026-11-09** (inventory, not
    current status or backlog).
  - Migration-sequence section notes **284 tracked `.sql` files** through `0289_produce_qc_result.sql`
    at this delivery head (`origin/main` `1daf5094e8`) (242 at `origin/main` `2389a9f0e0`;
    `0267_tenant_service_endpoint_contract_drop.sql` and `0268_dev_gate_set.sql` added on the
    self-development lane, `0269_tool_timeout_bound_1500.sql` added by the #3503 action-timeout
    fix, `0270_tool_row_timeout_backfill.sql` added by the #3532/#3534 `media.generate_image`
    timeout backfill, `0271_tool_row_timeout_backfill_rls.sql` added by the #3538/#3541
    RLS-aware backfill, and `0289_produce_qc_result.sql` added by the #2441 P5 signup removal
    lifecycle; the earlier 236 predated the main merge that added `0239`–`0246`); applied
    migrations are never deleted or rewritten (CONTRACT §2).
  - Early remaining/progress notes for S12, S14, S17 and S20 superseded with the later build
    records and evidence (`docs/evidence/S17-CORE.md` §P4 and §Final live receipts for S17).
- Applied migrations preserved: the diff deletes and renames no migration file; all 284 `.sql`
  files tracked at `origin/main` and all 284 tracked at the delivery head remain present.

Result: **CF-18.2 migration preservation: PASS** (0 deleted, 0 renamed; 284/284 base `.sql` files
present at `origin/main` `1daf5094e8`, 284/284 at the delivery head — `0267_tenant_service_endpoint_contract_drop.sql`,
`0268_dev_gate_set.sql`, `0269_tool_timeout_bound_1500.sql`, `0270_tool_row_timeout_backfill.sql`, `0271_tool_row_timeout_backfill_rls.sql` and `0289_produce_qc_result.sql` present). **CF-18.2 slice rows and stale counts: PASS** (26/26 slice rows name
an issue or a closed-with-evidence state; stale-claim guards clean).

## P3 — relative links resolve and `git diff --check` clean (CF-18.3, #18 DoD line 91)

Reconciled docs checked: `docs/evidence/2026-11-10-plan-audit.md`, `docs/plans/00-INDEX.md`,
`docs/evidence/closure-followup-18.md` (and `docs/evidence/S17-CORE.md`).

- Relative links: all resolve, 0 broken — **CF-18.3 relative links: PASS**.
- `git diff --check`: exit 0 — **CF-18.3 git diff --check: PASS**.

## Verification commands (run 2026-12-22)

| scenario | command | result |
|---|---|---|
| CF-18.1 | `bash scripts/ci/tests/closure_followup_18.sh CF-18.1` | exit 0 |
| CF-18.2 | `bash scripts/ci/tests/closure_followup_18.sh CF-18.2` | exit 0 |
| CF-18.3 | `bash scripts/ci/tests/closure_followup_18.sh CF-18.3` | exit 0 |

Re-verified 2026-12-23 at local commit `396563e065` on `origin/main` `f118b11c87`: the migration
count was reconciled from 244/`0268_dev_gate_set.sql` to 245/`0269_tool_timeout_bound_1500.sql`;
after #3534 merged `0270_tool_row_timeout_backfill.sql` on `origin/main` `bcfe2ef69e` the count
was reconciled to 246/`0270_tool_row_timeout_backfill.sql`, and after #3541 merged
`0271_tool_row_timeout_backfill_rls.sql` on `origin/main` `9ec6b13df0` it was reconciled to
253/`0289_produce_qc_result.sql` (the #2441 P5 signup removal lifecycle); `bash
scripts/ci/tests/closure_followup_18.sh` exits 0 with 284/284 base `.sql` files and 284/284 at
the delivery head preserved.
