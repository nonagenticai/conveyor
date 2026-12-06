-- inference_laya_shadow: the Laya (Jev) classification recorded beside the deterministic route
-- hint.
--
-- SHADOW ONLY. The row is written by a detached task after admission; nothing in routing reads
-- it, and a failing/missing Laya produces an error row, never a changed or delayed completion.
-- Tool-bearing requests are never classified (the deterministic tools rule owns them), so the
-- table's population is exactly the tool-free router-pick class a future enforcement pass would
-- need to judge.
--
-- One row per observation: `laya_error` XOR `laya_level` (a row is either an answer or a
-- recorded failure). `laya_probabilities` is the Jev score answer's probability map, kept raw so
-- a threshold can be re-tuned offline. No prompt text is stored; `request_sha256` is the ledger's
-- own canonical request fingerprint, the join key to `inference_call`.
--
-- The calibration view joins the NEAREST ledger row (same fingerprint + tenant, created within
-- a window; the +6h tail covers a long stream, whose ledger row is written when the stream ends).
--
-- 0018 is Rust-only (post the translated alembic head), like 0017: `serve` never migrates, and
-- the deploy runs plain `service migrate` from the new image before the Deployment bump.
SET LOCAL lock_timeout = '5s';

CREATE TABLE inference_laya_shadow (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    created_at timestamptz NOT NULL DEFAULT now(),
    request_sha256 char(64) NOT NULL,
    tenant_id uuid,
    route_hint text,
    route_hint_reason text,
    laya_level smallint,
    laya_probabilities jsonb,
    laya_confidence double precision,
    laya_latency_ms integer NOT NULL,
    laya_error text,
    laya_model text NOT NULL,
    CONSTRAINT ck_inference_laya_shadow_level
        CHECK (laya_level BETWEEN 1 AND 3),
    CONSTRAINT ck_inference_laya_shadow_outcome
        CHECK ((laya_level IS NULL) <> (laya_error IS NULL)),
    CONSTRAINT ck_inference_laya_shadow_hint
        CHECK (route_hint IN ('tier-small', 'tier-medium', 'tier-high'))
);

CREATE INDEX ix_inference_laya_shadow_request
    ON inference_laya_shadow (request_sha256, created_at DESC);

-- The accepted answer (`route_hint`, `laya_level`) beside what actually served, so the
-- calibration gate is one SELECT and cannot drift from the rows it is judging.
CREATE VIEW inference_laya_calibration AS
WITH served AS (
    SELECT DISTINCT ON (s.id)
           s.id,
           c.served_provider,
           c.served_model,
           c.latency_ms AS call_latency_ms,
           c.status,
           c.streamed
      FROM inference_laya_shadow s
      LEFT JOIN inference_call c
        ON c.request_sha256 = s.request_sha256
       AND c.tenant_id IS NOT DISTINCT FROM s.tenant_id
       AND c.created_at BETWEEN s.created_at - interval '30 minutes'
                            AND s.created_at + interval '6 hours'
     ORDER BY s.id, abs(extract(epoch FROM c.created_at - s.created_at))
)
SELECT s.*,
       served.served_provider,
       served.served_model,
       served.call_latency_ms,
       served.status,
       served.streamed
  FROM inference_laya_shadow s
  LEFT JOIN served USING (id);
