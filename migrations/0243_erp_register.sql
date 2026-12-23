-- 0243_erp_register.sql — the governance ERP register (conveyor#3355).
--
-- Expand-only (migrations/README.md): six new tenant-scoped tables for parties, contracts,
-- commitments, invoices, payments and delivery acceptances. Every table carries the tenant
-- default (`app_current_tenant()`), the tenant root FK with `ON DELETE CASCADE`, FORCE RLS with
-- the `tenant_isolation` policy, `id uuid PRIMARY KEY DEFAULT uuidv7()`, `version`,
-- `created_at`/`updated_at` and `extra jsonb`.
--
-- There is deliberately NO ERP document table: a contract links the existing `document` row by
-- id (`document_id`) and a party may link the global master-entity register (`master_entity_id`
-- names `master_entity.entity`, a text key). There is no prod/test environment column.

-- ── erp_party ───────────────────────────────────────────────────────────────────────────
-- A supplier, customer or partner in the tenant's register.
CREATE TABLE erp_party (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    kind             text NOT NULL CHECK (kind IN ('supplier', 'customer', 'partner')),
    name             text NOT NULL CHECK (btrim(name) <> ''),
    contact_name     text,
    contact_email    text,
    master_entity_id text,
    extra            jsonb NOT NULL DEFAULT '{}'::jsonb,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_party_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_party_master_entity_fk FOREIGN KEY (master_entity_id)
        REFERENCES master_entity (entity) ON DELETE SET NULL
);
CREATE INDEX erp_party_list_idx ON erp_party (tenant_id, kind, created_at DESC, id);

-- ── erp_contract ────────────────────────────────────────────────────────────────────────
-- A governed contract. Optional links to the existing programme, project and document rows;
-- the single-column FKs do not enforce tenancy (CONTRACT §2) — the store resolves every link
-- inside the caller's tenant before a write.
CREATE TABLE erp_contract (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    party_id      uuid,
    title         text NOT NULL CHECK (btrim(title) <> ''),
    terms_version int NOT NULL DEFAULT 1 CHECK (terms_version >= 1),
    status        text NOT NULL DEFAULT 'draft'
                  CHECK (status IN ('draft', 'active', 'closed', 'cancelled')),
    programme_id  uuid,
    project_id    uuid,
    document_id   uuid,
    extra         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_contract_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_contract_party_fk FOREIGN KEY (party_id)
        REFERENCES erp_party (id) ON DELETE SET NULL,
    CONSTRAINT erp_contract_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id) ON DELETE SET NULL,
    CONSTRAINT erp_contract_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id) ON DELETE SET NULL,
    CONSTRAINT erp_contract_document_fk FOREIGN KEY (document_id)
        REFERENCES document (id) ON DELETE SET NULL
);
CREATE INDEX erp_contract_list_idx ON erp_contract (tenant_id, status, created_at DESC, id);
CREATE INDEX erp_contract_programme_idx
    ON erp_contract (tenant_id, programme_id) WHERE programme_id IS NOT NULL;
CREATE INDEX erp_contract_project_idx
    ON erp_contract (tenant_id, project_id) WHERE project_id IS NOT NULL;
CREATE INDEX erp_contract_document_idx
    ON erp_contract (tenant_id, document_id) WHERE document_id IS NOT NULL;

-- ── erp_commitment ──────────────────────────────────────────────────────────────────────
-- A purchase order or commitment against a contract, optionally tied to a programme, project
-- or WBS node. `lines` is the structured line set; `total_amount_minor` is the integer amount
-- in the currency's minor unit.
CREATE TABLE erp_commitment (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    contract_id        uuid NOT NULL,
    title              text NOT NULL CHECK (btrim(title) <> ''),
    programme_id       uuid,
    project_id         uuid,
    wbs_node_id        uuid,
    lines              jsonb NOT NULL DEFAULT '[]'::jsonb,
    total_amount_minor bigint NOT NULL DEFAULT 0 CHECK (total_amount_minor >= 0),
    currency           text NOT NULL DEFAULT 'EUR' CHECK (currency ~ '^[A-Z]{3}$'),
    status             text NOT NULL DEFAULT 'open'
                       CHECK (status IN ('open', 'cancelled', 'paid', 'closed')),
    extra              jsonb NOT NULL DEFAULT '{}'::jsonb,
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_commitment_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_commitment_contract_fk FOREIGN KEY (contract_id)
        REFERENCES erp_contract (id) ON DELETE RESTRICT,
    CONSTRAINT erp_commitment_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id) ON DELETE SET NULL,
    CONSTRAINT erp_commitment_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id) ON DELETE SET NULL,
    CONSTRAINT erp_commitment_wbs_node_fk FOREIGN KEY (wbs_node_id)
        REFERENCES wbs_node (id) ON DELETE SET NULL
);
CREATE INDEX erp_commitment_list_idx ON erp_commitment (tenant_id, status, created_at DESC, id);
CREATE INDEX erp_commitment_contract_idx
    ON erp_commitment (tenant_id, contract_id, created_at DESC, id);
CREATE INDEX erp_commitment_project_idx
    ON erp_commitment (tenant_id, project_id) WHERE project_id IS NOT NULL;

