-- 0133_record_page.sql — #1567 (T13): the rendered standards pages of a record version, served
-- before the baked pack. Renumbered above main's 0131/0132 at the 2026-12-05 integration merge.
--
-- The record publish renders every artefact page (`generate-standards.py --html-out`); the
-- record worker stores the bytes under (tenant, version, path) in the SAME transaction as the
-- `record_snapshot` row, so a published record and its pages are one atomic fact. The route
-- reads the page at the newest snapshot's version and falls back to the static pack when this
-- table carries none, which is what makes a record publish — not an image deploy — change a
-- served page body.
--
-- Pages are kept with their record version (the open question's default: keep all for now).
-- The table deliberately carries no FK to `record_snapshot`: snapshot retention keeps the
-- newest two versions only, while the pages are retained for every version.
--
-- Forward only: new table and index; no existing row changes.

CREATE TABLE record_page (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    version    bigint NOT NULL,
    path       text NOT NULL,
    content    bytea NOT NULL,
    sha256     text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT record_page_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT record_page_tenant_version_path_key UNIQUE (tenant_id, version, path)
);

-- The route's lookup: one exact path at the newest record version.
CREATE INDEX ix_record_page_path_version ON record_page (tenant_id, path, version DESC);

ALTER TABLE record_page ENABLE ROW LEVEL SECURITY;
ALTER TABLE record_page FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON record_page FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
