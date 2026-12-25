-- 0260_pricing_acceptance.sql — WP-PRICE: deterministic pricing quote snapshots, versioned
-- proposal/contract document templates and non-e-signature acceptance events.
--
-- Local build-out only (owner ruling 2026-12-22, local only; live-pending). Expand-only: five
-- new tenant-scoped tables, one additive tenant-composite key on approval_decision, indexes,
-- CHECK constraints and append-only triggers only. No existing table is altered otherwise, no
-- existing row changes meaning, no RLS policy is changed and no destructive statement is
-- written. The schema-wide runtime GRANT in scripts/grants-runtime.sql (re-applied after every
-- migration) covers the new tables; no GRANT/REVOKE statement is written here.
--
-- Every table is tenant-scoped with `tenant_id` defaulting to `app_current_tenant()`, the
-- tenant FK, ENABLE + FORCE row-level security with one `tenant_isolation` policy on
-- `app_current_tenant()`, and every store/action statement also binds `tenant_id` explicitly.
-- Tenant-composite FKs `(tenant_id, x) -> (tenant_id, id)` bind the new tables to each other and
-- to `sales_proposal`, `sales_contract`, `pricing_basis`, `opportunity`, `approval`
-- (`approval_tenant_id_key` added in 0258) and `approval_decision`
-- (`approval_decision_tenant_id_key` added below).
--
--   * `sales_quote` / `sales_quote_line` — a deterministic pricing computation snapshot: explicit
--     subtotal, discount, tax and total in minor units from lines + an approved `pricing_basis`
--     pinned to its governed document version. The arithmetic is integer minor units and basis
--     points with half-up rounding pinned by CHECK (no float): discount_cents =
--     floor((subtotal_cents * discount_bps + 5000) / 10000), tax_cents =
--     floor(((subtotal_cents - discount_cents) * tax_bps + 5000) / 10000), total_cents =
--     subtotal_cents - discount_cents + tax_cents. No existing pricing_basis or
--     sales_proposal_line table is duplicated or altered.
--   * `sales_document_template` — versioned proposal/contract document templates: one immutable
--     row per (tenant, template_kind, template_key, version) carrying either an inline
--     `body_template` or a governed `document_id` + `document_version`, plus its sha256
--     `content_hash`. The current template for a key is its highest version.
--   * `sales_proposal_acceptance` / `sales_contract_acceptance` — append-only non-electronic-
--     signature acceptance events: one per proposal/contract, pinned to the subject row version
--     and governed document version, recording the accepting person (`accepted_by`, pinned
--     human kind and the person's membership role snapshot), the approving `approval_id` and
--     `decision_id` reference, the accepted terms snapshot and its sha256 content hash.
--     `e_signature_claimed` is pinned false by CHECK: an acceptance event is never presented as
--     an electronic signature, and no e-signature integration is provided.

-- ── additive tenant-composite key on approval_decision (accepted decision is tenant-bound) ─
ALTER TABLE approval_decision
    ADD CONSTRAINT approval_decision_tenant_id_key UNIQUE (tenant_id, id);

-- ── sales_quote — deterministic pricing computation snapshot ────────────────────────────────
CREATE TABLE sales_quote (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    title                  text NOT NULL CHECK (btrim(title) <> ''),
    pricing_basis_id       uuid NOT NULL,
    basis_document_id      uuid NOT NULL,
    basis_document_version bigint NOT NULL CHECK (basis_document_version >= 1),
    proposal_id            uuid,
    contract_id            uuid,
    opportunity_id         uuid,
    currency               text NOT NULL
                           CHECK (char_length(currency) = 3 AND currency = upper(currency)),
    discount_bps           smallint NOT NULL DEFAULT 0
                           CHECK (discount_bps BETWEEN 0 AND 10000),
    tax_bps                smallint NOT NULL DEFAULT 0
                           CHECK (tax_bps BETWEEN 0 AND 10000),
    subtotal_cents         bigint NOT NULL CHECK (subtotal_cents > 0),
    discount_cents         bigint NOT NULL DEFAULT 0 CHECK (discount_cents >= 0),
    tax_cents              bigint NOT NULL DEFAULT 0 CHECK (tax_cents >= 0),
    total_cents            bigint NOT NULL CHECK (total_cents >= 0),
    line_count             integer NOT NULL CHECK (line_count >= 1),
    content_hash           text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    created_by             uuid,
    created_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_quote_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_quote_discount_shape
        CHECK (discount_cents <= subtotal_cents),
    CONSTRAINT sales_quote_discount_math
        CHECK (discount_cents = floor((subtotal_cents::numeric * discount_bps + 5000) / 10000)::bigint),
    CONSTRAINT sales_quote_tax_math
        CHECK (tax_cents = floor(((subtotal_cents - discount_cents)::numeric * tax_bps + 5000) / 10000)::bigint),
    CONSTRAINT sales_quote_total_shape
        CHECK (total_cents = subtotal_cents - discount_cents + tax_cents),
    CONSTRAINT sales_quote_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_quote_basis_fk
        FOREIGN KEY (tenant_id, pricing_basis_id)
        REFERENCES pricing_basis (tenant_id, id),
    CONSTRAINT sales_quote_basis_document_fk
        FOREIGN KEY (basis_document_id) REFERENCES document (id),
    CONSTRAINT sales_quote_proposal_fk
        FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES sales_proposal (tenant_id, id),
    CONSTRAINT sales_quote_contract_fk
        FOREIGN KEY (tenant_id, contract_id)
        REFERENCES sales_contract (tenant_id, id),
    CONSTRAINT sales_quote_opportunity_fk
        FOREIGN KEY (tenant_id, opportunity_id)
        REFERENCES opportunity (tenant_id, id),
    CONSTRAINT sales_quote_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX sales_quote_tenant_created_idx
    ON sales_quote (tenant_id, created_at DESC, id);
CREATE INDEX sales_quote_basis_idx ON sales_quote (tenant_id, pricing_basis_id);
CREATE INDEX sales_quote_proposal_idx ON sales_quote (tenant_id, proposal_id)
    WHERE proposal_id IS NOT NULL;
CREATE INDEX sales_quote_contract_idx ON sales_quote (tenant_id, contract_id)
    WHERE contract_id IS NOT NULL;
CREATE INDEX sales_quote_opportunity_idx ON sales_quote (tenant_id, opportunity_id)
    WHERE opportunity_id IS NOT NULL;

ALTER TABLE sales_quote ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_quote FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_quote FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_quote_line — immutable priced lines of a quote snapshot ───────────────────────────
CREATE TABLE sales_quote_line (
    id                uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id         uuid NOT NULL DEFAULT app_current_tenant(),
    quote_id          uuid NOT NULL,
    position          smallint NOT NULL CHECK (position >= 1),
    description       text NOT NULL CHECK (btrim(description) <> ''),
    quantity          integer NOT NULL CHECK (quantity >= 1),
    unit_amount_cents bigint NOT NULL CHECK (unit_amount_cents > 0),
    line_total_cents  bigint NOT NULL CHECK (line_total_cents > 0),
    created_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_quote_line_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_quote_line_position_key UNIQUE (tenant_id, quote_id, position),
    CONSTRAINT sales_quote_line_total_shape
        CHECK (line_total_cents = quantity::bigint * unit_amount_cents),
    CONSTRAINT sales_quote_line_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_quote_line_quote_fk
        FOREIGN KEY (tenant_id, quote_id)
        REFERENCES sales_quote (tenant_id, id) ON DELETE CASCADE
);
CREATE INDEX sales_quote_line_quote_idx
    ON sales_quote_line (tenant_id, quote_id, position);

ALTER TABLE sales_quote_line ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_quote_line FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_quote_line FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_document_template — versioned proposal/contract document templates ────────────────
-- One immutable row per (tenant, template_kind, template_key, version). A template carries
-- either an inline body template or a governed document id + version, never both and never
-- neither. A new version is a new row; the latest version is the current template.
CREATE TABLE sales_document_template (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    template_key     text NOT NULL CHECK (template_key ~ '^[a-z][a-z0-9_.-]{0,99}$'),
    template_kind    text NOT NULL CHECK (template_kind IN ('proposal', 'contract')),
    version          bigint NOT NULL CHECK (version >= 1),
    title            text NOT NULL CHECK (btrim(title) <> ''),
    body_template    text,
    document_id      uuid,
    document_version bigint,
    content_hash     text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    created_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sales_document_template_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_document_template_version_key
        UNIQUE (tenant_id, template_kind, template_key, version),
    CONSTRAINT sales_document_template_source_shape
        CHECK ((body_template IS NOT NULL) <> (document_id IS NOT NULL)),
    CONSTRAINT sales_document_template_body_not_blank
        CHECK (body_template IS NULL OR btrim(body_template) <> ''),
    CONSTRAINT sales_document_template_document_shape
        CHECK ((document_id IS NULL) = (document_version IS NULL)),
    CONSTRAINT sales_document_template_document_version
        CHECK (document_version IS NULL OR document_version >= 1),
    CONSTRAINT sales_document_template_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_document_template_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_document_template_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX sales_document_template_lookup_idx
    ON sales_document_template (tenant_id, template_kind, template_key, version DESC);
CREATE INDEX sales_document_template_tenant_created_idx
    ON sales_document_template (tenant_id, created_at DESC, id);

ALTER TABLE sales_document_template ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_document_template FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_document_template FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_proposal_acceptance — append-only non-e-signature acceptance event ────────────────
CREATE TABLE sales_proposal_acceptance (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    proposal_id         uuid NOT NULL,
    proposal_version    bigint NOT NULL CHECK (proposal_version >= 1),
    document_id         uuid NOT NULL,
    document_version    bigint NOT NULL CHECK (document_version >= 1),
    approval_id         uuid NOT NULL,
    decision_id         uuid NOT NULL,
    accepted_by         uuid NOT NULL,
    accepted_by_kind    text NOT NULL DEFAULT 'human' CHECK (accepted_by_kind = 'human'),
    accepted_by_role    text NOT NULL
                        CHECK (accepted_by_role IN ('owner', 'admin', 'member', 'viewer')),
    accepted_at         timestamptz NOT NULL DEFAULT now(),
    terms_snapshot      text NOT NULL CHECK (btrim(terms_snapshot) <> ''),
    content_hash        text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    note                text,
    e_signature_claimed boolean NOT NULL DEFAULT false
                        CHECK (e_signature_claimed = false),
    CONSTRAINT sales_proposal_acceptance_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_proposal_acceptance_proposal_key UNIQUE (tenant_id, proposal_id),
    CONSTRAINT sales_proposal_acceptance_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_proposal_acceptance_proposal_fk
        FOREIGN KEY (tenant_id, proposal_id)
        REFERENCES sales_proposal (tenant_id, id),
    CONSTRAINT sales_proposal_acceptance_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_proposal_acceptance_approval_fk
        FOREIGN KEY (tenant_id, approval_id)
        REFERENCES approval (tenant_id, id),
    CONSTRAINT sales_proposal_acceptance_decision_fk
        FOREIGN KEY (tenant_id, decision_id)
        REFERENCES approval_decision (tenant_id, id),
    CONSTRAINT sales_proposal_acceptance_accepted_by_fk
        FOREIGN KEY (accepted_by) REFERENCES app_user (id)
);
CREATE INDEX sales_proposal_acceptance_accepted_idx
    ON sales_proposal_acceptance (tenant_id, accepted_at DESC, id);

ALTER TABLE sales_proposal_acceptance ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_proposal_acceptance FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_proposal_acceptance FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sales_contract_acceptance — append-only non-e-signature acceptance event ────────────────
CREATE TABLE sales_contract_acceptance (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    contract_id         uuid NOT NULL,
    contract_version    bigint NOT NULL CHECK (contract_version >= 1),
    document_id         uuid NOT NULL,
    document_version    bigint NOT NULL CHECK (document_version >= 1),
    approval_id         uuid NOT NULL,
    decision_id         uuid NOT NULL,
    accepted_by         uuid NOT NULL,
    accepted_by_kind    text NOT NULL DEFAULT 'human' CHECK (accepted_by_kind = 'human'),
    accepted_by_role    text NOT NULL
                        CHECK (accepted_by_role IN ('owner', 'admin', 'member', 'viewer')),
    accepted_at         timestamptz NOT NULL DEFAULT now(),
    terms_snapshot      text NOT NULL CHECK (btrim(terms_snapshot) <> ''),
    content_hash        text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    note                text,
    e_signature_claimed boolean NOT NULL DEFAULT false
                        CHECK (e_signature_claimed = false),
    CONSTRAINT sales_contract_acceptance_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT sales_contract_acceptance_contract_key UNIQUE (tenant_id, contract_id),
    CONSTRAINT sales_contract_acceptance_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sales_contract_acceptance_contract_fk
        FOREIGN KEY (tenant_id, contract_id)
        REFERENCES sales_contract (tenant_id, id),
    CONSTRAINT sales_contract_acceptance_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT sales_contract_acceptance_approval_fk
        FOREIGN KEY (tenant_id, approval_id)
        REFERENCES approval (tenant_id, id),
    CONSTRAINT sales_contract_acceptance_decision_fk
        FOREIGN KEY (tenant_id, decision_id)
        REFERENCES approval_decision (tenant_id, id),
    CONSTRAINT sales_contract_acceptance_accepted_by_fk
        FOREIGN KEY (accepted_by) REFERENCES app_user (id)
);
CREATE INDEX sales_contract_acceptance_accepted_idx
    ON sales_contract_acceptance (tenant_id, accepted_at DESC, id);

ALTER TABLE sales_contract_acceptance ENABLE ROW LEVEL SECURITY;
ALTER TABLE sales_contract_acceptance FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sales_contract_acceptance FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only guard on every snapshot/fact row ──────────────────────────────────────────
-- Quotes, their lines, template versions and acceptance events are facts fixed at insert: a
-- rewrite or deletion is refused in the database itself (the 0258 pattern).
CREATE FUNCTION refuse_pricing_acceptance_rewrite() RETURNS trigger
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
        RAISE EXCEPTION '% is append-only: delete is refused', TG_TABLE_NAME
            USING ERRCODE = '23514';
    END IF;
    RAISE EXCEPTION '% is append-only: update is refused', TG_TABLE_NAME
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER sales_quote_append_only
    BEFORE UPDATE OR DELETE ON sales_quote
    FOR EACH ROW
    EXECUTE FUNCTION refuse_pricing_acceptance_rewrite();

CREATE TRIGGER sales_quote_line_append_only
    BEFORE UPDATE OR DELETE ON sales_quote_line
    FOR EACH ROW
    EXECUTE FUNCTION refuse_pricing_acceptance_rewrite();

CREATE TRIGGER sales_document_template_append_only
    BEFORE UPDATE OR DELETE ON sales_document_template
    FOR EACH ROW
    EXECUTE FUNCTION refuse_pricing_acceptance_rewrite();

CREATE TRIGGER sales_proposal_acceptance_append_only
    BEFORE UPDATE OR DELETE ON sales_proposal_acceptance
    FOR EACH ROW
    EXECUTE FUNCTION refuse_pricing_acceptance_rewrite();

CREATE TRIGGER sales_contract_acceptance_append_only
    BEFORE UPDATE OR DELETE ON sales_contract_acceptance
    FOR EACH ROW
    EXECUTE FUNCTION refuse_pricing_acceptance_rewrite();
