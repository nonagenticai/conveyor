-- 0331_surface_action_nonce.sql — replay containment for surface actions (#3766 P5/P8).
--
-- One row per admitted surface action nonce, bound to
-- (tenant_id, conversation_id, surface_id, component_id, nonce). A second submission of the
-- same nonce inside the freshness window finds the composite unique key and is refused
-- 409 surface_action_replayed before any turn, approval or open-route dispatch. An omitted
-- nonce is admitted (no row). Rows older than the freshness window are pruned per
-- conversation before admission, so a nonce may be reused after that window.
--
-- Tenant-scoped with ENABLE + FORCE RLS; the runtime role keeps DELETE for the bounded prune.
--
-- Expand only: one new table and its indexes/constraints. Forward only: never edit after this
-- slice closes (CONTRACT §2).

CREATE TABLE surface_action_nonce (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    conversation_id uuid NOT NULL,
    surface_id      text NOT NULL,
    component_id    text NOT NULL,
    nonce           text NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT surface_action_nonce_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT surface_action_nonce_conversation_fk FOREIGN KEY (conversation_id)
        REFERENCES conversation (id) ON DELETE CASCADE,
    CONSTRAINT surface_action_nonce_unique UNIQUE (
        tenant_id, conversation_id, surface_id, component_id, nonce
    ),
    CONSTRAINT surface_action_nonce_shape CHECK (
        length(nonce) BETWEEN 1 AND 128
        AND nonce = btrim(nonce)
        AND btrim(surface_id) <> ''
        AND btrim(component_id) <> ''
    )
);
CREATE INDEX surface_action_nonce_prune_idx
    ON surface_action_nonce (tenant_id, conversation_id, created_at);

ALTER TABLE surface_action_nonce ENABLE ROW LEVEL SECURITY;
ALTER TABLE surface_action_nonce FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON surface_action_nonce FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
