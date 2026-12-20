-- 0232_authoring_materialisation.sql — T17 (#3138): authoring.publish materialises a reviewed
-- asset into its owning aggregate, and the two design-declared owners (`asset_template`,
-- `tool_request`) become tables (SPEC_V2 §5.7, §10.4; docs/plans/inception/T17/
-- 02-architecture-design.md § Aggregates, tables and actions).
--
-- The publish path writes the owning row and the authoring_asset status in ONE transaction.
-- `published_target_id` / `published_target_table` record the provenance link from the asset
-- to the row it released: no published authoring asset exists without naming its owner.
--
-- Expand only: two nullable columns, a partial unique index, a NOT VALID check (existing
-- published rows written before this migration keep their historical shape while every new or
-- updated row must name its owner), and two new tenant-scoped tables. Forward only: never edit
-- after this slice closes (CONTRACT §2).

-- ── the provenance link on the asset ─────────────────────────────────────────────────────
ALTER TABLE authoring_asset
    ADD COLUMN published_target_id uuid,
    ADD COLUMN published_target_table text;

-- NOT VALID: rows published before this migration carry no target table; every write after it
-- is held to the rule in code AND by this constraint.
ALTER TABLE authoring_asset
    ADD CONSTRAINT authoring_asset_published_owner
        CHECK (status <> 'published' OR published_target_table IS NOT NULL) NOT VALID;

ALTER TABLE authoring_asset
    ADD CONSTRAINT authoring_asset_published_target_table_not_blank
        CHECK (published_target_table IS NULL OR btrim(published_target_table) <> '');

-- One owning row is released by at most one published asset. (`approval_policy` has no uuid
-- id and leaves published_target_id NULL; its target name is the asset's payload action.)
CREATE UNIQUE INDEX uq_authoring_asset_published_target
    ON authoring_asset (tenant_id, published_target_table, published_target_id)
    WHERE published_target_id IS NOT NULL;

-- ── asset_template — the design's tenant-scoped project template ─────────────────────────
CREATE TABLE asset_template (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    authoring_asset_id uuid NOT NULL,
    key                text NOT NULL,
    project_type_code  text NOT NULL,
    title              text NOT NULL,
    payload            jsonb NOT NULL DEFAULT '{}'::jsonb,
    status             text NOT NULL DEFAULT 'published'
                       CHECK (status IN ('published', 'retired')),
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT asset_template_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT asset_template_asset_fk FOREIGN KEY (authoring_asset_id)
        REFERENCES authoring_asset (id),
    CONSTRAINT asset_template_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT asset_template_project_type_not_blank CHECK (btrim(project_type_code) <> ''),
    CONSTRAINT asset_template_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT asset_template_payload_is_object CHECK (jsonb_typeof(payload) = 'object'),
    CONSTRAINT asset_template_tenant_asset_key UNIQUE (tenant_id, authoring_asset_id)
);
CREATE INDEX asset_template_tenant_type_idx
    ON asset_template (tenant_id, project_type_code, key);

ALTER TABLE asset_template ENABLE ROW LEVEL SECURITY;
ALTER TABLE asset_template FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON asset_template FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── tool_request — the inert request a reviewed tool_request asset releases ──────────────
-- It names tool/toolkit intent, the requested effect class and the justification. It is NEVER
-- a tool, toolkit, tool_binding, tool_call, credential, ceiling or approval_policy row: T13's
-- own gate is the only path from an inert request to a bound tool (SPEC_V2 §11.4, D5).
CREATE TABLE tool_request (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    authoring_asset_id uuid NOT NULL,
    key                text NOT NULL,
    tool_key           text NOT NULL DEFAULT '',
    toolkit_key        text NOT NULL DEFAULT '',
    effect_class       text NOT NULL DEFAULT 'read'
                       CHECK (effect_class IN ('read', 'write', 'spend', 'destructive')),
    justification      text NOT NULL,
    status             text NOT NULL DEFAULT 'requested'
                       CHECK (status IN ('requested', 'accepted', 'refused')),
    payload            jsonb NOT NULL DEFAULT '{}'::jsonb,
    version            bigint NOT NULL DEFAULT 1,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT tool_request_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT tool_request_asset_fk FOREIGN KEY (authoring_asset_id)
        REFERENCES authoring_asset (id),
    CONSTRAINT tool_request_key_not_blank CHECK (btrim(key) <> ''),
    CONSTRAINT tool_request_justification_not_blank CHECK (btrim(justification) <> ''),
    CONSTRAINT tool_request_payload_is_object CHECK (jsonb_typeof(payload) = 'object'),
    CONSTRAINT tool_request_tenant_asset_key UNIQUE (tenant_id, authoring_asset_id)
);
CREATE INDEX tool_request_status_idx ON tool_request (tenant_id, status, created_at DESC, id);

ALTER TABLE tool_request ENABLE ROW LEVEL SECURITY;
ALTER TABLE tool_request FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tool_request FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
