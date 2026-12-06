-- 0142_project_stage_backfill_rls.sql — conveyor#1644: the programme-stage backfill applies
-- under FORCE RLS.
--
-- 0141 (conveyor#1593) added `project.programme_stage` and moved `meta.plateau` into it, but its
-- two UPDATEs ran without a tenant GUC. `project` is FORCE ROW LEVEL SECURITY with
-- `tenant_isolation` on `app_current_tenant()`, and the migrate/runtime roles are NOSUPERUSER
-- NOBYPASSRLS: the policy matched zero rows. Measured live 2026-12-06: ledger 141 applied,
-- 52 of the nonagentic programme's 54 projects still carried `meta.plateau`, and a second
-- tenant's 53 projects carried a null `programme_stage` and 53 `meta.plateau`.
--
-- This migration repeats the same condition per tenant inside the migration's own transaction,
-- the pattern 0131 established and 0139 used for 0134's terminal-reason backfill. It is
-- idempotent: a row with the stage already set is untouched by the first statement, the second
-- removes the key, and a second apply writes no row. Unknown values stay in `meta.plateau` and
-- are not mapped.
--
-- Forward only: no schema change; the prior release reads and writes the same columns.

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        UPDATE project p
           SET programme_stage = p.meta->>'plateau'
         WHERE p.tenant_id = t
           AND p.programme_stage IS NULL
           AND p.meta->>'plateau' IN ('definition', 'capability', 'delivery');
        UPDATE project p
           SET meta = p.meta - 'plateau'
         WHERE p.tenant_id = t
           AND p.meta->>'plateau' IN ('definition', 'capability', 'delivery');
    END LOOP;
END
$$;
