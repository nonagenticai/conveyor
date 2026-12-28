-- 0336_capability_agent_timeout_bound_1560.sql — capability_agent.timeout_secs may be up to 1,560 s.
--
-- conveyor#3769 P6: MAX_TIMEOUT_SECS (1,560 s) sits a documented 60 s above the published tool
-- timeout cap (TOOL_TIMEOUT_SECS_CAP 1,500 s) so a full-length tool call never shares the agent
-- loop's deadline. Widening the CHECK is expand-compatible: every existing row satisfies it.
ALTER TABLE capability_agent
    DROP CONSTRAINT capability_agent_timeout_secs_check,
    ADD CONSTRAINT capability_agent_timeout_secs_check CHECK (timeout_secs BETWEEN 1 AND 1560);
