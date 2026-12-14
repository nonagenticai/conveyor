-- 0189_email_suppression.sql — the server-side recipient suppression list (#2377 U3:
-- `email.send`).
--
-- Expand-only. An address present here is refused before any transport call or usage row is
-- written. Addresses are stored normalised (trimmed, lower-case), the same normalisation the
-- send action applies to its recipient, so a mixed-case repeat cannot bypass the check.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern), and every statement in
-- the action layer also binds `tenant_id` explicitly.

CREATE TABLE email_suppression (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    address    text NOT NULL CHECK (address <> '' AND address = lower(address)),
    reason     text NOT NULL DEFAULT 'manual' CHECK (btrim(reason) <> ''),
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT email_suppression_tenant_address_key UNIQUE (tenant_id, address),
    CONSTRAINT email_suppression_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE
);

ALTER TABLE email_suppression ENABLE ROW LEVEL SECURITY;
ALTER TABLE email_suppression FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON email_suppression FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
