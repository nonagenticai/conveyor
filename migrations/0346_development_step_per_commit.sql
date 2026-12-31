-- 0346_development_step_per_commit.sql — a reworked change records its own evidence (conveyor#4713).
--
-- After a rejected review or a red check, a delivery run adds a commit to the same branch and
-- pull request. That commit has its own pull request head and its own CI verdict. Each gets a row
-- of its own beside the earlier one; no row is ever changed (the runtime role still holds neither
-- UPDATE nor DELETE).
--
-- The unique key therefore says once per commit for these two steps and still once for every other
-- step. Expand-compatible: every existing row satisfies it, and the prior release refuses a second
-- row for a step before it writes.
ALTER TABLE development_step DROP CONSTRAINT development_step_one_per_step;
CREATE UNIQUE INDEX development_step_one_per_commit ON development_step (
    tenant_id,
    development_project_id,
    step,
    lower(CASE step
        WHEN 'pull_request' THEN COALESCE(evidence ->> 'head_sha', '')
        WHEN 'ci' THEN COALESCE(evidence ->> 'sha', '')
        ELSE ''
    END)
);
