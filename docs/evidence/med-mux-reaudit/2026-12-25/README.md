# med-mux re-audit — 2026-12-25 (conveyor#2959)

#2959 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 MED-MUX keys
MED.MUX.1–MED.MUX.3 had no executed test carrying the literal `@verify` tag. Gap unit #3411 delivered
dedicated tests in `apps/media/tests/keybind_gap_media.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `MED.MUX.1` `2026-12-25T02:26:33.6612731Z`: `PASS [   0.417s] ( 858/1173) conveyor-media::integration keybind_gap_media::mux_lifts_quiet_narration_to_minus_fourteen_lufs`
- `MED.MUX.2` `2026-12-25T02:26:03.1935255Z`: `PASS [   0.858s] ( 851/1172) conveyor-media::integration keybind_gap_media::mux_attenuates_loud_narration_to_minus_fourteen_lufs`
- `MED.MUX.3` `2026-12-25T02:26:28.0189750Z`: `PASS [   0.532s] ( 859/1172) conveyor-media::integration keybind_gap_media::subtitle_only_mux_copies_video_audio_and_adds_mov_text_track`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/med-mux_reaudit_2959.sh
ok: R2959.P1 the 3 MED-MUX keys are literal @verify tags on the keybind_gap_media tests
ok: R2959.P2 the executed PASS receipts for all 3 MED-MUX keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2959`).
