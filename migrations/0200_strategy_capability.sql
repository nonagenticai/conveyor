-- 0200_strategy_capability.sql — the M8 strategy + brand capability (#2779 P3).
--
-- Expand-only. A strategy set is a subject's positioning, ICP, personas, messaging and its
-- governed document; claims cite an approved (active + published) tenant document and stay
-- immutable in M8; a brand identity is grounded in an append-only `strategy_brand_fact` row
-- and has its own governed document. Every table carries ENABLE + FORCE RLS on
-- `app_current_tenant()` (the 0156/0192 pattern) and every statement in the action layer also
-- binds `tenant_id` explicitly.
--
-- The last block backfills the existing starter `marketing` capability with the `strategy.*`
-- action pattern (the 0188 pattern: FORCE is lifted for the data move only and restored in the
-- same transaction). New tenants get the pattern from `store::provisioning::STARTER_CAPABILITIES`.

CREATE TABLE strategy_set (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    subject     text NOT NULL CHECK (btrim(subject) <> ''),
    title       text NOT NULL CHECK (btrim(title) <> ''),
    document_id uuid NOT NULL,
    positioning jsonb,
    icp         jsonb,
    personas    jsonb NOT NULL DEFAULT '[]'::jsonb,
    messaging   jsonb,
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    updated_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_set_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_set_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT strategy_set_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT strategy_set_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT strategy_set_tenant_id_key UNIQUE (tenant_id, id)
);

CREATE INDEX strategy_set_updated_idx
    ON strategy_set (tenant_id, updated_at DESC, id);
CREATE INDEX strategy_set_document_idx
    ON strategy_set (tenant_id, document_id);

ALTER TABLE strategy_set ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_set FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_set FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE strategy_claim (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_set_id    uuid NOT NULL,
    text               text NOT NULL CHECK (btrim(text) <> ''),
    source_document_id uuid NOT NULL,
    source_ref         text,
    status             text NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft', 'approved')),
    approval_id        uuid,
    approved_by        uuid,
    approved_version   bigint,
    approved_at        timestamptz,
    version            bigint NOT NULL DEFAULT 1,
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_claim_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_claim_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_claim_source_document_fk
        FOREIGN KEY (source_document_id) REFERENCES document (id),
    CONSTRAINT strategy_claim_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT strategy_claim_approved_by_fk
        FOREIGN KEY (approved_by) REFERENCES app_user (id),
    CONSTRAINT strategy_claim_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT strategy_claim_approved_check CHECK (
        status <> 'approved'
        OR (
            approval_id IS NOT NULL
            AND approved_by IS NOT NULL
            AND approved_version IS NOT NULL
            AND approved_at IS NOT NULL
        )
    )
);

CREATE INDEX strategy_claim_set_created_idx
    ON strategy_claim (tenant_id, strategy_set_id, created_at, id);
CREATE INDEX strategy_claim_status_idx
    ON strategy_claim (tenant_id, status);

ALTER TABLE strategy_claim ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_claim FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_claim FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE strategy_brand_fact (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_set_id uuid NOT NULL,
    brand_facts     jsonb NOT NULL,
    provenance      jsonb NOT NULL,
    recorded_by     uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_brand_fact_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_brand_fact_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_brand_fact_recorded_by_fk
        FOREIGN KEY (recorded_by) REFERENCES app_user (id)
);

CREATE INDEX strategy_brand_fact_set_created_idx
    ON strategy_brand_fact (tenant_id, strategy_set_id, created_at DESC, id);

ALTER TABLE strategy_brand_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_brand_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_brand_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE strategy_brand_identity (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_set_id       uuid NOT NULL,
    document_id           uuid NOT NULL,
    brand_fact_id         uuid NOT NULL,
    name                  text NOT NULL CHECK (btrim(name) <> ''),
    voice                 jsonb NOT NULL DEFAULT '{}'::jsonb,
    visuals               jsonb NOT NULL DEFAULT '{}'::jsonb,
    narrative             text NOT NULL DEFAULT '',
    perceived_value_index jsonb NOT NULL DEFAULT '{}'::jsonb,
    status                text NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft', 'approved')),
    approval_id           uuid,
    approved_by           uuid,
    approved_version      bigint,
    approved_at           timestamptz,
    version               bigint NOT NULL DEFAULT 1,
    created_by            uuid,
    updated_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_brand_identity_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_brand_identity_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_brand_identity_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT strategy_brand_identity_fact_fk
        FOREIGN KEY (brand_fact_id) REFERENCES strategy_brand_fact (id),
    CONSTRAINT strategy_brand_identity_approval_fk
        FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT strategy_brand_identity_approved_by_fk
        FOREIGN KEY (approved_by) REFERENCES app_user (id),
    CONSTRAINT strategy_brand_identity_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT strategy_brand_identity_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT strategy_brand_identity_set_key UNIQUE (tenant_id, strategy_set_id),
    CONSTRAINT strategy_brand_identity_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT strategy_brand_identity_approved_check CHECK (
        status <> 'approved'
        OR (
            approval_id IS NOT NULL
            AND approved_by IS NOT NULL
            AND approved_version IS NOT NULL
            AND approved_at IS NOT NULL
        )
    )
);

CREATE INDEX strategy_brand_identity_document_idx
    ON strategy_brand_identity (tenant_id, document_id);

ALTER TABLE strategy_brand_identity ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_brand_identity FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_brand_identity FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── The existing starter `marketing` capability gains the `strategy.*` pattern ─────────────
-- Starter capabilities are skipped on re-provision, so a tenant provisioned before this
-- migration needs the pattern added here. FORCE is lifted for the data move only (0188).
ALTER TABLE capability NO FORCE ROW LEVEL SECURITY;
UPDATE capability
   SET action_patterns = array_append(action_patterns, 'strategy.*')
 WHERE code = 'marketing'
   AND COALESCE(meta->>'starter', '') = 'true'
   AND NOT ('strategy.*' = ANY(action_patterns));
ALTER TABLE capability FORCE ROW LEVEL SECURITY;
