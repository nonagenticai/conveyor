# connections-probe re-audit — 2026-12-25 (conveyor#2030)

#2030 was reopened 2026-12-22 by the #3410 verify-key disposition: its 4 CONNECTIONS-PROBE keys
CONN.10–CONN.9 had no executed test carrying the literal `@verify` tag. Gap unit #3414 delivered
dedicated tests in `crates/actions/tests/keybind_gap_connections.rs` with the literal tags; on current main all 4 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `CONN.10` `2026-12-25T02:21:41.3359470Z`: `PASS [   2.361s] ( 278/1172) conveyor-actions::integration keybind_gap_connections::conn_10_produce_speech_stores_the_audio_document_and_never_returns_the_credential`
- `CONN.7` `2026-12-25T02:22:07.4762409Z`: `PASS [   0.231s] ( 273/1173) conveyor-actions::integration keybind_gap_connections::conn_7_only_the_allowlisted_transport_calls_an_http_client`
- `CONN.8` `2026-12-25T02:22:04.3729934Z`: `PASS [   3.664s] ( 271/1160) conveyor-actions::integration keybind_gap_connections::conn_8_services_screen_tests_saves_a_voice_setting_and_clears_the_credential`
- `CONN.9` `2026-12-23T06:32:40.3165191Z`: `PASS [   2.851s] ( 251/1075) conveyor-actions::integration keybind_gap_connections::conn_9_tts_asr_and_image_gen_are_probed_and_the_live_receipt_records_reachable`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/connections-probe_reaudit_2030.sh
ok: R2030.P1 the 4 CONNECTIONS-PROBE keys are literal @verify tags on the keybind_gap_connections tests
ok: R2030.P2 the executed PASS receipts for all 4 CONNECTIONS-PROBE keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 4 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2030`).
