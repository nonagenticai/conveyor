-- 0182_capability_autonomy.sql — the autonomy ceiling, per capability, with an optional
-- programme override (#2377 P4a).
--
-- One capability has one ceiling (`off` < `assist` < `approval` < `automatic`) and a programme
-- may override it for that programme only. The two scopes are distinct rows: `programme_id IS
-- NULL` is the tenant-wide default, a named `programme_id` is that programme's override. The
-- store resolves the programme row first and falls back to the tenant row.
--
-- The scope index is UNIQUE ... NULLS NOT DISTINCT so the tenant-wide row (a NULL programme) is
-- unique too; without that, every upsert of the tenant row would insert a duplicate.
--
-- The table is ENABLE/FORCE ROW LEVEL SECURITY on `app_current_tenant()` (the 0156 pattern the
-- capability tables use): RLS is the backstop, and every statement in `store::autonomy` also
-- binds `tenant_id` explicitly.

CREATE TABLE capability_autonomy (
    id            uuid        PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid        NOT NULL DEFAULT app_current_tenant(),
    capability_id uuid        NOT NULL,
    programme_id  uuid,
    ceiling       text        NOT NULL CHECK (ceiling IN ('off', 'assist', 'approval', 'automatic')),
    version       bigint      NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT capability_autonomy_capability_fk
        FOREIGN KEY (capability_id) REFERENCES capability (id),
    CONSTRAINT capability_autonomy_programme_fk
        FOREIGN KEY (programme_id) REFERENCES programme (id)
);

CREATE UNIQUE INDEX capability_autonomy_scope_key
    ON capability_autonomy (tenant_id, capability_id, programme_id) NULLS NOT DISTINCT;

ALTER TABLE capability_autonomy ENABLE ROW LEVEL SECURITY;
ALTER TABLE capability_autonomy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON capability_autonomy
    FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
