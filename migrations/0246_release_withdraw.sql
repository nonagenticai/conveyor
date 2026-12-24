-- 0246_release_withdraw.sql — #3356 P4 (MECH.4.1, MECH.4.2): a job release can be withdrawn
-- from the active surface, with the withdrawal reason and time recorded on the row.
--
-- Delivery note: conveyor has no separate "cut" release model; the immutable compiled release
-- with pins and bindings is `job_release` (0040_organisation.sql). It gains the `withdrawn`
-- status (`published | retired | withdrawn`), `withdrawn_reason` and `withdrawn_at`.
--
-- Expand-only:
--   * the CHECK is widened (every previously legal status stays legal);
--   * both new columns are nullable;
--   * `withdrawn_at`/`withdrawn_reason` are stamped by a BEFORE UPDATE trigger because the
--     runtime role holds UPDATE on `job_release` for the three bookkeeping columns only
--     (`scripts/grants-runtime.sql`): the withdraw transaction sets the transaction-local
--     GUC `conveyor.withdrawn_reason` and updates `status`/`version`/`updated_at`; the trigger
--     copies the reason and `now()` into the new columns. The column grants are therefore
--     unchanged and an application bug still cannot rewrite hash/snapshot.
--   * a terminal trigger keeps `retired` and `withdrawn` terminal at the database (the store
--     refuses first with typed 409 `invalid_state`).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

ALTER TABLE job_release DROP CONSTRAINT IF EXISTS job_release_status_check;

ALTER TABLE job_release
    ADD CONSTRAINT job_release_status_check
    CHECK (status IN ('published', 'retired', 'withdrawn'));

ALTER TABLE job_release
    ADD COLUMN withdrawn_reason text,
    ADD COLUMN withdrawn_at timestamptz;

ALTER TABLE job_release
    ADD CONSTRAINT job_release_withdrawn_has_time
    CHECK (status <> 'withdrawn' OR withdrawn_at IS NOT NULL) NOT VALID;

CREATE FUNCTION stamp_job_release_withdrawn() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.status = 'withdrawn' AND OLD.status IS DISTINCT FROM 'withdrawn' THEN
        NEW.withdrawn_at := COALESCE(NEW.withdrawn_at, now());
        NEW.withdrawn_reason := COALESCE(
            NEW.withdrawn_reason,
            NULLIF(current_setting('conveyor.withdrawn_reason', true), '')
        );
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER job_release_stamp_withdrawn
    BEFORE UPDATE OF status ON job_release
    FOR EACH ROW
    EXECUTE FUNCTION stamp_job_release_withdrawn();

CREATE FUNCTION refuse_terminal_job_release_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status IN ('retired', 'withdrawn') THEN
        RAISE EXCEPTION
            'invalid_state: job release % is %; retirement and withdrawal are terminal',
            OLD.id, OLD.status
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER job_release_terminal_status
    BEFORE UPDATE ON job_release
    FOR EACH ROW
    EXECUTE FUNCTION refuse_terminal_job_release_rewrite();
