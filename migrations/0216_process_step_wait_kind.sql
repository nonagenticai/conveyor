-- 0214_process_step_wait_kind.sql — the durable wait step kind (conveyor#2984).
--
-- A `wait` step polls a named idempotent read action (coding_jobs.get) on the parked-step
-- backoff until its output status is terminal. This expands the kind CHECK with 'wait'; the
-- previous release writes only the prior four values, so the migration is additive and refuses
-- no existing row.
ALTER TABLE process_step DROP CONSTRAINT IF EXISTS process_step_kind_check;
ALTER TABLE process_step ADD CONSTRAINT process_step_kind_check
    CHECK (kind IN ('agent', 'computed', 'gate', 'call', 'wait'));
