-- 0192_email_sender.sql — the governed Microsoft 365 sender configuration (#2377 U3:
-- `email.send`; D12 ruling 11).
--
-- Expand-only. A sender row is the configuration reference `email.send` reads: the provider
-- (`microsoft365` for v1), the From identity, the aligned sending domain, the Microsoft Graph
-- API base, and a sealed tenant `secret` holding the bearer credential. The credential is a
-- reference only — the plaintext never lives in this table.
--
-- `sending_domain` is the domain SPF, DKIM and DMARC must align on: `email.send` refuses a
-- sender whose From address domain differs, so the From header cannot drift from the signed
-- domain without a config change.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern), and every statement in
-- the action layer also binds `tenant_id` explicitly.

CREATE TABLE email_sender (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    provider             text NOT NULL DEFAULT 'microsoft365'
                         CHECK (provider IN ('microsoft365')),
    from_address         text NOT NULL CHECK (from_address <> ''),
    from_name            text NOT NULL DEFAULT '',
    reply_to             text,
    sending_domain       text NOT NULL
                         CHECK (sending_domain <> '' AND sending_domain = lower(sending_domain)),
    api_base             text NOT NULL DEFAULT 'https://graph.microsoft.com/v1.0'
                         CHECK (api_base LIKE 'http%'),
    credential_secret_id uuid NOT NULL,
    is_active            boolean NOT NULL DEFAULT true,
    version              bigint NOT NULL DEFAULT 1,
    created_at           timestamptz NOT NULL DEFAULT now(),
    updated_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT email_sender_tenant_from_key UNIQUE (tenant_id, from_address),
    CONSTRAINT email_sender_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT email_sender_secret_fk
        FOREIGN KEY (credential_secret_id) REFERENCES secret (id)
);

CREATE INDEX email_sender_active_idx
    ON email_sender (tenant_id, is_active, created_at, id);

ALTER TABLE email_sender ENABLE ROW LEVEL SECURITY;
ALTER TABLE email_sender FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON email_sender FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
