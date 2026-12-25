-- 0279_capability_agent_timeout_bound_1500.sql — an agent's timeout_secs may be up to 1,500 s (conveyor#3563).
--
-- 0114 pinned the capability_agent CHECK to 1..=1200 while the domain's MAX_TIMEOUT_SECS now
-- resolves to 1,500 s (the 2026-12-24 timeout budget alignment, conveyor#3563). The schema-limits
-- parity test compares this CHECK with the domain constant, so the database copy must move with
-- it. Widening a CHECK is expand-compatible: every existing row satisfies the new bound, and
-- the domain still validates 1..=1500 before any write. The 300 s column default is unchanged.
ALTER TABLE capability_agent
    DROP CONSTRAINT capability_agent_timeout_secs_check,
    ADD CONSTRAINT capability_agent_timeout_secs_check CHECK (timeout_secs BETWEEN 1 AND 1500);
