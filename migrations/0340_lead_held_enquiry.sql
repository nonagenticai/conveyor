-- 0340_lead_held_enquiry.sql — enquiries over a soft limit are held for review (#4595).
--
-- `lead.capture` used to refuse an enquiry over its daily caps and store nothing. An enquiry over
-- a soft limit is now stored here with its full content and triggers nothing: it is not a card,
-- so no event, webhook, run, qualification or sequence can start from it. A person releases it
-- (it becomes a lead) or dismisses it. Either decision clears the address and the content from
-- this row; a released enquiry's content lives on its lead card.
--
-- `lead_capture` gains two nullable columns, so the previous release keeps reading and writing it:
-- `content_sha256` recognises an identical resend, and `held_enquiry_id` marks a capture that came
-- from a release, which does not count towards the day's limits.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern).

CREATE TABLE lead_held_enquiry (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    source         text NOT NULL CHECK (btrim(source) <> ''),
    reason         text NOT NULL CHECK (reason IN ('address_limit', 'source_limit', 'tenant_limit')),
    status         text NOT NULL DEFAULT 'held' CHECK (status IN ('held', 'released', 'dismissed')),
    address        text,
    content        jsonb,
    content_sha256 text,
    card_id        uuid,
    decided_by     uuid,
    decided_at     timestamptz,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_held_enquiry_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_held_enquiry_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT lead_held_enquiry_decided_by_fk
        FOREIGN KEY (decided_by) REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT lead_held_enquiry_content_check CHECK (
        (status = 'held' AND address IS NOT NULL AND content IS NOT NULL
            AND content_sha256 IS NOT NULL AND decided_at IS NULL)
        OR (status <> 'held' AND address IS NULL AND content IS NULL
            AND content_sha256 IS NULL AND decided_at IS NOT NULL)
    )
);

CREATE INDEX lead_held_enquiry_open_idx
    ON lead_held_enquiry (tenant_id, source, id) WHERE status = 'held';

ALTER TABLE lead_held_enquiry ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_held_enquiry FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_held_enquiry FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE lead_capture
    ADD COLUMN content_sha256 text,
    ADD COLUMN held_enquiry_id uuid,
    ADD CONSTRAINT lead_capture_held_enquiry_fk
        FOREIGN KEY (held_enquiry_id) REFERENCES lead_held_enquiry (id);

CREATE INDEX lead_capture_created_idx ON lead_capture (tenant_id, created_at DESC);
