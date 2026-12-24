-- 0233_trace_link_meta.sql — R-17: the optional citation metadata on a trace_link row.
--
-- Forward only: expand/contract (migrations/README.md). The column is nullable with the
-- constant DEFAULT '{}'::jsonb, so every existing row reads '{}' without an UPDATE (FORCE RLS
-- would hide rows from the owner) and a prior release that does not name the column keeps
-- writing every other field unchanged. The store coerces a NULL to '{}' on read; the schema-wide
-- runtime GRANT already covers `trace_link`, and its 0002 RLS policy (ENABLE + FORCE) is
-- unchanged. No architecture_artifact_entry trace end is added (R-17/D-8).

ALTER TABLE trace_link
    ADD COLUMN meta jsonb DEFAULT '{}'::jsonb;
