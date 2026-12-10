-- 0162_tenant_service_endpoint_settings.sql — conveyor#2030 (M5T CR-M5T-008): provider presets.
--
-- ADDITIVE. The registration's per-service settings (the provider's `model`, `voice`, ...) ride
-- the destination row as one closed JSON object; every existing row is carried with a NULL
-- settings, the 0157 URL-shape CHECK is untouched, and the row-level security policy installed
-- by 0157 stays in force unchanged. #1991 owns the https-only write rule and the 0157 copy; this
-- migration adds no rule to either.
--
-- The shape check is deliberately only "null or an object": the closed per-service key set is
-- the action's rule (`crates/actions/src/service_endpoint/service.rs`, the `settings` field of
-- the service vocabulary), so a later service may widen its keys without a migration.

ALTER TABLE tenant_service_endpoint
    ADD COLUMN settings jsonb,
    ADD CONSTRAINT tenant_service_endpoint_settings_shape
        CHECK (settings IS NULL OR jsonb_typeof(settings) = 'object');
