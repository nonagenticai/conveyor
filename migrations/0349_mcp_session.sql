-- 0349_mcp_session.sql — conveyor#4770: the shared MCP session store.
--
-- Expand only: one new table carrying the streamable-HTTP MCP session state so a session
-- opened on one server instance (or before a restart) is restored on any other instance.
-- The row is keyed by the client's random `Mcp-Session-Id` and holds only the `initialize`
-- parameters the transport replays to rebuild the session's handler. It carries no tenant
-- data: each call's credential supplies the tenant and the rights, and `/mcp` authenticates
-- before it reads the session. No tenant_id and no RLS, like the other global tables; the
-- runtime role receives the schema-wide grants (`scripts/grants-runtime.sql`).
-- Forward only: never edit after this slice closes (migrations/README.md).

CREATE TABLE mcp_session (
    session_id        text PRIMARY KEY,
    initialize_params jsonb NOT NULL,
    created_at        timestamptz NOT NULL DEFAULT now(),
    updated_at        timestamptz NOT NULL DEFAULT now()
);
