-- 0160_benchmark_case_note.sql — conveyor#1942 P3: the producer's note on the measured case.
--
-- The producer's note (why a case was written `no_attempt`, or what the producer did) was only
-- written to the server log, so a restart lost the reason the case row still carries. Persist it
-- on the case beside the status, patch and hash. Nullable and never backfilled: a case produced
-- before this migration keeps NULL, and a reader treats NULL as "no note recorded".
ALTER TABLE benchmark_case ADD COLUMN produce_note text;
