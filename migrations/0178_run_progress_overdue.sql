-- conveyor#2359 P6 — a stalled run is swept and names its outstanding work.
--
-- The dead-run reap keys on the driving `run.execute` job's lease; it cannot see a loop that is
-- alive enough to hold its job but has stopped making progress. This column is that loop's own
-- liveness beat, written at the top of every agent-loop iteration (crates/actions/src/workflow/
-- agent.rs, `read_boundary`), and the run-level sweep fails a `running` run whose beat is older
-- than twice its capability agent's wall-clock cap.
--
-- NULL, not a default: a run the agent loop has never driven (a process run driven by
-- `process.step` jobs, an action-only run, or a historical `running` row) has no beat and is
-- never swept. Only a run that HAS beaten can go overdue.
ALTER TABLE run ADD COLUMN progress_at timestamptz;

-- The sweep's read: `running`, card-scoped (S06 trap 10 — a card-less project execution is
-- long-lived by design), with a beat.
CREATE INDEX run_overdue_idx
    ON run (tenant_id, progress_at)
    WHERE status = 'running' AND card_id IS NOT NULL AND progress_at IS NOT NULL;
