-- 0153 — the storyboard panel board and per-line voice-over (#1804).
--
-- A board is a tenant-scoped, versioned row-set: each `storyboard` row IS one draft or
-- approved version, and its scenes, panels and voice-over lines hang off it. The pattern is
-- `procedure` (0035): partial unique indexes keep one live draft and one live approved row
-- per (tenant, key); a new version is a new row-set, an approval supersedes the previous
-- one without mutating it, and a restore copies an older row-set into a new draft.
--
-- The panel schema is w2v's (`w2v_orchestrator/src/services/storyboard/assist.py:87-151`):
-- the twelve fields round-trip, the four vocabularies are the w2v enums, and shot_number
-- stays text (w2v emits it as a string).
--
-- Per-panel `lock_version` is deliberate: the reorder contract is a per-panel
-- compare-and-swap (a stale panel refuses the whole reorder with 409), not a board-wide
-- If-Match alone.
--
-- Voice-over text is stored byte-for-byte (never trimmed): the verbatim guarantee is the
-- product requirement, and a model rewrite of a reviewer's line is the failure it forbids.

CREATE TABLE storyboard (
    id                uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id         uuid NOT NULL DEFAULT app_current_tenant(),
    key               text NOT NULL,
    title             text NOT NULL,
    project_id        uuid,
    status            text NOT NULL DEFAULT 'draft'
                      CHECK (status IN ('draft', 'approved', 'superseded')),
    version           bigint NOT NULL DEFAULT 1,
    lock_version      bigint NOT NULL DEFAULT 1,
    -- Configured verbatim items: every one must appear in the board's VO lines before
    -- synthesis (and before a line set is accepted).
    verbatim_items    jsonb NOT NULL DEFAULT '[]'::jsonb,
    approved_by       text,
    approved_at       timestamptz,
    created_by        text NOT NULL DEFAULT '',
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_tenant_key_version_key UNIQUE (tenant_id, key, version),
    CONSTRAINT storyboard_project_fk FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT storyboard_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT storyboard_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT storyboard_verbatim_is_array CHECK (jsonb_typeof(verbatim_items) = 'array')
);
CREATE UNIQUE INDEX uq_storyboard_draft ON storyboard (tenant_id, key) WHERE status = 'draft';
CREATE UNIQUE INDEX uq_storyboard_approved ON storyboard (tenant_id, key) WHERE status = 'approved';
CREATE INDEX storyboard_key_idx ON storyboard (tenant_id, key, version DESC);

ALTER TABLE storyboard ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_asset (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    kind         text NOT NULL CHECK (kind IN ('character', 'location', 'prop')),
    key          text NOT NULL,
    name         text NOT NULL,
    description  text NOT NULL DEFAULT '',
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_asset_tenant_kind_key_key UNIQUE (tenant_id, kind, key),
    CONSTRAINT storyboard_asset_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT storyboard_asset_name_not_blank CHECK (btrim(name) <> '')
);

ALTER TABLE storyboard_asset ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_asset FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_asset FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_scene (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    storyboard_id  uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    position       integer NOT NULL,
    title          text NOT NULL DEFAULT '',
    synopsis       text NOT NULL DEFAULT '',
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_scene_position_key UNIQUE (storyboard_id, position),
    CONSTRAINT storyboard_scene_position_non_negative CHECK (position >= 0)
);

ALTER TABLE storyboard_scene ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_scene FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_scene FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_panel (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    storyboard_id       uuid NOT NULL REFERENCES storyboard (id) ON DELETE CASCADE,
    scene_id            uuid NOT NULL REFERENCES storyboard_scene (id) ON DELETE CASCADE,
    position            integer NOT NULL,
    action_description  text NOT NULL DEFAULT '',
    dialogue            text NOT NULL DEFAULT '',
    vo_text             text NOT NULL DEFAULT '',
    shot_number         text NOT NULL DEFAULT '',
    shot_size           text NOT NULL DEFAULT 'MS'
                        CHECK (shot_size IN ('EWS','WS','LS','MLS','MS','MCU','CU','ECU',
                                             'establishing','insert','OTS','POV','two_shot')),
    angle               text NOT NULL DEFAULT 'eye_level'
                        CHECK (angle IN ('eye_level','high','low','dutch','overhead','worm')),
    movement            text NOT NULL DEFAULT 'static'
                        CHECK (movement IN ('static','pan','tilt','dolly','zoom','crane',
                                            'handheld','push_in','pull_out')),
    transition_out      text NOT NULL DEFAULT 'cut'
                        CHECK (transition_out IN ('cut','dissolve','wipe','fade_in',
                                                  'fade_out','match_cut')),
    duration_seconds    numeric(8,3) NOT NULL DEFAULT 0,
    -- Asset ids (uuid strings) resolved from the panel's character/prop names.
    characters          jsonb NOT NULL DEFAULT '[]'::jsonb,
    props               jsonb NOT NULL DEFAULT '[]'::jsonb,
    location_id         uuid REFERENCES storyboard_asset (id),
    lock_version        bigint NOT NULL DEFAULT 1,
    approved_by         text,
    approved_at         timestamptz,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_panel_position_key UNIQUE (storyboard_id, position),
    CONSTRAINT storyboard_panel_position_non_negative CHECK (position >= 0),
    CONSTRAINT storyboard_panel_duration_non_negative CHECK (duration_seconds >= 0),
    CONSTRAINT storyboard_panel_characters_is_array CHECK (jsonb_typeof(characters) = 'array'),
    CONSTRAINT storyboard_panel_props_is_array CHECK (jsonb_typeof(props) = 'array')
);
CREATE INDEX storyboard_panel_order_idx ON storyboard_panel (tenant_id, storyboard_id, position);

ALTER TABLE storyboard_panel ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_panel FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_panel FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE storyboard_vo_line (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    panel_id    uuid NOT NULL REFERENCES storyboard_panel (id) ON DELETE CASCADE,
    position    integer NOT NULL,
    -- Byte-for-byte the reviewer's text; never trimmed, never model-rewritten.
    text        text NOT NULL,
    seconds     numeric(6,3) NOT NULL,
    voice_pack  text NOT NULL DEFAULT '',
    speed       numeric(3,2) NOT NULL DEFAULT 1.00,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT storyboard_vo_line_position_key UNIQUE (panel_id, position),
    CONSTRAINT storyboard_vo_line_position_non_negative CHECK (position >= 0),
    CONSTRAINT storyboard_vo_line_seconds_positive CHECK (seconds > 0),
    CONSTRAINT storyboard_vo_line_speed_bounded CHECK (speed BETWEEN 0.5 AND 2.0)
);
CREATE INDEX storyboard_vo_line_panel_idx ON storyboard_vo_line (tenant_id, panel_id, position);

ALTER TABLE storyboard_vo_line ENABLE ROW LEVEL SECURITY;
ALTER TABLE storyboard_vo_line FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON storyboard_vo_line FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
