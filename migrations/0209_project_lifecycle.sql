-- 0209_project_lifecycle.sql — ordered child projects and project deliverables
-- (conveyor#2439).
--
-- Expand-only (migrations/README.md): `project.parent_project_id` already exists (0161);
-- this adds the sibling order for children and the project-attached deliverable table. The
-- earlier `deliverable` table (0008) was dropped in 0011 as unused; this is the new owner-scoped
-- record the project lifecycle actions write.

ALTER TABLE project
    ADD COLUMN child_position bigint NOT NULL DEFAULT 0;

CREATE TABLE project_deliverable (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    project_id  uuid NOT NULL,
    name        text NOT NULL,
    kind        text NOT NULL,
    status      text NOT NULL DEFAULT 'planned'
                CHECK (status IN ('planned', 'started', 'completed', 'cancelled')),
    description text NOT NULL DEFAULT '',
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT project_deliverable_project_fk FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT project_deliverable_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT project_deliverable_kind_not_blank CHECK (btrim(kind) <> '')
);
CREATE UNIQUE INDEX project_deliverable_project_name_key
    ON project_deliverable (tenant_id, project_id, lower(btrim(name)));
CREATE INDEX project_deliverable_project_idx
    ON project_deliverable (tenant_id, project_id, created_at, id);

ALTER TABLE project_deliverable ENABLE ROW LEVEL SECURITY;
ALTER TABLE project_deliverable FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON project_deliverable FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
