-- 0157_tenant_service_endpoint.sql — conveyor#1725 P6 (M5T): the per-tenant service endpoint
-- registry, the expand half.
--
-- One row per (tenant, service): the destination the engine calls for that service, resolved
-- before the deployment's `CONVEYOR_EXTERNAL_<SERVICE>_URL` and before a visible `unconfigured`
-- (M5T tool-estate spec §2 and §5). The credential is deliberately NOT here: it stays the sealed
-- `<service>.token` secret, so a destination is ordinary configuration a console may show while
-- the token remains never-readable-back.
--
-- The service key is the vocabulary of §2; the action normalises the legacy `llm` alias before it
-- writes, so `llm` is never stored. The URL check is the migration's half of "an address, not a
-- secret": https only, no whitespace. Internal placement is expressed by the deployment
-- environment, never by a tenant row.
--
-- Expand: the inference row is copied as service 'inference', and the single-purpose table is
-- renamed aside behind a compatibility view of its old name, so a pod of the prior release still
-- reading `tenant_inference_endpoint` during the rollout sees the same row. No dual-write: the
-- view is read-compatible only; 0157 removes it and the retired table.
--
-- ⚠️ The copy runs BEFORE RLS is enabled on purpose. The schema owner is subject to FORCE RLS and
-- a migration session carries no tenant GUC, so a copy after the policy would insert zero rows or
-- refuse — the defect 0142 repaired for the 0141 backfill. This whole migration is one
-- transaction, so no other session can observe the unguarded intermediate state.

CREATE TABLE tenant_service_endpoint (
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    service         text NOT NULL,
    destination_url text NOT NULL,
    updated_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tenant_service_endpoint_pkey PRIMARY KEY (tenant_id, service),
    CONSTRAINT tenant_service_endpoint_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT tenant_service_endpoint_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id) ON DELETE SET NULL,
    -- `http` is accepted here for a destination the record ALREADY holds: the estate's inference
    -- router is plain http in-cluster and its row predates this registry (#1991). New writes are
    -- still https-only at the edge — `destination_input` in crates/actions/src/service_endpoint
    -- refuses a plaintext destination — so this constraint accepts the past, not the future.
    CONSTRAINT tenant_service_endpoint_url_shape
        CHECK (destination_url ~ '^https?://[^[:space:]]+$'),
    CONSTRAINT tenant_service_endpoint_service_shape
        CHECK (service ~ '^[a-z][a-z0-9_]*$')
);

-- The SOURCE table is FORCE RLS too, and a migration session carries no tenant GUC: without
-- lifting FORCE the SELECT below reads zero rows and the copy silently loses every destination.
-- NO FORCE lets the owning migration role bypass the still-enabled policy; the whole migration is
-- one transaction, and 0157 drops this table.
ALTER TABLE tenant_inference_endpoint NO FORCE ROW LEVEL SECURITY;

-- The one existing destination moves under the general key, verbatim. It must: the live row is
-- `http://inference-router.inference-router.svc.cluster.local:8150`, and a CHECK that refused it
-- aborted this migration on the live record, crashlooping the deploy's `migrate` init container
-- (#1991). Dropping or rewriting the row would lose the tenant's destination.
INSERT INTO tenant_service_endpoint
    (tenant_id, service, destination_url, updated_by, created_at, updated_at)
SELECT tenant_id, 'inference', destination_url, updated_by, created_at, updated_at
  FROM tenant_inference_endpoint;

ALTER TABLE tenant_service_endpoint ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_service_endpoint FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tenant_service_endpoint FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The prior release's read surface: the same columns under the old name. `security_invoker`
-- keeps RLS evaluated as the runtime role, so the view can never widen tenant visibility.
ALTER TABLE tenant_inference_endpoint RENAME TO tenant_inference_endpoint_retired;

CREATE VIEW tenant_inference_endpoint WITH (security_invoker = true) AS
SELECT tenant_id, destination_url, updated_by, created_at, updated_at
  FROM tenant_service_endpoint
 WHERE service = 'inference';
