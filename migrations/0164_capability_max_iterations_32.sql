-- 0163_capability_max_iterations_32.sql — conveyor#2042 P1: the estate turn ceiling is 32.
--
-- Owner ruling 2026-12-10 raised the capability loop's ceiling from 20 to 32 at every
-- enforcement site. 0020's inline CHECK is the database's copy of that ceiling; this migration
-- replaces the bound in place. Widening a CHECK is expand-compatible: every existing row
-- satisfies the new bound, and the prior release still refuses above 20 at the domain layer.
ALTER TABLE capability_agent DROP CONSTRAINT capability_agent_max_iterations_check;
ALTER TABLE capability_agent ADD CONSTRAINT capability_agent_max_iterations_check
    CHECK (max_iterations BETWEEN 1 AND 32);
