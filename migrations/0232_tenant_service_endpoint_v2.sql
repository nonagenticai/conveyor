-- 0232_tenant_service_endpoint_v2.sql — conveyor#3209 P1: the tenant service registry v2 fields.
--
-- Expand-only. `tenant_service_endpoint` gains the v2 registration columns (`provider`,
-- `api_format`, `model`); `destination_url` becomes nullable so a strata override can carry a
-- token only; and legacy `inference` / `llm` / `laya` rows are COPIED to the canonical
-- `llm_medium` / `decision_model` keys together with their sealed credentials
-- (`inference.token` / `llm.token` → `llm_medium.token`, `laya.token` →
-- `decision_model.token`). The old rows and columns are kept so the prior release keeps reading
-- its own data during a rolling deploy. No tenant rows are seeded for the new canonical keys.
--
-- Every canonical row the backfill writes is a valid v2 registration: a provider/model left in
-- the legacy closed `settings` object is carried to the top-level field where one can be derived
-- (including the required provider label for llm/decision rows), the single format is named, and
-- `settings` keeps only the keys the v2 closed schema defines for that service (cleared otherwise).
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

-- Normalise every canonical v2 row (the legacy alias rows are copied below): carry provider and
-- model out of the old closed settings object into the top-level fields, derive a required
-- provider label from the format where the legacy row had none, name the single format, and keep
-- only the closed settings keys the v2 schema defines for that service.
WITH canonical AS (
    SELECT tenant_id,
           service,
           COALESCE(
               NULLIF(api_format, ''),
               CASE service
                   WHEN 'llm_small' THEN 'inference_router'
                   WHEN 'llm_medium' THEN 'inference_router'
                   WHEN 'llm_large' THEN 'inference_router'
                   WHEN 'decision_model' THEN 'systemone_jev'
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
                   WHEN 'strata_rag' THEN 'native'
                   WHEN 'strata_ingest' THEN 'native'
                   ELSE api_format
               END
           ) AS api_format,
           COALESCE(
               NULLIF(model, ''),
               NULLIF(settings ->> 'model', ''),
               CASE WHEN service = 'decision_model' THEN 'jev-latest' END
           ) AS model,
           NULLIF(settings ->> 'provider', '') AS settings_provider
      FROM tenant_service_endpoint
     WHERE service NOT IN ('inference', 'laya', 'llm')
)
UPDATE tenant_service_endpoint t
   SET api_format = c.api_format,
       model = c.model,
       provider = CASE
           WHEN t.service IN ('llm_small', 'llm_medium', 'llm_large', 'decision_model', 'video_gen')
               THEN COALESCE(
                   NULLIF(t.provider, ''),
                   c.settings_provider,
                   CASE c.api_format
                       WHEN 'openai_chat' THEN 'openai'
                       WHEN 'inference_router' THEN 'inference_router'
                       WHEN 'anthropic_messages' THEN 'anthropic'
                       WHEN 'google_generate_content' THEN 'google'
                       WHEN 'systemone_jev' THEN 'systemone'
                   END)
           ELSE NULLIF(t.provider, '')
       END,
       settings = CASE t.service
           WHEN 'embedding' THEN CASE
               WHEN t.settings IS NOT NULL
                AND jsonb_typeof(t.settings -> 'dimensions') = 'number'
                AND CASE
                    WHEN (t.settings ->> 'dimensions') ~ '^[0-9]+$'
                        THEN (t.settings ->> 'dimensions')::numeric >= 1
                    ELSE false
                END
               THEN jsonb_build_object('dimensions', t.settings -> 'dimensions')
               ELSE NULL
           END
           WHEN 'tts' THEN NULLIF(
               jsonb_strip_nulls(jsonb_build_object(
                   'language', CASE
                       WHEN jsonb_typeof(t.settings -> 'language') = 'string'
                        AND char_length(t.settings ->> 'language') BETWEEN 1 AND 200
                        AND btrim(t.settings ->> 'language') <> ''
                       THEN t.settings -> 'language'
                   END,
                   'voice', CASE
                       WHEN jsonb_typeof(t.settings -> 'voice') = 'string'
                        AND char_length(t.settings ->> 'voice') BETWEEN 1 AND 200
                        AND btrim(t.settings ->> 'voice') <> ''
                       THEN t.settings -> 'voice'
                   END
               )),
               '{}'::jsonb
           )
           WHEN 'image_gen' THEN CASE
               WHEN jsonb_typeof(t.settings -> 'size') = 'string'
                AND char_length(t.settings ->> 'size') BETWEEN 1 AND 200
                AND btrim(t.settings ->> 'size') <> ''
               THEN jsonb_build_object('size', t.settings -> 'size')
               ELSE NULL
           END
           ELSE NULL
       END
  FROM canonical c
 WHERE t.tenant_id = c.tenant_id
   AND t.service = c.service;

