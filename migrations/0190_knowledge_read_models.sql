-- 0190_knowledge_read_models.sql — the knowledge workbench's three recorded read models
-- (conveyor#2671; docs/design/STUDIO-SPEC.md § Sources and retrieval, § Memory,
-- § Explain context).
--
-- Expand only: every new table is additive, and the two `work_package_memory` columns are
-- nullable so the prior release keeps writing and reading rows unchanged. Each tenant-owned
-- table is ENABLE + FORCE RLS with one `tenant_isolation` policy, like every other domain
-- table; the migrator re-applies scripts/grants-runtime.sql after this file.

-- ── 1. The run context manifest — the compiled context each agent call received ──────────
--
-- One parent row per run and one child row per call (the issue's open-question default). The
-- manifest never stores the compiled prompt text: it records the prompt hash, the governing
-- policy versions, the eligible pins, and each included/excluded/truncated entry with its
-- reason and budget, so `runs.context_get` can explain a call and state whether exact
-- reconstruction from retained inputs is possible.
CREATE TABLE run_context_manifest (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    run_id     uuid NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT run_context_manifest_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT run_context_manifest_run_fk FOREIGN KEY (run_id) REFERENCES run (id)
        ON DELETE CASCADE,
    CONSTRAINT run_context_manifest_run_unique UNIQUE (tenant_id, run_id)
);

CREATE TABLE run_context_call (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    manifest_id      uuid NOT NULL,
    call_index       int NOT NULL CHECK (call_index >= 1),
    run_step_id      uuid,
    action           text NOT NULL DEFAULT 'agent.run'
                     CHECK (btrim(action) <> ''),
    prompt_ref       text NOT NULL CHECK (btrim(prompt_ref) <> ''),
    prompt_version   text NOT NULL CHECK (btrim(prompt_version) <> ''),
    prompt_sha256    text NOT NULL CHECK (prompt_sha256 ~ '^[0-9a-f]{64}$'),
    model_ref        text,
    eligible_sources jsonb NOT NULL DEFAULT '[]'::jsonb,
    eligible_memory  jsonb NOT NULL DEFAULT '[]'::jsonb,
    entries          jsonb NOT NULL DEFAULT '[]'::jsonb,
    policy           jsonb NOT NULL DEFAULT '{}'::jsonb,
    budget           jsonb NOT NULL DEFAULT '{}'::jsonb,
    reconstructable  boolean NOT NULL DEFAULT false,
    missing          jsonb NOT NULL DEFAULT '[]'::jsonb,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT run_context_call_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT run_context_call_manifest_fk FOREIGN KEY (manifest_id)
        REFERENCES run_context_manifest (id) ON DELETE CASCADE,
    CONSTRAINT run_context_call_step_fk FOREIGN KEY (run_step_id)
        REFERENCES run_step (id) ON DELETE SET NULL,
    CONSTRAINT run_context_call_index_unique UNIQUE (manifest_id, call_index),
    CONSTRAINT run_context_call_sources_is_array CHECK (jsonb_typeof(eligible_sources) = 'array'),
    CONSTRAINT run_context_call_memory_is_array CHECK (jsonb_typeof(eligible_memory) = 'array'),
    CONSTRAINT run_context_call_entries_is_array CHECK (jsonb_typeof(entries) = 'array'),
    CONSTRAINT run_context_call_policy_is_object CHECK (jsonb_typeof(policy) = 'object'),
    CONSTRAINT run_context_call_budget_is_object CHECK (jsonb_typeof(budget) = 'object'),
    CONSTRAINT run_context_call_missing_is_array CHECK (jsonb_typeof(missing) = 'array')
);
CREATE INDEX run_context_call_manifest_idx ON run_context_call (tenant_id, manifest_id, call_index);

-- ── 2. Memory records: validity, supersession reason and recall exclusion ────────────────
--
-- `work_package_memory` stays the record; a correction adds a successor naming the row it
-- supersedes, and an exclusion is an additive append-only row with a required reason. The
-- original row is never rewritten or deleted.
ALTER TABLE work_package_memory
    ADD COLUMN supersedes_reason text,
    ADD COLUMN valid_from        timestamptz,
    ADD COLUMN valid_until       timestamptz;

CREATE TABLE memory_record_exclusion (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    record_kind text NOT NULL CHECK (record_kind IN ('work_package_memory', 'lesson')),
    record_id   uuid NOT NULL,
    reason      text NOT NULL CHECK (btrim(reason) <> ''),
    excluded_by uuid,
    excluded_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT memory_record_exclusion_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT memory_record_exclusion_actor_fk FOREIGN KEY (excluded_by) REFERENCES app_user (id)
);
CREATE INDEX memory_record_exclusion_record_idx
    ON memory_record_exclusion (tenant_id, record_kind, record_id, excluded_at DESC, id DESC);

-- ── 3. Sources, passages, packs and publication ──────────────────────────────────────────
--
-- A source is the original record; its extracted passages carry a locator and a review
-- state; a pack names the passages it publishes; `capability_knowledge` remains the
-- eligibility pin. The seven-state chain (`sources.get`) is derived from these rows, the run
-- context manifest and the existing capability pins — never stored as a mutable flag.
CREATE TABLE source (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    key              text NOT NULL,
    title            text NOT NULL,
    kind             text NOT NULL DEFAULT 'document'
                     CHECK (kind IN ('document', 'url', 'text', 'lesson', 'pack')),
    media_type       text,
    origin           jsonb NOT NULL DEFAULT '{}'::jsonb,
    licence          text,
    verifier         text,
    next_review_at   timestamptz,
    imported_at      timestamptz,
    imported_by      uuid,
    extracted_at     timestamptz,
    extraction_state text NOT NULL DEFAULT 'pending'
                     CHECK (extraction_state IN ('pending', 'extracted', 'failed')),
    extraction_error text,
    reviewed_at      timestamptz,
    reviewed_by      uuid,
    meta             jsonb NOT NULL DEFAULT '{}'::jsonb,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT source_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT source_imported_by_fk FOREIGN KEY (imported_by) REFERENCES app_user (id),
    CONSTRAINT source_reviewed_by_fk FOREIGN KEY (reviewed_by) REFERENCES app_user (id),
    CONSTRAINT source_tenant_key_unique UNIQUE (tenant_id, key),
    CONSTRAINT source_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT source_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT source_origin_is_object CHECK (jsonb_typeof(origin) = 'object'),
    CONSTRAINT source_meta_is_object CHECK (jsonb_typeof(meta) = 'object')
);
CREATE INDEX source_tenant_created_idx ON source (tenant_id, created_at DESC, id DESC);

CREATE TABLE source_passage (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    source_id     uuid NOT NULL,
    ordinal       int NOT NULL CHECK (ordinal >= 0),
    locator       text NOT NULL,
    content       text NOT NULL,
    extract_state text NOT NULL DEFAULT 'extracted'
                  CHECK (extract_state IN ('extracted', 'failed', 'duplicate')),
    review_state  text NOT NULL DEFAULT 'unreviewed'
                  CHECK (review_state IN ('unreviewed', 'reviewed', 'rejected')),
    reviewed_by   uuid,
    reviewed_at   timestamptz,
    enabled       boolean NOT NULL DEFAULT true,
    meta          jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT source_passage_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT source_passage_source_fk FOREIGN KEY (source_id) REFERENCES source (id)
        ON DELETE CASCADE,
    CONSTRAINT source_passage_reviewer_fk FOREIGN KEY (reviewed_by) REFERENCES app_user (id),
    CONSTRAINT source_passage_locator_not_blank CHECK (btrim(locator) <> ''),
    CONSTRAINT source_passage_content_not_blank CHECK (btrim(content) <> ''),
    CONSTRAINT source_passage_source_ordinal_unique UNIQUE (source_id, ordinal),
    CONSTRAINT source_passage_meta_is_object CHECK (jsonb_typeof(meta) = 'object')
);
CREATE INDEX source_passage_source_idx ON source_passage (tenant_id, source_id, ordinal);

CREATE TABLE source_pack (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    pack_key     text NOT NULL,
    pack_version int NOT NULL CHECK (pack_version >= 1),
    status       text NOT NULL DEFAULT 'draft'
                 CHECK (status IN ('draft', 'published', 'retired')),
    published_at timestamptz,
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT source_pack_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT source_pack_key_not_blank CHECK (btrim(pack_key) <> ''),
    CONSTRAINT source_pack_tenant_key_version_unique UNIQUE (tenant_id, pack_key, pack_version),
    CONSTRAINT source_pack_meta_is_object CHECK (jsonb_typeof(meta) = 'object'),
    CONSTRAINT source_pack_published_is_dated
        CHECK (status <> 'published' OR published_at IS NOT NULL)
);

CREATE TABLE source_pack_member (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    pack_id    uuid NOT NULL,
    source_id  uuid NOT NULL,
    passage_id uuid,
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT source_pack_member_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id)
        ON DELETE CASCADE,
    CONSTRAINT source_pack_member_pack_fk FOREIGN KEY (pack_id) REFERENCES source_pack (id)
        ON DELETE CASCADE,
    CONSTRAINT source_pack_member_source_fk FOREIGN KEY (source_id) REFERENCES source (id)
        ON DELETE CASCADE,
    CONSTRAINT source_pack_member_passage_fk FOREIGN KEY (passage_id)
        REFERENCES source_passage (id) ON DELETE CASCADE
);
CREATE INDEX source_pack_member_pack_idx ON source_pack_member (tenant_id, pack_id);
CREATE INDEX source_pack_member_source_idx ON source_pack_member (tenant_id, source_id);

