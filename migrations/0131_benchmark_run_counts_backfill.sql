-- 0131_benchmark_run_counts_backfill.sql — conveyor#1495: a terminal run's stored counters
-- reclassify its cases.
--
-- `refresh_run_counts_tx` classifies a case once — `produce_status = 'no_attempt'` is withheld
-- (never `pending`, never graded), an `infra_error` verdict is withheld too, and `resolved`,
-- `unresolved`, `apply_failed` and `eval_timeout` are graded — but only the driver's tick calls
-- it. A run that finished before the fix keeps a false denominator: the measured run
-- `01a23348-2362-7934-98c8-2f6effe96480` reads `n_graded = 11` and `counts.pending = 18` with 21
-- `apply_failed` cases. This backfill recomputes the four counter columns for every TERMINAL run
-- (a queued or running run is refreshed by its next tick); the recompute is a pure function of
-- the cases, so a second apply writes the same bytes.
--
-- The tables are FORCE ROW LEVEL SECURITY with `tenant_isolation` on `app_current_tenant()`, so
-- the block sets the GUC per tenant inside the migration's own transaction.
--
-- Forward only: no schema change, no changed row outside the counters; the prior release reads
-- the same columns.

DO $$
DECLARE
    t uuid;
BEGIN
    FOR t IN SELECT id FROM tenant ORDER BY id LOOP
        PERFORM set_config('app.current_tenant', t::text, true);
        WITH per_bucket AS (
            SELECT c.benchmark_run_id AS run_id,
                   CASE WHEN c.produce_status = 'no_attempt' THEN 'withheld' ELSE c.verdict END AS bucket,
                   c.verdict,
                   c.produce_status,
                   count(*)::bigint AS n_bucket
              FROM benchmark_case c
             WHERE c.tenant_id = t
             GROUP BY 1, 2, 3, 4
        ), agg AS (
            SELECT run_id,
                   sum(n_bucket) AS n,
                   coalesce(sum(n_bucket) FILTER (
                       WHERE produce_status <> 'no_attempt'
                         AND verdict NOT IN ('pending', 'infra_error')), 0) AS n_graded,
                   coalesce(sum(n_bucket) FILTER (
                       WHERE produce_status <> 'no_attempt'
                         AND verdict = 'resolved'), 0) AS n_resolved,
                   coalesce(sum(n_bucket) FILTER (
                       WHERE produce_status = 'no_attempt'), 0) AS n_no_attempt,
                   jsonb_object_agg(bucket, n_bucket) AS counts
              FROM per_bucket
             GROUP BY run_id
        )
        UPDATE benchmark_run r
           SET n = agg.n,
               n_graded = agg.n_graded,
               n_resolved = agg.n_resolved,
               n_no_attempt = agg.n_no_attempt,
               counts = agg.counts
          FROM agg
         WHERE r.tenant_id = t
           AND r.id = agg.run_id
           AND r.status IN ('succeeded', 'failed', 'cancelled');
    END LOOP;
END $$;
