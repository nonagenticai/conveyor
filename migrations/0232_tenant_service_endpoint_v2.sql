-- 0232_tenant_service_endpoint_v2.sql — conveyor#3209 P1: the tenant service registry v2 fields.
--
-- Expand-only. `tenant_service_endpoint` gains the v2 registration columns (`provider`,
-- `api_format`, `model`); `destination_url` becomes nullable so a strata override can carry a
-- token only; and legacy `inference` / `laya` rows are COPIED to the canonical `llm_medium` /
-- `decision_model` keys together with their sealed credentials (`inference.token` →
-- `llm_medium.token`, `laya.token` → `decision_model.token`). The old rows and columns are kept
-- so the prior release keeps reading its own data during a rolling deploy. No tenant rows are
-- seeded for the new canonical keys.
--
-- The copy needs the schema owner to read across tenants: both tables are FORCE RLS and a
-- migration session carries no tenant GUC. NO FORCE is lifted for the one transaction and
-- restored before it ends (the 0157 copy precedent).

ALTER TABLE tenant_service_endpoint NO FORCE ROW LEVEL SECURITY;
ALTER TABLE secret NO FORCE ROW LEVEL SECURITY;

ALTER TABLE tenant_service_endpoint
    ADD COLUMN IF NOT EXISTS provider text,
    ADD COLUMN IF NOT EXISTS api_format text,
    ADD COLUMN IF NOT EXISTS model text;

ALTER TABLE tenant_service_endpoint
    ALTER COLUMN destination_url DROP NOT NULL;

ALTER TABLE tenant_service_endpoint
    DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape;

ALTER TABLE tenant_service_endpoint
    ADD CONSTRAINT tenant_service_endpoint_url_shape
        CHECK (destination_url IS NULL OR destination_url ~ '^https?://[^[:space:]]+$');

-- Carry the provider/model the old closed settings object held into the new top-level fields,
-- and name the single format of the services that had exactly one.
UPDATE tenant_service_endpoint
   SET provider = COALESCE(
           provider,
           CASE WHEN service = 'video_gen' THEN NULLIF(settings ->> 'provider', '') END),
       model = COALESCE(model, NULLIF(settings ->> 'model', '')),
       api_format = COALESCE(
           api_format,
           CASE service
               WHEN 'embedding' THEN 'openai_embeddings'
               WHEN 'reranker' THEN 'cohere_rerank'
               WHEN 'vlm' THEN 'openai_chat'
               WHEN 'ocr' THEN '/v1/ocr'
               WHEN 'asr' THEN '/v1/audio/transcriptions'
               WHEN 'tts' THEN '/api/tts/synthesize'
               WHEN 'image_gen' THEN '/v1/images/generations'
               WHEN 'video_gen' THEN '/v1/videos'
               WHEN 'unlimited_svg' THEN '/api/svg'
               WHEN 'docling' THEN '/v1/convert/file'
               ELSE api_format
           END)
 WHERE service NOT IN ('inference', 'laya', 'llm_medium', 'decision_model');

-- Legacy `inference` → canonical `llm_medium`, format inference_router.
INSERT INTO tenant_service_endpoint
    (tenant_id, service, destination_url, provider, api_format, model, settings,
     updated_by, created_at, updated_at)
SELECT
    e.tenant_id,
    'llm_medium',
    e.destination_url,
    NULLIF(e.settings ->> 'provider', ''),
    'inference_router',
    NULLIF(e.settings ->> 'model', ''),
    e.settings,
    e.updated_by,
    e.created_at,
    e.updated_at
  FROM tenant_service_endpoint e
 WHERE e.service = 'inference'
   AND NOT EXISTS (
       SELECT 1 FROM tenant_service_endpoint x
        WHERE x.tenant_id = e.tenant_id AND x.service = 'llm_medium'
   );

-- Legacy `laya` → canonical `decision_model`, format systemone_jev, model jev-latest.
INSERT INTO tenant_service_endpoint
    (tenant_id, service, destination_url, provider, api_format, model, settings,
     updated_by, created_at, updated_at)
SELECT
    e.tenant_id,
    'decision_model',
    e.destination_url,
    NULLIF(e.settings ->> 'provider', ''),
    'systemone_jev',
    'jev-latest',
    e.settings,
    e.updated_by,
    e.created_at,
    e.updated_at
  FROM tenant_service_endpoint e
 WHERE e.service = 'laya'
   AND NOT EXISTS (
       SELECT 1 FROM tenant_service_endpoint x
        WHERE x.tenant_id = e.tenant_id AND x.service = 'decision_model'
   );

-- Copy the sealed credentials byte-for-byte under the canonical service names. Ciphertext is
-- tenant-keyed, so the same row copies without re-sealing. An already-present canonical secret
-- wins (ON CONFLICT DO NOTHING); the legacy secret rows are kept for rollback safety.
INSERT INTO secret
    (tenant_id, name, ciphertext, key_id, scope, version, created_at, updated_at)
SELECT
    s.tenant_id,
    CASE s.name
        WHEN 'inference.token' THEN 'llm_medium.token'
        WHEN 'laya.token' THEN 'decision_model.token'
    END,
    s.ciphertext,
    s.key_id,
    s.scope,
    s.version,
    s.created_at,
    s.updated_at
  FROM secret s
 WHERE s.name IN ('inference.token', 'laya.token')
   AND EXISTS (
       SELECT 1 FROM tenant_service_endpoint e
        WHERE e.tenant_id = s.tenant_id
          AND ((s.name = 'inference.token' AND e.service = 'inference')
            OR (s.name = 'laya.token' AND e.service = 'laya'))
   )
ON CONFLICT (tenant_id, name) DO NOTHING;

ALTER TABLE tenant_service_endpoint FORCE ROW LEVEL SECURITY;
ALTER TABLE secret FORCE ROW LEVEL SECURITY;
