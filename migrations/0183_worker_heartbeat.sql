-- 0183_worker_heartbeat.sql — conveyor#2607: the worker's liveness heartbeat, read by
-- `/health/ready` so a healthy API cannot mask an execution outage.
--
-- One row per worker identity; the poll loop upserts its row on every tick. Global (no
-- tenant_id, no RLS) like `tenant`: worker liveness is a process fact, not tenant data.
-- Expand-only: a new table (migrations/README.md).
--
-- No GRANT is issued here: the `migrate` init container re-applies `scripts/grants-runtime.sql`
-- after the last migration, and the schema-wide GRANT in that file covers every table.

CREATE TABLE worker_heartbeat (
    worker       text PRIMARY KEY,
    last_seen_at timestamptz NOT NULL DEFAULT now()
);
