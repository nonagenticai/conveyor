-- 0252_research_output.sql — R6 of the research capability: output compilation and publication
-- (docs/plans/research-capability/README.md §4.3 item 8; PLAN.md § R6; tracking issue #3423).
--
-- A research output is a prepared snapshot of an approved protocol version, an optional sealed
-- corpus version, the accepted claims and observations of that protocol version and the
-- analysis runs of that protocol version, pinned by their content hashes. Preparation is
-- content-addressed: identical snapshot content in one project resolves to the same row.
--
-- Compilation renders the snapshot under a template (the project's pinned profile version or
-- the built-in default renderer) into three hash-pinned documents — canonical JSON, HTML and
-- CSV — and a `governed_asset(kind='publication')` draft, recording a canonical manifest whose
-- `artifact_hash` is the JSON document's content hash. Publication is a human-only approval
-- gate (`research.output.publish`, quorum 1 or 2 from the pinned profile's
-- `publication.dual_control`); the approval effect flips the output to `published` and the
-- governed asset to `approved`.
--
-- One tenant-scoped table, ENABLE + FORCE RLS. Content is frozen at insert; the lifecycle
-- (`prepared -> compiled -> published`) moves through the guard trigger and the column-restricted
-- runtime grant, and a published row is immutable.
--
-- Also widens `governed_asset.kind` by `publication` (the output artifact's governed asset).
--
-- Expand-only: one new tenant-scoped table, one trigger function, one kind-vocabulary widening.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── governed_asset — a research publication becomes a kind ───────────────────────────────
ALTER TABLE governed_asset DROP CONSTRAINT governed_asset_kind_check;
ALTER TABLE governed_asset ADD CONSTRAINT governed_asset_kind_check CHECK (
    kind IN ('requirement', 'principle', 'adr', 'charter', 'closure', 'postmortem',
             'sop_source', 'mandate', 'programme_brief', 'blueprint', 'business_case',
             'refined_vision', 'benefits_strategy', 'benefits_realization_plan',
             'projects_dossier', 'minutes', 'lesson_source', 'tool_draft',
             'information_strategy', 'risk_strategy', 'issue_strategy',
             'monitoring_strategy', 'communications_strategy', 'quality_strategy',
             'resource_strategy', 'status_report',
             'information_plan', 'communications_plan', 'quality_plan', 'resource_plan',
             'programme_plan', 'preparation_plan', 'publication')
);

-- ── research_output — the prepared snapshot, compiled documents and publication gate ─────
CREATE TABLE research_output (
    id                            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                     uuid NOT NULL DEFAULT app_current_tenant(),
    project_id                    uuid NOT NULL,
    protocol_version_id           uuid NOT NULL,
    corpus_version_id             uuid,
    claim_ids                     uuid[] NOT NULL DEFAULT '{}'::uuid[],
    observation_ids               uuid[] NOT NULL DEFAULT '{}'::uuid[],
    analysis_run_ids              uuid[] NOT NULL DEFAULT '{}'::uuid[],
    snapshot                      jsonb NOT NULL
                                  CHECK (jsonb_typeof(snapshot) = 'object'),
    snapshot_hash                 text NOT NULL CHECK (snapshot_hash ~ '^[0-9a-f]{64}$'),
    template_name                 text NOT NULL DEFAULT 'default' CHECK (btrim(template_name) <> ''),
    template_profile_version_id   uuid,
    template_content_hash         text CHECK (template_content_hash IS NULL
                                              OR template_content_hash ~ '^[0-9a-f]{64}$'),
    status                        text NOT NULL DEFAULT 'prepared'
                                  CHECK (status IN ('prepared', 'compiled', 'published')),
    documents                     jsonb NOT NULL DEFAULT '{}'::jsonb
                                  CONSTRAINT research_output_documents_object_check
                                  CHECK (jsonb_typeof(documents) = 'object'),
    artifact_hash                 text CHECK (artifact_hash IS NULL
                                              OR artifact_hash ~ '^[0-9a-f]{64}$'),
    manifest                      jsonb NOT NULL DEFAULT '{}'::jsonb
                                  CHECK (jsonb_typeof(manifest) = 'object'),
    manifest_hash                 text CHECK (manifest_hash IS NULL
                                              OR manifest_hash ~ '^[0-9a-f]{64}$'),
    governed_asset_id             uuid,
    publication_approval_id       uuid,
    published_by                  uuid,
    published_at                  timestamptz,
    created_by                    uuid,
    created_by_kind               text NOT NULL DEFAULT 'user'
                                  CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at                    timestamptz NOT NULL DEFAULT now(),
    updated_at                    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_output_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_output_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_output_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_output_corpus_version_fk
        FOREIGN KEY (tenant_id, corpus_version_id)
        REFERENCES research_corpus_version (tenant_id, id),
    CONSTRAINT research_output_template_profile_version_fk
        FOREIGN KEY (tenant_id, template_profile_version_id)
        REFERENCES research_profile_version (tenant_id, id),
    CONSTRAINT research_output_governed_asset_fk FOREIGN KEY (governed_asset_id)
        REFERENCES governed_asset (id),
    CONSTRAINT research_output_publication_approval_fk FOREIGN KEY (publication_approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_output_published_by_fk FOREIGN KEY (published_by)
        REFERENCES app_user (id),
    CONSTRAINT research_output_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_output_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_output_snapshot_key
        UNIQUE (tenant_id, project_id, snapshot_hash),
    CONSTRAINT research_output_compiled_check CHECK (
        status = 'prepared'
        OR (artifact_hash IS NOT NULL
            AND manifest_hash IS NOT NULL
            AND governed_asset_id IS NOT NULL
            AND documents <> '{}'::jsonb)
    ),
    CONSTRAINT research_output_published_check CHECK (
        status <> 'published'
        OR (published_at IS NOT NULL AND publication_approval_id IS NOT NULL)
    ),
    CONSTRAINT research_output_documents_check CHECK (
        documents ?& ARRAY['json', 'html', 'csv']
        OR status = 'prepared'
    )
);
CREATE INDEX research_output_project_idx
    ON research_output (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_output_status_idx
    ON research_output (tenant_id, status, created_at DESC, id DESC);
CREATE INDEX research_output_protocol_idx
    ON research_output (tenant_id, protocol_version_id);

ALTER TABLE research_output ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_output FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_output FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── the output lifecycle: snapshot and template frozen; prepared -> compiled -> published ─
CREATE FUNCTION guard_research_output() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'research output % cannot be deleted: the row is a pinned snapshot',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'published' THEN
        RAISE EXCEPTION 'research output % is published and immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.tenant_id, NEW.project_id, NEW.protocol_version_id, NEW.corpus_version_id,
        NEW.claim_ids, NEW.observation_ids, NEW.analysis_run_ids, NEW.snapshot,
        NEW.snapshot_hash, NEW.template_name, NEW.template_profile_version_id,
        NEW.template_content_hash, NEW.created_by, NEW.created_by_kind, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.project_id, OLD.protocol_version_id, OLD.corpus_version_id,
        OLD.claim_ids, OLD.observation_ids, OLD.analysis_run_ids, OLD.snapshot,
        OLD.snapshot_hash, OLD.template_name, OLD.template_profile_version_id,
        OLD.template_content_hash, OLD.created_by, OLD.created_by_kind, OLD.created_at)
    THEN
        RAISE EXCEPTION 'research output % snapshot and template are immutable', OLD.id
            USING ERRCODE = '23514',
                  HINT = 'a changed snapshot is a new output row';
    END IF;
    IF NOT (
        (OLD.status = 'prepared' AND NEW.status IN ('prepared', 'compiled'))
        OR (OLD.status = 'compiled' AND NEW.status IN ('compiled', 'published'))
    ) THEN
        RAISE EXCEPTION 'research output % cannot move from % to %', OLD.id, OLD.status, NEW.status
            USING ERRCODE = '23514',
                  HINT = 'prepared -> compiled -> published';
    END IF;
    IF OLD.status <> 'prepared'
       AND (NEW.documents, NEW.artifact_hash, NEW.manifest, NEW.manifest_hash,
            NEW.governed_asset_id)
           IS DISTINCT FROM
           (OLD.documents, OLD.artifact_hash, OLD.manifest, OLD.manifest_hash,
            OLD.governed_asset_id)
    THEN
        RAISE EXCEPTION 'research output % compiled fields are frozen', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'prepared' AND NEW.status = 'prepared'
       AND (NEW.publication_approval_id IS NOT NULL
            OR NEW.published_by IS NOT NULL
            OR NEW.published_at IS NOT NULL)
    THEN
        RAISE EXCEPTION 'research output % cannot record publication fields before compiling',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_output_guard
    BEFORE UPDATE OR DELETE ON research_output
    FOR EACH ROW EXECUTE FUNCTION guard_research_output();
