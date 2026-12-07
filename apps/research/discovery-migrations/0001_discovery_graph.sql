-- The discovery service's citation graph (issue #1733).
--
-- One service = one database = one role. This database is new, so unlike the media database it
-- has no legacy to inherit: every table carries `tenant_id` and FORCE row-level security, with the
-- tenant read from `app.tenant_id` on the connection's transaction. (PgBouncer is transaction
-- pooled, so `SET LOCAL` — never a session setting — is what a caller uses.)
--
-- Edges and works are kept forever; snowball job rows expire (30 days). Nothing here is derived:
-- scoring is conveyor's rubric, computed from these rows, never stored as the service's truth.

CREATE FUNCTION discovery_current_tenant() RETURNS uuid
    LANGUAGE sql STABLE
    AS $$ SELECT NULLIF(current_setting('app.tenant_id', true), '')::uuid $$;

CREATE TABLE discovery_work (
    tenant_id   uuid        NOT NULL,
    id_norm     text        NOT NULL,
    doi         text,
    arxiv_id    text,
    pmid        text,
    s2_id       text,
    openalex_id text,
    title       text        NOT NULL,
    year        integer,
    payload     jsonb       NOT NULL DEFAULT '{}'::jsonb,
    first_seen  timestamptz NOT NULL DEFAULT now(),
    last_seen   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, id_norm)
);

CREATE TABLE discovery_edge (
    tenant_id   uuid        NOT NULL,
    citing      text        NOT NULL,
    cited       text        NOT NULL,
    source      text        NOT NULL,
    observed_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, citing, cited, source)
);

CREATE INDEX discovery_edge_cited_idx ON discovery_edge (tenant_id, cited);

CREATE TABLE discovery_snowball_job (
    tenant_id  uuid        NOT NULL,
    id         uuid        NOT NULL,
    request    jsonb       NOT NULL,
    status     text        NOT NULL,
    started_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    PRIMARY KEY (tenant_id, id)
);

ALTER TABLE discovery_work ENABLE ROW LEVEL SECURITY;
ALTER TABLE discovery_work FORCE ROW LEVEL SECURITY;
CREATE POLICY discovery_work_tenant ON discovery_work
    USING (tenant_id = discovery_current_tenant())
    WITH CHECK (tenant_id = discovery_current_tenant());

ALTER TABLE discovery_edge ENABLE ROW LEVEL SECURITY;
ALTER TABLE discovery_edge FORCE ROW LEVEL SECURITY;
CREATE POLICY discovery_edge_tenant ON discovery_edge
    USING (tenant_id = discovery_current_tenant())
    WITH CHECK (tenant_id = discovery_current_tenant());

ALTER TABLE discovery_snowball_job ENABLE ROW LEVEL SECURITY;
ALTER TABLE discovery_snowball_job FORCE ROW LEVEL SECURITY;
CREATE POLICY discovery_snowball_job_tenant ON discovery_snowball_job
    USING (tenant_id = discovery_current_tenant())
    WITH CHECK (tenant_id = discovery_current_tenant());
