-- 0111_eval_run_instrument_digest.sql — v1-p93-1: a run records the instrument it measured (T5, #962).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- `eval_version.digest` is frozen when the version is created. A case edited after a run
-- completed therefore left the run with **no** record of the instrument it actually measured:
-- readiness compares a sign-off against the digest of the rows as they stand now
-- (`store::eval::version_digest_tx`), but the run row carried only its `version_id`.
--
-- `eval_run` now carries its own `instrument_digest`, written at insert from the rows as they
-- stood at that moment — the same value readiness compares a sign-off against, so a later edit
-- cannot silently re-point a completed run.
--
-- Nullable and deliberately not backfilled: a run that predates this migration measured an
-- instrument nobody recorded, and copying the version's creation-time digest onto it would claim
-- a measurement that may never have been made. Every row inserted from now on carries it.

ALTER TABLE eval_run ADD COLUMN instrument_digest text;

COMMENT ON COLUMN eval_run.instrument_digest IS
    'The instrument digest (version_digest_tx) as the rows stood when this run was created; '
    'NULL only for runs that predate migration 0111.';
