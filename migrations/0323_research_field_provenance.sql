-- 0286_research_field_provenance.sql — R20-M of the research capability (session-8
-- source-delta register S13; PLAN.md § R20-M; tracking issue #3423): field-level provenance
-- and typed absence/completeness claims.
--
-- One row pins where one field of an observation, claim or evidence row came from: a JSON
-- pointer (`field_path`, RFC 6901 — empty for the whole record) names the field, `presence`
-- says whether the field is present or absent, `absence_reason` types an absence
-- (`not_reported | not_applicable | withheld | unavailable | not_searched`), `completeness`
-- carries the completeness claim (`complete | partial | unknown`), and `evidence_id` /
-- `locator` point at the evidence that supports the field or its absence.
--
--   research_field_provenance — one append-only field-provenance row (tenant-scoped).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the trigger below refuses them at the database).
--
-- Expand only: one new tenant-scoped table and one immutability trigger function.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TABLE research_field_provenance (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    target_kind         text NOT NULL
                        CHECK (target_kind IN ('observation', 'claim', 'evidence')),
    target_id           uuid NOT NULL,
    field_path          text NOT NULL DEFAULT ''
                        CHECK (field_path = '' OR field_path ~ '^/'),
    presence            text NOT NULL CHECK (presence IN ('present', 'absent')),
    absence_reason      text CHECK (absence_reason IS NULL OR absence_reason IN
                        ('not_reported', 'not_applicable', 'withheld', 'unavailable',
                         'not_searched')),
    completeness        text NOT NULL DEFAULT 'unknown'
                        CHECK (completeness IN ('complete', 'partial', 'unknown')),
    evidence_id         uuid,
    locator             jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(locator) = 'object'),
    note                text NOT NULL DEFAULT '',
    created_by          uuid,
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_field_provenance_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_field_provenance_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_field_provenance_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_field_provenance_evidence_fk FOREIGN KEY (tenant_id, evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT research_field_provenance_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_field_provenance_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_field_provenance_absence_chk CHECK (
        (presence = 'absent' AND absence_reason IS NOT NULL)
        OR (presence = 'present' AND absence_reason IS NULL)
    )
);
CREATE INDEX research_field_provenance_target_idx
    ON research_field_provenance (tenant_id, target_kind, target_id, created_at DESC, id DESC);
CREATE INDEX research_field_provenance_project_idx
    ON research_field_provenance (tenant_id, project_id, created_at DESC, id DESC);

ALTER TABLE research_field_provenance ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_field_provenance FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_field_provenance FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_field_provenance_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a field provenance row is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed provenance row is a new research.provenance_set';
END;
$$;

CREATE TRIGGER research_field_provenance_immutable
    BEFORE UPDATE OR DELETE ON research_field_provenance
    FOR EACH ROW EXECUTE FUNCTION refuse_research_field_provenance_rewrite();
