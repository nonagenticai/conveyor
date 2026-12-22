-- 0247_sales_pipeline.sql — Wave E WP-E1: M3 sales pipeline (local build-out, conveyor#3346).
--
-- Scope: the sales pipeline's typed records beside the existing card/board spine (D5) —
-- `sales_pipeline`, `company`, `contact`, the typed contact<->company card relation (gap G5,
-- `contact_company_link`), `opportunity`, `deal` and the M3 procedure step ledger `sales_step`.
-- Every table is tenant-scoped with ENABLE + FORCE row-level security and one `tenant_isolation`
-- policy on `app_current_tenant()`; every action query also binds `tenant_id` explicitly.
--
-- Expand-only: new tables, new constraints that empty tables satisfy, and a widening of the
-- `usage_event.kind` CHECK (the 0195 pattern) adding `sales_paid_step` so a gated, metered
-- sales step records against the tenant's existing usage ledger. No existing table is altered
-- otherwise; no RLS policy is changed; no table is dropped or renamed.
--
-- The schema-wide runtime grant in `scripts/grants-runtime.sql` (re-applied after every
-- migration) covers the new tables; no GRANT/REVOKE statement is written here.
--
-- Tenant-composite FKs (`(tenant_id, x)` -> `(tenant_id, id)`) bind the new tables to each
-- other so an FK check cannot cross tenants. FKs to existing tables (`card`, `board`, `project`,
-- `campaign`, `lead`, `document`, `approval`, `app_user`) follow the 0208/0212 pattern: the
-- single-column FK plus an explicit tenant-scoped read in the action layer.

-- ── sales_pipeline ────────────────────────────────────────────────────────────────────────
-- One sales pipeline binds an existing project board (whose columns are the stages) to the M3
-- procedure stage list and an optional campaign/project anchor.
CREATE TABLE sales_pipeline (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    name           text NOT NULL,
    board_id       uuid NOT NULL,
    project_id     uuid,
    campaign_id    uuid,
    procedure_key  text NOT NULL DEFAULT 'sales.m3',
    stages         jsonb NOT NULL DEFAULT '[]'::jsonb,
    status         text NOT NULL DEFAULT 'active'
                   CHECK (status IN ('draft', 'active', 'archived')),
    version        bigint NOT NULL DEFAULT 1,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_pipeline_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_pipeline_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT sales_pipeline_procedure_not_blank CHECK (btrim(procedure_key) <> ''),
    CONSTRAINT sales_pipeline_stages_array
        CHECK (jsonb_typeof(stages) = 'array'),
    CONSTRAINT sales_pipeline_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_pipeline_board_fk
        FOREIGN KEY (board_id) REFERENCES board (id),
    CONSTRAINT sales_pipeline_project_fk
        FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT sales_pipeline_campaign_fk
        FOREIGN KEY (campaign_id) REFERENCES campaign (id)
);
CREATE INDEX sales_pipeline_tenant_created_idx
    ON sales_pipeline (tenant_id, created_at DESC, id);
CREATE INDEX sales_pipeline_board_idx ON sales_pipeline (tenant_id, board_id);
CREATE INDEX sales_pipeline_campaign_idx ON sales_pipeline (tenant_id, campaign_id)
    WHERE campaign_id IS NOT NULL;

ALTER TABLE sales_pipeline ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_pipeline FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_pipeline FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── company ───────────────────────────────────────────────────────────────────────────────
-- A company is a typed `crm_company` card plus this typed row (D5: no second CRM store).
CREATE TABLE company (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    card_id     uuid NOT NULL,
    name        text NOT NULL,
    domain      text,
    website     text,
    owner_id    uuid NOT NULL,
    attributes  jsonb NOT NULL DEFAULT '{}'::jsonb,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT company_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT company_tenant_card_key UNIQUE (tenant_id, card_id),
    CONSTRAINT company_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT company_domain_lower
        CHECK (domain IS NULL OR (domain <> '' AND domain = lower(domain))),
    CONSTRAINT company_website_not_blank
        CHECK (website IS NULL OR btrim(website) <> ''),
    CONSTRAINT company_attributes_object
        CHECK (jsonb_typeof(attributes) = 'object'),
    CONSTRAINT company_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT company_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT company_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id)
);
CREATE INDEX company_tenant_created_idx ON company (tenant_id, created_at DESC, id);
CREATE INDEX company_owner_idx ON company (tenant_id, owner_id);

