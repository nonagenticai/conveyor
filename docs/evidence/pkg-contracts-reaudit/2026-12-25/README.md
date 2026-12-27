# pkg-contracts re-audit — 2026-12-25 (conveyor#2741)

#2741 was reopened 2026-12-22 by the #3410 verify-key disposition: its 8 PKG-CONTRACTS keys
PKG-1.1–PKG-3.2 had no executed test carrying the literal `@verify` tag. Gap unit #3413 delivered
dedicated tests in `crates/actions/tests/keybind_gap_produce_decks.rs` with the literal tags; on current main all 8 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `PKG-1.1` `2026-12-25T02:22:46.4306609Z`: `PASS [   4.580s] ( 288/1172) conveyor-actions::integration keybind_gap_produce_decks::pkg_1_1_film_manifest_lists_scenes_file_references_and_totals`
- `PKG-1.2` `2026-12-25T02:21:22.1745216Z`: `PASS [   1.913s] ( 284/1171) conveyor-actions::integration keybind_gap_produce_decks::pkg_1_2_scene_total_and_duplicate_scene_ids_are_refused`
- `PKG-1.3` `2026-12-25T02:23:12.9198796Z`: `PASS [   4.998s] ( 292/1173) conveyor-actions::integration keybind_gap_produce_decks::pkg_1_3_unknown_or_inactive_document_is_refused_by_file_label`
- `PKG-2.1` `2026-12-25T02:22:13.6643698Z`: `PASS [   6.845s] ( 292/1172) conveyor-actions::integration keybind_gap_produce_decks::pkg_2_1_complete_package_passes_every_verification_check`
- `PKG-2.2` `2026-12-25T02:21:48.3821486Z`: `PASS [   4.575s] ( 294/1172) conveyor-actions::integration keybind_gap_produce_decks::pkg_2_2_missing_mark_screenshot_and_bad_video_shape_are_reported_by_name`
- `PKG-2.3` `2026-12-25T02:22:15.7857651Z`: `PASS [   3.678s] ( 292/1173) conveyor-actions::integration keybind_gap_produce_decks::pkg_2_3_secret_and_malformed_json_findings_are_reported_for_their_documents`
- `PKG-3.1` `2026-12-25T02:22:10.5986980Z`: `PASS [   4.900s] ( 282/1160) conveyor-actions::integration keybind_gap_produce_decks::pkg_3_1_verified_package_exports_delivery_manifest`
- `PKG-3.2` `2026-12-25T02:22:20.3018103Z`: `PASS [   3.452s] ( 284/1172) conveyor-actions::integration keybind_gap_produce_decks::pkg_3_2_export_of_a_failed_verification_is_refused`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/pkg-contracts_reaudit_2741.sh
ok: R2741.P1 the 8 PKG-CONTRACTS keys are literal @verify tags on the keybind_gap_produce_decks tests
ok: R2741.P2 the executed PASS receipts for all 8 PKG-CONTRACTS keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 8 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2741`).
