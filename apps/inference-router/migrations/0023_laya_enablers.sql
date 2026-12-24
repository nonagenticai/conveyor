-- 0023: Laya enabler schema.
--
-- Replaces the 0018/0022 shadow table with a tenant-scoped, rubric/prompt/model-versioned
-- observation record. The legacy rows are deliberately dropped (owner decision 2026-12-19):
-- the old 3-level rubric and global `request_sha256` key are not comparable with the binary
-- `small_safe` + corroborating rubric.
--
-- Adds the dynamic policy, policy history, quality-sample and response-observability schema,
-- plus the ledger index the calibration view needs. Forward-only and Rust-only (post the
-- translated alembic head), like 0017–0022.
SET LOCAL lock_timeout = '5s';

DROP VIEW IF EXISTS inference_laya_calibration;
DROP TABLE IF EXISTS inference_laya_shadow;

CREATE TABLE inference_laya_shadow (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    -- Missing tenant attribution is stored as the nil UUID, never as NULL, so the unique key
    -- below cannot silently admit duplicates through NULL comparison semantics.
    tenant_id uuid NOT NULL,
    request_sha256 char(64) NOT NULL,
    traffic_class text NOT NULL,
    route_hint text,
    route_hint_reason text,
    rubric_version text NOT NULL,
    prompt_version text NOT NULL,
    laya_model text NOT NULL,
    laya_answer jsonb,
    laya_probabilities jsonb,
    small_safe_choice text,
    small_safe_probability double precision,
    small_safe_margin double precision,
    corroborating_choice text,
    corroborating_probability double precision,
    corroborating_margin double precision,
    laya_confidence double precision,
    laya_latency_ms integer NOT NULL,
    laya_error text,
    called_laya boolean NOT NULL DEFAULT false,
    skip_reason text,
    tool_count integer NOT NULL DEFAULT 0,
    tool_names jsonb,
    prompt_tokens_estimate integer,
    streamed boolean NOT NULL DEFAULT false,
    endpoint text,
    state_text text,
    state_chars integer,
    state_tokens integer,
    state_tokens_dropped integer,
    truncated boolean NOT NULL DEFAULT false,
    CONSTRAINT ck_inference_laya_shadow_traffic_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_laya_shadow_hint
        CHECK (route_hint IS NULL OR route_hint IN ('tier-small', 'tier-medium', 'tier-high')),
    CONSTRAINT ck_inference_laya_shadow_outcome
        CHECK (laya_answer IS NOT NULL OR laya_error IS NOT NULL OR skip_reason IS NOT NULL),
    CONSTRAINT ck_inference_laya_shadow_tool_count
        CHECK (tool_count >= 0),
    CONSTRAINT ck_inference_laya_shadow_tool_names
        CHECK (tool_names IS NULL OR jsonb_typeof(tool_names) = 'array'),
    CONSTRAINT ck_inference_laya_shadow_state_counts
        CHECK ((state_chars IS NULL OR state_chars >= 0)
           AND (state_tokens IS NULL OR state_tokens >= 0)
           AND (state_tokens_dropped IS NULL OR state_tokens_dropped >= 0)),
    CONSTRAINT ck_inference_laya_shadow_probabilities
        CHECK ((small_safe_probability IS NULL OR (small_safe_probability >= 0 AND small_safe_probability <= 1))
           AND (small_safe_margin IS NULL OR (small_safe_margin >= 0 AND small_safe_margin <= 1))
           AND (corroborating_probability IS NULL OR (corroborating_probability >= 0 AND corroborating_probability <= 1))
           AND (corroborating_margin IS NULL OR (corroborating_margin >= 0 AND corroborating_margin <= 1))
           AND (laya_confidence IS NULL OR (laya_confidence >= 0 AND laya_confidence <= 1))),
    CONSTRAINT uq_inference_laya_shadow_versioned
        UNIQUE (tenant_id, request_sha256, rubric_version, prompt_version, laya_model)
);

CREATE INDEX ix_inference_laya_shadow_created_at
    ON inference_laya_shadow (created_at DESC);
CREATE INDEX ix_inference_laya_shadow_tenant_class_created
    ON inference_laya_shadow (tenant_id, traffic_class, created_at DESC);
CREATE INDEX ix_inference_laya_shadow_request
    ON inference_laya_shadow (request_sha256, tenant_id, created_at DESC);

