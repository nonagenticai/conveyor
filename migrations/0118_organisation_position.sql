-- 0118_organisation_position.sql — T20 U1: the position graph, the chain of command and its
-- refusals (SPEC_V2 §4.7; docs/plans/T20-org-charts-and-chain-of-command.md §4, §8 U1; issue
-- #1130).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- A position is a seat, not a person (§4.7): one command edge (`parent_position_id`), one scope
-- (none for the tenant seat; exactly one of the five typed FKs otherwise, the
-- `organisation_layer` pattern of 0074), an optional holder (`holder_user_id` NULL = vacant), an
-- optional job and binding. The **line chain** is tenant → department → job; the **change chain**
-- is portfolio (the tenant-scoped seat) → programme → project → work package. The change chain
-- has no `portfolio` scope_kind in §4.7's enum: the tenant row IS the portfolio, and the
-- programme seat is its first child.
--
-- One graph, one read: `chain_of_command` is the only ancestry read, a recursion over
-- `parent_position_id`. Every chart is a projection of these rows, so no chart can drift.
--
-- `position_authority` withholds or grants one decision class on one action for one seat.
-- `position_delegation` moves an authority to a user and lapses on its own `ends_at` — a lapsed
-- row is ignored by the resolver, never swept.
--
-- `decision_class` / `authority_class` are open text here: §4.7 names the columns but does not
-- enumerate their values, and a closed CHECK would gate every new class on a forward migration.
-- U2's resolver owns the vocabulary.
--
-- `tenant_id` is carried on all three tables even though §4's sketch omits it on the two child
-- tables: the plan's own "every table is FORCE RLS with tenant_isolation" rule needs a tenant
-- predicate without a join into `position`.
--
-- The scope FKs are validated in the store as well as by the FK, because an FK bypasses RLS: a
-- caller naming another tenant's programme would otherwise insert a row pointing at it. The
-- work-package scope names a `wbs_node` row of kind `work_package`; the FK can only guarantee
-- the row, so the store checks the kind.

CREATE TABLE position (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    chain              text NOT NULL
                       CHECK (chain IN ('line', 'change')),
    scope_kind         text NOT NULL
                       CHECK (scope_kind IN ('tenant', 'department', 'programme', 'project',
                                             'work_package', 'capability')),
    department_id      uuid,
    programme_id       uuid,
    project_id         uuid,
    work_package_id    uuid,
    capability_id      uuid,
    job_id             uuid,
    parent_position_id uuid,
    holder_user_id     uuid,
    binding_id         uuid,
    title              text NOT NULL,
    status             text NOT NULL DEFAULT 'open'
                       CHECK (status IN ('open', 'active', 'closed')),
    meta               jsonb NOT NULL DEFAULT '{}'::jsonb,
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT position_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT position_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT position_department_fk FOREIGN KEY (department_id)
        REFERENCES department (id) ON DELETE RESTRICT,
    CONSTRAINT position_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id) ON DELETE RESTRICT,
    CONSTRAINT position_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id) ON DELETE RESTRICT,
    CONSTRAINT position_work_package_fk FOREIGN KEY (work_package_id)
        REFERENCES wbs_node (id) ON DELETE RESTRICT,
    CONSTRAINT position_capability_fk FOREIGN KEY (capability_id)
        REFERENCES capability (id) ON DELETE RESTRICT,
    CONSTRAINT position_job_fk FOREIGN KEY (job_id)
        REFERENCES job_catalogue (id) ON DELETE RESTRICT,
    CONSTRAINT position_parent_fk FOREIGN KEY (parent_position_id)
        REFERENCES position (id) ON DELETE RESTRICT,
    CONSTRAINT position_holder_fk FOREIGN KEY (holder_user_id)
        REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT position_binding_fk FOREIGN KEY (binding_id)
        REFERENCES job_binding (id) ON DELETE SET NULL,
    -- A tenant seat has NO scope row; every other seat has exactly the one its kind names.
    CONSTRAINT position_scope CHECK (
        (scope_kind = 'tenant'
            AND department_id IS NULL AND programme_id IS NULL AND project_id IS NULL
            AND work_package_id IS NULL AND capability_id IS NULL)
        OR (scope_kind = 'department'
            AND department_id IS NOT NULL AND programme_id IS NULL AND project_id IS NULL
            AND work_package_id IS NULL AND capability_id IS NULL)
        OR (scope_kind = 'programme'
            AND department_id IS NULL AND programme_id IS NOT NULL AND project_id IS NULL
            AND work_package_id IS NULL AND capability_id IS NULL)
        OR (scope_kind = 'project'
            AND department_id IS NULL AND programme_id IS NULL AND project_id IS NOT NULL
            AND work_package_id IS NULL AND capability_id IS NULL)
        OR (scope_kind = 'work_package'
            AND department_id IS NULL AND programme_id IS NULL AND project_id IS NULL
            AND work_package_id IS NOT NULL AND capability_id IS NULL)
        OR (scope_kind = 'capability'
            AND department_id IS NULL AND programme_id IS NULL AND project_id IS NULL
            AND work_package_id IS NULL AND capability_id IS NOT NULL)
    ),
    CONSTRAINT position_not_its_own_parent CHECK (parent_position_id IS DISTINCT FROM id)
);

