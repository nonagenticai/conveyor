-- The Laya gate's evaluated decisions (#4621).
-- One row per evaluated request: the bounded decision reason, the classifier scores (when the
-- classifier was called), the model the caller requested and the delay the gate added. Request
-- text is never stored here. Forward-only and additive (post the translated alembic head).
SET LOCAL lock_timeout = '5s';

CREATE TABLE inference_laya_decision (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    tenant_id uuid NOT NULL,
    request_sha256 char(64) NOT NULL,
    traffic_class text NOT NULL,
    policy_version bigint NOT NULL,
    mode text NOT NULL,
    route_small boolean NOT NULL DEFAULT false,
    reason text NOT NULL,
    requested_model text NOT NULL,
    added_delay_ms integer NOT NULL DEFAULT 0,
    scores jsonb,
    CONSTRAINT ck_inference_laya_decision_class
        CHECK (traffic_class IN ('tool_free_short', 'tool_free_long', 'tool_bearing')),
    CONSTRAINT ck_inference_laya_decision_mode
        CHECK (mode IN ('enforce', 'shadow')),
    CONSTRAINT ck_inference_laya_decision_delay
        CHECK (added_delay_ms >= 0),
    CONSTRAINT ck_inference_laya_decision_scores
        CHECK (scores IS NULL OR jsonb_typeof(scores) = 'object')
);

CREATE INDEX ix_inference_laya_decision_tenant_class_created
    ON inference_laya_decision (tenant_id, traffic_class, created_at DESC);
CREATE INDEX ix_inference_laya_decision_created
    ON inference_laya_decision (created_at DESC);
CREATE INDEX ix_inference_laya_decision_request
    ON inference_laya_decision (request_sha256, tenant_id);
