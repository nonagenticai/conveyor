-- 0195_email_send.sql — the governed email send ledger and its one usage row (#2377 U3:
-- `email.send`).
--
-- Expand-only. One `email_send` row records every sent message: the sender config it used, the
-- normalised recipient, subject and bodies, the provider's message id, and the SPF/DKIM/DMARC
-- alignment expectation the sender config enforced. Each send writes exactly one `usage_event`
-- row of the new `email_send` kind, keyed on the send row's id, so a replay cannot double-count.
--
-- The `usage_event.kind` CHECK is widened, never narrowed: the prior release writes only
-- `tool_call` and `turn` and reads `kind` as text, so an application-only rollback keeps working.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern), and every statement in
-- the action layer also binds `tenant_id` explicitly.

CREATE TABLE email_send (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    sender_id           uuid NOT NULL,
    to_address          text NOT NULL CHECK (to_address <> ''),
    subject             text NOT NULL CHECK (btrim(subject) <> ''),
    body_text           text NOT NULL,
    body_html           text,
    provider_message_id text,
    alignment           jsonb NOT NULL DEFAULT '{}'::jsonb,
    metadata            jsonb NOT NULL DEFAULT '{}'::jsonb,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT email_send_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT email_send_sender_fk
        FOREIGN KEY (sender_id) REFERENCES email_sender (id)
);

CREATE INDEX email_send_tenant_created_idx
    ON email_send (tenant_id, created_at DESC, id);

ALTER TABLE email_send ENABLE ROW LEVEL SECURITY;
ALTER TABLE email_send FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON email_send FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE usage_event DROP CONSTRAINT IF EXISTS usage_event_kind_check;
ALTER TABLE usage_event
    ADD CONSTRAINT usage_event_kind_check
    CHECK (kind IN ('tool_call', 'turn', 'email_send'));
