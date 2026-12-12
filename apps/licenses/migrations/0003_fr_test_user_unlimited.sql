-- 0003: every LIVE fr-test-user licence moves to an unlimited dev plan.
--
-- WHY (owner instruction 2026-12-11). fr-test-user
-- 0195f48b-d000-7000-8000-000000000099 is the shared browser-test tenant, and its
-- licences are the dev surface for every app. They were metered exactly like a
-- paying customer's — plan quota 1,000,000 requests/month, token budget
-- 50,000,000/month, 600 rpm — so a load test or a chatty e2e run trips a cap and
-- the failure looks like a product bug. The owner asked for unlimited in every
-- way, dev only.
--
-- WHY A PLAN AND NOT A LICENCE OVERRIDE. `effective_metering_values`
-- (apps/licenses/src/billing/metering.rs, models.effective_metering_values in the
-- Python service) resolves each leg as `override OR plan` — an override of NULL
-- INHERITS, so a licence can never express "unlimited" on its own. The plan is
-- the only lever, and the shared `standard`/`perpetual` plans are used by paying
-- tenants, so this migration creates a dedicated global plan per app instead of
-- editing one in place.
--
-- WHY i32 MAX AND NOT NULL. Both readings are "no ceiling in practice". A NULL
-- budget makes billing skip the licence entirely, so its existing 50,000,000
-- budget and 1,000,000 quota rows would have to be deleted by hand, unaudited,
-- and nothing would ever re-create them. 2,147,483,647 is the largest value the
-- columns (`integer`) and the upstream contract (`i32`) accept, it is pushed
-- through the EXISTING audited provisioning path, and the metering reconcile
-- (POST /licenses/admin/metering/reconcile?force_plan_quota=true) converges
-- billing to it. 2.1 billion tokens and 2.1 billion requests per month are not
-- reachable by dev traffic.
--
-- SCOPE. Only licences with `deleted_at IS NULL` for tenant …0099 are repointed.
-- Lifecycle is NOT touched: a licence that is not `active` stays not active —
-- this migration changes limits, not who may use a licence.
--
-- FRESH DATABASE: the three statements select nothing and update nothing, so a
-- rebuilt database is untouched. Re-running them is a no-op (the plan lookup is
-- `NOT EXISTS`-guarded and the UPDATEs are value-idempotent).

-- 1. One unlimited plan per app that has a live fr-test-user licence.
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
    l.app_id,
    'dev-unlimited',
    'Dev unlimited (fr-test)',
    'Dev-only plan for the fr-test-user tenant: no practical token, request or rate ceiling.',
    -- Bare NULLs in a SELECT list are typed TEXT by the planner and the INSERT
    -- then refuses the uuid/integer target; the casts are load-bearing.
    NULL::uuid,
    NULL::integer,
    2147483647,
    2147483647,
    2147483647,
    2147483647,
    false
FROM license l
WHERE l.tenant_id = '0195f48b-d000-7000-8000-000000000099'
  AND l.deleted_at IS NULL
  AND NOT EXISTS (
      SELECT 1
      FROM plan p
      WHERE p.app_id = l.app_id
        AND p.code = 'dev-unlimited'
        AND p.region_id IS NULL
  );

-- 2. Repair the limits on any dev-unlimited plan that already exists (a partial
--    earlier run, or a manual edit). Scoped to the apps this tenant uses.
UPDATE plan p
SET duration_days = NULL,
    rate_limit_rpm = 2147483647,
    rate_limit_burst = 2147483647,
    quota_monthly = 2147483647,
    token_budget_monthly = 2147483647,
    revoked = false
WHERE p.code = 'dev-unlimited'
  AND p.region_id IS NULL
  AND EXISTS (
      SELECT 1
      FROM license l
      WHERE l.app_id = p.app_id
        AND l.tenant_id = '0195f48b-d000-7000-8000-000000000099'
        AND l.deleted_at IS NULL
  );

-- 3. Repoint the licences and clear anything that would still meter them.
UPDATE license l
SET plan_id = p.id,
    token_budget_override = NULL,
    quota_override = NULL,
    expires_at = NULL
FROM plan p
WHERE p.app_id = l.app_id
  AND p.code = 'dev-unlimited'
  AND p.region_id IS NULL
  AND l.tenant_id = '0195f48b-d000-7000-8000-000000000099'
  AND l.deleted_at IS NULL;
