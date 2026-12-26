-- 0256_research_compat.sql — R9-B of the research capability: the thin primitives that close the
-- apps/scientific evidence-review gap list (docs/plans/research-capability/SCIENTIFIC-COMPAT.md;
-- PLAN.md § R9; tracking issue #3423).
--
-- The apps/scientific evidence-review surface stays the review-lifecycle owner; these three
-- append-only tenant-scoped tables are the kernel side of the compatibility map:
--
--   research_import_batch   — one bibliographic import batch over research_source: the source
--                             system, the pinned protocol version and the imported/quarantined
--                             record counts.
--   research_import_record  — one submitted record of a batch: imported (a research_source row
--                             exists) or quarantined with a closed-set reason. Quarantine is a
--                             record status, not a separate table.
--   research_export         — one sealed export bundle over a published research_output: the
--                             pinned JSON document, the canonical bundle manifest and its
--                             content hash. Only a published output may be exported (guard below).
--
-- All three are tenant-scoped with ENABLE + FORCE RLS and tenant-composite FKs, and append-only
-- (the runtime grants revoke UPDATE/DELETE and the trigger below refuses them at the database).
--
-- Expand-only: three new tenant-scoped tables, one insert guard and one immutability trigger
-- function. Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_import_batch — one bibliographic import batch ───────────────────────────────
CREATE TABLE research_import_batch (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    project_id          uuid NOT NULL,
    protocol_version_id uuid NOT NULL,
    source_system       text NOT NULL CHECK (btrim(source_system) <> ''),
    record_count        integer NOT NULL CHECK (record_count >= 0),
    imported_count      integer NOT NULL DEFAULT 0 CHECK (imported_count >= 0),
    quarantined_count   integer NOT NULL DEFAULT 0 CHECK (quarantined_count >= 0),
    created_by_kind     text NOT NULL DEFAULT 'user'
                        CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_import_batch_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_import_batch_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT research_import_batch_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_import_batch_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_import_batch_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_import_batch_counts_check
        CHECK (record_count = imported_count + quarantined_count)
);
CREATE INDEX research_import_batch_project_idx
    ON research_import_batch (tenant_id, project_id, created_at DESC, id DESC);
CREATE INDEX research_import_batch_protocol_version_idx
    ON research_import_batch (tenant_id, protocol_version_id, created_at DESC, id DESC);

ALTER TABLE research_import_batch ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_import_batch FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_import_batch FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_import_record — one submitted record of a batch ─────────────────────────────
CREATE TABLE research_import_record (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    import_batch_id     uuid NOT NULL,
    ordinal             integer NOT NULL CHECK (ordinal >= 0),
    research_source_id  uuid,
    status              text NOT NULL CHECK (status IN ('imported', 'quarantined')),
    quarantine_reason   text CHECK (quarantine_reason IS NULL OR quarantine_reason IN (
                            'missing_title', 'missing_identifier', 'invalid_identifier',
                            'duplicate_in_batch', 'denied_identifier', 'invalid_record')),
    raw_payload         jsonb NOT NULL CHECK (jsonb_typeof(raw_payload) = 'object'),
    record_hash         text NOT NULL CHECK (record_hash ~ '^[0-9a-f]{64}$'),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_import_record_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_import_record_import_batch_fk
        FOREIGN KEY (tenant_id, import_batch_id)
        REFERENCES research_import_batch (tenant_id, id),
    CONSTRAINT research_import_record_research_source_fk
        FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_import_record_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_import_record_imported_source_check
        CHECK (status <> 'imported' OR research_source_id IS NOT NULL),
    CONSTRAINT research_import_record_quarantine_required_check
        CHECK (status <> 'quarantined' OR quarantine_reason IS NOT NULL),
    CONSTRAINT research_import_record_imported_no_reason_check
        CHECK (status <> 'imported' OR quarantine_reason IS NULL)
);
CREATE INDEX research_import_record_batch_idx
    ON research_import_record (tenant_id, import_batch_id, ordinal ASC);
CREATE INDEX research_import_record_source_idx
    ON research_import_record (tenant_id, research_source_id)
    WHERE research_source_id IS NOT NULL;

ALTER TABLE research_import_record ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_import_record FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_import_record FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_export — one sealed export bundle over a published output ───────────────────
CREATE TABLE research_export (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    output_id       uuid NOT NULL,
    document_id     uuid NOT NULL,
    bundle_manifest jsonb NOT NULL CHECK (jsonb_typeof(bundle_manifest) = 'object'),
    bundle_hash     text NOT NULL CHECK (bundle_hash ~ '^[0-9a-f]{64}$'),
    created_by_kind text NOT NULL DEFAULT 'user'
                    CHECK (created_by_kind IN ('user', 'agent', 'service')),
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_export_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_export_output_fk FOREIGN KEY (tenant_id, output_id)
        REFERENCES research_output (tenant_id, id),
    CONSTRAINT research_export_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_export_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_export_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_export_content_key UNIQUE (tenant_id, output_id, bundle_hash)
);
CREATE INDEX research_export_output_idx
    ON research_export (tenant_id, output_id, created_at DESC, id DESC);

ALTER TABLE research_export ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_export FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_export FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── export guard: only a published research output may be exported ───────────────────────
CREATE FUNCTION guard_research_export_insert() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    output_status text;
BEGIN
    SELECT status INTO output_status
      FROM research_output
     WHERE tenant_id = NEW.tenant_id AND id = NEW.output_id;
    IF output_status IS NULL THEN
        RAISE EXCEPTION 'research output % does not exist in this tenant', NEW.output_id
            USING ERRCODE = '23503';
    END IF;
    IF output_status <> 'published' THEN
        RAISE EXCEPTION 'research output % is %; only a published research output may be exported',
            NEW.output_id, output_status
            USING ERRCODE = '23514',
                  HINT = 'publish the research output through its human-only gate first';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_export_guard
    BEFORE INSERT ON research_export
    FOR EACH ROW EXECUTE FUNCTION guard_research_export_insert();

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_compat_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a change is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'an import batch, an import record and an export bundle are immutable';
END;
$$;

CREATE TRIGGER research_import_batch_immutable
    BEFORE UPDATE OR DELETE ON research_import_batch
    FOR EACH ROW EXECUTE FUNCTION refuse_research_compat_rewrite();

CREATE TRIGGER research_import_record_immutable
    BEFORE UPDATE OR DELETE ON research_import_record
    FOR EACH ROW EXECUTE FUNCTION refuse_research_compat_rewrite();

CREATE TRIGGER research_export_immutable
    BEFORE UPDATE OR DELETE ON research_export
    FOR EACH ROW EXECUTE FUNCTION refuse_research_compat_rewrite();
