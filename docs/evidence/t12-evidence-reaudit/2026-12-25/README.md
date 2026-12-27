# t12-evidence re-audit — 2026-12-25 (conveyor#2244)

#2244 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 T12-EVIDENCE keys
T12E.1–T12E.3 had no executed test carrying the literal `@verify` tag. Gap unit #3418 delivered
dedicated tests in `crates/actions/tests/keybind_gap_spec_evidence.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `T12E.1` `2026-12-25T02:22:10.2291133Z`: `PASS [   0.013s] ( 287/1172) conveyor-actions::integration keybind_gap_spec_evidence::t12e_1_unsupported_baseline_withdrawn_post_recorded`
- `T12E.2` `2026-12-25T02:21:45.7184713Z`: `PASS [   0.014s] ( 289/1172) conveyor-actions::integration keybind_gap_spec_evidence::t12e_2_sound_deltas_b8_b7_recorded`
- `T12E.3` `2026-12-25T02:22:13.9449585Z`: `PASS [   0.120s] ( 287/1173) conveyor-actions::integration keybind_gap_spec_evidence::t12e_3_build_docs_index_pin_and_check`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/t12-evidence_reaudit_2244.sh
ok: R2244.P1 the 3 T12-EVIDENCE keys are literal @verify tags on the keybind_gap_spec_evidence tests
ok: R2244.P2 the executed PASS receipts for all 3 T12-EVIDENCE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2244`).
