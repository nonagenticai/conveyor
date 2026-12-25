-- 0251_research_analysis.sql — R5 of the research capability: analysis specs, runs and the
-- manifest (docs/plans/research-capability/README.md §4.3 item 7; PLAN.md § R5; tracking issue
-- #3423).
--
-- An analysis specification is an immutable, content-addressed definition: the project, the
-- method (stats in-process, or formal / Lean 4 through the engine), the estimand, the
-- parameters, the typed input refs and the method tolerance. A changed parameter is a new
-- spec (a new canonical hash); identical content in one project resolves to the same row.
--
-- An analysis run is an append-only execution of one spec: the executor kind, the engine name
-- and version, the seed, the copied tolerance, the engine invocation ids, the hash-pinned
-- result document and the canonical manifest with its hash. A run is never edited; a re-run
-- with the same spec produces the same manifest hash and the same result hash (R5.1).
--
-- Two tenant-scoped tables, both ENABLE + FORCE RLS with tenant-composite FKs, both
-- append-only (no UPDATE, no DELETE — the runtime grants and the trigger below):
--
--   research_analysis_spec — content-addressed analysis specification. Unique
--                            (tenant_id, project_id, canonical_hash).
--   research_analysis_run  — append-only execution record with its manifest.
--
-- Expand-only: two new tenant-scoped tables and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_analysis_spec — the immutable, content-addressed analysis specification ──────
CREATE TABLE research_analysis_spec (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid,
    method              text NOT NULL CHECK (method IN (
                            'meta_analysis', 'confidence_interval', 'trend',
                            'formal_translate', 'formal_verify', 'lean4_check', 'lean4_prove'
                        )),
    estimand            text NOT NULL DEFAULT '',
    parameters          jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(parameters) = 'object'),
    inputs              jsonb NOT NULL DEFAULT '[]'::jsonb
                        CHECK (jsonb_typeof(inputs) = 'array'),
    tolerance           jsonb NOT NULL
                        CHECK (jsonb_typeof(tolerance) = 'object'),
    canonical_hash      text NOT NULL CHECK (canonical_hash ~ '^[0-9a-f]{64}$'),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_analysis_spec_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_analysis_spec_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_analysis_spec_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_analysis_spec_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_analysis_spec_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_analysis_spec_content_key
        UNIQUE (tenant_id, project_id, canonical_hash)
);
CREATE INDEX research_analysis_spec_protocol_version_idx
    ON research_analysis_spec (tenant_id, protocol_version_id)
    WHERE protocol_version_id IS NOT NULL;
CREATE INDEX research_analysis_spec_method_idx
    ON research_analysis_spec (tenant_id, project_id, method, created_at DESC, id DESC);

ALTER TABLE research_analysis_spec ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_analysis_spec FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_analysis_spec FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_analysis_run — the append-only execution and its manifest ────────────────────
CREATE TABLE research_analysis_run (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    spec_id            uuid NOT NULL,
    executor_kind      text NOT NULL CHECK (executor_kind IN ('in_process', 'engine_invoke')),
    engine             text NOT NULL CHECK (btrim(engine) <> ''),
    engine_version     text NOT NULL DEFAULT '',
    seed               bigint,
    tolerances         jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(tolerances) = 'object'),
    invocation_ids     uuid[] NOT NULL DEFAULT '{}'::uuid[],
    result_document_id uuid NOT NULL,
    result_hash        text NOT NULL CHECK (result_hash ~ '^[0-9a-f]{64}$'),
    manifest           jsonb NOT NULL CHECK (jsonb_typeof(manifest) = 'object'),
    manifest_hash      text NOT NULL CHECK (manifest_hash ~ '^[0-9a-f]{64}$'),
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_analysis_run_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_analysis_run_spec_fk FOREIGN KEY (tenant_id, spec_id)
        REFERENCES research_analysis_spec (tenant_id, id),
    CONSTRAINT research_analysis_run_result_document_fk
        FOREIGN KEY (tenant_id, result_document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_analysis_run_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_analysis_run_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_analysis_run_spec_idx
    ON research_analysis_run (tenant_id, spec_id, created_at DESC, id DESC);
CREATE INDEX research_analysis_run_result_document_idx
    ON research_analysis_run (tenant_id, result_document_id);

ALTER TABLE research_analysis_run ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_analysis_run FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_analysis_run FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_analysis_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed spec is a new spec; a re-run is a new run';
END;
$$;

CREATE TRIGGER research_analysis_spec_immutable
    BEFORE UPDATE OR DELETE ON research_analysis_spec
    FOR EACH ROW EXECUTE FUNCTION refuse_research_analysis_rewrite();

CREATE TRIGGER research_analysis_run_immutable
    BEFORE UPDATE OR DELETE ON research_analysis_run
    FOR EACH ROW EXECUTE FUNCTION refuse_research_analysis_rewrite();
