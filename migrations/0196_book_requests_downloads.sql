-- 0196_book_requests_downloads.sql — book requests, one-time download tokens, the non-consuming
-- audiobook ledger, email-log rows and interview tokens (#2377 U2, Stage 8 parity rows).
--
-- Expand-only: five new tenant-scoped tables with the standard `tenant_isolation` policy. The
-- download token is a text primary key (the emailed credential); its consume is a single
-- conditional UPDATE guarded by `state = 'issued' AND expires_at > now()`, so a second consume
-- and an expired consume both return zero rows. `book_email_log.dedupe_key` is unique per tenant
-- while `error_text IS NULL`, the partial-index rule the interview-event parity row relies on:
-- a failed send releases the key for retry, a successful one claims it once.

CREATE TABLE book_request (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    product_key text NOT NULL DEFAULT 'common-practice'
                CHECK (product_key ~ '^[a-z][a-z0-9_-]*$'),
    email       text NOT NULL CHECK (btrim(email) <> ''),
    language    text NOT NULL CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    source      text NOT NULL DEFAULT 'public' CHECK (source IN ('public', 'internal')),
    ip_hash     text,
    minted_by   text,
    lead_card_id uuid,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX book_request_email_idx
    ON book_request (tenant_id, lower(email), created_at DESC);
CREATE INDEX book_request_ip_hash_idx
    ON book_request (tenant_id, ip_hash, created_at DESC) WHERE ip_hash IS NOT NULL;

ALTER TABLE book_request ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_request FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_request FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_download_token (
    token       text PRIMARY KEY,
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    request_id  uuid NOT NULL REFERENCES book_request (id) ON DELETE CASCADE,
    product_key text NOT NULL DEFAULT 'common-practice',
    language    text NOT NULL CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    state       text NOT NULL DEFAULT 'issued'
                CHECK (state IN ('issued', 'consumed', 'expired')),
    issued_at   timestamptz NOT NULL DEFAULT now(),
    consumed_at timestamptz,
    expires_at  timestamptz NOT NULL DEFAULT now() + interval '14 days',
    country     text,
    version     bigint NOT NULL DEFAULT 1,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX book_download_token_request_idx
    ON book_download_token (tenant_id, request_id);
CREATE INDEX book_download_token_state_idx
    ON book_download_token (tenant_id, state, expires_at);

ALTER TABLE book_download_token ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_download_token FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_download_token FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_audio_download (
    id            bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    request_id    uuid NOT NULL REFERENCES book_request (id) ON DELETE CASCADE,
    product_key   text NOT NULL DEFAULT 'common-practice',
    language      text NOT NULL CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    country       text,
    downloaded_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX book_audio_download_request_idx
    ON book_audio_download (tenant_id, request_id);

ALTER TABLE book_audio_download ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_audio_download FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_audio_download FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_email_log (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    request_id uuid NOT NULL REFERENCES book_request (id) ON DELETE CASCADE,
    kind       text NOT NULL
               CHECK (kind IN ('download', 'interview', 'interview_complete', 'interview_abandoned')),
    sent_at    timestamptz NOT NULL DEFAULT now(),
    error_text text,
    dedupe_key text,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX book_email_log_request_idx
    ON book_email_log (tenant_id, request_id, sent_at DESC);
CREATE UNIQUE INDEX book_email_log_dedupe_key_uniq
    ON book_email_log (tenant_id, dedupe_key)
    WHERE dedupe_key IS NOT NULL AND error_text IS NULL;

ALTER TABLE book_email_log ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_email_log FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_email_log FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_interview_token (
    token       text PRIMARY KEY,
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    request_id  uuid NOT NULL REFERENCES book_request (id) ON DELETE CASCADE,
    state       text NOT NULL DEFAULT 'issued'
                CHECK (state IN ('issued', 'consumed', 'expired')),
    issued_at   timestamptz NOT NULL DEFAULT now(),
    consumed_at timestamptz,
    expires_at  timestamptz NOT NULL DEFAULT now() + interval '30 days',
    CONSTRAINT book_interview_token_one_per_request UNIQUE (tenant_id, request_id)
);

ALTER TABLE book_interview_token ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_interview_token FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_interview_token FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
