-- 0242_portfolio_recommendations.sql — deterministic portfolio and catalogue recommendations
-- (#3354).
--
-- Expand-only: one new tenant-scoped table. `portfolio.recommend` computes deterministic
-- signals over the tenant's programmes, projects, deliverables, capability links and
-- authoring assets and stores them here as open recommendations with the evidence behind
-- each signal. It changes no programme, project, deliverable, WBS or asset row: accepting or
-- dismissing a recommendation is a status write on this table only.
--
-- `kind` is the signal vocabulary (combine | split | unbound_knowledge | low_value_duplicate);
-- catalogue asset recommendations reuse `low_value_duplicate` with `subject_kind = 'asset'`.
-- `subject_ids` is the sorted subject-id array (the store sorts before writing) and the unique
-- index makes one row per (tenant, kind, subject_kind, subject set) — a re-run upserts the open
-- row in place and dismisses open rows whose evidence disappeared.
--
-- ENABLE + FORCE RLS and the `tenant_isolation` policy follow 0165/0128's tenant-table pattern.

CREATE TABLE portfolio_recommendation (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    kind         text NOT NULL
                 CHECK (kind IN ('combine', 'split', 'unbound_knowledge', 'low_value_duplicate')),
    subject_kind text NOT NULL
                 CHECK (subject_kind IN ('programme', 'project', 'capability', 'asset')),
    subject_ids  uuid[] NOT NULL CHECK (cardinality(subject_ids) > 0),
    evidence     jsonb NOT NULL DEFAULT '{}'::jsonb,
    status       text NOT NULL DEFAULT 'open'
                 CHECK (status IN ('open', 'dismissed', 'accepted')),
    accepted_ref text,
    note         text,
    extra        jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT portfolio_recommendation_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT portfolio_recommendation_evidence_is_object
        CHECK (jsonb_typeof(evidence) = 'object'),
    CONSTRAINT portfolio_recommendation_extra_is_object
        CHECK (jsonb_typeof(extra) = 'object')
);

-- One row per subject set and signal: a re-run refreshes the open row in place; a recommendation
-- a human already accepted or dismissed keeps its decision.
CREATE UNIQUE INDEX portfolio_recommendation_subject_key
    ON portfolio_recommendation (tenant_id, kind, subject_kind, subject_ids);
CREATE INDEX portfolio_recommendation_status_idx
    ON portfolio_recommendation (tenant_id, status, kind, updated_at DESC, id);

ALTER TABLE portfolio_recommendation ENABLE ROW LEVEL SECURITY;
ALTER TABLE portfolio_recommendation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON portfolio_recommendation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