ALTER TABLE company ENABLE ROW LEVEL SECURITY;
ALTER TABLE company FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON company FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── contact ───────────────────────────────────────────────────────────────────────────────
-- A contact is a typed `crm_contact` card plus this typed row; company membership is the typed
-- card-to-card relation below, never a scalar column on the contact.
CREATE TABLE contact (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    card_id     uuid NOT NULL,
    name        text NOT NULL,
    email       text,
    title       text,
    owner_id    uuid NOT NULL,
    attributes  jsonb NOT NULL DEFAULT '{}'::jsonb,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT contact_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT contact_tenant_card_key UNIQUE (tenant_id, card_id),
    CONSTRAINT contact_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT contact_email_lower
        CHECK (email IS NULL OR (email <> '' AND email = lower(email))),
    CONSTRAINT contact_attributes_object
        CHECK (jsonb_typeof(attributes) = 'object'),
    CONSTRAINT contact_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT contact_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT contact_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id)
);
CREATE INDEX contact_tenant_created_idx ON contact (tenant_id, created_at DESC, id);
CREATE INDEX contact_owner_idx ON contact (tenant_id, owner_id);
CREATE INDEX contact_email_idx ON contact (tenant_id, email)
    WHERE email IS NOT NULL;

ALTER TABLE contact ENABLE ROW LEVEL SECURITY;
ALTER TABLE contact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON contact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── contact_company_link (gap G5) ─────────────────────────────────────────────────────────
-- The typed card-to-card relation: a `crm_contact` card works at a `crm_company` card. It is a
-- typed row (relation, role_title, primary flag), not a generic `trace_link`; the action layer
-- verifies both cards' types inside the caller's tenant before inserting. One relation per
-- (contact card, company card); at most one primary company per contact card.
CREATE TABLE contact_company_link (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    contact_card_id  uuid NOT NULL,
    company_card_id  uuid NOT NULL,
    relation         text NOT NULL DEFAULT 'works_at'
                     CHECK (relation IN ('works_at')),
    role_title       text,
    is_primary       boolean NOT NULL DEFAULT false,
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT contact_company_link_not_self
        CHECK (contact_card_id <> company_card_id),
    CONSTRAINT contact_company_link_unique
        UNIQUE (tenant_id, contact_card_id, company_card_id),
    CONSTRAINT contact_company_link_role_not_blank
        CHECK (role_title IS NULL OR btrim(role_title) <> ''),
    CONSTRAINT contact_company_link_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT contact_company_link_contact_card_fk
        FOREIGN KEY (contact_card_id) REFERENCES card (id),
    CONSTRAINT contact_company_link_company_card_fk
        FOREIGN KEY (company_card_id) REFERENCES card (id),
    CONSTRAINT contact_company_link_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE UNIQUE INDEX contact_company_link_primary_key
    ON contact_company_link (tenant_id, contact_card_id)
    WHERE is_primary;
CREATE INDEX contact_company_link_contact_idx
    ON contact_company_link (tenant_id, contact_card_id, created_at DESC, id);
CREATE INDEX contact_company_link_company_idx
    ON contact_company_link (tenant_id, company_card_id, created_at DESC, id);

ALTER TABLE contact_company_link ENABLE ROW LEVEL SECURITY;
ALTER TABLE contact_company_link FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON contact_company_link FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── opportunity ───────────────────────────────────────────────────────────────────────────
-- The pipeline item: the qualified `crm_lead` card plus its typed fields (stage, amount, owner,
-- source, next action, expected close) and the linked company/contact records. One opportunity
-- per card. The stage set spans the lead/qualified entry plus the M3 procedure stages
-- (demo, pricing, proposal, contract, onboarding) and the terminal won/lost outcomes.
CREATE TABLE opportunity (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    card_id             uuid NOT NULL,
    lead_id             uuid,
    pipeline_id         uuid,
    company_id          uuid,
    contact_id          uuid,
    stage               text NOT NULL DEFAULT 'qualified'
                        CHECK (stage IN ('lead', 'qualified', 'demo', 'pricing', 'proposal',
                                         'contract', 'onboarding', 'won', 'lost')),
    amount_cents        bigint NOT NULL DEFAULT 0 CHECK (amount_cents >= 0),
    currency            text NOT NULL DEFAULT 'USD'
                        CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    probability         smallint NOT NULL DEFAULT 0
                        CHECK (probability BETWEEN 0 AND 100),
    owner_id            uuid NOT NULL,
    source              text NOT NULL DEFAULT 'sales',
    next_action         text,
    expected_close_date date,
    attributes          jsonb NOT NULL DEFAULT '{}'::jsonb,
    stage_entered_at    timestamptz NOT NULL DEFAULT now(),
    version             bigint NOT NULL DEFAULT 1,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT opportunity_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT opportunity_tenant_card_key UNIQUE (tenant_id, card_id),
    CONSTRAINT opportunity_source_not_blank CHECK (btrim(source) <> ''),
    CONSTRAINT opportunity_attributes_object
        CHECK (jsonb_typeof(attributes) = 'object'),
    CONSTRAINT opportunity_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT opportunity_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT opportunity_lead_fk
        FOREIGN KEY (lead_id) REFERENCES lead (id),
    CONSTRAINT opportunity_pipeline_fk
        FOREIGN KEY (tenant_id, pipeline_id)
        REFERENCES sales_pipeline (tenant_id, id),
    CONSTRAINT opportunity_company_fk
        FOREIGN KEY (tenant_id, company_id) REFERENCES company (tenant_id, id),
    CONSTRAINT opportunity_contact_fk
        FOREIGN KEY (tenant_id, contact_id) REFERENCES contact (tenant_id, id),
    CONSTRAINT opportunity_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id)
);
CREATE INDEX opportunity_tenant_created_idx
    ON opportunity (tenant_id, created_at DESC, id);
