-- R19-A of the research capability (conveyor#3423): database guards for the lifecycle and
-- settlement state machines found unguarded by the session-8 adversarial audit.
--
--   * 1. research_import_record gains the closed quarantine reason `rights_denied` so an
--        import record whose rights snapshot refuses storage is quarantined, never stored.
--   * 2. research_protocol_version and research_profile_version accept only their legal
--        lifecycle transitions at the database; a runtime-role UPDATE can no longer lock a
--        protocol or activate a profile version without the gate the store enforces.
--   * 3. the observation and claim rewrite triggers additionally freeze the settlement stamps
--        (accepted_*, rejected_*, superseded_*), so an accepted row's accepting member,
--        approval and timestamp cannot be rewritten while the row stays `accepted`.

-- ── 1. research_import_record: the `rights_denied` quarantine reason ──────────────────────
ALTER TABLE research_import_record
    DROP CONSTRAINT IF EXISTS research_import_record_quarantine_reason_check;
ALTER TABLE research_import_record
    ADD CONSTRAINT research_import_record_quarantine_reason_check
    CHECK (quarantine_reason IS NULL OR quarantine_reason IN (
        'missing_title', 'missing_identifier', 'invalid_identifier',
        'duplicate_in_batch', 'denied_identifier', 'invalid_record', 'rights_denied'));

-- ── 2a. protocol version lifecycle guard ──────────────────────────────────────────────────
-- Allowed: draft -> locked (the lock gate's approved `research.protocol.lock` approval named);
-- locked -> superseded (lock stamps frozen); same-state rewrites with the lock stamps frozen.
-- Everything else (locked -> draft, a lock without an approved lock approval, a stamp rewrite)
-- is refused at the database, so an application bug cannot bypass `apply_protocol_lock_tx`.
CREATE FUNCTION refuse_research_protocol_version_lifecycle_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'draft' AND NEW.status = 'draft' THEN
        IF NEW.locked_by IS NOT NULL OR NEW.locked_at IS NOT NULL OR NEW.approval_id IS NOT NULL
        THEN
            RAISE EXCEPTION
                'research protocol version % is a draft and carries no lock stamps', OLD.id
                USING ERRCODE = '23514',
                      HINT = 'a protocol version is locked only through the research.protocol.lock gate';
        END IF;
        RETURN NEW;
    END IF;
    IF OLD.status = 'draft' AND NEW.status = 'locked' THEN
        IF NEW.locked_by IS NULL OR NEW.locked_at IS NULL OR NEW.approval_id IS NULL THEN
            RAISE EXCEPTION
                'research protocol version % cannot be locked without the approving member, time and approval',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
        IF NOT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = OLD.tenant_id AND id = NEW.approval_id
               AND gate = 'research.protocol.lock' AND status = 'approved'
        ) THEN
            RAISE EXCEPTION
                'research protocol version % cannot be locked: approval % is not an approved research.protocol.lock gate',
                OLD.id, NEW.approval_id
                USING ERRCODE = '23514',
                      HINT = 'a protocol version is locked only through the research.protocol.lock gate';
        END IF;
        RETURN NEW;
    END IF;
    IF (OLD.status = 'locked' OR OLD.status = 'superseded') AND NEW.status = 'superseded' THEN
        IF (NEW.locked_by, NEW.locked_at, NEW.approval_id)
           IS DISTINCT FROM (OLD.locked_by, OLD.locked_at, OLD.approval_id) THEN
            RAISE EXCEPTION
                'research protocol version % lock stamps are immutable once locked', OLD.id
                USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;
    IF OLD.status = 'locked' AND NEW.status = 'locked' THEN
        IF (NEW.locked_by, NEW.locked_at, NEW.approval_id)
           IS DISTINCT FROM (OLD.locked_by, OLD.locked_at, OLD.approval_id) THEN
            RAISE EXCEPTION
                'research protocol version % lock stamps are immutable once locked', OLD.id
                USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;
    RAISE EXCEPTION 'research protocol version % cannot move from % to %',
        OLD.id, OLD.status, NEW.status
        USING ERRCODE = '23514',
              HINT = 'draft -> locked -> superseded; a change is a new version';
END;
$$;

CREATE TRIGGER research_protocol_version_lifecycle
    BEFORE UPDATE ON research_protocol_version
    FOR EACH ROW EXECUTE FUNCTION refuse_research_protocol_version_lifecycle_rewrite();

-- ── 2b. profile version lifecycle guard ───────────────────────────────────────────────────
-- Allowed: draft -> active (activating member and time set); active -> superseded (activation
-- stamps frozen); same-state rewrites with the activation stamps frozen.
CREATE FUNCTION refuse_research_profile_version_lifecycle_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'draft' AND NEW.status = 'draft' THEN
        IF NEW.activated_by IS NOT NULL OR NEW.activated_at IS NOT NULL THEN
            RAISE EXCEPTION
                'research profile version % is a draft and carries no activation stamps', OLD.id
                USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;
    IF OLD.status = 'draft' AND NEW.status = 'active' THEN
        IF NEW.activated_by IS NULL OR NEW.activated_at IS NULL THEN
            RAISE EXCEPTION
                'research profile version % cannot be activated without the activating member and time',
                OLD.id
                USING ERRCODE = '23514',
                      HINT = 'a profile version is activated only through profile activation';
        END IF;
        RETURN NEW;
    END IF;
    IF OLD.status = 'active' AND NEW.status IN ('active', 'superseded')
       OR OLD.status = 'superseded' AND NEW.status = 'superseded'
    THEN
        IF (NEW.activated_by, NEW.activated_at)
           IS DISTINCT FROM (OLD.activated_by, OLD.activated_at) THEN
            RAISE EXCEPTION
                'research profile version % activation stamps are immutable once activated',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
        RETURN NEW;
    END IF;
    RAISE EXCEPTION 'research profile version % cannot move from % to %',
        OLD.id, OLD.status, NEW.status
        USING ERRCODE = '23514',
              HINT = 'draft -> active -> superseded; a change is a new version';
END;
$$;

CREATE TRIGGER research_profile_version_lifecycle
    BEFORE UPDATE ON research_profile_version
    FOR EACH ROW EXECUTE FUNCTION refuse_research_profile_version_lifecycle_rewrite();

-- ── 3a. observation immutable content + frozen settlement stamps ──────────────────────────
CREATE OR REPLACE FUNCTION refuse_research_observation_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.evidence_id, NEW.subject, NEW.field,
        NEW.value, NEW.content_hash, NEW.proposed_by, NEW.proposed_by_kind, NEW.supersedes_id,
        NEW.meta, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.evidence_id, OLD.subject, OLD.field,
        OLD.value, OLD.content_hash, OLD.proposed_by, OLD.proposed_by_kind, OLD.supersedes_id,
        OLD.meta, OLD.created_at)
    THEN
        RAISE EXCEPTION
            'research observation % content is immutable: a correction is a superseding observation',
            OLD.id
            USING ERRCODE = '23514',
                  HINT = 'accepted rows are append-only; propose a new observation and supersede this one';
    END IF;
    IF NOT (
        (OLD.state = 'proposed' AND NEW.state IN ('proposed', 'accepted', 'rejected'))
        OR (OLD.state = 'accepted' AND NEW.state IN ('accepted', 'superseded'))
        OR (OLD.state IN ('rejected', 'superseded') AND NEW.state = OLD.state)
    ) THEN
        RAISE EXCEPTION 'research observation % cannot move from % to %',
            OLD.id, OLD.state, NEW.state
            USING ERRCODE = '23514',
                  HINT = 'proposed -> accepted | rejected; accepted -> superseded';
    END IF;
    -- R19-A: the settlement stamps move only on the transition that stamps them; once set they
    -- are frozen (an accepted row's accepting member, approval and time never change in place).
    IF OLD.state = 'proposed' AND NEW.state = 'proposed' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research observation % settlement stamps cannot change while proposed', OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'proposed' AND NEW.state = 'accepted' THEN
        IF (NEW.rejected_by, NEW.rejected_at, NEW.rejection_reason, NEW.superseded_by,
            NEW.superseded_at, NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.rejected_by, OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by,
            OLD.superseded_at, OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research observation % cannot set rejection or supersession stamps on acceptance',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'proposed' AND NEW.state = 'rejected' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.superseded_by,
            NEW.superseded_at, NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.superseded_by,
            OLD.superseded_at, OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research observation % cannot set acceptance or supersession stamps on rejection',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'accepted' AND NEW.state = 'accepted' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research observation % settlement stamps are immutable once accepted', OLD.id
                USING ERRCODE = '23514',
                      HINT = 'a correction is a superseding observation';
        END IF;
    ELSIF OLD.state = 'accepted' AND NEW.state = 'superseded' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason)
        THEN
            RAISE EXCEPTION
                'research observation % acceptance stamps are immutable once superseded', OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSE
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research observation % settlement stamps are immutable once %', OLD.id, OLD.state
                USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

-- ── 3b. claim immutable content + frozen settlement stamps ────────────────────────────────
CREATE OR REPLACE FUNCTION refuse_research_claim_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.kind, NEW.statement, NEW.assertion_basis,
        NEW.basis_text, NEW.interpretation_state, NEW.content_hash, NEW.proposed_by,
        NEW.proposed_by_kind, NEW.supersedes_id, NEW.meta, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.kind, OLD.statement, OLD.assertion_basis,
        OLD.basis_text, OLD.interpretation_state, OLD.content_hash, OLD.proposed_by,
        OLD.proposed_by_kind, OLD.supersedes_id, OLD.meta, OLD.created_at)
    THEN
        RAISE EXCEPTION
            'research claim % content is immutable: a correction is a superseding claim',
            OLD.id
            USING ERRCODE = '23514',
                  HINT = 'accepted rows are append-only; propose a new claim and supersede this one';
    END IF;
    IF NOT (
        (OLD.state = 'proposed' AND NEW.state IN ('proposed', 'accepted', 'rejected'))
        OR (OLD.state = 'accepted' AND NEW.state IN ('accepted', 'superseded'))
        OR (OLD.state IN ('rejected', 'superseded') AND NEW.state = OLD.state)
    ) THEN
        RAISE EXCEPTION 'research claim % cannot move from % to %', OLD.id, OLD.state, NEW.state
            USING ERRCODE = '23514',
                  HINT = 'proposed -> accepted | rejected; accepted -> superseded';
    END IF;
    -- R19-A: the settlement stamps move only on the transition that stamps them; once set they
    -- are frozen (an accepted row's accepting member, approval and time never change in place).
    IF OLD.state = 'proposed' AND NEW.state = 'proposed' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research claim % settlement stamps cannot change while proposed', OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'proposed' AND NEW.state = 'accepted' THEN
        IF (NEW.rejected_by, NEW.rejected_at, NEW.rejection_reason, NEW.superseded_by,
            NEW.superseded_at, NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.rejected_by, OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by,
            OLD.superseded_at, OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research claim % cannot set rejection or supersession stamps on acceptance',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'proposed' AND NEW.state = 'rejected' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.superseded_by,
            NEW.superseded_at, NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.superseded_by,
            OLD.superseded_at, OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research claim % cannot set acceptance or supersession stamps on rejection',
                OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSIF OLD.state = 'accepted' AND NEW.state = 'accepted' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research claim % settlement stamps are immutable once accepted', OLD.id
                USING ERRCODE = '23514',
                      HINT = 'a correction is a superseding claim';
        END IF;
    ELSIF OLD.state = 'accepted' AND NEW.state = 'superseded' THEN
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason)
        THEN
            RAISE EXCEPTION
                'research claim % acceptance stamps are immutable once superseded', OLD.id
                USING ERRCODE = '23514';
        END IF;
    ELSE
        IF (NEW.accepted_by, NEW.accepted_at, NEW.approval_id, NEW.rejected_by, NEW.rejected_at,
            NEW.rejection_reason, NEW.superseded_by, NEW.superseded_at,
            NEW.supersede_approval_id)
           IS DISTINCT FROM
           (OLD.accepted_by, OLD.accepted_at, OLD.approval_id, OLD.rejected_by,
            OLD.rejected_at, OLD.rejection_reason, OLD.superseded_by, OLD.superseded_at,
            OLD.supersede_approval_id)
        THEN
            RAISE EXCEPTION
                'research claim % settlement stamps are immutable once %', OLD.id, OLD.state
                USING ERRCODE = '23514';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;
