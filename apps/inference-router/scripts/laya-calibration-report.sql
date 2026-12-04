-- The Laya shadow calibration report (conveyor#1534).
--
-- The signal is observation-only: this report exists so a later enforcement decision is made on
-- live rows, never on a synthetic set. Run it against the inference-router database
-- (`~/.claude/scripts/prod-select.sh inference_router "$(cat …)"` or psql).
--
-- The population is tool-free requests only (tool-bearing requests are never classified). The
-- deterministic hint is the baseline; `laya_level` 1 is the only level that maps to the small
-- tier, so the confusion matrix's top-left cell is the agreement the deterministic rule already
-- has. `NULL` in a served column means the ledger row was not found in the view's join window.

-- 1. Outcome of the observations themselves: answered vs each error class.
SELECT coalesce(laya_error, 'answered') AS outcome,
       count(*) AS observations,
       round(avg(laya_latency_ms)) AS avg_ms,
       max(laya_latency_ms) AS max_ms
  FROM inference_laya_shadow
 GROUP BY 1
 ORDER BY 2 DESC;

-- 2. The confusion matrix: deterministic hint vs the Laya level, with what actually served.
--    `errors` is a request-level failure (status <> 'ok'); an enforcement gate must not trade
--    errors for latency.
SELECT coalesce(route_hint, '(none)') AS deterministic_tier,
       coalesce(route_hint_reason, '(none)') AS reason,
       laya_level,
       count(*) AS observations,
       count(*) FILTER (WHERE served_provider IS NOT NULL) AS served,
       round(avg(call_latency_ms)) AS served_avg_ms,
       count(*) FILTER (WHERE status IS NOT NULL AND status <> 'ok') AS errors
  FROM inference_laya_calibration
 GROUP BY 1, 2, 3
 ORDER BY 1, 2, 3;

-- 3. The disagreement cells that matter for the gate, with a minimum-n guard.
--    A "laya-small" on a deterministic tier-medium row is the only place Laya would ROUTE
--    differently; it is a candidate only when the cell has at least 100 observations.
SELECT route_hint, laya_level, count(*) AS observations,
       CASE WHEN count(*) >= 100 THEN 'candidate' ELSE 'insufficient data' END AS gate
  FROM inference_laya_calibration
 WHERE laya_error IS NULL
 GROUP BY 1, 2
 ORDER BY 1, 2;

-- 4. The calibration set's age and size, so "insufficient data" is a measured statement.
SELECT min(created_at) AS first_row,
       max(created_at) AS last_row,
       count(*) AS observations,
       count(*) FILTER (WHERE laya_error IS NULL) AS answered
  FROM inference_laya_shadow;