CREATE INDEX opportunity_pipeline_stage_idx
    ON opportunity (tenant_id, pipeline_id, stage);
CREATE INDEX opportunity_owner_idx ON opportunity (tenant_id, owner_id);
CREATE INDEX opportunity_company_idx ON opportunity (tenant_id, company_id)
    WHERE company_id IS NOT NULL;
CREATE INDEX opportunity_contact_idx ON opportunity (tenant_id, contact_id)
    WHERE contact_id IS NOT NULL;

ALTER TABLE opportunity ENABLE ROW LEVEL SECURITY;
ALTER TABLE opportunity FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON opportunity FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── deal ──────────────────────────────────────────────────────────────────────────────────
-- The commercial record opened from an opportunity at the contract step: its value snapshot,
-- the proposal/contract governed documents and the won/lost outcome. One deal per opportunity.
CREATE TABLE deal (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    opportunity_id       uuid NOT NULL,
    proposal_document_id uuid,
    contract_document_id uuid,
    status               text NOT NULL DEFAULT 'open'
                         CHECK (status IN ('open', 'won', 'lost')),
    amount_cents         bigint NOT NULL DEFAULT 0 CHECK (amount_cents >= 0),
    currency             text NOT NULL DEFAULT 'USD'
                         CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    owner_id             uuid NOT NULL,
    note                 text,
    closed_at            timestamptz,
    version              bigint NOT NULL DEFAULT 1,
    created_at           timestamptz NOT NULL DEFAULT now(),
    updated_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT deal_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT deal_tenant_opportunity_key UNIQUE (tenant_id, opportunity_id),
    CONSTRAINT deal_closed_shape
        CHECK ((status = 'open' AND closed_at IS NULL)
               OR (status IN ('won', 'lost') AND closed_at IS NOT NULL)),
    CONSTRAINT deal_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT deal_opportunity_fk
        FOREIGN KEY (tenant_id, opportunity_id) REFERENCES opportunity (tenant_id, id),
    CONSTRAINT deal_proposal_document_fk
        FOREIGN KEY (proposal_document_id) REFERENCES document (id),
    CONSTRAINT deal_contract_document_fk
        FOREIGN KEY (contract_document_id) REFERENCES document (id),
    CONSTRAINT deal_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id)
);
CREATE INDEX deal_tenant_created_idx ON deal (tenant_id, created_at DESC, id);
CREATE INDEX deal_owner_idx ON deal (tenant_id, owner_id);
CREATE INDEX deal_status_idx ON deal (tenant_id, status);

