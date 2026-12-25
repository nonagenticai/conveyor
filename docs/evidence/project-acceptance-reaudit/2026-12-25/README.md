# project-acceptance re-audit — 2026-12-25 (conveyor#2167)

#2167 was reopened 2026-12-22 by the #3410 verify-key disposition: its 4 PROJECT-ACCEPTANCE keys
PROJ.1–PROJ.4 had no executed test carrying the literal `@verify` tag. Gap unit #3420 delivered
dedicated tests in `crates/actions/tests/keybind_gap_provisioning_lsr.rs` with the literal tags; on current main all 4 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `PROJ.1` `2026-12-25T02:21:44.3504573Z`: `PASS [   0.196s] ( 285/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::proj_1_behavioural_project_claim_names_manifest_gate_checks_and_plan_path`
- `PROJ.2` `2026-12-25T02:22:13.4489700Z`: `PASS [   0.099s] ( 283/1173) conveyor-actions::integration keybind_gap_provisioning_lsr::proj_2_manifestless_project_is_honest_empty_with_output_and_gate`
- `PROJ.3` `2026-12-25T02:22:07.5697841Z`: `PASS [   0.637s] ( 277/1160) conveyor-actions::integration keybind_gap_provisioning_lsr::proj_3_manifest_command_executes_and_writes_receipt`
- `PROJ.4` `2026-12-25T02:22:17.8091590Z`: `PASS [   0.529s] ( 281/1172) conveyor-actions::integration keybind_gap_provisioning_lsr::proj_4_failing_acceptance_is_not_built_and_names_failing_check`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/project-acceptance_reaudit_2167.sh
ok: R2167.P1 the 4 PROJECT-ACCEPTANCE keys are literal @verify tags on the keybind_gap_provisioning_lsr tests
ok: R2167.P2 the executed PASS receipts for all 4 PROJECT-ACCEPTANCE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 4 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2167`).
