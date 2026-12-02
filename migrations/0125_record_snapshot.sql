-- 0125_record_snapshot.sql — #1212: the served standards record's event-driven snapshot.
-- Renumbered above #1257's 0124_portfolio_default.sql at the integration merge.
--
-- The record is no longer served from a GitHub ref behind a 30 s cache: a record-changing
-- mutation bumps `record_state.version` and writes one `record_refresh` row in the caller's
-- transaction (the durable event), and the worker writes `record_snapshot` rows. The route reads
-- the newest snapshot. The `record-live` ref stays the static/offline export, never the live
-- route's source.
--
-- Forward only: new tables and indexes; no existing row changes.
--
-- Every table is ENABLE/FORCE RLS with tenant_isolation on app_current_tenant().

CREATE TABLE record_snapshot (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    version      bigint NOT NULL,
    source_sha   text,
    generated_at timestamptz NOT NULL DEFAULT now(),
    json         text NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT record_snapshot_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT record_snapshot_tenant_version_key UNIQUE (tenant_id, version)
);

CREATE INDEX ix_record_snapshot_latest ON record_snapshot (tenant_id, version DESC, id DESC);

CREATE TABLE record_state (
    tenant_id           uuid PRIMARY KEY DEFAULT app_current_tenant(),
    version             bigint NOT NULL DEFAULT 0,
    current_snapshot_id uuid,
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT record_state_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT record_state_snapshot_fk FOREIGN KEY (current_snapshot_id)
        REFERENCES record_snapshot (id) ON DELETE SET NULL
);

CREATE TABLE record_refresh (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    version      bigint NOT NULL,
    requested_at timestamptz NOT NULL DEFAULT now(),
    claimed_at   timestamptz,
    completed_at timestamptz,
    error        text,
    CONSTRAINT record_refresh_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT record_refresh_tenant_version_key UNIQUE (tenant_id, version)
);

CREATE INDEX ix_record_refresh_pending ON record_refresh (tenant_id, requested_at)
    WHERE completed_at IS NULL;

ALTER TABLE record_snapshot ENABLE ROW LEVEL SECURITY;
ALTER TABLE record_snapshot FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON record_snapshot FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE record_state ENABLE ROW LEVEL SECURITY;
ALTER TABLE record_state FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON record_state FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE record_refresh ENABLE ROW LEVEL SECURITY;
ALTER TABLE record_refresh FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON record_refresh FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
