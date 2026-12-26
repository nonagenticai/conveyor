-- 0264_dedupe_cluster_append_only.sql — R16-0 of the research capability: the dedupe cluster
-- row is append-only at the trigger too (tracking issue #3423).
--
-- `resolution_resolve_tx` locks the cluster row with `SELECT ... FOR UPDATE` to serialise
-- concurrent resolutions and the screening-freeze check. PostgreSQL requires the UPDATE
-- privilege for a row-locking read, so `scripts/grants-runtime.sql` keeps UPDATE granted on
-- `research_dedupe_cluster` (DELETE stays revoked). The 0250 migration carried the append-only
-- trigger for the dedupe member and resolution rows but not for the cluster; this adds it so a
-- granted UPDATE still cannot rewrite the row.
--
-- Expand-only: one BEFORE UPDATE OR DELETE trigger on an existing table; no row is rewritten.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TRIGGER research_dedupe_cluster_immutable
    BEFORE UPDATE OR DELETE ON research_dedupe_cluster
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();
