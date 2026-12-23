-- 0272_research_screening_conflict_reopen.sql — R4 screening audit fix: a re-opened conflict
-- can be unblinded and adjudicated again (tracking issue #3423).
--
-- A conflict that was unblinded, then resolved by consensus, and then re-opened by a fresh
-- disagreement (`resolved_consensus -> open`) has its unblinding record cleared by
-- `reconcile_conflict_tx`. The 0250 trigger froze the unblinding columns whenever
-- `OLD.unblinded_at IS NOT NULL`, so clearing them on the re-open was refused and the
-- conflict could never be unblinded/adjudicated again.
--
-- The trigger function is replaced so that the unblinding columns may be cleared — and only
-- cleared — on a `resolved_consensus -> open` re-open; every other rewrite of a recorded
-- disclosure still raises. The rest of the state machine and immutability checks are
-- unchanged.
--
-- Expand-only: one BEFORE UPDATE OR DELETE trigger function replaced on an existing table; no
-- row is rewritten. Forward only: never edit after this slice closes (CONTRACT §2).

DROP TRIGGER IF EXISTS research_screening_conflict_rewrite ON research_screening_conflict;
DROP FUNCTION IF EXISTS refuse_research_screening_conflict_rewrite();

CREATE FUNCTION refuse_research_screening_conflict_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'research screening conflict % cannot be deleted', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.source_id, NEW.stage, NEW.round_number,
        NEW.opened_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.source_id, OLD.stage, OLD.round_number,
        OLD.opened_at)
    THEN
        RAISE EXCEPTION 'research screening conflict % identity is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'adjudicated' AND NEW.status <> 'adjudicated' THEN
        RAISE EXCEPTION 'research screening conflict % is adjudicated and final', OLD.id
            USING ERRCODE = '23514';
    END IF;
    -- The state machine: open -> unblinded | resolved_consensus; unblinded -> adjudicated |
    -- resolved_consensus; resolved_consensus -> open (a fresh disagreement re-opens it).
    IF OLD.status <> NEW.status AND NOT (
        (OLD.status = 'open' AND NEW.status IN ('unblinded', 'resolved_consensus'))
        OR (OLD.status = 'unblinded' AND NEW.status IN ('adjudicated', 'resolved_consensus'))
        OR (OLD.status = 'resolved_consensus' AND NEW.status = 'open')
    ) THEN
        RAISE EXCEPTION 'research screening conflict % cannot move from % to %',
            OLD.id, OLD.status, NEW.status
            USING ERRCODE = '23514';
    END IF;
    -- Once disclosed, the unblinding record is frozen, except that a resolved_consensus
    -- conflict re-opened by a fresh disagreement clears it so it can be unblinded again.
    IF OLD.unblinded_at IS NOT NULL AND (
        NEW.unblinded_at IS DISTINCT FROM OLD.unblinded_at
        OR NEW.unblinded_by IS DISTINCT FROM OLD.unblinded_by
        OR NEW.unblinded_by_position_id IS DISTINCT FROM OLD.unblinded_by_position_id
        OR NEW.unblinding_reason IS DISTINCT FROM OLD.unblinding_reason
    ) THEN
        IF NOT (
            OLD.status = 'resolved_consensus' AND NEW.status = 'open'
            AND NEW.unblinded_at IS NULL
            AND NEW.unblinded_by IS NULL
            AND NEW.unblinded_by_position_id IS NULL
            AND NEW.unblinding_reason = ''
        ) THEN
            RAISE EXCEPTION 'research screening conflict % unblinding record is immutable', OLD.id
                USING ERRCODE = '23514';
        END IF;
    END IF;
    IF OLD.closed_by_position_id IS NOT NULL
       AND NEW.closed_by_position_id IS DISTINCT FROM OLD.closed_by_position_id THEN
        RAISE EXCEPTION 'research screening conflict % adjudicator is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    -- resolved_at is set on resolution and cleared only when resolved_consensus re-opens.
    IF OLD.resolved_at IS NOT NULL
       AND NEW.status <> 'open'
       AND NEW.resolved_at IS DISTINCT FROM OLD.resolved_at THEN
        RAISE EXCEPTION 'research screening conflict % resolved_at is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_screening_conflict_rewrite
    BEFORE UPDATE OR DELETE ON research_screening_conflict
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_conflict_rewrite();
