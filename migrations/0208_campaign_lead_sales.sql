-- 0208_campaign_lead_sales.sql — AS-31 campaign/lead intake and AS-33 sales lead-to-order
-- (conveyor#2719).
--
-- The campaign, lead and sales-transition records are typed rows beside the card board spine:
-- a lead is one typed card (card_type `crm_lead`) with its custom fields, and its consent and
-- accountable seat are recorded here so an outbound message can refuse an unconsented lead.
-- A sales transition records the procedure step and the evidence that moved the lead card.
--
-- Every table carries tenant_id and FORCE ROW LEVEL SECURITY; the schema-wide runtime grant in
-- scripts/grants-runtime.sql covers them.

-- ── campaign ──────────────────────────────────────────────────────────────────────────────
CREATE TABLE campaign (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    name             text NOT NULL,
    brief            jsonb NOT NULL DEFAULT '{}'::jsonb,
    accountable_seat uuid NOT NULL,
    status           text NOT NULL DEFAULT 'active'
                     CHECK (status IN ('draft', 'active', 'archived')),
    lead_card_id     uuid,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT campaign_accountable_seat_fk
        FOREIGN KEY (accountable_seat) REFERENCES app_user (id),
    CONSTRAINT campaign_lead_card_fk
        FOREIGN KEY (lead_card_id) REFERENCES card (id)
);
CREATE INDEX campaign_tenant_created_idx ON campaign (tenant_id, created_at DESC, id);

ALTER TABLE campaign ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── lead ──────────────────────────────────────────────────────────────────────────────────
-- One lead per card. Consent to contact is recorded only when granted; an unconsented lead
-- has no recorded consent and the outbound surface refuses the step before any message row.
CREATE TABLE lead (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id         uuid,
    card_id             uuid NOT NULL,
    name                text NOT NULL,
    email               text,
    source              text NOT NULL DEFAULT 'intake',
    accountable_seat    uuid NOT NULL,
    consent_to_contact  boolean NOT NULL DEFAULT false,
    consent_recorded_at timestamptz,
    qualification       jsonb NOT NULL DEFAULT '{}'::jsonb,
    version             bigint NOT NULL DEFAULT 1,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT lead_campaign_fk FOREIGN KEY (campaign_id) REFERENCES campaign (id),
    CONSTRAINT lead_card_fk FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT lead_accountable_seat_fk
        FOREIGN KEY (accountable_seat) REFERENCES app_user (id),
    CONSTRAINT lead_consent_recorded_shape
        CHECK (NOT consent_to_contact OR consent_recorded_at IS NOT NULL)
);
CREATE UNIQUE INDEX lead_tenant_card_key ON lead (tenant_id, card_id);
CREATE INDEX lead_campaign_idx ON lead (tenant_id, campaign_id)
    WHERE campaign_id IS NOT NULL;

ALTER TABLE lead ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_transition ──────────────────────────────────────────────────────────────────────
-- One recorded advance of a lead card along a published sales procedure: the step, the lane
-- the card moved from and to, its state and the evidence supplied with the advance.
CREATE TABLE sales_transition (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    card_id          uuid NOT NULL,
    process_id       uuid NOT NULL,
    process_key      text NOT NULL,
    process_step_id  uuid,
    step_position    int NOT NULL CHECK (step_position >= 1),
    step_action      text,
    step_gate        text,
    from_list_id     uuid NOT NULL,
    to_list_id       uuid NOT NULL,
    from_state       text NOT NULL,
    to_state         text NOT NULL,
    evidence         jsonb NOT NULL DEFAULT '{}'::jsonb,
    accountable_seat uuid NOT NULL,
    actor_id         uuid NOT NULL,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_transition_card_fk FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT sales_transition_process_fk FOREIGN KEY (process_id) REFERENCES process (id),
    CONSTRAINT sales_transition_step_fk FOREIGN KEY (process_step_id) REFERENCES process_step (id),
    CONSTRAINT sales_transition_from_list_fk FOREIGN KEY (from_list_id) REFERENCES list (id),
    CONSTRAINT sales_transition_to_list_fk FOREIGN KEY (to_list_id) REFERENCES list (id),
    CONSTRAINT sales_transition_accountable_fk
        FOREIGN KEY (accountable_seat) REFERENCES app_user (id),
    CONSTRAINT sales_transition_actor_fk FOREIGN KEY (actor_id) REFERENCES app_user (id)
);
CREATE INDEX sales_transition_card_idx
    ON sales_transition (tenant_id, card_id, created_at DESC, id);

ALTER TABLE sales_transition ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_transition FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_transition FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
