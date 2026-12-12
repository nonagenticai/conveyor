-- 0176_tool_credential_health.sql — a repeatedly refused credential alias is quarantined
-- (SPEC_V2 §11.3; conveyor#2359 P8, ROTATE.1/ROTATE.2).
--
-- The external-call engine counts a classified 401/403 refusal per `(tenant, credential_alias)`
-- when the caller supplied the alias (the broker's binding grant). Two refusals within
-- `REFUSAL_WINDOW` quarantine the alias: the next call answers `409 credential_rotation_required`
-- BEFORE any dispatch, and every further quarantine doubles the window up to one hour. A
-- successful call after the window clears the row's counters. `credential_source` records the
-- sealed envelope's provenance so only a `licences`-minted credential is ever re-mint eligible;
-- the engine never mints an arbitrary credential.
--
-- Every row is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on `app_current_tenant()`
-- (the 0128/0054 pattern). The store's reads and writes also carry an explicit `tenant_id` — RLS
-- is the backstop, not the only filter.
-- Ordinary mutable evidence row: the runtime role needs UPDATE, which the schema-wide GRANT in
-- `scripts/grants-runtime.sql` already covers; do NOT add a per-table GRANT there.
CREATE TABLE tool_credential_health (
    tenant_id            uuid NOT NULL,
    credential_alias     text NOT NULL,
    refusal_count        int NOT NULL DEFAULT 0,
    first_refused_at     timestamptz,
    last_refused_at      timestamptz,
    quarantined_until    timestamptz,
    -- How many times this alias has been quarantined; doubles the next window (capped at 1 h).
    quarantine_count     int NOT NULL DEFAULT 0,
    -- The sealed envelope's `source` when it carries one (`licences` is the only re-mintable
    -- provenance). A raw BYO credential has no source and is never auto-minted.
    credential_source    text,
    -- Set when a licences-sourced alias was quarantined; the engine's upstream-token refresh
    -- routine is the only minter and consumes this request. Never set for an arbitrary alias.
    re_mint_requested_at timestamptz,
    version              int NOT NULL DEFAULT 1,
    updated_at           timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, credential_alias),
    CONSTRAINT tool_credential_health_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT tool_credential_health_alias_not_blank CHECK (btrim(credential_alias) <> ''),
    CONSTRAINT tool_credential_health_count_not_negative CHECK (refusal_count >= 0)
);

-- A quarantined alias is looked up by its key; the primary key covers the read. This index only
-- serves an operator sweep of what is currently quarantined.
CREATE INDEX tool_credential_health_quarantined
    ON tool_credential_health (tenant_id, quarantined_until)
    WHERE quarantined_until IS NOT NULL;

ALTER TABLE tool_credential_health ENABLE ROW LEVEL SECURITY;
ALTER TABLE tool_credential_health FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON tool_credential_health FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
