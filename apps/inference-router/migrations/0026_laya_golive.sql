-- 0026: Laya all-tenant go-live schema.
--
-- Adds the tenant-agnostic default policy and its audit history (a tenant row still overrides
-- the default, and an explicit mode=off tenant row remains the kill switch), the judge's
-- bounded request excerpt and attempt counter, and a separate router-side state drop counter so
-- model-reported drops (`state_tokens_dropped`) and router compaction drops
-- (`state_tokens_router_dropped`) are never conflated. No seed row is inserted: no default row
-- means today's behaviour (tenant rows only). Forward-only and Rust-only like 0017–0025.
SET LOCAL lock_timeout = '5s';

CREATE TABLE inference_laya_policy_default (
    traffic_class text PRIMARY KEY,
    mode text NOT NULL DEFAULT 'shadow',
    enabled boolean NOT NULL DEFAULT false,
    small_safe_min_probability double precision NOT NULL DEFAULT 0.5,
    corroborating_min_probability double precision NOT NULL DEFAULT 0.5,
    min_margin double precision NOT NULL DEFAULT 0.0,
    holdout_percent double precision NOT NULL DEFAULT 2.0,
    quality_floor double precision NOT NULL DEFAULT 0.8,
    max_routed_share_percent double precision NOT NULL DEFAULT 100.0,
    min_net_saving_ms double precision NOT NULL DEFAULT 0.0,
    allow_truncated boolean NOT NULL DEFAULT false,
    max_prompt_tokens bigint,
    max_completion_tokens bigint,
    max_laya_latency_ms bigint,
    version bigint NOT NULL DEFAULT 1,
    evidence jsonb NOT NULL DEFAULT '{}'::jsonb,
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT ck_inference_laya_policy_default_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_laya_policy_default_mode
        CHECK (mode IN ('off', 'shadow', 'enforce')),
    CONSTRAINT ck_inference_laya_policy_default_ranges
        CHECK (small_safe_min_probability >= 0 AND small_safe_min_probability <= 1
           AND corroborating_min_probability >= 0 AND corroborating_min_probability <= 1
           AND min_margin >= 0 AND min_margin <= 1
           AND holdout_percent >= 0 AND holdout_percent <= 100
           AND quality_floor >= 0 AND quality_floor <= 1
           AND max_routed_share_percent >= 0 AND max_routed_share_percent <= 100
           AND min_net_saving_ms >= 0),
    CONSTRAINT ck_inference_laya_policy_default_guard_prompt
        CHECK (max_prompt_tokens IS NULL OR max_prompt_tokens >= 1),
    CONSTRAINT ck_inference_laya_policy_default_guard_completion
        CHECK (max_completion_tokens IS NULL OR max_completion_tokens >= 1),
    CONSTRAINT ck_inference_laya_policy_default_guard_latency
        CHECK (max_laya_latency_ms IS NULL OR max_laya_latency_ms >= 1)
);

