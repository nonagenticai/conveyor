-- 0201 — storyboard authoring: board-scoped assets, panel images, snapshots and event feeds
-- (#2433).
--
-- P3: an asset is scoped to its owning board — the version family keyed by `storyboard.key`.
-- A pre-0174 asset keeps the empty scope (`''`), which stays resolvable by name for the boards
-- that already reference it, so the change is additive to live data. Every asset written from
-- now on carries the board key, and only that board may list, update or delete it.
--
-- P2: a panel's generated image is a row carrying the producing job id and the stored document.
-- A panel keeps its whole generation history; reads return the newest image.
--
-- P4: a snapshot is a named, self-contained JSONB copy of one board's scenes and panels (with
-- their voice-over lines and panel images), taken from a version and restorable into a later
-- draft of the same key. The event feed is an append-only trail of panel and scene edits; every
-- row carries the board version that produced it and stays readable across later versions of the
-- same key.

ALTER TABLE storyboard_asset ADD COLUMN storyboard_key text NOT NULL DEFAULT '';
ALTER TABLE storyboard_asset DROP CONSTRAINT storyboard_asset_tenant_kind_key_key;
CREATE UNIQUE INDEX storyboard_asset_scope_key
    ON storyboard_asset (tenant_id, storyboard_key, kind, key);
CREATE INDEX storyboard_asset_scope_idx
    ON storyboard_asset (tenant_id, storyboard_key, kind);

CREATE TABLE storyboard_panel_image (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    storyboard_id uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    panel_id      uuid NOT NULL REFERENCES storyboard_panel (id) ON DELETE CASCADE,
    -- The generation that produced this image; minted by the action that queued/ran it.
    job_id        uuid NOT NULL,
    -- The stored PNG. Documents are soft-deleted, so the reference outlives a document's
    -- status change; a hard-delete would clear the reference rather than strand the panel.
    document_id   uuid REFERENCES document (id) ON DELETE SET NULL,
    prompt        text NOT NULL DEFAULT '',
    content_type  text NOT NULL DEFAULT 'image/png',
    created_by    text NOT NULL DEFAULT '',
    created_at    timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX storyboard_panel_image_panel_idx
    ON storyboard_panel_image (tenant_id, panel_id, created_at DESC);

ALTER TABLE storyboard_panel_image ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_panel_image FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_panel_image FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_snapshot (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    storyboard_key text NOT NULL,
    name           text NOT NULL,
    -- The `storyboard.version` the snapshot was taken from.
    board_version  bigint NOT NULL,
    -- The captured scene/panel graph, self-contained (no row ids: a restore re-mints them).
    payload        jsonb NOT NULL,
    created_by     text NOT NULL DEFAULT '',
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_snapshot_name_key UNIQUE (tenant_id, storyboard_key, name),
    CONSTRAINT storyboard_snapshot_key_not_blank CHECK (btrim(storyboard_key) <> ''),
    CONSTRAINT storyboard_snapshot_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT storyboard_snapshot_payload_is_object CHECK (jsonb_typeof(payload) = 'object')
);
CREATE INDEX storyboard_snapshot_key_idx
    ON storyboard_snapshot (tenant_id, storyboard_key, created_at DESC);

ALTER TABLE storyboard_snapshot ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_snapshot FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_snapshot FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_event (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    -- The version row that produced the event.
    storyboard_id  uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    storyboard_key text NOT NULL,
    subject_kind   text NOT NULL CHECK (subject_kind IN ('panel', 'scene')),
    subject_id     uuid NOT NULL,
    event_type     text NOT NULL
                   CHECK (event_type IN ('created', 'updated', 'rewritten', 'image_attached',
                                         'restored')),
    -- The `storyboard.version` that produced the event; the feed spans a key's versions.
    board_version  bigint NOT NULL,
    -- The board-level compare-and-swap counter at the time of the event.
    lock_version   bigint NOT NULL,
    actor_id       text NOT NULL DEFAULT '',
    detail         jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_event_key_not_blank CHECK (btrim(storyboard_key) <> ''),
    CONSTRAINT storyboard_event_detail_is_object CHECK (jsonb_typeof(detail) = 'object')
);
CREATE INDEX storyboard_event_feed_idx
    ON storyboard_event (tenant_id, storyboard_key, subject_kind, subject_id, created_at, id);
CREATE INDEX storyboard_event_board_idx
    ON storyboard_event (tenant_id, storyboard_key, created_at, id);

ALTER TABLE storyboard_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_event FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_event FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
