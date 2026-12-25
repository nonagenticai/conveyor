-- 0253_proposals_pricing_contracts.sql — Wave E.3 (WP-M1): sales proposals, pricing bases and
-- contracts (owner lifted ruling 26 on 2026-12-22 for local build-out only; conveyor#3346).
--
-- Scope: the dedicated sales pricing/proposal/contract records beside the existing governed
-- document store (`document` + `revision`), the approval store (`approval` +
-- `approval_decision`) and the approved strategy claims (`strategy_claim`):
--
--   * `pricing_basis` — an approved pricing basis pinned to a governed document id + version
--     and the person-approved `documents.publish` gate that approved it (`approval_id`,
--     `approved_by`, `approved_at`); the `approved` shape CHECK requires all three;
--   * `sales_proposal` — a governed sales proposal document (id + version) with optional
--     opportunity link, priced-line total, approval gate and send linkage;
--   * `sales_proposal_claim` — the typed claims a proposal cites (composite FK to the proposal;
--     single-column FK to `strategy_claim` plus explicit tenant-scoped validation in the action
--     layer, the 0208/0212/0247 pattern);
--   * `sales_proposal_line` — the priced lines, each referencing a `pricing_basis` row and the
--     basis's governed document id + version (`line_total_cents` CHECK equals quantity × unit);
--   * `sales_contract` — a governed sales contract document (id + version), optional
--     proposal/opportunity links, approval gate, send linkage and `e_signature_claimed` pinned
--     false by CHECK (no electronic signature is claimed).
--
-- Expand-only: five new tables, indexes and constraints only; no existing table is altered,
-- dropped or renamed and no RLS policy is changed.
--
-- Every table is tenant-scoped with ENABLE + FORCE row-level security and one `tenant_isolation`
-- policy on `app_current_tenant()`; every store statement also binds `tenant_id` explicitly.
-- Tenant-composite FKs bind the new tables to each other (`sales_proposal_claim`,
-- `sales_proposal_line`, `sales_contract` -> `sales_proposal`; `sales_proposal_line` ->
-- `pricing_basis`; `sales_proposal`/`sales_contract` -> `opportunity` (0247)). Existing tables
-- without a `(tenant_id, id)` unique key (`document`, `approval`, `app_user`, `email_send`,
-- `strategy_claim`) keep the single-column FK plus explicit tenant-scoped reads in the action
-- layer (the 0208/0212/0247/0249 pattern).
--
-- The schema-wide runtime grant in `scripts/grants-runtime.sql` (re-applied after every
-- migration) covers the new tables; no GRANT/REVOKE statement is written here.

-- ── pricing_basis ─────────────────────────────────────────────────────────────────────────
CREATE TABLE pricing_basis (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    title            text NOT NULL CHECK (btrim(title) <> ''),
    document_id      uuid NOT NULL,
    document_version bigint NOT NULL CHECK (document_version >= 1),
    currency         text NOT NULL DEFAULT 'USD'
                     CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    status           text NOT NULL DEFAULT 'draft'
                     CHECK (status IN ('draft', 'approved')),
    approval_id      uuid,
    approved_by      uuid,
    approved_at      timestamptz,
    notes            text,
    version          bigint NOT NULL DEFAULT 1,
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT pricing_basis_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT pricing_basis_tenant_document_version_key
        UNIQUE (tenant_id, document_id, document_version),
    CONSTRAINT pricing_basis_approved_shape CHECK (
        status <> 'approved'
        OR (approval_id IS NOT NULL AND approved_by IS NOT NULL AND approved_at IS NOT NULL)
    ),
    CONSTRAINT pricing_basis_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT pricing_basis_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT pricing_basis_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT pricing_basis_approved_by_fk
        FOREIGN KEY (approved_by) REFERENCES app_user (id),
    CONSTRAINT pricing_basis_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX pricing_basis_tenant_created_idx
    ON pricing_basis (tenant_id, created_at DESC, id);
CREATE INDEX pricing_basis_document_idx
    ON pricing_basis (tenant_id, document_id, document_version);

ALTER TABLE pricing_basis ENABLE ROW LEVEL SECURITY;
ALTER TABLE pricing_basis FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON pricing_basis FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_proposal ────────────────────────────────────────────────────────────────────────
CREATE TABLE sales_proposal (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    title            text NOT NULL CHECK (btrim(title) <> ''),
    document_id      uuid NOT NULL,
    document_version bigint NOT NULL DEFAULT 1 CHECK (document_version >= 1),
    opportunity_id   uuid,
    currency         text NOT NULL DEFAULT 'USD'
                     CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    total_cents      bigint NOT NULL DEFAULT 0 CHECK (total_cents >= 0),
    status           text NOT NULL DEFAULT 'draft'
                     CHECK (status IN ('draft', 'pending_approval')),
    approval_id      uuid,
    sent_at          timestamptz,
    sent_to          text,
    email_send_id    uuid,
    version          bigint NOT NULL DEFAULT 1,
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_proposal_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_proposal_pending_approval CHECK (
        status <> 'pending_approval' OR approval_id IS NOT NULL
    ),
    CONSTRAINT sales_proposal_sent_shape CHECK ((sent_at IS NULL) = (sent_to IS NULL)),
    CONSTRAINT sales_proposal_sent_to_not_blank
        CHECK (sent_to IS NULL OR btrim(sent_to) <> ''),
    CONSTRAINT sales_proposal_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_proposal_opportunity_fk
        FOREIGN KEY (tenant_id, opportunity_id)
        REFERENCES opportunity (tenant_id, id),
    CONSTRAINT sales_proposal_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT sales_proposal_email_send_fk
        FOREIGN KEY (email_send_id) REFERENCES email_send (id),
    CONSTRAINT sales_proposal_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX sales_proposal_tenant_created_idx
    ON sales_proposal (tenant_id, created_at DESC, id);
CREATE INDEX sales_proposal_opportunity_idx
    ON sales_proposal (tenant_id, opportunity_id)
    WHERE opportunity_id IS NOT NULL;
CREATE INDEX sales_proposal_status_idx ON sales_proposal (tenant_id, status);

ALTER TABLE sales_proposal ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_proposal FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_proposal FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_proposal_claim ──────────────────────────────────────────────────────────────────
-- The strategy claims a proposal cites. The action layer checks every claim through the same
-- person-approval contract as `strategy.claim_use` (gate `strategy.claim.approve`, target
-- `strategy_claim/<id>`) before any row is written.
CREATE TABLE sales_proposal_claim (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    proposal_id uuid NOT NULL,
    claim_id    uuid NOT NULL,
    position    smallint NOT NULL CHECK (position >= 1),
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_proposal_claim_unique UNIQUE (tenant_id, proposal_id, claim_id),
    CONSTRAINT sales_proposal_claim_position_key
        UNIQUE (tenant_id, proposal_id, position),
    CONSTRAINT sales_proposal_claim_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_claim_proposal_fk
        FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES sales_proposal (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_claim_claim_fk
        FOREIGN KEY (claim_id) REFERENCES strategy_claim (id)
);
CREATE INDEX sales_proposal_claim_claim_idx
    ON sales_proposal_claim (tenant_id, claim_id);

ALTER TABLE sales_proposal_claim ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_proposal_claim FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_proposal_claim FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_proposal_line ───────────────────────────────────────────────────────────────────
-- Priced lines: each references a `pricing_basis` row (composite FK) and pins the basis's
-- governed document id + version. `line_total_cents` is checked against quantity × unit.
CREATE TABLE sales_proposal_line (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    proposal_id            uuid NOT NULL,
    position               smallint NOT NULL CHECK (position >= 1),
    pricing_basis_id       uuid NOT NULL,
    basis_document_id      uuid NOT NULL,
    basis_document_version bigint NOT NULL CHECK (basis_document_version >= 1),
    description            text NOT NULL CHECK (btrim(description) <> ''),
    quantity               integer NOT NULL CHECK (quantity >= 1),
    unit_amount_cents      bigint NOT NULL CHECK (unit_amount_cents >= 0),
    line_total_cents       bigint NOT NULL CHECK (line_total_cents >= 0),
    created_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_proposal_line_position_key
        UNIQUE (tenant_id, proposal_id, position),
    CONSTRAINT sales_proposal_line_total_shape
        CHECK (line_total_cents = quantity::bigint * unit_amount_cents),
    CONSTRAINT sales_proposal_line_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_line_proposal_fk
        FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES sales_proposal (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_line_basis_fk
        FOREIGN KEY (tenant_id, pricing_basis_id)
        REFERENCES pricing_basis (tenant_id, id),
    CONSTRAINT sales_proposal_line_basis_document_fk
        FOREIGN KEY (basis_document_id) REFERENCES document (id)
);
CREATE INDEX sales_proposal_line_basis_idx
    ON sales_proposal_line (tenant_id, pricing_basis_id);

ALTER TABLE sales_proposal_line ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_proposal_line FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_proposal_line FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_contract ────────────────────────────────────────────────────────────────────────
-- A governed contract document behind an `approvals.*` gate decided by a distinct person. No
-- electronic signature is claimed: `e_signature_claimed` is pinned false by CHECK.
CREATE TABLE sales_contract (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    title               text NOT NULL CHECK (btrim(title) <> ''),
    document_id         uuid NOT NULL,
    document_version    bigint NOT NULL DEFAULT 1 CHECK (document_version >= 1),
    proposal_id         uuid,
    opportunity_id      uuid,
    currency            text NOT NULL DEFAULT 'USD'
                        CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    amount_cents        bigint NOT NULL DEFAULT 0 CHECK (amount_cents >= 0),
    status              text NOT NULL DEFAULT 'draft'
                        CHECK (status IN ('draft', 'pending_approval')),
    approval_id         uuid,
    e_signature_claimed boolean NOT NULL DEFAULT false
                        CHECK (e_signature_claimed = false),
    sent_at             timestamptz,
    sent_to             text,
    email_send_id       uuid,
    version             bigint NOT NULL DEFAULT 1,
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_contract_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_contract_pending_approval CHECK (
        status <> 'pending_approval' OR approval_id IS NOT NULL
    ),
    CONSTRAINT sales_contract_sent_shape CHECK ((sent_at IS NULL) = (sent_to IS NULL)),
    CONSTRAINT sales_contract_sent_to_not_blank
        CHECK (sent_to IS NULL OR btrim(sent_to) <> ''),
    CONSTRAINT sales_contract_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_contract_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_contract_proposal_fk
        FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES sales_proposal (tenant_id, id),
    CONSTRAINT sales_contract_opportunity_fk
        FOREIGN KEY (tenant_id, opportunity_id)
        REFERENCES opportunity (tenant_id, id),
    CONSTRAINT sales_contract_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT sales_contract_email_send_fk
        FOREIGN KEY (email_send_id) REFERENCES email_send (id),
    CONSTRAINT sales_contract_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX sales_contract_tenant_created_idx
    ON sales_contract (tenant_id, created_at DESC, id);
CREATE INDEX sales_contract_proposal_idx
    ON sales_contract (tenant_id, proposal_id)
    WHERE proposal_id IS NOT NULL;
CREATE INDEX sales_contract_opportunity_idx
    ON sales_contract (tenant_id, opportunity_id)
    WHERE opportunity_id IS NOT NULL;

ALTER TABLE sales_contract ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_contract FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_contract FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
