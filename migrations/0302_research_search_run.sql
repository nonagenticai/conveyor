-- 0259_research_search_run.sql — R13-B of the research capability: the search execution record
-- (docs/plans/research-capability/README.md §4.4; PLAN.md § R13-B; tracking issue #3423).
--
-- `research.search_strategy` records a PRISMA identification strategy; `research.search_run`
-- executes it against the federated `discovery.search` and records what it found. One run is
-- one append-only row over a strategy: the per-query result summaries (hit counts, queried and
-- failed adapters, the registered/candidate identifiers), the totals and the hash of the
-- canonical request that produced it.
--
--   research_search_run — one executed search-strategy run (tenant-scoped, append-only).
--
-- Tenant-scoped with ENABLE + FORCE RLS and tenant-composite FKs; append-only (the runtime
-- grants revoke UPDATE/DELETE and the trigger below refuses them at the database).
--
-- Expand-only: one new tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_search_run — one executed search-strategy run ────────────────────────────────
CREATE TABLE research_search_run (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    strategy_id         uuid NOT NULL,
    status              text NOT NULL CHECK (status IN ('completed')),
    results             jsonb NOT NULL DEFAULT '[]'::jsonb
                        CHECK (jsonb_typeof(results) = 'array'),
    hit_count           integer NOT NULL CHECK (hit_count >= 0),
    source_count        integer NOT NULL CHECK (source_count >= 0),
    input_hash          text NOT NULL CHECK (input_hash ~ '^[0-9a-f]{64}$'),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_search_run_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_search_run_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_search_run_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_search_run_strategy_fk
        FOREIGN KEY (tenant_id, strategy_id)
        REFERENCES research_search_strategy (tenant_id, id),
    CONSTRAINT research_search_run_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_search_run_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_search_run_strategy_idx
    ON research_search_run (tenant_id, strategy_id, created_at DESC, id DESC);
CREATE INDEX research_search_run_project_idx
    ON research_search_run (tenant_id, project_id, created_at DESC, id DESC);

ALTER TABLE research_search_run ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_search_run FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_search_run FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_search_run_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a re-run is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'an executed search run is a fact; a new execution is a new research.search_run';
END;
$$;

CREATE TRIGGER research_search_run_immutable
    BEFORE UPDATE OR DELETE ON research_search_run
    FOR EACH ROW EXECUTE FUNCTION refuse_research_search_run_rewrite();