-- Legacy `inference` / `llm` → canonical `llm_medium`, format inference_router. The old app
-- normalised `llm` to `inference`, but a row written under either alias is migrated; `inference`
-- wins when both exist.
WITH legacy AS (
    SELECT DISTINCT ON (e.tenant_id) e.*
      FROM tenant_service_endpoint e
     WHERE e.service IN ('inference', 'llm')
     ORDER BY e.tenant_id,
              CASE e.service WHEN 'inference' THEN 0 ELSE 1 END,
              e.updated_at DESC
)
INSERT INTO tenant_service_endpoint
    (tenant_id, service, destination_url, provider, api_format, model, settings,
     updated_by, created_at, updated_at)
SELECT
    e.tenant_id,
    'llm_medium',
    e.destination_url,
    COALESCE(NULLIF(e.settings ->> 'provider', ''), 'inference_router'),
    'inference_router',
    NULLIF(e.settings ->> 'model', ''),
    NULL,
    e.updated_by,
    e.created_at,
    e.updated_at
  FROM legacy e
 WHERE NOT EXISTS (
       SELECT 1 FROM tenant_service_endpoint x
        WHERE x.tenant_id = e.tenant_id AND x.service = 'llm_medium'
   );

-- Legacy `laya` → canonical `decision_model`, format systemone_jev, model default jev-latest.
INSERT INTO tenant_service_endpoint
    (tenant_id, service, destination_url, provider, api_format, model, settings,
     updated_by, created_at, updated_at)
SELECT
    e.tenant_id,
    'decision_model',
    e.destination_url,
    COALESCE(NULLIF(e.settings ->> 'provider', ''), 'systemone'),
    'systemone_jev',
    COALESCE(NULLIF(e.settings ->> 'model', ''), 'jev-latest'),
    NULL,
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
-- tenant-keyed, so the same row copies without re-sealing. The legacy aliases `inference.token`
-- and `llm.token` both land on `llm_medium.token` (`inference.token` wins if both exist); an
-- already-present canonical secret wins (ON CONFLICT DO NOTHING), and the legacy secret rows are
-- kept for rollback safety.
WITH legacy_secret AS (
    SELECT DISTINCT ON (s.tenant_id, s.target_name)
           s.tenant_id,
           s.target_name,
           s.ciphertext,
           s.key_id,
           s.scope,
           s.version,
           s.created_at,
           s.updated_at
      FROM (
          SELECT s.name,
                 s.tenant_id,
                 CASE s.name
                     WHEN 'inference.token' THEN 'llm_medium.token'
                     WHEN 'llm.token' THEN 'llm_medium.token'
                     WHEN 'laya.token' THEN 'decision_model.token'
                 END AS target_name,
                 s.ciphertext,
                 s.key_id,
                 s.scope,
                 s.version,
                 s.created_at,
                 s.updated_at,
                 CASE s.name
                     WHEN 'inference.token' THEN 0
                     WHEN 'llm.token' THEN 1
                     ELSE 2
                 END AS priority
            FROM secret s
           WHERE s.name IN ('inference.token', 'llm.token', 'laya.token')
      ) s
     WHERE EXISTS (
         SELECT 1 FROM tenant_service_endpoint e
          WHERE e.tenant_id = s.tenant_id
            AND ((s.name IN ('inference.token', 'llm.token')
                  AND e.service IN ('inference', 'llm', 'llm_medium'))
              OR (s.name = 'laya.token' AND e.service IN ('laya', 'decision_model')))
     )
     ORDER BY s.tenant_id, s.target_name, s.priority, s.updated_at DESC
)
INSERT INTO secret
    (tenant_id, name, ciphertext, key_id, scope, version, created_at, updated_at)
SELECT
    tenant_id, target_name, ciphertext, key_id, scope, version, created_at, updated_at
  FROM legacy_secret
ON CONFLICT (tenant_id, name) DO NOTHING;

ALTER TABLE tenant_service_endpoint FORCE ROW LEVEL SECURITY;
ALTER TABLE secret FORCE ROW LEVEL SECURITY;
