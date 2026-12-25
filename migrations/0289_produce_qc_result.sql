-- 0289_produce_qc_result.sql — GTM G3: direct `produce.qc` invocation persistence.
--
-- Expand only: one new tenant-scoped append-only table. `produce.qc` is an `effect: read`
-- action; a procedure run keeps its QcOut on `run_step.output`, while a direct invocation
-- outside a procedure step previously left only the `action_invocation` metadata row. This
-- table persists the direct invocation's verdict, findings, judged media evidence and judged
-- deck evidence, with the optional caller-supplied `project_id` anchor, so the read model
-- (`crates/store/src/qc_read.rs`) can return direct results alongside run-step findings.
--
-- The project reference is tenant-composite (`(tenant_id, project_id) -> project(tenant_id, id)`,
-- backed by the additive key added in 0249); the handler validates the project in the caller's
-- tenant before writing. `action_invocation` is written after the handler returns, so this table
-- records provenance through `request_id` and `actor_id` rather than inventing an invocation id.
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156/0192/0249/0255/0261 pattern); the
-- append-only guarantee is enforced by the trigger below, independent of the runtime grants.
-- No existing table is altered. Forward only: never edit after this slice closes
-- (migrations/README.md).

CREATE TABLE produce_qc_result (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    project_id uuid,
    action     text NOT NULL DEFAULT 'produce.qc'
               CHECK (action = 'produce.qc'),
    request_id text,
    actor_id   uuid,
    verdict    text NOT NULL CHECK (verdict IN ('pass', 'fail')),
    findings   jsonb NOT NULL DEFAULT '[]'::jsonb
               CHECK (jsonb_typeof(findings) = 'array'),
    evidence   jsonb NOT NULL DEFAULT '[]'::jsonb
               CHECK (jsonb_typeof(evidence) = 'array'),
    decks      jsonb NOT NULL DEFAULT '[]'::jsonb
               CHECK (jsonb_typeof(decks) = 'array'),
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT produce_qc_result_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT produce_qc_result_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT produce_qc_result_actor_fk FOREIGN KEY (actor_id)
        REFERENCES app_user (id),
    CONSTRAINT produce_qc_result_request_id_not_blank
        CHECK (request_id IS NULL OR btrim(request_id) <> '')
);

CREATE INDEX produce_qc_result_project_idx
    ON produce_qc_result (tenant_id, project_id, created_at DESC, id DESC);

ALTER TABLE produce_qc_result ENABLE ROW LEVEL SECURITY;
ALTER TABLE produce_qc_result FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON produce_qc_result FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only guard ─────────────────────────────────────────────────────────────────────
-- A direct QC result is a recorded fact: every column is fixed at insert and UPDATE/DELETE is
-- refused in the database itself, independent of the runtime role's grants.
CREATE FUNCTION refuse_produce_qc_result_rewrite() RETURNS trigger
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
    RAISE EXCEPTION 'produce_qc_result is append-only: update and delete are refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER produce_qc_result_append_only
    BEFORE UPDATE OR DELETE ON produce_qc_result
    FOR EACH ROW
    EXECUTE FUNCTION refuse_produce_qc_result_rewrite();
