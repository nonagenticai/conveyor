-- 0163_tenant_service_endpoint_http_carry.sql — conveyor#1991, carried as its own migration
-- (conveyor#2070; renumbered from 0162 above main's 0162_tenant_service_endpoint_settings.sql at
-- the 2026-12-10 merge).
--
-- 0157 builds `tenant_service_endpoint` with a strict `^https://` CHECK on the destination, so a
-- record that already holds a plain-http row aborts the copy. The estate's inference router IS
-- plain http in-cluster and its row predates this registry (#1991), so the check had to admit
-- `http` for the past.
--
-- That widening cannot live in 0157. Its checksum is in the live ledger (`_sqlx_migrations`
-- version 157, applied 2026-12-09 20:19) and sqlx refuses a changed checksum by design — editing
-- the file in place widened nothing on any existing database and stopped every image built after
-- it from starting (#2070). An applied migration is never edited; the change ships here, as an
-- expand step the prior release can run after.
--
-- `http` is accepted only for a destination the record ALREADY holds. New writes stay https-only
-- at the edge: `destination_input` in crates/actions/src/service_endpoint refuses a plaintext
-- destination (InvalidDestination), so this constraint accepts the past, not the future.
ALTER TABLE tenant_service_endpoint
    DROP CONSTRAINT tenant_service_endpoint_url_shape;

ALTER TABLE tenant_service_endpoint
    ADD CONSTRAINT tenant_service_endpoint_url_shape
        CHECK (destination_url ~ '^https?://[^[:space:]]+$');
