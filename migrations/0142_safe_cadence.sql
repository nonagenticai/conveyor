-- 0142_safe_cadence.sql — SAFe 6.0's PI timebox and the commitment half (issue #1595 P4;
-- SPEC_V2 §8.2 D79, proposed).
--
-- Expand-only. A **cadence** gains its ART (`tranche_id`), its timebox (`starts_on`/`ends_on`)
-- and the `release` kind; a **PI objective** is a per-team commitment with planned and actual
-- business value; a **PI risk** carries its ROAM disposition; a **confidence vote** is one
-- per team per PI. The PI rule (kind `pi` requires a tranche and both dates) lives in the
-- action/store because existing cadence rows predate the columns and cannot be forced
-- NOT NULL here.
--
-- A team named by an objective, risk or vote must be a member of the PI's tranche (the ART):
-- the store pre-checks and returns the 422; the trigger is the backstop for a raw writer.

-- ── 1. The cadence's ART, timebox and release kind ─────────────────────────────────────
ALTER TABLE programme_cadence
    ADD COLUMN tranche_id uuid,
    ADD COLUMN starts_on  date,
    ADD COLUMN ends_on    date;

ALTER TABLE programme_cadence
    ADD CONSTRAINT programme_cadence_tranche_fk
        FOREIGN KEY (tranche_id) REFERENCES programme_tranche (id),
    ADD CONSTRAINT programme_cadence_window
        CHECK (ends_on IS NULL OR starts_on IS NULL OR ends_on >= starts_on);

-- 0044's kind check is inline and therefore named by PostgreSQL; widen it in place.
ALTER TABLE programme_cadence DROP CONSTRAINT programme_cadence_kind_check;
ALTER TABLE programme_cadence
    ADD CONSTRAINT programme_cadence_kind_check
    CHECK (kind IN ('pi', 'sprint', 'demo', 'retro', 'refinement', 'release'));

CREATE INDEX programme_cadence_tranche_idx
    ON programme_cadence (tenant_id, tranche_id) WHERE tranche_id IS NOT NULL;

COMMENT ON COLUMN programme_cadence.tranche_id IS
    'The ART (programme_tranche) the cadence belongs to (SPEC_V2 §8.2). The action requires '
    'one for kind=pi; other kinds may leave it null.';
COMMENT ON COLUMN programme_cadence.starts_on IS
    'The timebox start. The action requires both dates for kind=pi; other kinds may leave '
    'them null.';
COMMENT ON COLUMN programme_cadence.ends_on IS
    'The timebox end; the table refuses an end before the start.';

-- Existing cadences recorded their tranche in meta (the pre-typed link). Backfill where the
-- value resolves to a tranche of the same programme; anything else stays null for the action
-- to repair, never a cast error.
UPDATE programme_cadence c
   SET tranche_id = t.id
  FROM programme_tranche t
 WHERE c.tranche_id IS NULL
   AND t.tenant_id = c.tenant_id
   AND t.programme_id = c.programme_id
   AND (
        (c.meta->>'tranche_id' IS NOT NULL AND t.id::text = c.meta->>'tranche_id')
     OR (c.meta->>'tranche_number' IS NOT NULL AND t.number::text = c.meta->>'tranche_number')
   );

