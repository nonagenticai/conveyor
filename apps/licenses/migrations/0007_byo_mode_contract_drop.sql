-- 0007: contract drop of the retired `byo_mode` columns (conveyor#3334).
--
-- 0006_byo_mode_retirement.sql set compatibility defaults so the switched service code (which
-- stopped reading and writing `byo_mode` in #3209/PR #3233) could insert rows during the rolling
-- rollout. With that code live on every pod, the contract-drop step removes the legacy columns
-- and their CHECK constraints from `offering`, `tenant_app_byo_mode` and `tenants`.
--
-- The tables and their rows survive: `tenant_app_byo_mode` remains the tenant/app offering
-- posture row with its `offering_code`. Deploy only after the #3233 switched code is live on
-- every pod (conveyor#3334 deployment prerequisite).

ALTER TABLE offering
    DROP CONSTRAINT IF EXISTS ck_offering_byo_mode;
ALTER TABLE offering
    DROP COLUMN IF EXISTS byo_mode;

ALTER TABLE tenant_app_byo_mode
    DROP CONSTRAINT IF EXISTS ck_tenant_app_byo_mode;
ALTER TABLE tenant_app_byo_mode
    DROP COLUMN IF EXISTS byo_mode;

ALTER TABLE tenants
    DROP CONSTRAINT IF EXISTS ck_tenants_byo_mode;
ALTER TABLE tenants
    DROP CONSTRAINT IF EXISTS ck_tenants_service_not_byo_required;
ALTER TABLE tenants
    DROP COLUMN IF EXISTS byo_mode;
