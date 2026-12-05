-- 0134_programme_streams.sql — programme streams, project stream/tranche membership and the
-- stream × tranche matrix (T10; SPEC_V2 §8.3, D62; issue #1592).
--
-- A programme's delivery is organised by streams (a coherent line of work) across tranches.
-- Until this migration that organisation lived only in a tranche's prose entry/exit criteria,
-- so the matrix could not be read from the record. These three tables make it rows:
--
--   * programme_stream           — the stream itself, with a stable code and an owning job;
--   * project_stream_membership  — a project's membership of a stream, with history;
--   * project_tranche_membership — a project's membership of a tranche, with history.
--
-- Membership is historically many-to-many: a partial unique index keeps one ACTIVE row per
-- (project, stream/tranche), while a closed membership (left_on set) stays as history.
--
-- Forward only (CONTRACT §2).

CREATE TABLE programme_stream (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id uuid NOT NULL,
    code         text NOT NULL,
    title        text NOT NULL,
    owner_job_id uuid NOT NULL,
    status       text NOT NULL DEFAULT 'active'
                 CHECK (status IN ('active', 'retired')),
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT programme_stream_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT programme_stream_programme_fk
        FOREIGN KEY (programme_id) REFERENCES programme (id),
    CONSTRAINT programme_stream_owner_fk
        FOREIGN KEY (owner_job_id) REFERENCES job_catalogue (id),
    CONSTRAINT programme_stream_code_key UNIQUE (tenant_id, programme_id, code),
    CONSTRAINT programme_stream_code_not_blank CHECK (btrim(code) <> ''),
    CONSTRAINT programme_stream_title_not_blank CHECK (btrim(title) <> '')
);
CREATE INDEX programme_stream_programme_idx
    ON programme_stream (tenant_id, programme_id, status);

ALTER TABLE programme_stream ENABLE ROW LEVEL SECURITY;
ALTER TABLE programme_stream FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON programme_stream FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE project_stream_membership (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    project_id uuid NOT NULL,
    stream_id  uuid NOT NULL,
    joined_on  date NOT NULL DEFAULT current_date,
    left_on    date,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT project_stream_membership_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT project_stream_membership_project_fk
        FOREIGN KEY (project_id) REFERENCES project (id) ON DELETE CASCADE,
    CONSTRAINT project_stream_membership_stream_fk
        FOREIGN KEY (stream_id) REFERENCES programme_stream (id) ON DELETE CASCADE,
    CONSTRAINT project_stream_membership_dates CHECK (left_on IS NULL OR left_on >= joined_on)
);
CREATE UNIQUE INDEX project_stream_membership_active_key
    ON project_stream_membership (tenant_id, project_id, stream_id) WHERE left_on IS NULL;
CREATE INDEX project_stream_membership_stream_idx
    ON project_stream_membership (tenant_id, stream_id) WHERE left_on IS NULL;

ALTER TABLE project_stream_membership ENABLE ROW LEVEL SECURITY;
ALTER TABLE project_stream_membership FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON project_stream_membership FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE project_tranche_membership (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    project_id uuid NOT NULL,
    tranche_id uuid NOT NULL,
    joined_on  date NOT NULL DEFAULT current_date,
    left_on    date,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT project_tranche_membership_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT project_tranche_membership_project_fk
        FOREIGN KEY (project_id) REFERENCES project (id) ON DELETE CASCADE,
    CONSTRAINT project_tranche_membership_tranche_fk
        FOREIGN KEY (tranche_id) REFERENCES programme_tranche (id) ON DELETE CASCADE,
    CONSTRAINT project_tranche_membership_dates CHECK (left_on IS NULL OR left_on >= joined_on)
);
CREATE UNIQUE INDEX project_tranche_membership_active_key
    ON project_tranche_membership (tenant_id, project_id, tranche_id) WHERE left_on IS NULL;
CREATE INDEX project_tranche_membership_tranche_idx
    ON project_tranche_membership (tenant_id, tranche_id) WHERE left_on IS NULL;

ALTER TABLE project_tranche_membership ENABLE ROW LEVEL SECURITY;
ALTER TABLE project_tranche_membership FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON project_tranche_membership FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
