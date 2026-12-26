-- 0279_research_rights_grant.sql — R20-A of the research capability (S1 of the session-8
-- source-delta register; PLAN.md § R20-A; tracking issue #3423): per-(action × use_basis)
-- content-rights grants.
--
-- A rights snapshot recorded on `research_source` / `research_evidence` carries the legacy
-- boolean flags (`store`, `display`, `export`, `process`, `redistribute`) and, from R20-A,
-- per-use-basis flags (`store`, `display`, `export`, `analysis_input`, `redistribute`,
-- `provider_send`, `model_inference`, `translation`) plus territory, attribution, expiry and
-- link-only constraints. `research_rights_grant` is the override layer: an append-only row
-- grants or refuses one `use_basis` for one subject (tenant-wide, a source or an evidence row)
-- and one action (`*` = every action). A changed grant is a new row; the latest row per
-- (subject, action, use_basis) wins, a subject row beats a tenant row, an exact action beats
-- the wildcard.
--
--   research_rights_grant — one append-only rights grant row (tenant-scoped).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the trigger below refuses them at the database).
--
-- Expand only: one new tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TABLE research_rights_grant (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    subject_kind text NOT NULL
                  CHECK (subject_kind IN ('tenant', 'source', 'evidence')),
    subject_id  uuid,
    action      text NOT NULL CHECK (char_length(action) BETWEEN 1 AND 64),
    use_basis   text NOT NULL
                  CHECK (use_basis IN ('store', 'display', 'export', 'analysis_input',
                                       'redistribute', 'provider_send', 'model_inference',
                                       'translation')),
    allowed     boolean NOT NULL,
    territory   jsonb NOT NULL DEFAULT '[]'::jsonb
                  CHECK (jsonb_typeof(territory) = 'array'),
    attribution text,
    expires_at  timestamptz,
    link_only   boolean NOT NULL DEFAULT false,
    note        text NOT NULL DEFAULT '',
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_rights_grant_subject_check
        CHECK ((subject_kind = 'tenant') = (subject_id IS NULL)),
    CONSTRAINT research_rights_grant_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_rights_grant_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_rights_grant_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_rights_grant_subject_idx
    ON research_rights_grant (tenant_id, subject_kind, subject_id, action, use_basis,
                              created_at DESC, id DESC);

ALTER TABLE research_rights_grant ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_rights_grant FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_rights_grant FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_rights_grant_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a rights grant is an append-only fact; a change is a new grant row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'record the change with research.rights_set; the latest row wins';
END;
$$;

CREATE TRIGGER research_rights_grant_immutable
    BEFORE UPDATE OR DELETE ON research_rights_grant
    FOR EACH ROW EXECUTE FUNCTION refuse_research_rights_grant_rewrite();
