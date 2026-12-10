-- 0123_portfolio_hierarchy.sql — the first-class portfolio (D78, owner 2026-12-02; renumbered
-- above #1169's 0122 collaboration migration at this merge).
--
-- Expand-only. A tenant runs one or more portfolios; a programme and a project each carry a
-- `portfolio_id`; a solo project is a project with a `portfolio_id` and no `programme_id`.
-- Every existing row backfills to one `default` portfolio per tenant. The position scope gains
-- the `portfolio` kind so a seat can serve a portfolio. Nothing is dropped or renamed.
--
-- The backfill runs with FORCE lifted for the owner-run migration only: the tables carry FORCE
-- ROW LEVEL SECURITY, and the migration has no tenant setting to satisfy the policy (the same
-- pattern as 0117's seeded artefact types).

-- ── 1. The portfolio row ────────────────────────────────────────────────────────────────
CREATE TABLE portfolio (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    key           text NOT NULL,
    name          text NOT NULL,
    status        text NOT NULL DEFAULT 'active',
    owner_user_id uuid,
    meta          jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT portfolio_tenant_key_key UNIQUE (tenant_id, key),
    CONSTRAINT portfolio_tenant_name_key UNIQUE (tenant_id, name),
    CONSTRAINT portfolio_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT portfolio_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT portfolio_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id)
);
CREATE INDEX portfolio_status_idx ON portfolio (tenant_id, status, updated_at DESC, id);

-- ── 2. The membership columns, nullable until the backfill ─────────────────────────────
ALTER TABLE programme ADD COLUMN portfolio_id uuid;
ALTER TABLE project   ADD COLUMN portfolio_id uuid;

-- ── 3. The backfill ────────────────────────────────────────────────────────────────────
ALTER TABLE portfolio NO FORCE ROW LEVEL SECURITY;
ALTER TABLE programme NO FORCE ROW LEVEL SECURITY;
ALTER TABLE project   NO FORCE ROW LEVEL SECURITY;

INSERT INTO portfolio (tenant_id, key, name, status)
SELECT t.id, 'default', 'Default portfolio', 'active'
  FROM tenant t
ON CONFLICT DO NOTHING;

UPDATE programme p
   SET portfolio_id = pf.id
  FROM portfolio pf
 WHERE pf.tenant_id = p.tenant_id
   AND pf.key = 'default'
   AND p.portfolio_id IS NULL;

UPDATE project p
   SET portfolio_id = COALESCE(
        (SELECT pr.portfolio_id
           FROM programme pr
          WHERE pr.id = p.programme_id
            AND pr.tenant_id = p.tenant_id),
        (SELECT pf.id
           FROM portfolio pf
          WHERE pf.tenant_id = p.tenant_id
            AND pf.key = 'default'))
 WHERE p.portfolio_id IS NULL;

ALTER TABLE portfolio FORCE ROW LEVEL SECURITY;
ALTER TABLE programme FORCE ROW LEVEL SECURITY;
ALTER TABLE project   FORCE ROW LEVEL SECURITY;

ALTER TABLE programme ALTER COLUMN portfolio_id SET NOT NULL;
ALTER TABLE project   ALTER COLUMN portfolio_id SET NOT NULL;

ALTER TABLE programme ADD CONSTRAINT programme_portfolio_fk
    FOREIGN KEY (portfolio_id) REFERENCES portfolio (id);
ALTER TABLE project ADD CONSTRAINT project_portfolio_fk
    FOREIGN KEY (portfolio_id) REFERENCES portfolio (id);
CREATE INDEX programme_portfolio_idx ON programme (tenant_id, portfolio_id);
CREATE INDEX project_portfolio_idx ON project (tenant_id, portfolio_id);

-- ── 4. RLS for the new table ───────────────────────────────────────────────────────────
ALTER TABLE portfolio ENABLE ROW LEVEL SECURITY;
ALTER TABLE portfolio FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON portfolio FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 5. The portfolio position scope ────────────────────────────────────────────────────
ALTER TABLE position ADD COLUMN portfolio_id uuid;
ALTER TABLE position ADD CONSTRAINT position_portfolio_fk
    FOREIGN KEY (portfolio_id) REFERENCES portfolio (id) ON DELETE RESTRICT;

ALTER TABLE position DROP CONSTRAINT position_scope_kind_check;
ALTER TABLE position ADD CONSTRAINT position_scope_kind_check CHECK (
    scope_kind IN ('tenant', 'department', 'portfolio', 'programme', 'project',
                   'work_package', 'capability')
);

ALTER TABLE position DROP CONSTRAINT position_scope;
ALTER TABLE position ADD CONSTRAINT position_scope CHECK (
    (scope_kind = 'tenant'
        AND portfolio_id IS NULL AND department_id IS NULL AND programme_id IS NULL
        AND project_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'department'
        AND department_id IS NOT NULL AND portfolio_id IS NULL AND programme_id IS NULL
        AND project_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'portfolio'
        AND portfolio_id IS NOT NULL AND department_id IS NULL AND programme_id IS NULL
        AND project_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'programme'
        AND programme_id IS NOT NULL AND portfolio_id IS NULL AND department_id IS NULL
        AND project_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'project'
        AND project_id IS NOT NULL AND portfolio_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND work_package_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'work_package'
        AND work_package_id IS NOT NULL AND portfolio_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND project_id IS NULL AND capability_id IS NULL)
    OR (scope_kind = 'capability'
        AND capability_id IS NOT NULL AND portfolio_id IS NULL AND department_id IS NULL
        AND programme_id IS NULL AND project_id IS NULL AND work_package_id IS NULL)
);

DROP INDEX uq_position;
CREATE UNIQUE INDEX uq_position ON position
    (tenant_id, chain, scope_kind, portfolio_id, department_id, programme_id, project_id,
     work_package_id, capability_id, job_id, parent_position_id) NULLS NOT DISTINCT;
