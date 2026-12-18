-- 0221_lesson_integrity.sql — MEM-8: a retro finding key is unique only when it is present.
--
-- 0056_cadence_tranche.sql made `(tenant_id, cadence_id, finding_key)` unconditionally unique,
-- while `finding_key` defaults to `''`. A cadence raising more than one lesson without a
-- finding key therefore collided on the empty string, so `lessons.propose` failed instead of
-- storing a second proposal. A finding key is meaningful only when it is non-blank and the
-- lesson belongs to a cadence: replace the table constraint with the partial unique index
-- that expresses exactly that.
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE lesson DROP CONSTRAINT IF EXISTS lesson_cadence_finding_key;

CREATE UNIQUE INDEX uq_lesson_cadence_finding_key
    ON lesson (tenant_id, cadence_id, finding_key)
    WHERE cadence_id IS NOT NULL AND btrim(finding_key) <> '';
