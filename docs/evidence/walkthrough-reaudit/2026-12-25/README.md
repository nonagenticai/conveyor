# Walkthrough-chain re-audit — 2026-12-25 (conveyor#1802)

#1802 was reopened 2026-12-22 by the #3410 verify-key disposition: its 11 W1802 keys
W1802.P1.1–P5.2 had no executed test carrying the literal `@verify` tag. On current main all 11 keys
are literal `@verify` tags in `crates/actions/tests/keybind_gap_content_estate.rs` and executed PASS
in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `W1802.P1.1` `2026-12-25T02:21:44.1539079Z`: `PASS [   2.818s] ( 284/1172) conveyor-actions::integration keybind_gap_content_estate::w1802_p1_1_a_tenant_session_is_applied_to_the_recording`
- `W1802.P1.2` `2026-12-25T02:22:12.1072777Z`: `PASS [   3.695s] ( 281/1173) conveyor-actions::integration keybind_gap_content_estate::w1802_p1_2_a_bad_session_is_a_typed_refusal_and_no_session_keeps_the_path`
- `W1802.P2.1` `2026-12-25T02:22:07.6135655Z`: `PASS [   3.977s] ( 280/1160) conveyor-actions::integration keybind_gap_content_estate::w1802_p2_1_one_invocation_produces_a_stored_video`
- `W1802.P2.2` `2026-12-25T02:22:20.9526565Z`: `PASS [   7.180s] ( 290/1172) conveyor-actions::integration keybind_gap_content_estate::w1802_p2_2_a_failing_step_is_typed_and_claims_nothing`
- `W1802.P3.1` `2026-12-25T02:22:43.7255581Z`: `PASS [   3.598s] ( 281/1172) conveyor-actions::integration keybind_gap_content_estate::w1802_p3_1_upload_scope_and_consent_are_declared_and_an_upload_completes`
- `W1802.P3.2` `2026-12-25T02:21:22.4034506Z`: `PASS [   3.176s] ( 286/1171) conveyor-actions::integration keybind_gap_content_estate::w1802_p3_2_the_publish_phase_binds_the_upload`
- `W1802.P3.3` `2026-12-25T02:23:09.3576210Z`: `PASS [   4.992s] ( 284/1173) conveyor-actions::integration keybind_gap_content_estate::w1802_p3_3_a_missing_channel_is_a_typed_refusal`
- `W1802.P4.1` `2026-12-25T02:22:10.2014798Z`: `PASS [   4.731s] ( 285/1172) conveyor-actions::integration keybind_gap_content_estate::w1802_p4_1_narration_is_muxed_into_the_video`
- `W1802.P4.2` `2026-12-25T02:21:45.4762487Z`: `PASS [   3.036s] ( 286/1172) conveyor-actions::integration keybind_gap_content_estate::w1802_p4_2_media_mux_declares_its_inputs_and_output`
- `W1802.P5.1` `2026-12-25T02:22:13.7373333Z`: `PASS [   2.916s] ( 284/1173) conveyor-actions::integration keybind_gap_content_estate::w1802_p5_1_a_two_slide_deck_is_stored_as_a_pptx_document`
- `W1802.P5.2` `2026-12-25T02:22:06.9306760Z`: `PASS [   2.873s] ( 275/1160) conveyor-actions::integration keybind_gap_content_estate::w1802_p5_2_an_empty_deck_or_unknown_layout_is_refused_and_stores_nothing`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/walkthrough_reaudit_1802.sh
ok: R1802.P1 the 11 W1802 keys are literal @verify tags on the keybind_gap_content_estate tests
ok: R1802.P2 the executed PASS receipts for all 11 W1802 keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 11 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #1802`).
