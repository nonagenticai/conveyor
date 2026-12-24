-- The Laya shadow calibration report (conveyor#1534, refreshed by conveyor#3099).
--
-- Observation-only: this report exists so a routing decision is made on live rows, never on a
-- synthetic set. Run it against the inference-router database (`prod-select.sh inference_router`
-- or psql). Migration 0023 starts a clean epoch: tenant-scoped, versioned rows, binary
-- `small_safe` + corroborating rubric, tool-bearing observations now call Laya, and the calibration
-- view joins the ledger by tenant + request fingerprint through the new index.

-- 1. Outcome of the observations themselves: answered vs threshold abstain vs error vs skip.
SELECT CASE
         WHEN laya_error IS NOT NULL THEN laya_error
         WHEN skip_reason IS NOT NULL THEN 'skip:' || skip_reason
         ELSE 'answered'
       END AS outcome,
       count(*) AS observations,
       count(*) FILTER (WHERE called_laya) AS called_laya,
       count(*) FILTER (WHERE truncated) AS truncated,
       round(avg(laya_latency_ms)) AS avg_ms,
       max(laya_latency_ms) AS max_ms
  FROM inference_laya_shadow
 GROUP BY 1
 ORDER BY 2 DESC;

-- 2. Confusion matrix: deterministic hint vs the binary Laya answers, with what actually served.
--    Grouped by rubric_version so the shortened v2 wording stays comparable with v1 rows.
SELECT coalesce(route_hint, '(none)') AS deterministic_tier,
       coalesce(route_hint_reason, '(none)') AS reason,
       small_safe_choice,
       corroborating_choice,
       traffic_class,
       rubric_version,
       count(*) AS observations,
       count(*) FILTER (WHERE status IS NOT NULL) AS served,
       round(avg(call_latency_ms)) AS served_avg_ms,
       count(*) FILTER (WHERE status IS NOT NULL AND status <> 'ok') AS errors
  FROM inference_laya_calibration
 GROUP BY 1, 2, 3, 4, 5, 6
 ORDER BY 1, 2, 3, 4, 5, 6;

-- 3. Threshold sweep over the binary rubric: both choices must agree, then probabilities clear
--    the sweep threshold. The grid is evidence for the policy updater, not a live gate, and
--    keeps each rubric_version separate so old and new wording are never pooled.
WITH thresholds AS (
    SELECT g::double precision AS threshold
      FROM generate_series(0.50::numeric, 0.95::numeric, 0.05::numeric) AS g
), joined AS (
    SELECT s.*,
           (s.small_safe_choice = 'small'
            AND s.corroborating_choice = 'no_external_or_tools') AS agrees,
           least(s.small_safe_probability, s.corroborating_probability) AS joint_probability,
           least(s.small_safe_margin, s.corroborating_margin) AS joint_margin
      FROM inference_laya_calibration s
     WHERE s.laya_answer IS NOT NULL
)
SELECT j.traffic_class,
       j.rubric_version,
       t.threshold,
       count(*) AS eligible_observations,
       count(*) FILTER (WHERE j.agrees) AS both_agree,
       count(*) FILTER (WHERE j.agrees AND j.joint_probability >= t.threshold) AS would_route,
       count(*) FILTER (WHERE j.agrees AND j.joint_probability >= t.threshold
                          AND j.status IS NOT NULL AND j.status <> 'ok') AS routed_errors,
       round(avg(j.call_latency_ms) FILTER (WHERE j.agrees AND j.joint_probability >= t.threshold)) AS avg_served_ms
  FROM joined j
  CROSS JOIN thresholds t
 WHERE j.laya_error IS NULL
 GROUP BY 1, 2, 3
 ORDER BY 1, 2, 3;

-- 3b. Same sweep requiring a minimum margin too (the policy's margin guard).
WITH thresholds AS (
    SELECT g::double precision AS threshold,
           m::double precision AS min_margin
      FROM generate_series(0.50::numeric, 0.95::numeric, 0.05::numeric) AS g
      CROSS JOIN (VALUES (0.0::numeric), (0.10::numeric), (0.20::numeric)) AS ms(m)
), joined AS (
    SELECT s.*,
           (s.small_safe_choice = 'small'
            AND s.corroborating_choice = 'no_external_or_tools') AS agrees,
           least(s.small_safe_probability, s.corroborating_probability) AS joint_probability,
           least(s.small_safe_margin, s.corroborating_margin) AS joint_margin
      FROM inference_laya_calibration s
     WHERE s.laya_answer IS NOT NULL
)
SELECT j.traffic_class,
       j.rubric_version,
       t.threshold,
       t.min_margin,
       count(*) FILTER (WHERE j.agrees AND j.joint_probability >= t.threshold
                          AND j.joint_margin >= t.min_margin) AS would_route,
       count(*) FILTER (WHERE j.agrees AND j.joint_probability >= t.threshold
                          AND j.joint_margin >= t.min_margin
                          AND j.truncated) AS routed_truncated
  FROM joined j
  CROSS JOIN thresholds t
 WHERE j.laya_error IS NULL
 GROUP BY 1, 2, 3, 4
 ORDER BY 1, 2, 3, 4;

-- 4. Calibration-set age, size and rubric/model composition.
SELECT traffic_class,
       rubric_version,
       prompt_version,
       laya_model,
       min(created_at) AS first_row,
       max(created_at) AS last_row,
       count(*) AS observations,
       count(*) FILTER (WHERE laya_answer IS NOT NULL) AS answered,
       count(*) FILTER (WHERE laya_error LIKE 'abstain_%') AS threshold_abstains,
       count(*) FILTER (WHERE called_laya = false) AS not_called,
       count(*) FILTER (WHERE truncated) AS truncated
  FROM inference_laya_shadow
 GROUP BY 1, 2, 3, 4
 ORDER BY 1, 2, 3, 4;

-- 5. Tool-bearing traffic: now classified, with state/truncation facts. Router compaction
--    drops (`state_tokens_router_dropped`) are separate from model-reported drops
--    (`state_tokens_dropped`), and `prompt_version` identifies the laya_state_v3 budget schema.
SELECT count(*) AS tool_requests,
       prompt_version,
       count(*) FILTER (WHERE called_laya) AS called_laya,
       count(*) FILTER (WHERE truncated) AS truncated,
       coalesce(round(avg(tool_count)), 0) AS avg_tools,
       max(tool_count) AS max_tools,
       round(avg(state_tokens)) AS avg_state_tokens,
       sum(state_tokens_dropped) AS model_dropped_tokens,
       sum(state_tokens_router_dropped) AS router_dropped_tokens
  FROM inference_laya_shadow
 WHERE traffic_class = 'tool_bearing'
 GROUP BY prompt_version
 ORDER BY prompt_version;

-- 6. Per-tenant volume for the first canary and policy-updater decisions.
SELECT tenant_id,
       traffic_class,
       count(*) AS observations,
       count(*) FILTER (WHERE laya_answer IS NOT NULL) AS answered,
       count(*) FILTER (WHERE small_safe_choice = 'small'
                          AND corroborating_choice = 'no_external_or_tools') AS both_agree,
       count(*) FILTER (WHERE truncated) AS truncated
  FROM inference_laya_shadow
 GROUP BY 1, 2
 ORDER BY 1, 2;

-- 7. Quality sample arms and judge outcomes. Candidate samples exist only when route_small was
--    served by the small provider; control covers holdout (and a fallback served by the base
--    provider). Judge retries are bounded by judge_attempts <= 3.
SELECT traffic_class,
       arm,
       judge_rubric_version,
       judge_model,
       count(*) AS samples,
       count(*) FILTER (WHERE judge_score IS NOT NULL) AS judged,
       count(*) FILTER (WHERE judge_error IS NOT NULL) AS judge_errors,
       count(*) FILTER (WHERE judge_attempts > 0) AS attempted,
       round(avg(judge_attempts)::numeric, 3) AS avg_attempts,
       round(avg(judge_score)::numeric, 4) AS avg_judge_score,
       count(*) FILTER (WHERE request_excerpt IS NOT NULL) AS with_excerpt
  FROM inference_quality_sample
 GROUP BY 1, 2, 3, 4
 ORDER BY 1, 2, 3, 4;
