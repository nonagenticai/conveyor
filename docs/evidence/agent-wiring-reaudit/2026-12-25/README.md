# Agent-wiring re-audit — 2026-12-25 (conveyor#1921)

#1921 was reopened 2026-12-22 by the #3410 verify-key disposition: its 11 AGWIRE keys had no
executed test/harness carrying the literal `@verify` tag. On current main all 11 keys are literal
`@verify` tags in the repository sources, the three offline agent-wiring harnesses pass, and the
Rust and web e2e tests executed PASS.

## Literal tag bindings (main e1da7b1dc8)

| Key | File |
|---|---|
| AGWIRE.1.1 | `crates/actions/tests/keybind_gap_coding_toolkit.rs` |
| AGWIRE.1.2, AGWIRE.4.1 | `scripts/ci/tests/agent_wiring_check.sh` |
| AGWIRE.2.1 | `crates/store/tests/process_seed.rs` |
| AGWIRE.2.2 | `crates/actions/tests/job_binding_gate.rs` |
| AGWIRE.3.1 | `crates/actions/tests/agent_tool_grant.rs` |
| AGWIRE.3.2, AGWIRE.3.3, AGWIRE.4.2 | `scripts/ci/tests/agent_wiring.sh` (and `scripts/ci/tests/test_apply_agent_wiring.py` for AGWIRE.3.3) |
| AGWIRE.5.1 | `apps/web/e2e/agents.spec.ts` |
| AGWIRE.5.2 | `apps/web/e2e/jobs.spec.ts` |

## Executed receipts — Rust (merge_group run 51706624323 at b9b96f9849, 2026-12-25)

- shard 7 job 159845304716, process 1784: `PASS [   3.725s] ( 265/1172) conveyor-actions::integration job_binding_gate::an_authority_bearing_binding_without_role_text_is_refused`
- shard 7 job 159845304716, process 1790: `PASS [   0.018s] ( 271/1172) conveyor-actions::integration keybind_gap_coding_toolkit::agwire_1_1_state_document_reproduces_from_the_stated_queries`
- shard 4 job 159845304620: `PASS [   5.102s] ( 266/1173) conveyor-actions::integration job_binding_gate::an_authority_bearing_binding_with_role_text_activates`
- shard 1 job 159845304645: `PASS [   6.460s] (  87/1160) conveyor-actions::integration agent_tool_grant::the_shipped_sre_grant_projects_its_reads_and_not_its_writes`
- shard 5 job 159845304671: `PASS [   9.300s] (1048/1172) conveyor-store::integration process_seed::applying_the_catalogue_twice_inserts_nothing_and_creates_no_version_two`

## Executed receipts — web e2e (web workflow run 51700810928, PR #3449 head 4e9c811cbf, 2026-12-25)

- 01:39:43Z: `✓   32 e2e/agents.spec.ts:18:1 › the agents screen reports each agent's use (1.1s)` (AGWIRE.5.1)
- 01:45:36Z: `✓  238 e2e/jobs.spec.ts:72:1 › a stale binding refuses with the server code (1.8s)` (AGWIRE.5.2; the `@verify=AGWIRE.5.2` comment precedes this test in `jobs.spec.ts`)

## Offline harnesses executed at the PR head

- `bash scripts/ci/tests/agent_wiring_check.sh` — exit 0 (check-agent-wiring self-test + tree check).
- `bash scripts/ci/tests/agent_wiring.sh` — exit 0 (committed wiring receipts agree; 24 role texts, 38 process agents, 41 grants).
- `python3 -I scripts/ci/tests/test_apply_agent_wiring.py` — 26 tests OK.

```
$ bash scripts/ci/tests/agent_wiring_reaudit_1921.sh
ok: R1921.P1 all 11 AGWIRE keys are literal @verify tags in the repository sources
ok: R1921.P2 the offline agent-wiring harnesses execute and pass
ok: R1921.P3 the recorded Rust and web e2e executed receipts are present
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 11 keys are bound; the offline
harnesses pass and the Rust/web e2e receipts are recorded. The unit closes through this PR
(`Closes #1921`).
