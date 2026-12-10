-- 0150 — the S18 case session's reference on the measured case (conveyor#1735, P1).
--
-- Owner decision, 2026-12-06: the measured agent in a per-case sandbox session may receive the
-- case's test material — its test patch, its FAIL_TO_PASS list and the test command extracted
-- from the instance's eval script (the session material class `files+test`). This supersedes
-- 0025's blanket "answers are grader-only" sentence FOR THE SESSION ONLY: the gold patch,
-- PASS_TO_PASS and the eval script document remain grader-only — no action returns them and the
-- session projection never carries them. 0025 is checksummed and is never edited.
ALTER TABLE benchmark_case ADD COLUMN session_ref text;
