-- 0271_tool_row_timeout_backfill_rls.sql — apply the image tool timeout backfill under FORCE RLS
-- (conveyor#3538, follow-up to #3532/#3534).
--
-- 0270's UPDATE ran as `conveyor_migrate`, the schema owner and a NOSUPERUSER NOBYPASSRLS role
-- (scripts/db-roles.sql). `tool` is FORCE ROW LEVEL SECURITY with the `tenant_isolation` policy
-- on `tenant_id = app_current_tenant()`, and a migration session carries no tenant GUC — so 0270
-- matched zero rows silently while the ledger recorded success. Live verification after
-- deploying bcfe2efb found the ledger at version 270 and migrations=246 while the existing
-- published `image_gen.generate` v1/v2 rows still stored 300 s.
--
-- This migration repeats the same scoped backfill with FORCE lifted for the migration
-- transaction and restored before commit (the 0102 / 0149 / 0166 / 0267 pattern). Scope is
-- unchanged: published rows dispatching `media.generate_image` below 1,500 s move to 1,500 s;
-- rows already >= 1,500 s, draft/retired rows and other actions keep their stored timeout.
-- A migration session runs with no tenant GUC, so NO FORCE sees every tenant's rows.
--
-- Forward only: data-only update within the 0269 CHECK; the prior release reads and writes the
-- same columns.
ALTER TABLE tool NO FORCE ROW LEVEL SECURITY;

UPDATE tool
   SET timeout_secs = 1500,
       updated_at = now()
 WHERE status = 'published'
   AND handler_action = 'media.generate_image'
   AND timeout_secs < 1500;

ALTER TABLE tool FORCE ROW LEVEL SECURITY;
