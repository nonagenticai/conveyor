-- 0008: the `standard` token cap is 1B, and every app with a `standard` plan has an `unlimited` one.
--
-- WHY (owner instruction 2026-12-30). `standard` sold 50,000,000 tokens a month, which internal
-- inference exhausts; the default is now 1,000,000,000. And a licence cannot be made unlimited on
-- its own: `effective_metering_values` resolves each leg as `override OR plan`, so a NULL override
-- INHERITS and only a plan can say "no limit". The one unlimited plan until now, `dev-unlimited`,
-- belongs to the browser-test tenant and on some apps carries a paid-model entitlement.
--
-- 1. RAISE. Only a `standard` plan still at exactly 50,000,000 moves. A `standard` plan somebody
--    set to another value, and every plan under another code, keeps its limit. The affected
--    licences lose `metering_verified_at`, the reconcile sweep's signal to re-push their cap.
--
-- 2. ADD. `unlimited` has NULL token budget and NULL quota, which billing receives as the
--    unlimited cap and a NULL quota, and NO entitlements: uncapped tokens must not silently
--    grant a paid model. Nor is it rate limited (owner, same day: these are automated clients that
--    must run as fast as the hardware allows). The rate columns are NOT NULL, so they hold the
--    integer maximum, as `dev-unlimited` does; the gateway enforces by plan CODE.
--
-- NO LICENCE CHANGES PLAN HERE. Moving a tenant is an audited `PATCH /licenses/{id}/plan`.
--
-- FRESH DATABASE: both statements select nothing. Re-running is a no-op.

WITH raised AS (
    UPDATE plan
       SET token_budget_monthly = 1000000000
     WHERE code = 'standard'
       AND token_budget_monthly = 50000000
    RETURNING id
)
UPDATE license l
   SET metering_verified_at = NULL,
       updated_at = now()
  FROM raised
 WHERE l.plan_id = raised.id
   AND l.token_budget_override IS NULL
   AND l.metering_verified_at IS NOT NULL;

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
    revoked
)
SELECT DISTINCT
       p.app_id,
       'unlimited',
       'Unlimited',
       'No token budget, request quota or rate limit. Grants no model entitlement.',
       NULL::uuid,
       NULL::integer,
       2147483647,
       2147483647,
       NULL::integer,
       NULL::integer,
       false
  FROM plan p
 WHERE p.code = 'standard'
   AND p.region_id IS NULL
   AND NOT p.revoked
ON CONFLICT DO NOTHING;
