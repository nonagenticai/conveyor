-- 0225_autonomy_ceiling.sql — S1 (D-C): one autonomy ceiling dial per programme and project.
--
-- Forward only: expand/contract (migrations/README.md). Both columns are nullable: an unset
-- ceiling leaves today's behaviour unchanged, and the effective level narrows (never widens) the
-- existing `capability_autonomy` ceiling (0189) — min of the set ceilings. The vocabulary is the
-- exact four-value set `capability_autonomy.ceiling` already uses: off | assist | approval |
-- automatic. Existing rows carry NULL, which the CHECK admits.
--
-- RLS is unchanged: `programme` and `project` keep their existing tenant_isolation policies
-- (ENABLE + FORCE) and the new columns inherit them. The schema-wide runtime GRANT already covers
-- both tables.
--
-- Expand-only: nullable columns with CHECKs every existing row satisfies.

ALTER TABLE programme
    ADD COLUMN autonomy_ceiling text
        CONSTRAINT programme_autonomy_ceiling_check
            CHECK (autonomy_ceiling IS NULL OR autonomy_ceiling IN
                   ('off', 'assist', 'approval', 'automatic'));

ALTER TABLE project
    ADD COLUMN autonomy_ceiling text
        CONSTRAINT project_autonomy_ceiling_check
            CHECK (autonomy_ceiling IS NULL OR autonomy_ceiling IN
                   ('off', 'assist', 'approval', 'automatic'));
