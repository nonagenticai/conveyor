-- 0149_gate_kind.sql — approval gates as an enumerated vocabulary (#1595 P8; SPEC_V2 §8.2
-- D79, proposed).
--
-- `approval.gate` was free text (0002_domain.sql:196), so a value-boundary gate could not be
-- enumerated and a typo invented a second gate. The vocabulary is GLOBAL reference data (the
-- `commercial_price` precedent), not tenant data: every tenant shares the gate names.
--
-- Three steps keep it complete by construction:
--   1. the SAFe value-boundary gates that an action actually raises are seeded with their real
--      boundary (`card_done` at the team boundary; the tranche review at the programme
--      increment);
--   2. every distinct existing gate is backfilled as boundary `other`;
--   3. a BEFORE INSERT OR UPDATE OF gate trigger auto-registers an unknown gate as `other`
--      (required_decisions 1), so the FK added afterwards can never refuse a lawful insert —
--      and a gate a raw writer invents is still registered rather than silently accepted.
--
-- The table carries no tenant_id and no RLS on purpose; `check-data-architecture.py` records
-- that reason. Approval rows stay tenant-scoped exactly as before.

CREATE TABLE gate_kind (
    key                text PRIMARY KEY,
    boundary           text NOT NULL
                       CHECK (boundary IN ('team', 'programme_increment', 'portfolio', 'other')),
    required_decisions integer NOT NULL DEFAULT 1 CHECK (required_decisions >= 1),
    description        text NOT NULL DEFAULT '',
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gate_kind_key_not_blank CHECK (btrim(key) <> '')
);

COMMENT ON TABLE gate_kind IS
    'The global approval-gate vocabulary (SPEC_V2 §8.2 D79): every distinct gate with its SAFe '
    'value boundary (team, programme_increment, portfolio) or other. Reference data shared by '
    'every tenant; approval.gate references it, and the auto-register trigger keeps it complete '
    'by construction.';

INSERT INTO gate_kind (key, boundary, description) VALUES
    ('card_done', 'team', 'a team work item reaching done'),
    ('tranche_review', 'programme_increment', 'the end-of-tranche review'),
    ('tranches.review', 'programme_increment', 'the tranches.review action''s gate')
ON CONFLICT (key) DO NOTHING;

-- The backfill must see every tenant's rows: `conveyor_migrate` is NOBYPASSRLS, so FORCE is
-- lifted for the one statement (the 0142 pattern) and restored before the FK is added.
ALTER TABLE approval NO FORCE ROW LEVEL SECURITY;

INSERT INTO gate_kind (key, boundary)
SELECT DISTINCT gate, 'other' FROM approval
ON CONFLICT (key) DO NOTHING;

ALTER TABLE approval FORCE ROW LEVEL SECURITY;

CREATE FUNCTION gate_kind_auto_register() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    INSERT INTO gate_kind (key, boundary) VALUES (NEW.gate, 'other')
    ON CONFLICT (key) DO NOTHING;
    RETURN NEW;
END;
$$;

CREATE TRIGGER approval_gate_auto_register
    BEFORE INSERT OR UPDATE OF gate ON approval
    FOR EACH ROW EXECUTE FUNCTION gate_kind_auto_register();

ALTER TABLE approval
    ADD CONSTRAINT approval_gate_fk FOREIGN KEY (gate) REFERENCES gate_kind (key);
