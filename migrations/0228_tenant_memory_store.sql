-- 0228_tenant_memory_store.sql — MEM-5: the tenant's one memory store id in `strata_rag`.
--
-- Consolidation and recall resolve the tenant's memory leaf through this cache under a
-- per-tenant advisory lock. The table holds the id only (strata owns the store itself); the
-- tenant FK cascades so a removed tenant leaves no mapping behind.
--
-- Expand only: a new table, no existing table or column is changed. Ordinary mutable mapping
-- row: the runtime role needs SELECT/INSERT/UPDATE, which the schema-wide GRANT in
-- `scripts/grants-runtime.sql` already covers.

CREATE TABLE tenant_memory_store (
    tenant_id  uuid PRIMARY KEY,
    store_id   uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tenant_memory_store_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE
);

ALTER TABLE tenant_memory_store ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_memory_store FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tenant_memory_store FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
