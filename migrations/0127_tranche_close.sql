-- 0127_tranche_close.sql — the last tranche's terminal `close` decision (issue #1313).
--
-- Migration 0051 constrained a tranche review's decision to continue|pause|stop. The last
-- tranche needs a terminal close: MSP's "close the programme" is a distinct decision from
-- `continue` (which authorises a successor) and from `stop` (which halts without closing), and
-- a stopped last tranche currently leaves its closed member project and the prior `continue`
-- non-authorising. The store applies the last-tranche rule; this migration only widens the
-- vocabulary.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
DO $$
DECLARE
    existing text;
BEGIN
    SELECT conname INTO existing
      FROM pg_constraint
     WHERE conrelid = 'programme_tranche_review'::regclass
       AND contype = 'c'
       AND pg_get_constraintdef(oid) LIKE '%decision%';
    IF existing IS NOT NULL THEN
        EXECUTE format('ALTER TABLE programme_tranche_review DROP CONSTRAINT %I', existing);
    END IF;
END $$;

ALTER TABLE programme_tranche_review
    ADD CONSTRAINT programme_tranche_review_decision_check
    CHECK (decision IN ('continue', 'pause', 'stop', 'close'));