-- The calibration join filters by request_sha256 + tenant_id and ranges over created_at.
CREATE INDEX IF NOT EXISTS ix_inference_call_request_lookup
    ON inference_call (request_sha256, tenant_id, created_at);

-- Response-side observability needed by the quality loop (nullable; filled where available).
-- finish_reason already exists from 0010.
ALTER TABLE inference_call
    ADD COLUMN completion_tokens integer,
    ADD COLUMN ttft_ms integer;
ALTER TABLE inference_call
    ADD CONSTRAINT ck_inference_call_completion_tokens
        CHECK (completion_tokens IS NULL OR completion_tokens >= 0) NOT VALID,
    ADD CONSTRAINT ck_inference_call_ttft_ms
        CHECK (ttft_ms IS NULL OR ttft_ms >= 0) NOT VALID;

-- Per tenant × traffic class routing policy, updated from evidence and never edited as a static
-- env threshold. `allow_truncated` lets evidence decide whether truncated states are eligible.
CREATE TABLE inference_laya_policy (
    tenant_id uuid NOT NULL,
    traffic_class text NOT NULL,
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
    version bigint NOT NULL DEFAULT 1,
    evidence jsonb NOT NULL DEFAULT '{}'::jsonb,
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, traffic_class),
    CONSTRAINT ck_inference_laya_policy_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_laya_policy_mode
        CHECK (mode IN ('off', 'shadow', 'enforce')),
    CONSTRAINT ck_inference_laya_policy_ranges
        CHECK (small_safe_min_probability >= 0 AND small_safe_min_probability <= 1
           AND corroborating_min_probability >= 0 AND corroborating_min_probability <= 1
           AND min_margin >= 0 AND min_margin <= 1
           AND holdout_percent >= 0 AND holdout_percent <= 100
           AND quality_floor >= 0 AND quality_floor <= 1
           AND max_routed_share_percent >= 0 AND max_routed_share_percent <= 100
           AND min_net_saving_ms >= 0)
);

CREATE TABLE inference_laya_policy_history (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    recorded_at timestamptz NOT NULL DEFAULT now(),
    tenant_id uuid NOT NULL,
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
    evidence jsonb NOT NULL,
    UNIQUE (tenant_id, traffic_class, version)
);

-- One sampled response for the asynchronous LLM judge. Nothing on the request path writes a
-- judge result; the judge fills the judge_* columns later.
CREATE TABLE inference_quality_sample (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    tenant_id uuid NOT NULL,
    traffic_class text NOT NULL,
    request_sha256 char(64) NOT NULL,
    policy_version bigint,
    arm text NOT NULL,
    provider text,
    model text,
    response_text text,
    prompt_tokens integer,
    completion_tokens integer,
    ttft_ms integer,
    latency_ms integer,
    judge_model text,
    judge_rubric_version text,
    judge_score double precision,
    judge_error text,
    outcome_flags jsonb NOT NULL DEFAULT '{}'::jsonb,
    CONSTRAINT ck_inference_quality_sample_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_quality_sample_arm
        CHECK (arm IN ('candidate', 'control')),
    CONSTRAINT ck_inference_quality_sample_counts
        CHECK ((prompt_tokens IS NULL OR prompt_tokens >= 0)
           AND (completion_tokens IS NULL OR completion_tokens >= 0)
           AND (ttft_ms IS NULL OR ttft_ms >= 0)
           AND (latency_ms IS NULL OR latency_ms >= 0)),
    CONSTRAINT ck_inference_quality_sample_score
        CHECK (judge_score IS NULL OR (judge_score >= 0 AND judge_score <= 1))
);

CREATE INDEX ix_inference_quality_sample_tenant_class_created
    ON inference_quality_sample (tenant_id, traffic_class, created_at DESC);
CREATE INDEX ix_inference_quality_sample_request
    ON inference_quality_sample (request_sha256, tenant_id);
CREATE INDEX ix_inference_quality_sample_pending_judge
    ON inference_quality_sample (created_at)
    WHERE judge_score IS NULL AND judge_error IS NULL;

-- The calibration view joins the nearest ledger row by tenant + fingerprint within a window; the
-- +6h tail covers a long stream whose ledger row is written when the stream ends.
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
