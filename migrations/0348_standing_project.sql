-- 0348_standing_project.sql — conveyor#4597: the standing-project declaration.
--
-- Forward only: never edited after this unit closes (migrations/README.md). Expand-only: one new
-- table, nothing altered, so the prior release runs unchanged against this schema and an
-- application-only rollback is admitted (`backward_compatible = true`).
--
-- A standing project is one the tenant means to run on, so it never closes. The tranche exit gate
-- (`tranche_exit_gate_tx`) judges a project declared here on its delivered work packages instead
-- of on its closure; a project with no active row is judged on its closure. The declaration is a
-- tenant fact, never a project key in the engine.
--
-- `tranches.standing_project_set` is the only writer. Both approvals are kept on the row: the one
-- that declared the project and the one that retired the declaration. A row is never deleted or
-- replaced: retiring it keeps it readable, and declaring the project again writes a new row.
--
-- `ongoing_nodes` are the open work packages the approver accepted as running on, and
-- `open_nodes` the other open work packages the approver was shown; both are `[{id, title}]`.

CREATE TABLE programme_standing_declaration (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id        uuid NOT NULL,
    project_id          uuid NOT NULL,
    status              text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    reason              text NOT NULL,
    ongoing_nodes       jsonb NOT NULL DEFAULT '[]'::jsonb,
    open_nodes          jsonb NOT NULL DEFAULT '[]'::jsonb,
    approval_id         uuid NOT NULL,
    declared_by         uuid NOT NULL,
    declared_at         timestamptz NOT NULL DEFAULT clock_timestamp(),
    retired_reason      text,
    retired_approval_id uuid,
    retired_by          uuid,
    retired_at          timestamptz,
    version             bigint NOT NULL DEFAULT 1,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT programme_standing_declaration_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT programme_standing_declaration_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id),
    CONSTRAINT programme_standing_declaration_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id),
    CONSTRAINT programme_standing_declaration_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT programme_standing_declaration_declared_by_fk FOREIGN KEY (declared_by)
        REFERENCES app_user (id),
    CONSTRAINT programme_standing_declaration_retired_approval_fk
        FOREIGN KEY (retired_approval_id) REFERENCES approval (id),
    CONSTRAINT programme_standing_declaration_retired_by_fk FOREIGN KEY (retired_by)
        REFERENCES app_user (id),
    CONSTRAINT programme_standing_declaration_reason_not_blank CHECK (btrim(reason) <> ''),
    CONSTRAINT programme_standing_declaration_nodes_are_arrays CHECK (
        jsonb_typeof(ongoing_nodes) = 'array' AND jsonb_typeof(open_nodes) = 'array'
    ),
    CONSTRAINT programme_standing_declaration_retirement_complete CHECK (
        (status = 'active' AND retired_reason IS NULL AND retired_approval_id IS NULL
             AND retired_by IS NULL AND retired_at IS NULL)
        OR (status = 'retired' AND btrim(coalesce(retired_reason, '')) <> ''
             AND retired_approval_id IS NOT NULL AND retired_by IS NOT NULL
             AND retired_at IS NOT NULL)
    )
);
-- One active declaration per project; the retired ones stay beside it as history.
CREATE UNIQUE INDEX programme_standing_declaration_active_key
    ON programme_standing_declaration (tenant_id, project_id) WHERE status = 'active';
-- An approval is used once: a retired declaration cannot be set again on its old approval.
CREATE UNIQUE INDEX programme_standing_declaration_approval_key
    ON programme_standing_declaration (tenant_id, approval_id);
CREATE UNIQUE INDEX programme_standing_declaration_retired_approval_key
    ON programme_standing_declaration (tenant_id, retired_approval_id)
    WHERE retired_approval_id IS NOT NULL;
CREATE INDEX programme_standing_declaration_programme_idx
    ON programme_standing_declaration (tenant_id, programme_id, project_id);

ALTER TABLE programme_standing_declaration ENABLE ROW LEVEL SECURITY;
ALTER TABLE programme_standing_declaration FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON programme_standing_declaration FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
