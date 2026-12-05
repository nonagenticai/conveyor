-- 0140_safe_levels.sql — SAFe 6.0's levels between the portfolio and the work package
-- (issue #1595 P2; SPEC_V2 §8.2 D79, proposed).
--
-- Expand-only. A **value stream** groups programmes under a portfolio; a **team** is a
-- persistent row (it outlives a PI); a **tranche is the ART** and therefore carries a name and
-- a team membership; a **project names its tranche**. The position graph gains the
-- `value_stream`, `tranche` and `team` scopes so an RTE/team seat is placeable.
--
-- Nothing is dropped or renamed. The two defaults are the 0123/0124 pattern: every existing
-- portfolio gets one `default` value stream, and a writer that names none gets one through a
-- BEFORE INSERT trigger, so `programme.value_stream_id` can be NOT NULL without breaking a
-- prior-release writer or a raw fixture. `programme_tranche.name` is filled the same way
-- (`Tranche <number>`) when a writer omits it.

-- ── 1. The value stream ─────────────────────────────────────────────────────────────────
CREATE TABLE value_stream (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    portfolio_id  uuid NOT NULL,
    key           text NOT NULL,
    name          text NOT NULL,
    status        text NOT NULL DEFAULT 'active',
    owner_user_id uuid,
    meta          jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT value_stream_portfolio_fk FOREIGN KEY (portfolio_id) REFERENCES portfolio (id),
    CONSTRAINT value_stream_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT value_stream_portfolio_key_key UNIQUE (tenant_id, portfolio_id, key),
    CONSTRAINT value_stream_portfolio_name_key UNIQUE (tenant_id, portfolio_id, name),
    CONSTRAINT value_stream_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT value_stream_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX value_stream_portfolio_idx
    ON value_stream (tenant_id, portfolio_id, status, updated_at DESC, id);

-- ── 2. The team ─────────────────────────────────────────────────────────────────────────
-- A team is persistent: it is joined to a tranche through `tranche_team`, never owned by one.
CREATE TABLE team (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    key        text NOT NULL,
    name       text NOT NULL,
    status     text NOT NULL DEFAULT 'active',
    meta       jsonb NOT NULL DEFAULT '{}'::jsonb,
    version    bigint NOT NULL DEFAULT 1,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT team_tenant_key_key UNIQUE (tenant_id, key),
    CONSTRAINT team_tenant_name_key UNIQUE (tenant_id, name),
    CONSTRAINT team_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT team_name_not_blank CHECK (btrim(name) <> '')
);

-- ── 3. The tranche ↔ team membership ────────────────────────────────────────────────────
CREATE TABLE tranche_team (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    tranche_id uuid NOT NULL,
    team_id    uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tranche_team_tranche_fk FOREIGN KEY (tranche_id)
        REFERENCES programme_tranche (id) ON DELETE CASCADE,
    CONSTRAINT tranche_team_team_fk FOREIGN KEY (team_id)
        REFERENCES team (id) ON DELETE CASCADE,
    CONSTRAINT tranche_team_tranche_team_key UNIQUE (tenant_id, tranche_id, team_id)
);
CREATE INDEX tranche_team_team_idx ON tranche_team (tenant_id, team_id);

-- ── 4. The programme → value stream link ────────────────────────────────────────────────
ALTER TABLE programme ADD COLUMN value_stream_id uuid;

-- The backfill reads portfolio/programme and runs as the schema owner with no tenant set, so
-- FORCE is lifted for the owner-run migration only (the 0123 pattern).
ALTER TABLE portfolio        NO FORCE ROW LEVEL SECURITY;
ALTER TABLE programme        NO FORCE ROW LEVEL SECURITY;
ALTER TABLE programme_tranche NO FORCE ROW LEVEL SECURITY;
ALTER TABLE project          NO FORCE ROW LEVEL SECURITY;

INSERT INTO value_stream (tenant_id, portfolio_id, key, name)
SELECT p.tenant_id, p.id, 'default', 'Default value stream'
  FROM portfolio p
ON CONFLICT DO NOTHING;

UPDATE programme pr
   SET value_stream_id = vs.id
  FROM value_stream vs
 WHERE vs.tenant_id = pr.tenant_id
   AND vs.portfolio_id = pr.portfolio_id
   AND vs.key = 'default'
   AND pr.value_stream_id IS NULL;

ALTER TABLE programme ALTER COLUMN value_stream_id SET NOT NULL;
ALTER TABLE programme ADD CONSTRAINT programme_value_stream_fk
    FOREIGN KEY (value_stream_id) REFERENCES value_stream (id);
CREATE INDEX programme_value_stream_idx ON programme (tenant_id, value_stream_id);

-- ── 5. The tranche names itself as the ART ──────────────────────────────────────────────
ALTER TABLE programme_tranche ADD COLUMN name text;
UPDATE programme_tranche SET name = 'Tranche ' || number WHERE name IS NULL;
ALTER TABLE programme_tranche ALTER COLUMN name SET NOT NULL;
ALTER TABLE programme_tranche ADD CONSTRAINT programme_tranche_name_not_blank
    CHECK (btrim(name) <> '');

-- ── 6. The project → tranche link (from the programme-owned meta.tranche) ───────────────
ALTER TABLE project ADD COLUMN tranche_id uuid;

UPDATE project p
   SET tranche_id = t.id
  FROM programme_tranche t
 WHERE p.tranche_id IS NULL
   AND p.programme_id IS NOT NULL
   AND t.tenant_id = p.tenant_id
   AND t.programme_id = p.programme_id
   AND t.number = CASE
        WHEN (p.meta->>'tranche') ~ '^[0-9]+$' THEN (p.meta->>'tranche')::int
        ELSE NULL
      END;

ALTER TABLE project ADD CONSTRAINT project_tranche_fk
    FOREIGN KEY (tranche_id) REFERENCES programme_tranche (id);
CREATE INDEX project_tranche_idx ON project (tenant_id, programme_id, tranche_id);

-- Every backfill above ran with FORCE lifted; restore it before the new tables take traffic.
ALTER TABLE portfolio        FORCE ROW LEVEL SECURITY;
ALTER TABLE programme        FORCE ROW LEVEL SECURITY;
ALTER TABLE programme_tranche FORCE ROW LEVEL SECURITY;
ALTER TABLE project          FORCE ROW LEVEL SECURITY;

-- ── 7. RLS for the three new tables (after the backfill) ────────────────────────────────
ALTER TABLE value_stream ENABLE ROW LEVEL SECURITY;
ALTER TABLE value_stream FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON value_stream FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE team ENABLE ROW LEVEL SECURITY;
ALTER TABLE team FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON team FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE tranche_team ENABLE ROW LEVEL SECURITY;
ALTER TABLE tranche_team FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tranche_team FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 8. The defaults a prior-release writer relies on ───────────────────────────────────
-- A column DEFAULT cannot read NEW.tenant_id/portfolio_id or create the row it names, so the
-- compatibility floor is a BEFORE INSERT trigger (the 0124 pattern). The store still resolves
-- the value stream explicitly on every application path; this keeps raw writers working.
CREATE FUNCTION ensure_programme_default_value_stream() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.value_stream_id IS NULL THEN
        INSERT INTO value_stream (tenant_id, portfolio_id, key, name)
        VALUES (NEW.tenant_id, NEW.portfolio_id, 'default', 'Default value stream')
        ON CONFLICT (tenant_id, portfolio_id, key) DO NOTHING;

        SELECT id INTO NEW.value_stream_id
          FROM value_stream
         WHERE tenant_id = NEW.tenant_id
           AND portfolio_id = NEW.portfolio_id
           AND key = 'default';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER programme_default_value_stream
    BEFORE INSERT ON programme
    FOR EACH ROW EXECUTE FUNCTION ensure_programme_default_value_stream();

CREATE FUNCTION ensure_tranche_name() RETURNS trigger
LANGUAGE plpgsql
AS $$
BEGIN
    IF NEW.name IS NULL OR btrim(NEW.name) = '' THEN
        NEW.name := 'Tranche ' || NEW.number;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER programme_tranche_default_name
    BEFORE INSERT ON programme_tranche
    FOR EACH ROW EXECUTE FUNCTION ensure_tranche_name();

-- ── 9. The position scopes ─────────────────────────────────────────────────────────────
ALTER TABLE position ADD COLUMN value_stream_id uuid;
ALTER TABLE position ADD COLUMN tranche_id uuid;
ALTER TABLE position ADD COLUMN team_id uuid;
ALTER TABLE position ADD CONSTRAINT position_value_stream_fk
    FOREIGN KEY (value_stream_id) REFERENCES value_stream (id) ON DELETE RESTRICT;
ALTER TABLE position ADD CONSTRAINT position_tranche_fk
    FOREIGN KEY (tranche_id) REFERENCES programme_tranche (id) ON DELETE RESTRICT;
ALTER TABLE position ADD CONSTRAINT position_team_fk
    FOREIGN KEY (team_id) REFERENCES team (id) ON DELETE RESTRICT;

ALTER TABLE position DROP CONSTRAINT position_scope_kind_check;
ALTER TABLE position ADD CONSTRAINT position_scope_kind_check CHECK (
    scope_kind IN ('tenant', 'department', 'portfolio', 'value_stream', 'programme',
                   'tranche', 'project', 'team', 'work_package', 'capability')
);

ALTER TABLE position DROP CONSTRAINT position_scope;
ALTER TABLE position ADD CONSTRAINT position_scope CHECK (
    (scope_kind = 'tenant'
        AND portfolio_id IS NULL AND value_stream_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND tranche_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'department'
        AND department_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND programme_id IS NULL AND tranche_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'portfolio'
        AND portfolio_id IS NOT NULL AND value_stream_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND tranche_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'value_stream'
        AND value_stream_id IS NOT NULL AND portfolio_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND tranche_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'programme'
        AND programme_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND tranche_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'tranche'
        AND tranche_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND programme_id IS NULL AND project_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'project'
        AND project_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND programme_id IS NULL AND tranche_id IS NULL
        AND team_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'team'
        AND team_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND programme_id IS NULL AND tranche_id IS NULL
        AND project_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'work_package'
        AND work_package_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND programme_id IS NULL AND tranche_id IS NULL
        AND project_id IS NULL AND team_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'capability'
        AND capability_id IS NOT NULL AND portfolio_id IS NULL AND value_stream_id IS NULL
        AND department_id IS NULL AND programme_id IS NULL AND tranche_id IS NULL
        AND project_id IS NULL AND team_id IS NULL AND work_package_id IS NULL)
);

DROP INDEX uq_position;
CREATE UNIQUE INDEX uq_position ON position
    (tenant_id, chain, scope_kind, portfolio_id, value_stream_id, department_id, programme_id,
     tranche_id, project_id, team_id, work_package_id, capability_id, job_id,
     parent_position_id) NULLS NOT DISTINCT;
