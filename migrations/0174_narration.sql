-- 0174_narration.sql — project-scoped narration phrases, acting direction, pronunciation
-- proposals and the accepted lexicon (conveyor#2416, SPEC_V2 §10.4; CI-A34/CI-A35,
-- PR-P35/PR-P37/PR-P38/PR-P63).
--
-- Renumbered from 0173 at the claim: main took 0173 for #2335's proof link grade after the
-- issue baseline (0172) was measured.
--
-- Four tables, one rule each:
--
-- * `narration_phrase` stores the author's words byte-for-byte. It has **no status column**:
--   placed/pending/rejected is derived per track from `narration_phrase_event`, which the
--   stages write. A phrase action never writes a status.
-- * `narration_direction` stores `voice_acting` at `acting_granularity = 'span'` (the only
--   granularity the speech stage honours) per project scope.
-- * `narration_cast_pin` pins a voice to one scope; a scene pin overrides a chapter pin and a
--   pipeline default.
-- * `narration_pronunciation_proposal` is the review queue; nothing reaches
--   `narration_lexicon` until a proposal is accepted, and only accepted rows are sent to the
--   synthesis input.
--
-- Every table is tenant-scoped and FORCE ROW LEVEL SECURITY: the tenant GUC is the isolation
-- anchor for each store read and write (`crates/store/src/scope.rs`).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).

CREATE TABLE narration_phrase (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    project_id  uuid NOT NULL,
    -- The two tracks: slides and text-to-speech. The derived status is per track.
    kind        text NOT NULL,
    -- Where the phrase applies: the whole pipeline, one chapter, scene, shot or slide.
    scope       text NOT NULL,
    -- The chapter/scene/shot/slide identity; empty for `pipeline`.
    scope_key   text NOT NULL DEFAULT '',
    -- The author's words, byte-for-byte: never trimmed, joined or model-rewritten.
    text        text NOT NULL,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT narration_phrase_kind_check CHECK (kind IN ('slide', 'tts')),
    CONSTRAINT narration_phrase_scope_check
        CHECK (scope IN ('pipeline', 'chapter', 'scene', 'shot', 'slide')),
    CONSTRAINT narration_phrase_text_check CHECK (text <> ''),
    CONSTRAINT narration_phrase_scope_key_check
        CHECK ((scope = 'pipeline' AND scope_key = '') OR (scope <> 'pipeline' AND scope_key <> ''))
);
CREATE INDEX narration_phrase_project_idx
    ON narration_phrase (tenant_id, project_id, kind, scope, scope_key);

ALTER TABLE narration_phrase ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_phrase FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_phrase FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The placement evidence a stage writes. The phrase's status is the latest row for its own
-- track: `rejected` wins only while it is the latest event, and a later stage may place it
-- again. There is deliberately no uniqueness: the history is the record, the latest row is the
-- status.
CREATE TABLE narration_phrase_event (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    phrase_id   uuid NOT NULL REFERENCES narration_phrase (id) ON DELETE CASCADE,
    -- Which track the stage acted on. A stage may only move the status of its own track.
    track       text NOT NULL,
    state       text NOT NULL,
    -- The stage that made the decision, e.g. `produce.script` or `audiobook.qa`.
    stage       text NOT NULL,
    evidence    jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT narration_phrase_event_track_check CHECK (track IN ('slide', 'tts')),
    CONSTRAINT narration_phrase_event_state_check CHECK (state IN ('placed', 'rejected')),
    CONSTRAINT narration_phrase_event_stage_check CHECK (stage <> '')
);
CREATE INDEX narration_phrase_event_latest_idx
    ON narration_phrase_event (tenant_id, phrase_id, track, created_at DESC, id DESC);

ALTER TABLE narration_phrase_event ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_phrase_event FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_phrase_event FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE narration_direction (
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    project_id         uuid NOT NULL,
    scope              text NOT NULL,
    scope_key          text NOT NULL DEFAULT '',
    -- The performance direction the speech input carries, e.g. "warm, measured".
    voice_acting       text NOT NULL,
    acting_granularity text NOT NULL DEFAULT 'span',
    updated_at         timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, project_id, scope, scope_key),
    CONSTRAINT narration_direction_scope_check
        CHECK (scope IN ('pipeline', 'chapter', 'scene', 'shot', 'slide')),
    CONSTRAINT narration_direction_granularity_check
        CHECK (acting_granularity = 'span'),
    CONSTRAINT narration_direction_scope_key_check
        CHECK ((scope = 'pipeline' AND scope_key = '') OR (scope <> 'pipeline' AND scope_key <> '')),
    CONSTRAINT narration_direction_voice_acting_check CHECK (voice_acting <> '')
);

ALTER TABLE narration_direction ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_direction FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_direction FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE narration_cast_pin (
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    project_id  uuid NOT NULL,
    scope       text NOT NULL,
    scope_key   text NOT NULL DEFAULT '',
    -- A Kokoro voice pack id, e.g. `af_heart`.
    voice       text NOT NULL,
    updated_at  timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, project_id, scope, scope_key),
    CONSTRAINT narration_cast_pin_scope_check
        CHECK (scope IN ('pipeline', 'chapter', 'scene', 'shot', 'slide')),
    CONSTRAINT narration_cast_pin_scope_key_check
        CHECK ((scope = 'pipeline' AND scope_key = '') OR (scope <> 'pipeline' AND scope_key <> '')),
    CONSTRAINT narration_cast_pin_voice_check CHECK (voice <> '')
);

ALTER TABLE narration_cast_pin ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_cast_pin FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_cast_pin FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The review queue. A proposal is inert: the synthesis input reads the lexicon table, never
-- this one, so an unaccepted proposal changes no audio.
CREATE TABLE narration_pronunciation_proposal (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    project_id    uuid NOT NULL,
    chapter       text NOT NULL DEFAULT '',
    term          text NOT NULL,
    pronunciation text NOT NULL,
    status        text NOT NULL DEFAULT 'pending',
    created_at    timestamptz NOT NULL DEFAULT now(),
    decided_at    timestamptz,
    CONSTRAINT narration_pronunciation_proposal_status_check
        CHECK (status IN ('pending', 'accepted', 'rejected')),
    CONSTRAINT narration_pronunciation_proposal_term_check CHECK (term <> ''),
    CONSTRAINT narration_pronunciation_proposal_value_check CHECK (pronunciation <> '')
);
CREATE INDEX narration_pronunciation_proposal_queue_idx
    ON narration_pronunciation_proposal (tenant_id, project_id, status, created_at);

ALTER TABLE narration_pronunciation_proposal ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_pronunciation_proposal FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_pronunciation_proposal FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The accepted lexicon. Only an accepted proposal reaches this table; the synthesis input
-- reads it, so an inert proposal can never change a produced recording.
CREATE TABLE narration_lexicon (
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    project_id     uuid NOT NULL,
    term           text NOT NULL,
    pronunciation  text NOT NULL,
    proposal_id    uuid REFERENCES narration_pronunciation_proposal (id) ON DELETE SET NULL,
    created_at     timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, project_id, term),
    CONSTRAINT narration_lexicon_term_check CHECK (term <> ''),
    CONSTRAINT narration_lexicon_value_check CHECK (pronunciation <> '')
);

ALTER TABLE narration_lexicon ENABLE ROW LEVEL SECURITY;
ALTER TABLE narration_lexicon FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON narration_lexicon FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
