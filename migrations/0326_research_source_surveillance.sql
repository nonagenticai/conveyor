-- 0289_research_source_surveillance.sql — R20-K of the research capability (session-8
-- source-delta register S11; PLAN.md § R20-K; tracking issue #3423): authority-verification
-- levels on sources and the surveillance check record.
--
--   research_source.authority_level — how far the issuing authority was verified
--       (`unverified | declared | verified | primary`, default `unverified`).
--
--   research_surveillance_check — one append-only surveillance observation of a registered
--       source: the HTTP status, ETag/Last-Modified and content hash seen, the outcome
--       (`unchanged | changed | gone | unreachable`) and whether a change was detected. A
--       `gone` (404) or `unreachable` outcome is reported and recorded; the surveillance check
--       never auto-withdraws the source or its evidence — a withdrawal stays a separate human
--       act.
--
-- Tenant-scoped with ENABLE + FORCE RLS; the surveillance table is append-only (runtime
-- grants revoke UPDATE/DELETE and the trigger below refuses them).
--
-- Expand only: one defaulted column with its CHECK and one new tenant-scoped table.
-- Forward only: never edit after this slice closes (CONTRACT §2).

ALTER TABLE research_source
    ADD COLUMN authority_level text NOT NULL DEFAULT 'unverified',
    ADD CONSTRAINT research_source_authority_level_chk CHECK (
        authority_level IN ('unverified', 'declared', 'verified', 'primary')
    );

CREATE TABLE research_surveillance_check (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    research_source_id uuid NOT NULL,
    outcome            text NOT NULL
                       CHECK (outcome IN ('unchanged', 'changed', 'gone', 'unreachable')),
    change_detected    boolean NOT NULL DEFAULT false,
    http_status        integer CHECK (http_status IS NULL OR (http_status >= 100 AND http_status <= 599)),
    etag               text,
    last_modified      text,
    content_hash       text CHECK (content_hash IS NULL OR content_hash ~ '^[0-9a-f]{64}$'),
    previous_hash      text CHECK (previous_hash IS NULL OR previous_hash ~ '^[0-9a-f]{64}$'),
    detail             text NOT NULL DEFAULT '',
    checked_by         uuid,
    checked_by_kind    text NOT NULL DEFAULT 'user'
                       CHECK (checked_by_kind IN ('user', 'agent', 'service')),
    checked_at         timestamptz NOT NULL DEFAULT now(),
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_surveillance_check_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_surveillance_check_source_fk FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_surveillance_check_checked_by_fk FOREIGN KEY (checked_by)
        REFERENCES app_user (id),
    CONSTRAINT research_surveillance_check_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_surveillance_check_source_idx
    ON research_surveillance_check (tenant_id, research_source_id, created_at DESC, id DESC);

ALTER TABLE research_surveillance_check ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_surveillance_check FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_surveillance_check FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE FUNCTION refuse_research_surveillance_check_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: a surveillance check is an append-only fact',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'a new check is a new research.surveillance_check';
END;
$$;

CREATE TRIGGER research_surveillance_check_immutable
    BEFORE UPDATE OR DELETE ON research_surveillance_check
    FOR EACH ROW EXECUTE FUNCTION refuse_research_surveillance_check_rewrite();
