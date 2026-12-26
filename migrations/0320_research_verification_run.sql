-- 0283_research_verification_run.sql — R20-Q of the research capability (Chain-of-Verification
-- leftover of the session-8 source-delta register; PLAN.md § R20-Q; tracking issue #3423): the
-- verification pass record.
--
-- A Chain-of-Verification pass checks claims against a hash-pinned evidence set: it records
-- the questions asked, the answers given and the locators each answer rests on, together with
-- the evidence ids it read and the canonical hash of that evidence set (`[{id, content_hash}]`,
-- sorted by id). A later change to the evidence content changes the set hash, so the pass
-- cannot be silently re-attributed to different evidence.
--
--   research_verification_run — one append-only verification pass (tenant-scoped).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the trigger below refuses them at the database).
--
-- Expand only: one new tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TABLE research_verification_run (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    items               jsonb NOT NULL
                        CHECK (jsonb_typeof(items) = 'array'),
    evidence_ids        uuid[] NOT NULL DEFAULT '{}'::uuid[],
    evidence_set_hash   text NOT NULL CHECK (evidence_set_hash ~ '^[0-9a-f]{64}$'),
    created_by          uuid,
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_verification_run_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_verification_run_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_verification_run_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_verification_run_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_verification_run_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_verification_run_protocol_idx
    ON research_verification_run (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_verification_run ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_verification_run FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_verification_run FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_verification_run_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a verification pass is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a new verification pass is a new research.verification_run';
END;
$$;

CREATE TRIGGER research_verification_run_immutable
    BEFORE UPDATE OR DELETE ON research_verification_run
    FOR EACH ROW EXECUTE FUNCTION refuse_research_verification_run_rewrite();
