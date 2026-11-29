-- CONTRACT §17, owner ruling 2026-11-29: the agent loop's wall-clock ceiling is 1200 s, not 300.
--
-- The domain validates `1..=1200` first, so a bad input is a 422; this CHECK is the database's
-- copy of the same ceiling. Leaving it at 300 would turn a create the domain admits into a 500
-- (measured on the capability suite: `timeout_secs: 301` answered `internal_error`).
--
-- Forward-only: existing rows are all inside the old range, and a value above 300 is only ever
-- written by a caller the domain has already admitted.
ALTER TABLE capability_agent
    DROP CONSTRAINT capability_agent_timeout_secs_check,
    ADD CONSTRAINT capability_agent_timeout_secs_check CHECK (timeout_secs BETWEEN 1 AND 1200);
