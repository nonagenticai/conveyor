-- Repair the Laya shadow table: one latest-wins row per request fingerprint, plus the structured
-- tool-bearing abstain columns.
--
-- Duplicates (measured 2026-12-18: 4,460 `request_sha256` values with >1 row, 547 conflicting
-- labels, up to 65 repeats) collapse to the newest observation `(created_at, id)` before the
-- unique index is created; later observations UPSERT over the row in place (see
-- `ledger::insert_shadow`).
--
-- Tool-bearing requests are never sent to Laya (the `/v1/systemone` contract has no tools field);
-- they record a structured abstain row instead: `laya_error = 'abstain_tools'`, `tool_count` and
-- the tool names in `tool_names` (a JSON array of strings). Tool-free rows leave both NULL.
--
-- 0021 is Rust-only (post the translated alembic head), like 0017–0020.
SET LOCAL lock_timeout = '5s';

DELETE FROM inference_laya_shadow older
 USING inference_laya_shadow newer
 WHERE older.request_sha256 = newer.request_sha256
   AND (older.created_at, older.id) < (newer.created_at, newer.id);

DROP INDEX IF EXISTS ix_inference_laya_shadow_request;

CREATE UNIQUE INDEX uq_inference_laya_shadow_request_sha256
    ON inference_laya_shadow (request_sha256);

CREATE INDEX ix_inference_laya_shadow_created_at
    ON inference_laya_shadow (created_at DESC);

ALTER TABLE inference_laya_shadow
    ADD COLUMN tool_count integer,
    ADD COLUMN tool_names jsonb,
    ADD CONSTRAINT ck_inference_laya_shadow_tool_count
        CHECK (tool_count IS NULL OR tool_count >= 0),
    ADD CONSTRAINT ck_inference_laya_shadow_tool_names
        CHECK (tool_names IS NULL OR jsonb_typeof(tool_names) = 'array'),
    ADD CONSTRAINT ck_inference_laya_shadow_tool_pair
        CHECK ((tool_count IS NULL) = (tool_names IS NULL));

-- Recreate the calibration view so the new tool columns are part of `s.*` (a view expands `*`
-- at creation time).
DROP VIEW inference_laya_calibration;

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
