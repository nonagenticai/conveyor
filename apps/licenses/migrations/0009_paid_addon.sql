-- 0009: the paid-only add-on storage and the `claude-code` paid add-on grant.
--
-- WHY (issue #4651, T11). The Claude Code licence's paid-model calls draw from a separate
-- 1,000,000,000 tokens/month paid-only add-on, so exhausting that cap refuses paid models while
-- local models keep working and are neither counted toward nor rate limited by it. The add-on is
-- licence storage beside the plan's shared token budget, never a replacement for it.
--
-- DDL (additive, idempotent): `license_addon` holds one row per (licence, add-on code). The
-- `(license_id, code)` uniqueness makes the grant below safe to replay; `scope` is the
-- introspection scope (`paid`); the billing push marks the row `paid_only`.
--
-- DATA: the `claude-code` plan gains the `inference-router:paid-addon` entitlement (appended so
-- existing entitlements survive) and every licence on a `claude-code` plan receives the paid-only
-- add-on at 1,000,000,000 tokens/month. A `dev-unlimited` plan and its licences are never
-- selected: no entitlement and no add-on row. No plan limit, quota, budget, licence column or
-- billing row is modified, and the second run changes nothing.
--
-- FRESH DATABASE: the table is created and both data statements select nothing. Replaying the
-- migration is a no-op (the plan UPDATE is guarded on NOT ANY and the grant is ON CONFLICT DO
-- NOTHING).

CREATE TABLE IF NOT EXISTS license_addon (
    id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    license_id uuid NOT NULL REFERENCES license(id) ON DELETE CASCADE,
    code text NOT NULL,
    scope text NOT NULL DEFAULT 'paid',
    cap_tokens bigint NOT NULL,
    remaining_tokens bigint NOT NULL,
    active boolean NOT NULL DEFAULT true,
    created_at timestamp with time zone NOT NULL DEFAULT now(),
    updated_at timestamp with time zone NOT NULL DEFAULT now(),
    CONSTRAINT ck_license_addon_cap_tokens_nonneg CHECK (cap_tokens >= 0),
    CONSTRAINT ck_license_addon_remaining_tokens_nonneg CHECK (remaining_tokens >= 0),
    CONSTRAINT uq_license_addon_license_code UNIQUE (license_id, code)
);

-- 1. The claude-code plan carries the paid-addon entitlement; dev-unlimited never does.
UPDATE plan
   SET entitlements = array_append(entitlements, 'inference-router:paid-addon')
 WHERE code = 'claude-code'
   AND code <> 'dev-unlimited'
   AND NOT ('inference-router:paid-addon' = ANY(entitlements));

-- 2. Every claude-code licence carries the paid-only add-on at 1,000,000,000 tokens/month.
--    Standard and dev-unlimited licences are not selected.
INSERT INTO license_addon (license_id, code, scope, cap_tokens, remaining_tokens, active)
SELECT l.id,
       'paid-addon',
       'paid',
       1000000000,
       1000000000,
       true
  FROM license l
  JOIN plan p ON p.id = l.plan_id
 WHERE p.code = 'claude-code'
   AND p.code <> 'dev-unlimited'
ON CONFLICT (license_id, code) DO NOTHING;
