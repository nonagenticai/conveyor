-- 0177_tenant_halt.sql — one tenant-scoped halt row, read at the invoke boundary (#2377 P5a).
--
-- A tenant is halted exactly while its row exists, and release deletes the row: there is no
-- `halted` flag to get out of step with a timestamp. The audit trail is the `action_invocation`
-- row each `authority.halt_set` call writes, so this table keeps no history of its own.
--
-- The row is tenant-keyed, so the primary key also makes the read a single-row look-up the
-- invoke boundary can take before any effect. RLS is the backstop: every statement binds
-- `tenant_id = $1`, and the policy refuses a row from another tenant even if a query forgets.

CREATE TABLE tenant_halt (
    tenant_id  uuid PRIMARY KEY,
    halted_at  timestamptz NOT NULL DEFAULT now(),
    actor_id   uuid,
    reason     text NOT NULL CHECK (btrim(reason) <> ''),
    version    bigint NOT NULL DEFAULT 1,
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tenant_halt_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
);

ALTER TABLE tenant_halt ENABLE ROW LEVEL SECURITY;
ALTER TABLE tenant_halt FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tenant_halt FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- No GRANT here: `scripts/grants-runtime.sql` carries the schema-wide grant and is re-applied
-- after every migration (migrations/README.md).
