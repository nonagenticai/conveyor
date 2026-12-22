-- 0006: compatibility defaults for the byo_mode retirement (non-destructive; forward-only).
--
-- The service code stops reading and writing `byo_mode` in this release, but the columns stay
-- until every pod serves that code (rolling rollout). New INSERTs that omit the legacy columns
-- therefore need defaults that satisfy the existing NOT NULL and CHECK constraints:
--
--   * `offering.byo_mode` and `tenant_app_byo_mode.byo_mode` had no default;
--   * `tenants.byo_mode` defaulted to 'byo_required', which the service-tenant CHECK forbade, so a
--     new `kind='service'` row omitted the column would fail.
--
-- `byo_required` is the fail-closed legacy value. No column, table or data is dropped here; the
-- contract-drop migration (DROP COLUMN byo_mode ...) is the next rollout step, after this code is
-- live everywhere.

ALTER TABLE offering
    ALTER COLUMN byo_mode SET DEFAULT 'byo_required'::character varying;

ALTER TABLE tenant_app_byo_mode
    ALTER COLUMN byo_mode SET DEFAULT 'byo_required'::character varying;

ALTER TABLE tenants
    ALTER COLUMN byo_mode SET DEFAULT 'byo_required'::character varying;

ALTER TABLE tenants
    DROP CONSTRAINT IF EXISTS ck_tenants_service_not_byo_required;
