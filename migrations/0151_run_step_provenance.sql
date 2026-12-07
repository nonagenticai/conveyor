-- 0151 — the provenance pin for an agent step (conveyor#1720, B08.7).
--
-- `capability_agent` has no revision/version family, so the pair (prompt_sha256, model_ref) is
-- what answers "which model, at which prompt, produced this output" from the run alone.
--
-- Both columns are additive and nullable ON PURPOSE:
--   * a non-agent step (action, condition, loop, gate, procedure) leaves both NULL;
--   * a run in flight at migration time is NOT backfilled — NULL means "not recorded", never
--     "no model". Guessing a value here would make the pair look authoritative when it is not.
ALTER TABLE run_step
    ADD COLUMN prompt_sha256 text,
    ADD COLUMN model_ref     text;
