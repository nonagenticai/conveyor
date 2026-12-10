-- 0161 — storyboard branches and three-way merges (conveyor#1953, gap U5).
--
-- A branch is a board copied into a hidden child project, with a base version and a live head.
-- The storyboard version family (0154) is linear per key: a fork creates a NEW key in the child
-- project, so the root's one-draft/one-approved invariants are untouched, and the branch carries
-- its own draft. A merge never mutates an approved row: it copy-forwards a new draft of the
-- target and records the base, the source and the conflicting panels.
--
-- Panel identity across a copy is positional — (scene.position, panel.position) — because
-- restore/fork copy rows with new ids; shot_number is carried for the human reader, not as the key.

ALTER TABLE project ADD COLUMN parent_project_id uuid REFERENCES project (id);
ALTER TABLE project ADD COLUMN hidden boolean NOT NULL DEFAULT false;
CREATE INDEX project_hidden_idx ON project (tenant_id, hidden) WHERE hidden;

CREATE TABLE storyboard_branch (
    id                       uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                uuid NOT NULL DEFAULT app_current_tenant(),
    root_storyboard_id       uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    base_storyboard_id       uuid NOT NULL REFERENCES storyboard (id),
    head_storyboard_id       uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    child_project_id         uuid NOT NULL REFERENCES project (id),
    name                     text NOT NULL,
    hidden                   boolean NOT NULL DEFAULT true,
    merged_into_storyboard_id uuid REFERENCES storyboard (id),
    merged_at                timestamptz,
    created_by               text NOT NULL DEFAULT '',
    created_at               timestamptz NOT NULL DEFAULT now(),
    updated_at               timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_branch_tenant_root_name_key UNIQUE (tenant_id, root_storyboard_id, name),
    CONSTRAINT storyboard_branch_name_not_blank CHECK (btrim(name) <> '')
);
CREATE INDEX storyboard_branch_root_idx ON storyboard_branch (tenant_id, root_storyboard_id);

ALTER TABLE storyboard_branch ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_branch FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_branch FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_merge (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    branch_id            uuid NOT NULL REFERENCES storyboard_branch (id) ON DELETE CASCADE,
    base_storyboard_id   uuid NOT NULL REFERENCES storyboard (id),
    source_storyboard_id uuid NOT NULL REFERENCES storyboard (id),
    target_storyboard_id uuid NOT NULL REFERENCES storyboard (id),
    result_storyboard_id uuid NOT NULL REFERENCES storyboard (id),
    status               text NOT NULL CHECK (status IN ('merged', 'conflicted')),
    conflicting_panels   jsonb NOT NULL DEFAULT '[]'::jsonb,
    created_by           text NOT NULL DEFAULT '',
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_merge_conflicts_is_array CHECK (jsonb_typeof(conflicting_panels) = 'array')
);
CREATE INDEX storyboard_merge_branch_idx ON storyboard_merge (tenant_id, branch_id, created_at DESC);

ALTER TABLE storyboard_merge ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_merge FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_merge FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
