-- 0255_campaign_diagnostics.sql — WP-M5 (C2 campaign-scoped diagnostics): local diagnostic
-- measurements tied to one campaign and one real `analyse.*` invocation.
--
-- Expand-only: one new tenant-scoped append-only table beside the existing campaign/lead/
-- handover and action_invocation rows. No existing row changes meaning; the only change to an
-- existing table is the additive `(tenant_id, id)` unique constraint on `campaign` and
-- `action_invocation` that backs the tenant-composite foreign keys below (both hold because
-- `id` is already the primary key). The schema-wide runtime GRANT in
-- scripts/grants-runtime.sql (re-applied after every migration) covers the new table; the
-- append-only guarantee is enforced by the trigger below so it does not depend on that file.
--
--   * `campaign_diagnostic` — one append-only diagnostic measurement for a campaign, pinned to
--     the existing `analyse.*` action invocation that produced it (`action`, `input_hash` and
--     `outcome = 'ok'` copied from the invocation row, never fabricated). The measured figures
--     (`leads_count`, `consented_count`, `qualified_count`, `handovers_count`, `conversions`,
--     `inference_calls`, `cost_usd`) are read-time counts over the tenant's lead,
--     lead_qualification, lead_handover, sales_transition and inference_call rows for the
--     campaign inside `[period_start, period_end)`; no metric is accepted from the caller and
--     no figure is stored anywhere else. `measures` is the same measured object with the
--     provenance copy; `summary` is the deterministic text derived from it.
--   * One diagnostic per `analyse.*` action invocation per tenant (`uq_campaign_diagnostic_
--     invocation`), matching `gtm_measurement` provenance uniqueness. The invocation link is
--     `ON DELETE SET NULL (analyse_action_invocation_id)` (the 0209/0249 column-list pattern)
--     so `action_invocation.prune` detaches the link without erasing the append-only row.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156/0192/0249 pattern), the table
-- carries tenant-composite FKs to `campaign` and `action_invocation`, and every statement in
-- the store and action layers also binds `tenant_id` explicitly.

-- ── tenant-composite keys on the referenced tables (additive) ─────────────────────────────
ALTER TABLE campaign
    ADD CONSTRAINT campaign_tenant_id_key UNIQUE (tenant_id, id);
ALTER TABLE action_invocation
    ADD CONSTRAINT action_invocation_tenant_id_key UNIQUE (tenant_id, id);

-- ── campaign_diagnostic — append-only measured diagnostic for one campaign ────────────────
CREATE TABLE campaign_diagnostic (
    id                           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                    uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id                  uuid NOT NULL,
    analyse_action_invocation_id uuid,
    action                       text NOT NULL CHECK (action LIKE 'analyse.%'),
    input_hash                   text NOT NULL CHECK (btrim(input_hash) <> ''),
    outcome                      text NOT NULL DEFAULT 'ok' CHECK (outcome = 'ok'),
    period_start                 timestamptz NOT NULL,
    period_end                   timestamptz NOT NULL,
    leads_count                  bigint NOT NULL DEFAULT 0 CHECK (leads_count >= 0),
    consented_count              bigint NOT NULL DEFAULT 0 CHECK (consented_count >= 0),
    qualified_count              bigint NOT NULL DEFAULT 0 CHECK (qualified_count >= 0),
    handovers_count              bigint NOT NULL DEFAULT 0 CHECK (handovers_count >= 0),
    conversions                  bigint NOT NULL DEFAULT 0 CHECK (conversions >= 0),
    inference_calls              bigint NOT NULL DEFAULT 0 CHECK (inference_calls >= 0),
    cost_usd                     numeric(18,6) NOT NULL DEFAULT 0
                                 CHECK (cost_usd >= 0),
    measures                     jsonb NOT NULL DEFAULT '{}'::jsonb
                                 CHECK (jsonb_typeof(measures) = 'object'),
    summary                      text NOT NULL CHECK (btrim(summary) <> ''),
    created_by                   uuid,
    created_at                   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_diagnostic_period_shape CHECK (period_end >= period_start),
    CONSTRAINT campaign_diagnostic_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_diagnostic_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id),
    CONSTRAINT campaign_diagnostic_invocation_fk
        FOREIGN KEY (tenant_id, analyse_action_invocation_id)
        REFERENCES action_invocation (tenant_id, id)
        ON DELETE SET NULL (analyse_action_invocation_id),
    CONSTRAINT campaign_diagnostic_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

-- One diagnostic per analyse.* action invocation per tenant: provenance is a fact of the
-- invocation and is measured once, even if a later call names the same invocation.
CREATE UNIQUE INDEX uq_campaign_diagnostic_invocation
    ON campaign_diagnostic (tenant_id, analyse_action_invocation_id)
    WHERE analyse_action_invocation_id IS NOT NULL;
CREATE INDEX campaign_diagnostic_campaign_idx
    ON campaign_diagnostic (tenant_id, campaign_id, created_at DESC, id DESC);

ALTER TABLE campaign_diagnostic ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_diagnostic FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_diagnostic FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only guard ─────────────────────────────────────────────────────────────────────
-- A diagnostic row is a fact: every column is fixed at insert. The single permitted update is
-- the `ON DELETE SET NULL` detach of `analyse_action_invocation_id` when action_invocation.prune
-- removes an aged invocation; every other UPDATE and every DELETE is refused in the database
-- itself, independent of the runtime role's grants.
CREATE FUNCTION refuse_campaign_diagnostic_rewrite() RETURNS trigger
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
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'campaign_diagnostic is append-only: delete is refused'
            USING ERRCODE = '23514';
    END IF;
    IF NEW.analyse_action_invocation_id IS NOT NULL
       OR NEW.analyse_action_invocation_id IS NOT DISTINCT FROM OLD.analyse_action_invocation_id
       OR NEW.id IS DISTINCT FROM OLD.id
       OR NEW.tenant_id IS DISTINCT FROM OLD.tenant_id
       OR NEW.campaign_id IS DISTINCT FROM OLD.campaign_id
       OR NEW.action IS DISTINCT FROM OLD.action
       OR NEW.input_hash IS DISTINCT FROM OLD.input_hash
       OR NEW.outcome IS DISTINCT FROM OLD.outcome
       OR NEW.period_start IS DISTINCT FROM OLD.period_start
       OR NEW.period_end IS DISTINCT FROM OLD.period_end
       OR NEW.leads_count IS DISTINCT FROM OLD.leads_count
       OR NEW.consented_count IS DISTINCT FROM OLD.consented_count
       OR NEW.qualified_count IS DISTINCT FROM OLD.qualified_count
       OR NEW.handovers_count IS DISTINCT FROM OLD.handovers_count
       OR NEW.conversions IS DISTINCT FROM OLD.conversions
       OR NEW.inference_calls IS DISTINCT FROM OLD.inference_calls
       OR NEW.cost_usd IS DISTINCT FROM OLD.cost_usd
       OR NEW.measures IS DISTINCT FROM OLD.measures
       OR NEW.summary IS DISTINCT FROM OLD.summary
       OR NEW.created_by IS DISTINCT FROM OLD.created_by
       OR NEW.created_at IS DISTINCT FROM OLD.created_at
    THEN
        RAISE EXCEPTION
            'campaign_diagnostic is append-only: only provenance detach is allowed'
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER campaign_diagnostic_append_only
    BEFORE UPDATE OR DELETE ON campaign_diagnostic
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_diagnostic_rewrite();
