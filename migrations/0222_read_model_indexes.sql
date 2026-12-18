-- 0219_read_model_indexes.sql — MEM-10: index the memory read model's newest-first page.
--
-- `memory_records::list_records_as_of_tx` reads both `work_package_memory` and `lesson` for one
-- tenant in `(created_at DESC, id DESC)` order. Each UNION arm now carries the tenant, card,
-- kind and cursor predicates plus its own top-N `ORDER BY created_at DESC, id DESC`, so the
-- page asks the planner for an index that supplies that order without a sort. The exclusion
-- lookup already has `memory_record_exclusion_record_idx` (0205) and the latest-successor
-- lookup already has `work_package_memory_supersedes_idx` (0214); these two are the missing
-- indexes.
--
-- Expand only: new indexes; the prior release's reads and writes are unchanged.
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE INDEX IF NOT EXISTS work_package_memory_tenant_created_idx
    ON work_package_memory (tenant_id, created_at DESC, id DESC);

CREATE INDEX IF NOT EXISTS lesson_tenant_created_idx
    ON lesson (tenant_id, created_at DESC, id DESC);