-- One row per (tenant, chain, scope row, job, parent). NULLS NOT DISTINCT is what makes two
-- identical root seats collide instead of every all-null parent being "different".
CREATE UNIQUE INDEX uq_position ON position
    (tenant_id, chain, scope_kind, department_id, programme_id, project_id, work_package_id,
     capability_id, job_id, parent_position_id) NULLS NOT DISTINCT;
CREATE INDEX ix_position_parent ON position (tenant_id, parent_position_id)
    WHERE parent_position_id IS NOT NULL;
CREATE INDEX ix_position_holder ON position (tenant_id, holder_user_id)
    WHERE holder_user_id IS NOT NULL;
CREATE INDEX ix_position_status ON position (tenant_id, chain, status);

CREATE TABLE position_authority (
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    position_id    uuid NOT NULL,
    action         text NOT NULL
                   CHECK (action ~ '^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$'),
    decision_class text NOT NULL CHECK (btrim(decision_class) <> ''),
    allowed        boolean NOT NULL,
    max_effect     text,
    updated_by     uuid NOT NULL,
    updated_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (position_id, action, decision_class),
    CONSTRAINT position_authority_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT position_authority_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE CASCADE,
    CONSTRAINT position_authority_updated_by_fk FOREIGN KEY (updated_by)
        REFERENCES app_user (id) ON DELETE RESTRICT
);

CREATE TABLE position_delegation (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    position_id     uuid NOT NULL,
    from_user_id    uuid NOT NULL,
    to_user_id      uuid NOT NULL,
    authority_class text NOT NULL CHECK (btrim(authority_class) <> ''),
    starts_at       timestamptz NOT NULL DEFAULT now(),
    ends_at         timestamptz NOT NULL,
    revoked_at      timestamptz,
    created_at      timestamptz NOT NULL DEFAULT now(),
    -- A delegation is never permanent (T20 §10): it carries its end, and the resolver ignores
    -- a lapsed row instead of a sweep deleting it.
    CONSTRAINT position_delegation_window CHECK (ends_at > starts_at),
    CONSTRAINT position_delegation_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT position_delegation_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE CASCADE,
    CONSTRAINT position_delegation_from_fk FOREIGN KEY (from_user_id)
        REFERENCES app_user (id) ON DELETE CASCADE,
    CONSTRAINT position_delegation_to_fk FOREIGN KEY (to_user_id)
        REFERENCES app_user (id) ON DELETE CASCADE
);

CREATE INDEX ix_position_delegation_live ON position_delegation
    (tenant_id, position_id, authority_class, to_user_id)
    WHERE revoked_at IS NULL;

-- The one ancestry read. `security_invoker = true` keeps the caller's RLS on `position`; the
-- tenant predicate is carried inside the recursion so a join can never cross tenants.
CREATE VIEW chain_of_command
    WITH (security_invoker = true)
AS
WITH RECURSIVE chain AS (
    SELECT p.id AS position_id, p.id AS ancestor_id, 0 AS depth, p.tenant_id
      FROM position p
    UNION ALL
    SELECT c.position_id, p.parent_position_id, c.depth + 1, c.tenant_id
      FROM chain c
      JOIN position p ON p.id = c.ancestor_id AND p.tenant_id = c.tenant_id
     WHERE p.parent_position_id IS NOT NULL
)
SELECT position_id, ancestor_id, depth
  FROM chain
 WHERE tenant_id = app_current_tenant();

ALTER TABLE position ENABLE ROW LEVEL SECURITY;
ALTER TABLE position FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON position FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE position_authority ENABLE ROW LEVEL SECURITY;
ALTER TABLE position_authority FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON position_authority FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE position_delegation ENABLE ROW LEVEL SECURITY;
ALTER TABLE position_delegation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON position_delegation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
