-- 0247_project_tranche_membership_backfill.sql — backfill active project tranche memberships
-- (renumbered from 0239 at the 2026-12-23 merge over main's 0239-0246 set)
-- from `project.tranche_id` (prompt-management follow-up).
--
-- Migration 0144 linked existing projects to their programme's tranche in `project.tranche_id`
-- (from the programme-owned `meta.tranche`), but `project_tranche_membership` was never
-- backfilled (0140 says assigning seeded projects is a programme-manager data act). The
-- stream × tranche matrix reads memberships only, so a project that already carries a
-- `tranche_id` and no active membership row reads as unassigned.
--
-- This migration backfills exactly the missing active membership for every tenant's project
-- that already has a non-null `tranche_id`, without deriving from text `meta.tranche` and
-- without overwriting any existing membership (active or historical). It is idempotent: a
-- second run inserts nothing. It is expand-only and forward-only: only rows are inserted; no
-- table, column or constraint changes, and the one-active unique index stays in force.
--
-- The backfill runs as the schema owner with no tenant set, so FORCE is lifted for the
-- owner-run migration only (the 0144 pattern) and restored before the migration ends.

ALTER TABLE project NO FORCE ROW LEVEL SECURITY;
ALTER TABLE project_tranche_membership NO FORCE ROW LEVEL SECURITY;

INSERT INTO project_tranche_membership (tenant_id, project_id, tranche_id, effective_from)
SELECT p.tenant_id, p.id, p.tranche_id, current_date
  FROM project p
 WHERE p.tranche_id IS NOT NULL
   AND NOT EXISTS (
        SELECT 1
          FROM project_tranche_membership m
         WHERE m.tenant_id = p.tenant_id
           AND m.project_id = p.id
           AND m.effective_to IS NULL
   )
ON CONFLICT DO NOTHING;

ALTER TABLE project FORCE ROW LEVEL SECURITY;
ALTER TABLE project_tranche_membership FORCE ROW LEVEL SECURITY;
