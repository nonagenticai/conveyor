-- 0024: Laya runtime wiring guards, lease table and history columns.
--
-- Adds the deterministic per-class guards (NULL = guard off) to the policy and its history so
-- every audited version carries the exact bounds that were active, plus the single-row-per-worker
-- lease table the periodic policy updater, judge worker and retention task coordinate through.
-- Forward-only and Rust-only (post the translated alembic head), like 0017–0023.
SET LOCAL lock_timeout = '5s';

ALTER TABLE inference_laya_policy
    ADD COLUMN max_prompt_tokens bigint,
    ADD COLUMN max_completion_tokens bigint,
    ADD COLUMN max_laya_latency_ms bigint,
    ADD CONSTRAINT ck_inference_laya_policy_guard_prompt
        CHECK (max_prompt_tokens IS NULL OR max_prompt_tokens >= 1),
    ADD CONSTRAINT ck_inference_laya_policy_guard_completion
        CHECK (max_completion_tokens IS NULL OR max_completion_tokens >= 1),
    ADD CONSTRAINT ck_inference_laya_policy_guard_latency
        CHECK (max_laya_latency_ms IS NULL OR max_laya_latency_ms >= 1);

ALTER TABLE inference_laya_policy_history
    ADD COLUMN max_prompt_tokens bigint,
    ADD COLUMN max_completion_tokens bigint,
    ADD COLUMN max_laya_latency_ms bigint,
    ADD CONSTRAINT ck_inference_laya_policy_history_guard_prompt
        CHECK (max_prompt_tokens IS NULL OR max_prompt_tokens >= 1),
    ADD CONSTRAINT ck_inference_laya_policy_history_guard_completion
        CHECK (max_completion_tokens IS NULL OR max_completion_tokens >= 1),
    ADD CONSTRAINT ck_inference_laya_policy_history_guard_latency
        CHECK (max_laya_latency_ms IS NULL OR max_laya_latency_ms >= 1);

CREATE TABLE inference_laya_lease (
    worker text PRIMARY KEY,
    holder_id text NOT NULL,
    acquired_at timestamptz NOT NULL DEFAULT now(),
    renewed_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL
);
