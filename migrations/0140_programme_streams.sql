-- 0140_programme_streams.sql — #1592 (T10, MSP/TOGAF deepening U3): programme streams and
-- explicit project stream/tranche membership.
--
-- The 2016 workshop guide's slide 21 draws a workstream × tranche matrix: a stream groups
-- related work over time, a tranche groups the work the programme reviews together, and a
-- project sits at one stream/tranche intersection. Until now the tranche was only a JSON key
-- (`project.meta.tranche`) and a stream had no row at all, so the matrix could not be read.
--
-- This migration adds the stream and the two membership histories. It deliberately does NOT
-- backfill from `meta.tranche`: assigning the seeded projects is a programme-manager data act,
-- so the matrix reports them unassigned until someone assigns them. `project_tranche_state_tx`
-- keeps reading `meta.tranche` as the declared state in the meantime.
--
-- Forward only: three new tables and their indexes; no existing row is rewritten.

CREATE TABLE programme_stream (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id  uuid NOT NULL,
    code          text NOT NULL,
    title         text NOT NULL,
    owner_job_id  uuid,
    retired_at    timestamptz,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT programme_stream_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT programme_stream_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id),
    CONSTRAINT programme_stream_owner_fk FOREIGN KEY (owner_job_id)
        REFERENCES job_catalogue (id),
    CONSTRAINT programme_stream_code_key UNIQUE (tenant_id, programme_id, code),
    CONSTRAINT programme_stream_code_not_blank CHECK (btrim(code) <> ''),
    CONSTRAINT programme_stream_title_not_blank CHECK (btrim(title) <> '')
);

CREATE INDEX programme_stream_programme_idx
    ON programme_stream (tenant_id, programme_id, retired_at, created_at DESC, id);

ALTER TABLE programme_stream ENABLE ROW LEVEL SECURITY;
ALTER TABLE programme_stream FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON programme_stream FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── project_stream_membership — one current stream per project, with history ─────────────
-- A project has at most one active (effective_to IS NULL) stream. A reassignment closes the
-- old row at the new row's start date, so the history survives the move.
CREATE TABLE project_stream_membership (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    project_id     uuid NOT NULL,
    stream_id      uuid NOT NULL,
    effective_from date NOT NULL DEFAULT current_date,
    effective_to   date,
    recorded_by    uuid,
    version        bigint NOT NULL DEFAULT 1,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT project_stream_membership_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT project_stream_membership_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id),
    CONSTRAINT project_stream_membership_stream_fk FOREIGN KEY (stream_id)
        REFERENCES programme_stream (id) ON DELETE CASCADE,
    CONSTRAINT project_stream_membership_recorded_by_fk FOREIGN KEY (recorded_by)
        REFERENCES app_user (id),
    CONSTRAINT project_stream_membership_dates CHECK (
        effective_to IS NULL OR effective_to >= effective_from
    )
);

CREATE UNIQUE INDEX project_stream_membership_active_key
    ON project_stream_membership (tenant_id, project_id) WHERE effective_to IS NULL;
CREATE INDEX project_stream_membership_stream_idx
    ON project_stream_membership (tenant_id, stream_id) WHERE effective_to IS NULL;

ALTER TABLE project_stream_membership ENABLE ROW LEVEL SECURITY;
ALTER TABLE project_stream_membership FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON project_stream_membership FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── project_tranche_membership — one current tranche per project, with history ───────────
CREATE TABLE project_tranche_membership (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    project_id     uuid NOT NULL,
    tranche_id     uuid NOT NULL,
    effective_from date NOT NULL DEFAULT current_date,
    effective_to   date,
    recorded_by    uuid,
    version        bigint NOT NULL DEFAULT 1,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT project_tranche_membership_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT project_tranche_membership_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id),
    CONSTRAINT project_tranche_membership_tranche_fk FOREIGN KEY (tranche_id)
        REFERENCES programme_tranche (id) ON DELETE CASCADE,
    CONSTRAINT project_tranche_membership_recorded_by_fk FOREIGN KEY (recorded_by)
        REFERENCES app_user (id),
    CONSTRAINT project_tranche_membership_dates CHECK (
        effective_to IS NULL OR effective_to >= effective_from
    )
);

CREATE UNIQUE INDEX project_tranche_membership_active_key
    ON project_tranche_membership (tenant_id, project_id) WHERE effective_to IS NULL;
CREATE INDEX project_tranche_membership_tranche_idx
    ON project_tranche_membership (tenant_id, tranche_id) WHERE effective_to IS NULL;

ALTER TABLE project_tranche_membership ENABLE ROW LEVEL SECURITY;
ALTER TABLE project_tranche_membership FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON project_tranche_membership FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
