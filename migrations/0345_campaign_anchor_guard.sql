-- 0345_campaign_anchor_guard.sql — RQ-13 (MSP-3): a new campaign belongs to a programme and a
-- project, and a campaign that has either anchor keeps it.
--
-- A trigger and not a CHECK, NOT VALID included: a CHECK is evaluated on every UPDATE, so a
-- campaign from before 0281 could no longer be paused, closed or renamed. Decision R-07 keeps
-- those rows ("existing rows stay unanchored"). The trigger judges an INSERT, and an UPDATE only
-- when the statement names an anchor column, so nothing else about an old row changes.
--
-- Expand-only: no row is read or rewritten, and the prior release always writes both anchors.
-- Rows without an anchor, for an operator with a role that sees every tenant:
--   SELECT tenant_id, lifecycle_status, count(*) FROM campaign
--    WHERE programme_id IS NULL OR project_id IS NULL GROUP BY 1, 2 ORDER BY 1, 2;

CREATE FUNCTION guard_campaign_anchors() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.programme_id IS NULL OR NEW.project_id IS NULL THEN
            RAISE EXCEPTION 'a new campaign needs a programme and a project'
                USING ERRCODE = '23514', CONSTRAINT = 'campaign_anchor_required';
        END IF;
    ELSIF (OLD.programme_id IS NOT NULL AND NEW.programme_id IS NULL)
        OR (OLD.project_id IS NOT NULL AND NEW.project_id IS NULL) THEN
        RAISE EXCEPTION 'the programme or project of campaign % cannot be removed', OLD.id
            USING ERRCODE = '23514', CONSTRAINT = 'campaign_anchor_required';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER campaign_anchor_guard
    BEFORE INSERT OR UPDATE OF programme_id, project_id ON campaign
    FOR EACH ROW EXECUTE FUNCTION guard_campaign_anchors();
