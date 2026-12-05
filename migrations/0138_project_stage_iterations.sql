-- 0138_project_stage_iterations.sql — #1593 (T9, MSP/TOGAF deepening U4): one vocabulary for the
-- programme stage, and architecture iterations whose focus per artefact type can never weaken a
-- mandatory gate.
--
-- The word "plateau" meant two incompatible things: `project.meta.plateau` carried the programme
-- stage (delivery / capability / definition) as free text, while `architecture_artifact.plateau`
-- is CHECK-constrained to the architecture plateau (psa / hld / sd). This migration moves the
-- stage to its own column, `project.programme_stage`, under a CHECK, and removes the key from
-- the meta. The increment lives in `meta.track` (v1 / v2 / …) and is deliberately untouched.
--
-- The guide's slide 22 asks which architecture activities receive attention in each iteration:
-- core (primary), light (secondary) or informal (outside the stated focus). The two new tables
-- carry that matrix. `artifact_type.mandatory` is unchanged, and the focus is an additional
-- tailoring layer: the action refuses `informal` on a mandatory type, and the existing
-- mandatory-set phase gate is not touched here.
--
-- Forward only. The stage backfill copies only the three known values; any other value stays in
-- `meta.plateau` and is reported, never mapped. No row is otherwise rewritten.

ALTER TABLE project ADD COLUMN programme_stage text
    CHECK (programme_stage IS NULL OR programme_stage IN
           ('definition', 'capability', 'delivery'));

UPDATE project
   SET programme_stage = meta->>'plateau'
 WHERE programme_stage IS NULL
   AND meta->>'plateau' IN ('definition', 'capability', 'delivery');

UPDATE project
   SET meta = meta - 'plateau'
 WHERE meta->>'plateau' IN ('definition', 'capability', 'delivery');

-- ── architecture_iteration — the guide's development / transition / governance rounds ────
CREATE TABLE architecture_iteration (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    project_id  uuid NOT NULL,
    kind        text NOT NULL
                CHECK (kind IN ('development', 'transition', 'governance')),
    ordinal     int NOT NULL CHECK (ordinal >= 1),
    title       text NOT NULL DEFAULT '',
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT architecture_iteration_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT architecture_iteration_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id),
    CONSTRAINT architecture_iteration_key UNIQUE (tenant_id, project_id, kind, ordinal)
);

CREATE INDEX architecture_iteration_project_idx
    ON architecture_iteration (tenant_id, project_id, kind, ordinal);

ALTER TABLE architecture_iteration ENABLE ROW LEVEL SECURITY;
ALTER TABLE architecture_iteration FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON architecture_iteration FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── architecture_iteration_focus — one focus per artefact type and iteration ─────────────
-- An absent row is a blank cell; the read reports it as null rather than inventing a level.
CREATE TABLE architecture_iteration_focus (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    iteration_id     uuid NOT NULL,
    artifact_type_id uuid NOT NULL,
    focus            text NOT NULL
                     CHECK (focus IN ('core', 'light', 'informal')),
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT architecture_iteration_focus_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT architecture_iteration_focus_iteration_fk FOREIGN KEY (iteration_id)
        REFERENCES architecture_iteration (id) ON DELETE CASCADE,
    CONSTRAINT architecture_iteration_focus_type_fk FOREIGN KEY (artifact_type_id)
        REFERENCES artifact_type (id),
    CONSTRAINT architecture_iteration_focus_key UNIQUE
        (tenant_id, iteration_id, artifact_type_id)
);

ALTER TABLE architecture_iteration_focus ENABLE ROW LEVEL SECURITY;
ALTER TABLE architecture_iteration_focus FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON architecture_iteration_focus FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