CREATE TABLE inference_laya_policy_default_history (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    recorded_at timestamptz NOT NULL DEFAULT now(),
    traffic_class text NOT NULL,
    version bigint NOT NULL,
    mode text NOT NULL,
    enabled boolean NOT NULL,
    small_safe_min_probability double precision NOT NULL,
    corroborating_min_probability double precision NOT NULL,
    min_margin double precision NOT NULL,
    holdout_percent double precision NOT NULL,
    quality_floor double precision NOT NULL,
    max_routed_share_percent double precision NOT NULL,
    min_net_saving_ms double precision NOT NULL,
    allow_truncated boolean NOT NULL,
    max_prompt_tokens bigint,
    max_completion_tokens bigint,
    max_laya_latency_ms bigint,
    evidence jsonb NOT NULL,
    actor_kind text NOT NULL DEFAULT 'policy_updater',
    actor_ref_hash text,
    UNIQUE (traffic_class, version),
    CONSTRAINT ck_inference_laya_policy_default_history_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_laya_policy_default_history_mode
        CHECK (mode IN ('off', 'shadow', 'enforce')),
    CONSTRAINT ck_inference_laya_policy_default_history_ranges
        CHECK (small_safe_min_probability >= 0 AND small_safe_min_probability <= 1
           AND corroborating_min_probability >= 0 AND corroborating_min_probability <= 1
           AND min_margin >= 0 AND min_margin <= 1
           AND holdout_percent >= 0 AND holdout_percent <= 100
           AND quality_floor >= 0 AND quality_floor <= 1
           AND max_routed_share_percent >= 0 AND max_routed_share_percent <= 100
           AND min_net_saving_ms >= 0),
    CONSTRAINT ck_inference_laya_policy_default_history_guard_prompt
        CHECK (max_prompt_tokens IS NULL OR max_prompt_tokens >= 1),
    CONSTRAINT ck_inference_laya_policy_default_history_guard_completion
        CHECK (max_completion_tokens IS NULL OR max_completion_tokens >= 1),
    CONSTRAINT ck_inference_laya_policy_default_history_guard_latency
        CHECK (max_laya_latency_ms IS NULL OR max_laya_latency_ms >= 1),
    CONSTRAINT ck_inference_laya_policy_default_history_actor_kind
        CHECK (actor_kind IN ('policy_updater', 'super_admin', 'tenant_admin')),
    CONSTRAINT ck_inference_laya_policy_default_history_actor_ref
        CHECK ((actor_kind = 'policy_updater' AND actor_ref_hash IS NULL)
            OR (actor_kind <> 'policy_updater' AND actor_ref_hash IS NOT NULL))
);

ALTER TABLE inference_quality_sample
    ADD COLUMN request_excerpt text,
    ADD COLUMN judge_attempts integer NOT NULL DEFAULT 0,
    ADD CONSTRAINT ck_inference_quality_sample_judge_attempts
        CHECK (judge_attempts >= 0 AND judge_attempts <= 3);

CREATE INDEX ix_inference_quality_sample_pending_judge_v2
    ON inference_quality_sample (created_at)
    WHERE judge_score IS NULL AND judge_attempts < 3;

ALTER TABLE inference_laya_shadow
    ADD COLUMN state_tokens_router_dropped integer,
    ADD CONSTRAINT ck_inference_laya_shadow_router_tokens
        CHECK (state_tokens_router_dropped IS NULL OR state_tokens_router_dropped >= 0);

-- Recreate the calibration view so `s.*` carries the new router-drop column.
DROP VIEW IF EXISTS inference_laya_calibration;

CREATE VIEW inference_laya_calibration AS
WITH served AS (
    SELECT DISTINCT ON (s.id)
           s.id,
           c.id AS call_id,
           c.served_provider,
           c.served_model,
           c.latency_ms AS call_latency_ms,
           c.status,
           c.streamed AS call_streamed,
           c.prompt_tokens,
           c.tool_count AS call_tool_count,
           c.completion_tokens,
           c.ttft_ms,
           c.finish_reason,
           abs(extract(epoch FROM c.created_at - s.created_at)) AS call_delta_seconds
      FROM inference_laya_shadow s
      LEFT JOIN inference_call c
        ON c.request_sha256 = s.request_sha256
       AND c.tenant_id = s.tenant_id
       AND c.created_at BETWEEN s.created_at - interval '30 minutes'
                            AND s.created_at + interval '6 hours'
     ORDER BY s.id, abs(extract(epoch FROM c.created_at - s.created_at))
)
SELECT s.*,
       served.call_id,
       served.served_provider,
       served.served_model,
       served.call_latency_ms,
       served.status,
       served.call_streamed,
       served.prompt_tokens,
       served.call_tool_count,
       served.completion_tokens,
       served.ttft_ms,
       served.finish_reason,
       served.call_delta_seconds
  FROM inference_laya_shadow s
  LEFT JOIN served USING (id);