-- ── 2. The PI objective: a per-team commitment with planned and actual business value ──
CREATE TABLE pi_objective (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    cadence_id    uuid NOT NULL,
    team_id       uuid NOT NULL,
    key           text NOT NULL,
    name          text NOT NULL,
    planned_value integer NOT NULL CHECK (planned_value >= 0),
    actual_value  integer CHECK (actual_value >= 0),
    status        text NOT NULL DEFAULT 'planned'
                  CHECK (status IN ('planned', 'committed', 'stretch', 'done', 'cancelled')),
    meta          jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pi_objective_cadence_fk FOREIGN KEY (cadence_id) REFERENCES programme_cadence (id),
    CONSTRAINT pi_objective_team_fk FOREIGN KEY (team_id) REFERENCES team (id),
    CONSTRAINT pi_objective_cadence_team_key_key UNIQUE (tenant_id, cadence_id, team_id, key),
    CONSTRAINT pi_objective_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT pi_objective_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX pi_objective_cadence_idx
    ON pi_objective (tenant_id, cadence_id, team_id, updated_at DESC, id);

-- ── 3. The PI risk: its ROAM disposition ──────────────────────────────────────────────
CREATE TABLE pi_risk (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    cadence_id    uuid NOT NULL,
    team_id       uuid,
    key           text NOT NULL,
    description   text NOT NULL,
    roam          text NOT NULL
                  CHECK (roam IN ('resolved', 'owned', 'accepted', 'mitigated')),
    owner_user_id uuid,
    mitigation    text NOT NULL DEFAULT '',
    meta          jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pi_risk_cadence_fk FOREIGN KEY (cadence_id) REFERENCES programme_cadence (id),
    CONSTRAINT pi_risk_team_fk FOREIGN KEY (team_id) REFERENCES team (id),
    CONSTRAINT pi_risk_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT pi_risk_cadence_key_key UNIQUE (tenant_id, cadence_id, key),
    CONSTRAINT pi_risk_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT pi_risk_description_not_blank CHECK (btrim(description) <> '')
);
CREATE INDEX pi_risk_cadence_idx ON pi_risk (tenant_id, cadence_id, updated_at DESC, id);
CREATE INDEX pi_risk_team_idx ON pi_risk (tenant_id, team_id) WHERE team_id IS NOT NULL;

-- ── 4. The confidence vote: one per team per PI (a re-vote updates it) ────────────────
CREATE TABLE pi_confidence_vote (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    cadence_id  uuid NOT NULL,
    team_id     uuid NOT NULL,
    vote        smallint NOT NULL CHECK (vote BETWEEN 1 AND 5),
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pi_confidence_vote_cadence_fk
        FOREIGN KEY (cadence_id) REFERENCES programme_cadence (id),
    CONSTRAINT pi_confidence_vote_team_fk FOREIGN KEY (team_id) REFERENCES team (id),
    CONSTRAINT pi_confidence_vote_cadence_team_key UNIQUE (tenant_id, cadence_id, team_id)
);
CREATE INDEX pi_confidence_vote_cadence_idx
    ON pi_confidence_vote (tenant_id, cadence_id, updated_at DESC, id);

-- ── 5. The team-membership backstop for all three families ────────────────────────────
CREATE FUNCTION pi_commitment_team_in_tranche() RETURNS trigger
LANGUAGE plpgsql
AS $$
DECLARE
    art uuid;
BEGIN
    IF NEW.team_id IS NULL THEN
        RETURN NEW;
    END IF;
    SELECT c.tranche_id INTO art
      FROM programme_cadence c
     WHERE c.tenant_id = NEW.tenant_id AND c.id = NEW.cadence_id;
    IF art IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM tranche_team tt
         WHERE tt.tenant_id = NEW.tenant_id
           AND tt.tranche_id = art
           AND tt.team_id = NEW.team_id
    ) THEN
        RAISE EXCEPTION 'PI team % is not a member of tranche %', NEW.team_id, art
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER pi_objective_team_in_tranche
    BEFORE INSERT OR UPDATE OF team_id, cadence_id ON pi_objective
    FOR EACH ROW EXECUTE FUNCTION pi_commitment_team_in_tranche();

CREATE TRIGGER pi_risk_team_in_tranche
    BEFORE INSERT OR UPDATE OF team_id, cadence_id ON pi_risk
    FOR EACH ROW EXECUTE FUNCTION pi_commitment_team_in_tranche();

CREATE TRIGGER pi_confidence_vote_team_in_tranche
    BEFORE INSERT OR UPDATE OF team_id, cadence_id ON pi_confidence_vote
    FOR EACH ROW EXECUTE FUNCTION pi_commitment_team_in_tranche();

-- ── 6. RLS for the three new tables ───────────────────────────────────────────────────
ALTER TABLE pi_objective ENABLE ROW LEVEL SECURITY;
ALTER TABLE pi_objective FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON pi_objective FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE pi_risk ENABLE ROW LEVEL SECURITY;
ALTER TABLE pi_risk FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON pi_risk FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE pi_confidence_vote ENABLE ROW LEVEL SECURITY;
ALTER TABLE pi_confidence_vote FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON pi_confidence_vote FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
