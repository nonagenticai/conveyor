-- 0261_campaign_performance_discovery.sql — WP-M5B-M4: governed campaign-performance documents
-- (M5B.3) and M4.1 target-discovery records.
--
-- Expand-only: two new tenant-scoped append-only tables beside the existing campaign,
-- document, run, card and company/contact rows, plus one additive tenant-composite key on
-- `document` that backs the tenant-composite foreign key from the new report table (the key
-- holds because `id` is already the document primary key). No existing row changes meaning.
-- The schema-wide runtime GRANT in scripts/grants-runtime.sql (re-applied after every
-- migration) covers the new tables; the append-only guarantee is enforced by the triggers
-- below so it does not depend on that file.
--
--   * `campaign_performance_report` — one append-only governed performance report row per
--     generated document. It binds the campaign, the stored `document` (created through the
--     existing document store; kind `document` with a Markdown body and governed meta
--     `meta.kind = 'campaign_performance_report'`), the requested half-open period
--     `[period_start, period_end)`, the counts of diagnostics/measured figures/unmeasured
--     figures, and the immutable measured payload (data sources, figures with their
--     per-figure sources, unmeasured entries and diagnostics in the window). A report row is
--     a fact: every column is fixed at insert and UPDATE/DELETE is refused in the database
--     itself.
--   * `discovery_record` — one append-only record of an M4.1 discovery/enrichment recording
--     run. It binds the campaign and its ICP target profile (`icp_profile`), the CRM
--     board/lane/owner that received the typed company/contact cards, the card counts and the
--     payload naming every created company/contact card with the evidence documents it cited.
--     Evidence is an active tenant `document` in the `evidence` category; sources are a
--     closed vocabulary with no bought-list path. UPDATE/DELETE is refused by the trigger.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156/0192/0249/0255 pattern). Every
-- cross-table reference is tenant-composite and every store/action statement also binds
-- `tenant_id` explicitly.

-- ── tenant-composite key on document (additive) ──────────────────────────────────────────
ALTER TABLE document
    ADD CONSTRAINT document_tenant_id_key UNIQUE (tenant_id, id);

-- ── campaign_performance_report — append-only governed report record ─────────────────────
CREATE TABLE campaign_performance_report (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id      uuid NOT NULL,
    document_id      uuid NOT NULL,
    period_start     timestamptz NOT NULL,
    period_end       timestamptz NOT NULL,
    diagnostic_count bigint NOT NULL DEFAULT 0 CHECK (diagnostic_count >= 0),
    measured_count   bigint NOT NULL DEFAULT 0 CHECK (measured_count >= 0),
    unmeasured_count bigint NOT NULL DEFAULT 0 CHECK (unmeasured_count >= 0),
    payload          jsonb NOT NULL DEFAULT '{}'::jsonb
                     CHECK (jsonb_typeof(payload) = 'object'),
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_performance_report_period_shape
        CHECK (period_end >= period_start),
    CONSTRAINT campaign_performance_report_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_performance_report_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id),
    CONSTRAINT campaign_performance_report_document_fk
        FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT campaign_performance_report_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT campaign_performance_report_document_key
        UNIQUE (tenant_id, document_id)
);

CREATE INDEX campaign_performance_report_campaign_idx
    ON campaign_performance_report (tenant_id, campaign_id, created_at DESC, id DESC);

ALTER TABLE campaign_performance_report ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_performance_report FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_performance_report FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── discovery_record — append-only M4.1 discovery recording run ──────────────────────────
CREATE TABLE discovery_record (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id    uuid NOT NULL,
    icp_profile_id uuid NOT NULL,
    board_id       uuid NOT NULL,
    list_id        uuid NOT NULL,
    owner_id       uuid NOT NULL,
    company_count  int NOT NULL DEFAULT 0 CHECK (company_count >= 0),
    contact_count  int NOT NULL DEFAULT 0 CHECK (contact_count >= 0),
    payload        jsonb NOT NULL DEFAULT '{}'::jsonb
                   CHECK (jsonb_typeof(payload) = 'object'),
    created_by     uuid,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT discovery_record_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT discovery_record_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id),
    CONSTRAINT discovery_record_icp_profile_fk
        FOREIGN KEY (tenant_id, icp_profile_id)
        REFERENCES icp_profile (tenant_id, id),
    CONSTRAINT discovery_record_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id),
    CONSTRAINT discovery_record_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT discovery_record_tenant_id_key UNIQUE (tenant_id, id)
);

CREATE INDEX discovery_record_campaign_idx
    ON discovery_record (tenant_id, campaign_id, created_at DESC, id DESC);
CREATE INDEX discovery_record_icp_idx
    ON discovery_record (tenant_id, icp_profile_id, created_at DESC, id DESC);

ALTER TABLE discovery_record ENABLE ROW LEVEL SECURITY;
ALTER TABLE discovery_record FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON discovery_record FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only guards ───────────────────────────────────────────────────────────────────
-- Both records are facts fixed at insert: every UPDATE and DELETE is refused in the database
-- itself, independent of the runtime role's grants.
CREATE FUNCTION refuse_campaign_performance_report_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    -- A tenant removal (signup_approvals in-flight removal) cascades the tenant DELETE into
    -- this table; the cascade is the one permitted delete, and the lifecycle gate on
    -- platform_delete_tenant already proved the removal (PRV.P3).
    IF TG_OP = 'DELETE' AND EXISTS (
        SELECT 1
          FROM public.signup_approvals s
         WHERE s.tenant_id = OLD.tenant_id
           AND s.removal IS NOT NULL
           AND s.removal->>'kind' = 'removal'
           AND s.removal->>'state' IN ('pending', 'failed', 'blocked')
    ) THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'campaign_performance_report is append-only: update and delete are refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER campaign_performance_report_append_only
    BEFORE UPDATE OR DELETE ON campaign_performance_report
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_performance_report_rewrite();

CREATE FUNCTION refuse_discovery_record_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    -- A tenant removal (signup_approvals in-flight removal) cascades the tenant DELETE into
    -- this table; the cascade is the one permitted delete, and the lifecycle gate on
    -- platform_delete_tenant already proved the removal (PRV.P3).
    IF TG_OP = 'DELETE' AND EXISTS (
        SELECT 1
          FROM public.signup_approvals s
         WHERE s.tenant_id = OLD.tenant_id
           AND s.removal IS NOT NULL
           AND s.removal->>'kind' = 'removal'
           AND s.removal->>'state' IN ('pending', 'failed', 'blocked')
    ) THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'discovery_record is append-only: update and delete are refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER discovery_record_append_only
    BEFORE UPDATE OR DELETE ON discovery_record
    FOR EACH ROW
    EXECUTE FUNCTION refuse_discovery_record_rewrite();
