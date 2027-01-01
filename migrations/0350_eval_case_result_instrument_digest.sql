-- conveyor#4067 (RQ-09): which instrument each case result was produced with.
--
-- A run records the digest of its instrument when it is created, but its cases run later. Content
-- that is edited and put back while the run is going leaves the run's digest right and some of its
-- results wrong, so each result records its own.
--
-- Expand only: nullable, no default and not backfilled, because nobody recorded which instrument
-- an earlier result was graded with. A server of the previous release keeps writing rows; its rows
-- have NULL, and `kata.measure` refuses them.
ALTER TABLE eval_case_result ADD COLUMN instrument_digest text;

COMMENT ON COLUMN eval_case_result.instrument_digest IS
    'The digest of the eval version''s content, read in one snapshot with the case and again with '
    'the metrics and the answer key; NULL when it was not recorded.';