-- ── erp_invoice ─────────────────────────────────────────────────────────────────────────
-- An invoice against a contract or commitment, payable or receivable.
CREATE TABLE erp_invoice (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    contract_id   uuid,
    commitment_id uuid,
    direction     text NOT NULL CHECK (direction IN ('payable', 'receivable')),
    amount_minor  bigint NOT NULL CHECK (amount_minor > 0),
    currency      text NOT NULL DEFAULT 'EUR' CHECK (currency ~ '^[A-Z]{3}$'),
    status        text NOT NULL DEFAULT 'draft'
                  CHECK (status IN ('draft', 'issued', 'paid', 'void')),
    issued_at     timestamptz,
    due_at        timestamptz,
    paid_at       timestamptz,
    extra         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_invoice_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_invoice_contract_fk FOREIGN KEY (contract_id)
        REFERENCES erp_contract (id) ON DELETE SET NULL,
    CONSTRAINT erp_invoice_commitment_fk FOREIGN KEY (commitment_id)
        REFERENCES erp_commitment (id) ON DELETE SET NULL
);
CREATE INDEX erp_invoice_list_idx ON erp_invoice (tenant_id, status, created_at DESC, id);
CREATE INDEX erp_invoice_contract_idx
    ON erp_invoice (tenant_id, contract_id) WHERE contract_id IS NOT NULL;

-- ── erp_payment ─────────────────────────────────────────────────────────────────────────
-- A payment or refund movement. `refund_of` names the captured payment a refund reverses; a
-- refund row starts `pending` and bounds by the original amount in the store.
CREATE TABLE erp_payment (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    direction     text NOT NULL CHECK (direction IN ('payable', 'receivable')),
    amount_minor  bigint NOT NULL CHECK (amount_minor > 0),
    currency      text NOT NULL DEFAULT 'EUR' CHECK (currency ~ '^[A-Z]{3}$'),
    status        text NOT NULL DEFAULT 'pending'
                  CHECK (status IN ('pending', 'captured', 'failed', 'cancelled')),
    refund_of     uuid,
    paid_at       timestamptz,
    method        text,
    reference     text,
    contract_id   uuid,
    commitment_id uuid,
    invoice_id    uuid,
    extra         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_payment_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_payment_refund_of_fk FOREIGN KEY (refund_of)
        REFERENCES erp_payment (id) ON DELETE RESTRICT,
    CONSTRAINT erp_payment_contract_fk FOREIGN KEY (contract_id)
        REFERENCES erp_contract (id) ON DELETE SET NULL,
    CONSTRAINT erp_payment_commitment_fk FOREIGN KEY (commitment_id)
        REFERENCES erp_commitment (id) ON DELETE SET NULL,
    CONSTRAINT erp_payment_invoice_fk FOREIGN KEY (invoice_id)
        REFERENCES erp_invoice (id) ON DELETE SET NULL,
    CONSTRAINT erp_payment_refund_not_self CHECK (refund_of IS DISTINCT FROM id)
);
CREATE INDEX erp_payment_list_idx ON erp_payment (tenant_id, status, created_at DESC, id);
CREATE INDEX erp_payment_refund_idx
    ON erp_payment (tenant_id, refund_of) WHERE refund_of IS NOT NULL;

-- ── erp_delivery ────────────────────────────────────────────────────────────────────────
-- A milestone or deliverable acceptance tied optionally to an existing project_deliverable.
CREATE TABLE erp_delivery (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    title                 text NOT NULL CHECK (btrim(title) <> ''),
    programme_id          uuid,
    project_id            uuid,
    project_deliverable_id uuid,
    status                text NOT NULL DEFAULT 'pending'
                          CHECK (status IN ('pending', 'accepted', 'rejected', 'problem')),
    accepted_at           timestamptz,
    notes                 text NOT NULL DEFAULT '',
    extra                 jsonb NOT NULL DEFAULT '{}'::jsonb,
    version               bigint NOT NULL DEFAULT 1,
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT erp_delivery_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT erp_delivery_programme_fk FOREIGN KEY (programme_id)
        REFERENCES programme (id) ON DELETE SET NULL,
    CONSTRAINT erp_delivery_project_fk FOREIGN KEY (project_id)
        REFERENCES project (id) ON DELETE SET NULL,
    CONSTRAINT erp_delivery_deliverable_fk FOREIGN KEY (project_deliverable_id)
        REFERENCES project_deliverable (id) ON DELETE SET NULL
);
CREATE INDEX erp_delivery_list_idx ON erp_delivery (tenant_id, status, created_at DESC, id);
CREATE INDEX erp_delivery_project_idx
    ON erp_delivery (tenant_id, project_id) WHERE project_id IS NOT NULL;

-- ── RLS: enabled AND forced on all six ──────────────────────────────────────────────────
ALTER TABLE erp_party      ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_party      FORCE  ROW LEVEL SECURITY;
ALTER TABLE erp_contract   ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_contract   FORCE  ROW LEVEL SECURITY;
ALTER TABLE erp_commitment ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_commitment FORCE  ROW LEVEL SECURITY;
ALTER TABLE erp_invoice    ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_invoice    FORCE  ROW LEVEL SECURITY;
ALTER TABLE erp_payment    ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_payment    FORCE  ROW LEVEL SECURITY;
ALTER TABLE erp_delivery   ENABLE ROW LEVEL SECURITY;
ALTER TABLE erp_delivery   FORCE  ROW LEVEL SECURITY;

CREATE POLICY tenant_isolation ON erp_party FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON erp_contract FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON erp_commitment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON erp_invoice FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON erp_payment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
CREATE POLICY tenant_isolation ON erp_delivery FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
