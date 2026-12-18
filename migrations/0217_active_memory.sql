-- 0217_active_memory.sql — MEM-1: index the supersession lookup used by the active-memory
-- predicate (a row with a successor is superseded and must leave recall/prompt/consolidation).
--
-- Expand only: a new nullable-column index; the prior release keeps writing and reading rows
-- unchanged. Forward only: never edited after this slice closes (CONTRACT §2).

CREATE INDEX IF NOT EXISTS work_package_memory_supersedes_idx
    ON work_package_memory (tenant_id, supersedes_id)
    WHERE supersedes_id IS NOT NULL;
