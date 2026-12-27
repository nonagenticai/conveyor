# ws-search re-audit — 2026-12-25 (conveyor#2770)

#2770 was reopened 2026-12-22 by the #3410 verify-key disposition: its 3 WS-SEARCH keys
WS-SEARCH-BING-1–WS-SEARCH-REFUSAL-3 had no executed test carrying the literal `@verify` tag. Gap unit #3414 delivered
dedicated tests in `crates/actions/tests/keybind_gap_connections.rs` with the literal tags; on current main all 3 keys are literal
`@verify` tags there and executed PASS in merge_group run 51706624323 at merge head b9b96f9849.

## Executed receipts (run 51706624323, b9b96f9849, 2026-12-25)

- `WS-SEARCH-BING-1` `2026-12-25T02:22:13.3230316Z`: `PASS [   0.018s] ( 271/1172) conveyor-actions::integration keybind_gap_connections::ws_search_bing_1_primary_html_provider_returns_titled_deduplicated_http_results`
- `WS-SEARCH-FALLBACK-2` `2026-12-25T02:22:38.7327086Z`: `PASS [   0.024s] ( 271/1172) conveyor-actions::integration keybind_gap_connections::ws_search_fallback_2_a_failed_primary_falls_back_once_and_all_failures_are_a_named_502`
- `WS-SEARCH-REFUSAL-3` `2026-12-25T02:21:19.0697763Z`: `PASS [   0.023s] ( 275/1171) conveyor-actions::integration keybind_gap_connections::ws_search_refusal_3_invalid_query_or_limit_is_refused_before_any_fetch`

## Local harness run at the PR head

```
$ bash scripts/ci/tests/ws-search_reaudit_2770.sh
ok: R2770.P1 the 3 WS-SEARCH keys are literal @verify tags on the keybind_gap_connections tests
ok: R2770.P2 the executed PASS receipts for all 3 WS-SEARCH keys are recorded with run 51706624323 at b9b96f9849
exit 0
```

## Disposition

Re-audited as new work per the owner decision 2026-12-25. All 3 keys are literal tags on executed
passing tests; the unit closes through this PR (`Closes #2770`).
