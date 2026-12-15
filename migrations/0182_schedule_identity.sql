-- 0182_schedule_identity.sql — conveyor#2603: a schedule is identified by
-- (tenant_id, kind, name), and carries a catch-up policy.
--
-- Existing rows are backfilled with `name = kind` so each keeps the identity it had under the
-- old (tenant_id, kind) key. The backfill runs per tenant under FORCE RLS (the 0139 pattern):
-- the migrate role is NOSUPERUSER NOBYPASSRLS, so an unscoped UPDATE would match zero rows.
--
-- Catch-up policy: workflow/recurring schedules (`workflow.start`) materialise every missed
-- occurrence up to the scheduler's cap; maintenance kinds keep single-fire skip-backlog.

ALTER TABLE schedule ADD COLUMN name text;
ALTER TABLE schedule ADD COLUMN catch_up_policy text NOT NULL DEFAULT 'skip_backlog'
    CONSTRAINT schedule_catch_up_policy_check
    CHECK (catch_up_policy IN ('skip_backlog', 'catch_up'));

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        UPDATE schedule SET name = kind WHERE tenant_id = t AND name IS NULL;
        UPDATE schedule SET catch_up_policy = 'catch_up'
         WHERE tenant_id = t AND kind = 'workflow.start';
    END LOOP;
END
$$;

ALTER TABLE schedule ALTER COLUMN name SET NOT NULL;
ALTER TABLE schedule DROP CONSTRAINT schedule_tenant_kind_key;
ALTER TABLE schedule ADD CONSTRAINT schedule_tenant_kind_name_key UNIQUE (tenant_id, kind, name);
