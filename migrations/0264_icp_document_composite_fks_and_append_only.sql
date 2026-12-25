-- 0264_icp_document_composite_fks_and_append_only.sql — session-23 validator-deep follow-up.
--
-- Two corrections to migration 0259 (forward only; 0259 is not edited):
--
--   1. The four document references added by 0259 (`icp_profile.source_document_id`,
--      `icp_persona.source_document_id`, `icp_segment.source_document_id`,
--      `strategy_artefact.document_id`) were single-column FKs to `document(id)`, so a
--      cross-tenant document id passed the FK and was refused only later by the RLS read.
--      They become tenant-composite FKs `(tenant_id, x) -> document(tenant_id, id)`. The
--      backing unique key `document_tenant_id_key UNIQUE (tenant_id, id)` is added by migration
--      0261; this migration creates it idempotently if absent so 0264 is safe in isolation.
--      The `created_by`/`updated_by` references to `app_user(id)` stay single-column on purpose:
--      `app_user` is the global identity row (tenancy allowlist), scoped by `membership`.
--
--   2. `scripts/grants-runtime.sql` revokes UPDATE/DELETE on `campaign_target` and
--      `campaign_member` as append-only tables, but 0259 left them without the rewrite guard
--      that `campaign_transition` carries. This migration adds the same BEFORE UPDATE OR DELETE
--      trigger to both (no store path updates or deletes either table).

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint WHERE conname = 'document_tenant_id_key'
    ) THEN
        ALTER TABLE document ADD CONSTRAINT document_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
END $$;

ALTER TABLE icp_profile DROP CONSTRAINT icp_profile_source_document_fk;
ALTER TABLE icp_profile
    ADD CONSTRAINT icp_profile_source_document_fk
    FOREIGN KEY (tenant_id, source_document_id) REFERENCES document (tenant_id, id);

ALTER TABLE icp_persona DROP CONSTRAINT icp_persona_source_document_fk;
ALTER TABLE icp_persona
    ADD CONSTRAINT icp_persona_source_document_fk
    FOREIGN KEY (tenant_id, source_document_id) REFERENCES document (tenant_id, id);

ALTER TABLE icp_segment DROP CONSTRAINT icp_segment_source_document_fk;
ALTER TABLE icp_segment
    ADD CONSTRAINT icp_segment_source_document_fk
    FOREIGN KEY (tenant_id, source_document_id) REFERENCES document (tenant_id, id);

ALTER TABLE strategy_artefact DROP CONSTRAINT strategy_artefact_document_fk;
ALTER TABLE strategy_artefact
    ADD CONSTRAINT strategy_artefact_document_fk
    FOREIGN KEY (tenant_id, document_id) REFERENCES document (tenant_id, id);

CREATE FUNCTION refuse_campaign_target_member_rewrite() RETURNS trigger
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
    RAISE EXCEPTION '% is append-only: update and delete are refused', TG_TABLE_NAME
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER campaign_target_append_only
    BEFORE UPDATE OR DELETE ON campaign_target
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_target_member_rewrite();

CREATE TRIGGER campaign_member_append_only
    BEFORE UPDATE OR DELETE ON campaign_member
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_target_member_rewrite();
