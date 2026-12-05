-- 0138_architecture_terminal_reason_rls.sql — conveyor#1622: the terminal-reason backfill
-- applies under FORCE RLS.
--
-- 0134 (conveyor#1575 P4.2) added `terminal_reason` and backfilled it, but its UPDATE ran
-- without a tenant GUC. `architecture_contract` is FORCE ROW LEVEL SECURITY with
-- `tenant_isolation` on `app_current_tenant()`, and the migrate/runtime roles are NOSUPERUSER
-- NOBYPASSRLS: the policy matched zero rows. Measured live 2026-12-05: ledger 134 applied,
-- 0 of 68 superseded contracts carried a reason.
--
-- This migration repeats the same condition per tenant inside the migration's own transaction,
-- the pattern 0131 established. It is idempotent: a row with a successor or with a reason
-- already recorded is untouched, and a second apply writes no row.
--
-- Expand only: no schema change; the prior release reads and writes the same columns.

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        UPDATE architecture_contract c
           SET terminal_reason = 'superseded without a successor before the terminal-reason requirement; recorded by the conveyor#1575 repair'
         WHERE c.tenant_id = t
           AND c.status = 'superseded'
           AND c.superseded_by_id IS NULL
           AND NOT EXISTS (
               SELECT 1 FROM architecture_contract s
                WHERE s.tenant_id = c.tenant_id AND s.supersedes_id = c.id
           )
           AND c.terminal_reason IS NULL;
    END LOOP;
END
$$;