ALTER TABLE deal ENABLE ROW LEVEL SECURITY;
ALTER TABLE deal FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON deal FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_step ────────────────────────────────────────────────────────────────────────────
-- The M3 procedure step ledger: one row per (opportunity, stage) for the five procedure stages
-- (demo, pricing, proposal, contract, onboarding). A document-bearing step (proposal, contract)
-- carries its governed document and approval gate; a paid step carries its usage-ledger subject.
-- Status moves active -> pending_approval and then to completed once the approval gate is
-- approved and the step is finished (the opportunity advances off the stage, or a won deal
-- closes); `approved` and `refused` remain valid recorded states, and a refused gate is
-- recorded without rewriting history.
CREATE TABLE sales_step (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    opportunity_id uuid NOT NULL,
    card_id       uuid NOT NULL,
    stage         text NOT NULL
                  CHECK (stage IN ('demo', 'pricing', 'proposal', 'contract', 'onboarding')),
    position      smallint NOT NULL CHECK (position BETWEEN 1 AND 5),
    status        text NOT NULL DEFAULT 'active'
                  CHECK (status IN ('active', 'pending_approval', 'approved', 'completed',
                                    'refused')),
    document_id   uuid,
    approval_id   uuid,
    paid          boolean NOT NULL DEFAULT false,
    usage_subject text,
    evidence      jsonb NOT NULL DEFAULT '{}'::jsonb,
    actor_id      uuid,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_step_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_step_tenant_opportunity_stage_key
        UNIQUE (tenant_id, opportunity_id, stage),
    CONSTRAINT sales_step_pending_has_document
        CHECK (status <> 'pending_approval'
               OR (document_id IS NOT NULL AND approval_id IS NOT NULL)),
    CONSTRAINT sales_step_paid_has_subject
        CHECK (NOT paid OR usage_subject IS NOT NULL),
    CONSTRAINT sales_step_usage_subject_not_blank
        CHECK (usage_subject IS NULL OR usage_subject <> ''),
    CONSTRAINT sales_step_evidence_object
        CHECK (jsonb_typeof(evidence) = 'object'),
    CONSTRAINT sales_step_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_step_opportunity_fk
        FOREIGN KEY (tenant_id, opportunity_id) REFERENCES opportunity (tenant_id, id),
    CONSTRAINT sales_step_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT sales_step_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_step_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT sales_step_actor_fk
        FOREIGN KEY (actor_id) REFERENCES app_user (id)
);
CREATE INDEX sales_step_opportunity_idx
    ON sales_step (tenant_id, opportunity_id, position);

ALTER TABLE sales_step ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_step FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_step FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── usage_event: the metered sales step kind ──────────────────────────────────────────────
-- Widened, never narrowed (the 0195 pattern): the prior release writes only `tool_call`,
-- `turn` and `email_send` and reads `kind` as text, so an application-only rollback keeps
-- working. The subject is the `sales_step.id`, so the existing unit key makes a replay a no-op.
ALTER TABLE usage_event DROP CONSTRAINT IF EXISTS usage_event_kind_check;
ALTER TABLE usage_event
    ADD CONSTRAINT usage_event_kind_check
    CHECK (kind IN ('tool_call', 'turn', 'email_send', 'sales_paid_step'));
