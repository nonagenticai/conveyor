-- 0288_research_object.sql — R20-G of the research capability (session-8 source-delta register
-- S7; PLAN.md § R20-G; tracking issue #3423): the ResearchObject study grouping.
--
-- A ResearchObject groups the reports of one study: exactly one primary report
-- (`role = 'primary'`) and zero or more included reports (`role = 'included'`). Membership is
-- included-only — there is no excluded role — and a member may join only after the report is
-- cited: at least one `research_evidence` row must name it (the citation precondition enforced
-- by the store and the trigger below).
--
--   research_object        — one study grouping (tenant-scoped, append-only).
--   research_object_member — one member of a grouping (tenant-scoped, append-only).
--
-- Tenant-scoped with ENABLE + FORCE RLS; append-only (the runtime grants revoke UPDATE/DELETE
-- and the triggers below refuse them at the database).
--
-- Expand only: two new tenant-scoped tables and their immutability triggers.
-- Forward only: never edit after this slice closes (CONTRACT §2).

CREATE TABLE research_object (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    title               text NOT NULL CHECK (btrim(title) <> ''),
    description         text NOT NULL DEFAULT '',
    meta                jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(meta) = 'object'),
    created_by          uuid,
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_object_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_object_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_object_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_object_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_object_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_object_project_idx
    ON research_object (tenant_id, project_id, created_at DESC, id DESC);

ALTER TABLE research_object ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_object FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_object FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE research_object_member (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    object_id          uuid NOT NULL,
    role               text NOT NULL CHECK (role IN ('primary', 'included')),
    document_id        uuid,
    research_source_id uuid,
    evidence_id        uuid,
    note               text NOT NULL DEFAULT '',
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_object_member_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_object_member_object_fk FOREIGN KEY (tenant_id, object_id)
        REFERENCES research_object (tenant_id, id),
    CONSTRAINT research_object_member_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_object_member_source_fk FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_object_member_evidence_fk FOREIGN KEY (tenant_id, evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT research_object_member_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_object_member_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_object_member_one_target_chk CHECK (
        (CASE WHEN document_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN research_source_id IS NOT NULL THEN 1 ELSE 0 END)
        + (CASE WHEN evidence_id IS NOT NULL THEN 1 ELSE 0 END) = 1
    )
);
-- One primary report per ResearchObject.
CREATE UNIQUE INDEX research_object_member_one_primary_idx
    ON research_object_member (tenant_id, object_id)
    WHERE role = 'primary';
-- One membership per object and report.
CREATE UNIQUE INDEX research_object_member_unique_document_idx
    ON research_object_member (tenant_id, object_id, document_id)
    WHERE document_id IS NOT NULL;
CREATE UNIQUE INDEX research_object_member_unique_source_idx
    ON research_object_member (tenant_id, object_id, research_source_id)
    WHERE research_source_id IS NOT NULL;
CREATE UNIQUE INDEX research_object_member_unique_evidence_idx
    ON research_object_member (tenant_id, object_id, evidence_id)
    WHERE evidence_id IS NOT NULL;

ALTER TABLE research_object_member ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_object_member FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_object_member FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── the citation precondition at the database: a member must be cited by research_evidence ──
CREATE FUNCTION research_object_member_requires_citation() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    cited boolean;
BEGIN
    IF NEW.document_id IS NOT NULL THEN
        SELECT EXISTS (
            SELECT 1 FROM research_evidence
             WHERE tenant_id = NEW.tenant_id AND document_id = NEW.document_id
        ) INTO cited;
    ELSIF NEW.research_source_id IS NOT NULL THEN
        SELECT EXISTS (
            SELECT 1 FROM research_evidence
             WHERE tenant_id = NEW.tenant_id AND research_source_id = NEW.research_source_id
        ) INTO cited;
    ELSE
        SELECT EXISTS (
            SELECT 1 FROM research_evidence
             WHERE tenant_id = NEW.tenant_id AND id = NEW.evidence_id
        ) INTO cited;
    END IF;
    IF NOT cited THEN
        RAISE EXCEPTION 'the member is not cited by any research_evidence row'
            USING ERRCODE = '23514',
                  HINT = 'capture evidence citing the report before joining it to a research object';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_object_member_citation
    BEFORE INSERT ON research_object_member
    FOR EACH ROW EXECUTE FUNCTION research_object_member_requires_citation();

-- ── append-only rows: refuse UPDATE and DELETE at the database too ────────────────────────
CREATE FUNCTION refuse_research_object_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a research object grouping is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a changed grouping is a new research_object';
END;
$$;

CREATE TRIGGER research_object_immutable
    BEFORE UPDATE OR DELETE ON research_object
    FOR EACH ROW EXECUTE FUNCTION refuse_research_object_rewrite();
CREATE TRIGGER research_object_member_immutable
    BEFORE UPDATE OR DELETE ON research_object_member
    FOR EACH ROW EXECUTE FUNCTION refuse_research_object_rewrite();
