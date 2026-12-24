-- 0005: plan entitlements and the inference-router large-model plan.
--
-- Owner requirement 2026-12-17: access to the inference-router `large` model (deepseek) must be
-- available only to specific licences via a specific plan that includes large-model access. A
-- plan now carries an `entitlements` text array; `/license/introspect` and `/licenses/active`
-- publish it on the plan object so the router gate can require `inference-router:large`.
--
-- DDL: `entitlements` is added to every existing plan with the empty-array default, so existing
-- plans report `[]` and keep their limits unchanged.
--
-- DATA: the global `large-model` plan is registered on the EXISTING `inference-router` app with
-- the same limits as its `standard` plan (600 rpm / 60 burst / 1,000,000 quota / 50,000,000
-- token budget; perpetual, global, not revoked) and entitlements `["inference-router:large"]`.
-- No licence or token is created or changed, and the `standard` plan is not modified.
--
-- FRESH DATABASE: the ALTER runs as usual; the INSERT selects no app row when
-- `inference-router` is absent and therefore inserts nothing, so a rebuilt schema still migrates
-- cleanly. Re-running the migration is a no-op: the column add is IF NOT EXISTS and the plan
-- insert is guarded by NOT EXISTS and ON CONFLICT DO NOTHING.

ALTER TABLE plan
    ADD COLUMN IF NOT EXISTS entitlements text[] NOT NULL DEFAULT '{}'::text[];

INSERT INTO plan (
    app_id,
    code,
    name,
    description,
    region_id,
    duration_days,
    rate_limit_rpm,
    rate_limit_burst,
    quota_monthly,
    token_budget_monthly,
    revoked,
    entitlements
)
SELECT a.id,
       'large-model',
       'Inference Router — Large Model Access',
       'Grants access to the inference-router `large` model identifier (deepseek). Only licences on this plan may use the large model.',
       NULL::uuid,
       NULL::integer,
       600,
       60,
       1000000,
       50000000,
       false,
       ARRAY['inference-router:large']::text[]
  FROM app a
 WHERE a.key = 'inference-router'
   AND NOT EXISTS (
       SELECT 1
         FROM plan p
        WHERE p.app_id = a.id
          AND p.code = 'large-model'
          AND p.region_id IS NULL
   )
ON CONFLICT DO NOTHING;
