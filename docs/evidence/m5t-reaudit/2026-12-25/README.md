# M5T re-audit — 2026-12-25 (conveyor#1725)

#1725 was reopened 2026-12-22 by the #3410 verify-key disposition: its 18 M5T keys
M5T.P1.1–P9.2 had no executed test carrying the literal `@verify` tag. On current main all 18 keys
are literal `@verify` tags in `crates/actions/tests/keybind_gap_content_estate.rs` and executed PASS
in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `M5T.P1.1` `02:23:03.6907979Z`: `PASS [   0.024s] ( 275/1173) conveyor-actions::integration keybind_gap_content_estate::m5t_p1_1_d10_supersedes_d6_for_m5t_only_and_d7_d8_point_at_it`
- `M5T.P1.2` `02:22:05.4369415Z`: `PASS [   0.167s] ( 275/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p1_2_the_m5t_adr_register_passes_the_register_verifier`
- `M5T.P2.1` `02:21:40.7937594Z`: `PASS [   0.073s] ( 277/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p2_1_the_inception_documents_satisfy_the_published_artefact_standard`
- `M5T.P2.2` `02:22:07.7908152Z`: `PASS [   0.125s] ( 275/1173) conveyor-actions::integration keybind_gap_content_estate::m5t_p2_2_the_typed_architecture_artefact_validates`
- `M5T.P3.1` `02:22:04.0571593Z`: `PASS [   0.847s] ( 270/1160) conveyor-actions::integration keybind_gap_content_estate::m5t_p3_1_the_wbs_baseline_registers_and_change_control_are_published`
- `M5T.P3.2` `02:22:13.6129431Z`: `PASS [   0.289s] ( 272/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p3_2_the_contract_request_and_phase_g_review_are_prepared_and_pending`
- `M5T.P4.1` `02:22:38.7597142Z`: `PASS [   0.028s] ( 272/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p4_1_the_seed_and_the_programme_carry_the_m5t_row`
- `M5T.P4.2` `02:21:19.6889339Z`: `PASS [   0.619s] ( 278/1171) conveyor-actions::integration keybind_gap_content_estate::m5t_p4_2_the_design_pack_covers_the_registered_project`
- `M5T.P5.1` `02:23:03.7146545Z`: `PASS [   0.023s] ( 276/1173) conveyor-actions::integration keybind_gap_content_estate::m5t_p5_1_the_tts_and_asr_health_routes_answer_publicly`
- `M5T.P5.2` `02:22:05.4533685Z`: `PASS [   0.016s] ( 276/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p5_2_a_conveyor_tenant_token_authorises_a_service_call`
- `M5T.P6.1` `02:21:43.8067789Z`: `PASS [   3.013s] ( 283/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p6_1_the_endpoint_row_is_tenant_isolated_and_its_secret_is_write_only`
- `M5T.P6.2` `02:22:11.4580864Z`: `PASS [   3.669s] ( 279/1173) conveyor-actions::integration keybind_gap_content_estate::m5t_p6_2_resolution_prefers_the_tenant_row_and_the_settings_page_drives_it`
- `M5T.P7.1` `02:22:05.6979031Z`: `PASS [   2.357s] ( 274/1160) conveyor-actions::integration keybind_gap_content_estate::m5t_p7_1_the_new_actions_are_registered_in_every_mirror`
- `M5T.P7.2` `02:22:16.8497725Z`: `PASS [   3.236s] ( 278/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p7_2_the_asset_qc_and_delivery_phases_execute`
- `M5T.P8.1` `02:22:42.1620287Z`: `PASS [   3.402s] ( 278/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p8_1_the_video_transport_submits_and_polls_against_a_stub`
- `M5T.P8.2` `02:21:19.2272077Z`: `PASS [   0.034s] ( 277/1171) conveyor-actions::integration keybind_gap_content_estate::m5t_p8_2_the_blueprint_reconciliation_closes`
- `M5T.P9.1` `02:23:06.0117502Z`: `PASS [   2.297s] ( 278/1173) conveyor-actions::integration keybind_gap_content_estate::m5t_p9_1_the_gates_and_one_pr_contract_hold`
- `M5T.P9.2` `02:22:05.4708649Z`: `PASS [   0.017s] ( 277/1172) conveyor-actions::integration keybind_gap_content_estate::m5t_p9_2_the_deployed_unit_answers_on_the_public_platform`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/m5t_reaudit_1725.sh
ok: R1725.P1 the 18 M5T keys are literal @verify tags on the keybind_gap_content_estate tests
ok: R1725.P2 the executed PASS receipts for all 18 M5T keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 18 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #1725`).
