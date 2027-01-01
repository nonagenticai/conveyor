-- 0346_development_step_per_commit.sql — a reworked change records its own evidence (conveyor#4713).
--
-- After a rejected review or a red check, a delivery run adds a commit to the same branch and
-- pull request. That commit has its own pull request head and its own CI verdict. Each gets a row
-- of its own beside the earlier one; no row is ever changed (the runtime role still holds neither
-- UPDATE nor DELETE).
--
-- Such a row carries the commit in its name: `ci@<sha>` beside `ci`. What follows a second attempt
-- (the merge, the deploy) carries the name of that attempt too. The unique key of 0068 stays as it
-- is, and now says once per step and attempt.
--
-- Expand-compatible. The previous release runs beside this one during a rollout, and it reads a
-- step by its plain name, without a look at the commit. It therefore sees the first attempt only
-- and never a mix of two. The trigger keeps it from adding to a project with a second attempt.
-- The undo is `scripts/undo-0346-development-step.sql`.
ALTER TABLE development_step DROP CONSTRAINT development_step_step_check;
ALTER TABLE development_step ADD CONSTRAINT development_step_step_check
    CHECK (step ~ '^(branch|pull_request|ci|merge|rollback_plan|deploy|live_verify|rollback_exercise)(@[0-9a-f]{7,64})?$');

CREATE FUNCTION refuse_development_step_outside_attempt() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF EXISTS (SELECT 1 FROM development_step s
                WHERE s.tenant_id = NEW.tenant_id
                  AND s.development_project_id = NEW.development_project_id
                  AND s.step LIKE '%@%') THEN
        RAISE EXCEPTION 'step % of development project % names no commit, and the project has a second attempt',
            NEW.step, NEW.development_project_id
            USING ERRCODE = '23514',
                  HINT = 'the writer is a release from before migration 0346';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER development_step_names_its_attempt
    BEFORE INSERT ON development_step
    FOR EACH ROW WHEN (NEW.step NOT LIKE '%@%')
    EXECUTE FUNCTION refuse_development_step_outside_attempt();