-- ── 4. Row level security ────────────────────────────────────────────────────────────────
ALTER TABLE run_context_manifest    ENABLE ROW LEVEL SECURITY;
ALTER TABLE run_context_manifest    FORCE  ROW LEVEL SECURITY;
ALTER TABLE run_context_call        ENABLE ROW LEVEL SECURITY;
ALTER TABLE run_context_call        FORCE  ROW LEVEL SECURITY;
ALTER TABLE memory_record_exclusion ENABLE ROW LEVEL SECURITY;
ALTER TABLE memory_record_exclusion FORCE  ROW LEVEL SECURITY;
ALTER TABLE source                  ENABLE ROW LEVEL SECURITY;
ALTER TABLE source                  FORCE  ROW LEVEL SECURITY;
ALTER TABLE source_passage          ENABLE ROW LEVEL SECURITY;
ALTER TABLE source_passage          FORCE  ROW LEVEL SECURITY;
ALTER TABLE source_pack             ENABLE ROW LEVEL SECURITY;
ALTER TABLE source_pack             FORCE  ROW LEVEL SECURITY;
ALTER TABLE source_pack_member      ENABLE ROW LEVEL SECURITY;
ALTER TABLE source_pack_member      FORCE  ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON run_context_manifest FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON run_context_call FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON memory_record_exclusion FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON source FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON source_passage FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON source_pack FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON source_pack_member FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
