-- 0338_run_started_by.sql — the run records who started it, so a delivery gate refuses that person.
--
-- ADR 0043 / status overview 2026-12-27 C1: the delivery executor opens the review and merge
-- gates on the run with `requested_by` set to its own agent actor, so the gate's requester
-- exclusion names no person and the person who started the run could approve both gates.
-- `run.started_by` records that person (the `runs.create` / `cards.assign` actor);
-- `approval::record_decision_tx` refuses a decision on a run-scoped development gate by the
-- run's starter. Nullable and expand-compatible: rows created before this migration (and run
-- paths that name no person) carry no starter and keep the existing separation rules.
ALTER TABLE run
    ADD COLUMN started_by uuid,
    ADD CONSTRAINT run_started_by_fk FOREIGN KEY (started_by)
        REFERENCES app_user (id) ON DELETE SET NULL;
