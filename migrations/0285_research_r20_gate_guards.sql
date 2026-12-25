-- R20-AUDIT-15 of the research capability (conveyor#3423): the database gate guards for the
-- human acceptance/publication transitions, found missing by the session-9 adversarial audit.
--
-- The R19 lifecycle triggers enforce which state transitions are legal but did not verify that
-- the named approval row is an APPROVED gate of the right kind. These triggers close that gap:
--
--   1. research_observation proposed -> accepted requires approval_id to name an approved
--      `research.observation.accept` gate approval in the same tenant.
--   2. research_claim proposed -> accepted requires approval_id to name an approved
--      `research.claim.accept` gate approval in the same tenant.
--   3. research_output compiled -> published requires publication_approval_id to name an
--      approved `research.output.publish` gate approval in the same tenant.

-- ── 1. observation acceptance gate ────────────────────────────────────────────────────────
CREATE OR REPLACE FUNCTION require_research_observation_accept_gate() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.state = 'proposed' AND NEW.state = 'accepted' THEN
        IF NEW.approval_id IS NULL OR NOT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = OLD.tenant_id AND id = NEW.approval_id
               AND gate = 'research.observation.accept' AND status = 'approved'
        ) THEN
            RAISE EXCEPTION
                'research observation % cannot be accepted without an approved research.observation.accept gate approval',
                OLD.id
                USING ERRCODE = '23514',
                      HINT = 'acceptance is the human research.observation.accept gate';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_observation_gate_guard
    BEFORE UPDATE ON research_observation
    FOR EACH ROW EXECUTE FUNCTION require_research_observation_accept_gate();

-- ── 2. claim acceptance gate ──────────────────────────────────────────────────────────────
CREATE OR REPLACE FUNCTION require_research_claim_accept_gate() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.state = 'proposed' AND NEW.state = 'accepted' THEN
        IF NEW.approval_id IS NULL OR NOT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = OLD.tenant_id AND id = NEW.approval_id
               AND gate = 'research.claim.accept' AND status = 'approved'
        ) THEN
            RAISE EXCEPTION
                'research claim % cannot be accepted without an approved research.claim.accept gate approval',
                OLD.id
                USING ERRCODE = '23514',
                      HINT = 'acceptance is the human research.claim.accept gate';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_claim_gate_guard
    BEFORE UPDATE ON research_claim
    FOR EACH ROW EXECUTE FUNCTION require_research_claim_accept_gate();

-- ── 3. output publication gate ────────────────────────────────────────────────────────────
CREATE OR REPLACE FUNCTION require_research_output_publish_gate() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'compiled' AND NEW.status = 'published' THEN
        IF NEW.publication_approval_id IS NULL OR NOT EXISTS (
            SELECT 1 FROM approval
             WHERE tenant_id = OLD.tenant_id AND id = NEW.publication_approval_id
               AND gate = 'research.output.publish' AND status = 'approved'
        ) THEN
            RAISE EXCEPTION
                'research output % cannot be published without an approved research.output.publish gate approval',
                OLD.id
                USING ERRCODE = '23514',
                      HINT = 'publication is the human research.output.publish gate';
        END IF;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_output_publish_gate_guard
    BEFORE UPDATE ON research_output
    FOR EACH ROW EXECUTE FUNCTION require_research_output_publish_gate();
