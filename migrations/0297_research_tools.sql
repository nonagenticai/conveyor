-- 0254_research_tools.sql — R8 of the research capability: the research tools' proposal-only
-- stores (docs/plans/research-capability/README.md §4.4; PLAN.md § R8; tracking issue #3423).
--
-- Three append-only records the new research tools return and keep. None of them is an accepted
-- research row: a search strategy is a PRISMA identification record, an extraction proposal is
-- a schema-constrained draft with evidence spans, and an appraisal draft is a RoB/GRADE/AGREE/
-- applicability proposal. Acceptance stays on the existing paths (`research.observation_*`,
-- `research.claim_*` and the human-only gates); no column here carries a state or reviewer.
--
--   research_search_strategy       — one recorded search strategy (databases, queries, dates,
--                                    hit counts) for the PRISMA identification stage.
--   research_extraction_proposal   — one schema-constrained extraction proposal with evidence
--                                    spans, caller-supplied or model-drafted (R8.3: proposal
--                                    only, never an accepted row).
--   research_appraisal_draft       — one appraisal draft judgement for a target (observation,
--                                    claim or document) under a closed framework vocabulary.
--
-- All three are tenant-scoped with ENABLE + FORCE RLS and tenant-composite FKs, and append-only
-- (the runtime grants revoke UPDATE/DELETE and the trigger below refuses them at the database).
--
-- Expand-only: three new tenant-scoped tables and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_search_strategy — a recorded search strategy (PRISMA identification) ────────
CREATE TABLE research_search_strategy (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    name                text NOT NULL CHECK (btrim(name) <> ''),
    databases           jsonb NOT NULL
                        CHECK (jsonb_typeof(databases) = 'array'
                               AND jsonb_array_length(databases) > 0),
    queries             jsonb NOT NULL
                        CHECK (jsonb_typeof(queries) = 'array'
                               AND jsonb_array_length(queries) > 0),
    date_from           date,
    date_to             date,
    hit_counts          jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(hit_counts) = 'object'),
    executed_at         timestamptz,
    notes               text NOT NULL DEFAULT '',
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_search_strategy_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_search_strategy_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_search_strategy_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_search_strategy_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_search_strategy_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_search_strategy_dates_check
        CHECK (date_from IS NULL OR date_to IS NULL OR date_from <= date_to)
);
CREATE INDEX research_search_strategy_project_idx
    ON research_search_strategy (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_search_strategy_protocol_version_idx
    ON research_search_strategy (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_search_strategy ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_search_strategy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_search_strategy FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_extraction_proposal — a schema-constrained extraction proposal ───────────────
CREATE TABLE research_extraction_proposal (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    document_id         uuid NOT NULL,
    evidence_id         uuid,
    schema_key          text NOT NULL CHECK (btrim(schema_key) <> ''),
    fields              jsonb NOT NULL CHECK (jsonb_typeof(fields) = 'object'),
    spans               jsonb NOT NULL DEFAULT '[]'::jsonb
                        CHECK (jsonb_typeof(spans) = 'array'),
    method              text NOT NULL CHECK (method IN ('caller_supplied', 'inference')),
    model               text NOT NULL DEFAULT '',
    prompt_version      text NOT NULL DEFAULT '',
    input_hash          text NOT NULL CHECK (input_hash ~ '^[0-9a-f]{64}$'),
    created_by          uuid,
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_extraction_proposal_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_extraction_proposal_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_extraction_proposal_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_extraction_proposal_document_fk
        FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_extraction_proposal_evidence_fk
        FOREIGN KEY (tenant_id, evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT research_extraction_proposal_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_extraction_proposal_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_extraction_proposal_project_idx
    ON research_extraction_proposal (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_extraction_proposal_document_idx
    ON research_extraction_proposal (tenant_id, document_id, created_at DESC, id DESC);

ALTER TABLE research_extraction_proposal ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_extraction_proposal FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_extraction_proposal FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_appraisal_draft — one appraisal draft judgement (proposal only) ──────────────
CREATE TABLE research_appraisal_draft (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    target_kind         text NOT NULL CHECK (target_kind IN ('observation', 'claim', 'document')),
    target_id           uuid NOT NULL,
    framework           text NOT NULL CHECK (framework IN ('rob', 'grade', 'agree', 'applicability')),
    judgements          jsonb NOT NULL
                        CHECK (jsonb_typeof(judgements) = 'object'),
    rationale           text NOT NULL DEFAULT '',
    method              text NOT NULL CHECK (method IN ('caller_supplied', 'inference')),
    model               text NOT NULL DEFAULT '',
    prompt_version      text NOT NULL DEFAULT '',
    created_by          uuid,
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_appraisal_draft_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_appraisal_draft_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_appraisal_draft_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_appraisal_draft_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_appraisal_draft_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_appraisal_draft_project_idx
    ON research_appraisal_draft (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_appraisal_draft_target_idx
    ON research_appraisal_draft (tenant_id, target_kind, target_id, created_at DESC, id DESC);

ALTER TABLE research_appraisal_draft ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_appraisal_draft FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_appraisal_draft FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_tooling_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed strategy, proposal or draft is a new research.* tool call';
END;
$$;

CREATE TRIGGER research_search_strategy_immutable
    BEFORE UPDATE OR DELETE ON research_search_strategy
    FOR EACH ROW EXECUTE FUNCTION refuse_research_tooling_rewrite();

CREATE TRIGGER research_extraction_proposal_immutable
    BEFORE UPDATE OR DELETE ON research_extraction_proposal
    FOR EACH ROW EXECUTE FUNCTION refuse_research_tooling_rewrite();

CREATE TRIGGER research_appraisal_draft_immutable
    BEFORE UPDATE OR DELETE ON research_appraisal_draft
    FOR EACH ROW EXECUTE FUNCTION refuse_research_tooling_rewrite();
