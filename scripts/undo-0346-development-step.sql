-- Undo of migrations/0346_development_step_per_commit.sql (conveyor#4713).
--
-- Run it before you start a release from before 0346, as the schema owner and in one transaction:
--
--     psql "$DATABASE_URL" --single-transaction -v ON_ERROR_STOP=1 -f scripts/undo-0346-development-step.sql
--
-- It stops with an error, and changes nothing, when a second attempt is on record. The earlier
-- release cannot see that attempt: it would neither merge, deploy nor close such a project. What to
-- do then, step by step, is in migrations/README.md ("Rollback across a migration"). The evidence
-- itself is never removed.
LOCK TABLE development_step IN ACCESS EXCLUSIVE MODE;

-- The table's owner is bound by row-level security too, and would see no row without a tenant.
ALTER TABLE development_step NO FORCE ROW LEVEL SECURITY;
DO $$
DECLARE
    projects text;
BEGIN
    SELECT string_agg(DISTINCT development_project_id::text, ', ') INTO projects
      FROM development_step WHERE step LIKE '%@%';
    IF projects IS NOT NULL THEN
        RAISE EXCEPTION 'do not start a release from before migration 0346: a second attempt is on record for development project(s) %', projects;
    END IF;
END;
$$;
ALTER TABLE development_step FORCE ROW LEVEL SECURITY;

DROP TRIGGER development_step_names_its_attempt ON development_step;
DROP FUNCTION refuse_development_step_outside_attempt();
ALTER TABLE development_step DROP CONSTRAINT development_step_step_check;
ALTER TABLE development_step ADD CONSTRAINT development_step_step_check
    CHECK (step IN ('branch', 'pull_request', 'ci', 'merge', 'rollback_plan', 'deploy',
                    'live_verify', 'rollback_exercise'));

-- A later roll-forward applies the migration again.
DELETE FROM _sqlx_migrations WHERE version = 346;
