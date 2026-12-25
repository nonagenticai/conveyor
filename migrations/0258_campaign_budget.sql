-- 0258_campaign_budget.sql — WP-CB: campaign-programme spend budget, read-time usage roll-up and
-- crossing approval link (M5A.5, M3.3, D9).
--
-- One campaign-programme budget per campaign, in USD, plus an append-only link between a budget
-- crossing and the existing `approval` gate row that a person decides. No second meter is
-- created: the usage roll-up is computed at read time from the existing spend ledgers
-- (`inference_call` priced from `commercial_price`, `tool_call.cost` for non-capturing handlers)
-- and the existing `usage_event` ledger; no usage row or counter is stored here.
--
-- Expand-only: two new tenant-scoped tables, one additive `(tenant_id, id)` unique key on
-- `approval` (backs the tenant-composite FK from the approval link) and one partial unique index
-- on `approval` that stops two pending budget approvals for the same campaign budget. No existing
-- table is altered otherwise, no row changes meaning, and the schema-wide runtime GRANT in
-- `scripts/grants-runtime.sql` (re-applied after every migration) covers the new tables.
--
--   * `campaign_budget` — the campaign's programme spend budget: `ceiling_usd` (numeric, USD),
--     an optional earlier `approval_threshold_usd` (never above the ceiling) and the row version.
--     One budget per campaign per tenant (`campaign_budget_campaign_key`).
--   * `campaign_budget_approval` — the crossing/approval link: one append-only row per approval
--     gate opened for a crossing (`trigger_kind` = `ceiling` or `threshold`), carrying the
--     proposed ceiling and the observed spend snapshot at request time. The gate row itself is
--     the existing `approval` row (`gate = 'campaign.budget'`); its status is the one approval
--     state (never duplicated here), and an approved row whose target matches is what raises the
--     effective ceiling at read time. A person decides it through `approvals.decide`; the
--     requester cannot decide (store-level separation of duties), and no action self-approves.
--
-- RLS is ENABLE + FORCE with one `tenant_isolation` policy on `app_current_tenant()` on both
-- tables; every store statement also binds `tenant_id` explicitly. Tenant-composite FKs
-- `(tenant_id, x)` -> `(tenant_id, id)` bind the new tables to `campaign`, each other and
-- `approval` (FK checks bypass RLS).

-- ── additive tenant-composite key on approval (approved links are tenant-bound) ───────────
ALTER TABLE approval
    ADD CONSTRAINT approval_tenant_id_key UNIQUE (tenant_id, id);

-- ── campaign_budget — one USD spend budget per campaign-programme ─────────────────────────
CREATE TABLE campaign_budget (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id            uuid NOT NULL,
    ceiling_usd            numeric(18,6) NOT NULL CHECK (ceiling_usd >= 0),
    approval_threshold_usd numeric(18,6)
                           CHECK (approval_threshold_usd IS NULL
                                  OR (approval_threshold_usd >= 0
                                      AND approval_threshold_usd <= ceiling_usd)),
    version                bigint NOT NULL DEFAULT 1,
    created_by             uuid,
    created_at             timestamptz NOT NULL DEFAULT now(),
    updated_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_budget_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT campaign_budget_campaign_key UNIQUE (tenant_id, campaign_id),
    CONSTRAINT campaign_budget_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_budget_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT campaign_budget_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX campaign_budget_tenant_created_idx
    ON campaign_budget (tenant_id, created_at DESC, id);

ALTER TABLE campaign_budget ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_budget FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_budget FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── campaign_budget_approval — append-only crossing / approval link ────────────────────────
CREATE TABLE campaign_budget_approval (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    budget_id            uuid NOT NULL,
    campaign_id          uuid NOT NULL,
    approval_id          uuid NOT NULL,
    trigger_kind         text NOT NULL CHECK (trigger_kind IN ('ceiling', 'threshold')),
    proposed_ceiling_usd numeric(18,6) NOT NULL CHECK (proposed_ceiling_usd > 0),
    observed_spent_usd   numeric(18,6) NOT NULL DEFAULT 0 CHECK (observed_spent_usd >= 0),
    target               text NOT NULL CHECK (btrim(target) <> ''),
    requested_by         uuid,
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_budget_approval_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT campaign_budget_approval_approval_key UNIQUE (tenant_id, approval_id),
    CONSTRAINT campaign_budget_approval_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_budget_approval_budget_fk
        FOREIGN KEY (tenant_id, budget_id)
        REFERENCES campaign_budget (tenant_id, id),
    CONSTRAINT campaign_budget_approval_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id),
    CONSTRAINT campaign_budget_approval_approval_fk
        FOREIGN KEY (tenant_id, approval_id)
        REFERENCES approval (tenant_id, id),
    CONSTRAINT campaign_budget_approval_requested_by_fk
        FOREIGN KEY (requested_by) REFERENCES app_user (id)
);
CREATE INDEX campaign_budget_approval_budget_idx
    ON campaign_budget_approval (tenant_id, budget_id, created_at DESC, id);

ALTER TABLE campaign_budget_approval ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_budget_approval FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_budget_approval FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- At most one pending budget approval per campaign budget. The existing `uq_appr_pending` is
-- (tenant_id, run_id, gate) and run_id is NULL here, so this partial index is the guarantee.
CREATE UNIQUE INDEX uq_approval_campaign_budget_pending
    ON approval (tenant_id, (meta->>'campaign_budget_id'))
    WHERE gate = 'campaign.budget' AND status = 'pending';

-- ── append-only guard on the crossing link ────────────────────────────────────────────────
-- The gate row's status is the one mutable approval state; the crossing link is a fact fixed at
-- insert, so a rewrite or deletion of the link is refused in the database itself.
CREATE FUNCTION refuse_campaign_budget_approval_rewrite() RETURNS trigger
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
        RAISE EXCEPTION 'campaign_budget_approval is append-only: delete is refused'
            USING ERRCODE = '23514';
    END IF;
    RAISE EXCEPTION 'campaign_budget_approval is append-only: update is refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER campaign_budget_approval_append_only
    BEFORE UPDATE OR DELETE ON campaign_budget_approval
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_budget_approval_rewrite();
