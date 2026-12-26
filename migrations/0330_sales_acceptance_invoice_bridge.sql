-- 0330_sales_acceptance_invoice_bridge.sql — sales-acceptance → ERP invoice bridge.
--
-- Expand only: `erp_invoice` gains one nullable column, `sales_contract_acceptance_id`, so an
-- invoice generated from an accepted `sales_contract` records its source acceptance event. The
-- link is bound by a tenant-composite FK (`(tenant_id, sales_contract_acceptance_id)` ->
-- `(tenant_id, id)` on `sales_contract_acceptance`, whose `sales_contract_acceptance_tenant_id_key
-- UNIQUE (tenant_id, id)` was created by 0260) and at most one invoice (whatever its status,
-- including void) may reference an acceptance
-- (`UNIQUE (tenant_id, sales_contract_acceptance_id)`; NULLs stay distinct so every
-- pre-existing invoice survives unlinked). The unique key's btree is the lookup index for the
-- duplicate check and for acceptance → invoice reads; no separate index is added.
--
-- Every existing invoice has NULL in the new column, so the constraints validate without a
-- backfill and the prior release's reads/writes keep working. `erp_invoice` already carries
-- ENABLE + FORCE ROW LEVEL SECURITY with the `tenant_isolation` policy (0243), so no RLS
-- statement is added, and no grant is issued from a migration (`scripts/grants-runtime.sql`
-- re-applies after every run). Forward only: never edit after this slice closes
-- (migrations/README.md). Renumbered from 0291 over the research lane's 0290-0328 at the
-- 2026-12-26 batch-3 merge.

ALTER TABLE erp_invoice
    ADD COLUMN sales_contract_acceptance_id uuid;

ALTER TABLE erp_invoice
    ADD CONSTRAINT erp_invoice_sales_acceptance_fk
    FOREIGN KEY (tenant_id, sales_contract_acceptance_id)
    REFERENCES sales_contract_acceptance (tenant_id, id);

ALTER TABLE erp_invoice
    ADD CONSTRAINT erp_invoice_sales_acceptance_key
    UNIQUE (tenant_id, sales_contract_acceptance_id);
