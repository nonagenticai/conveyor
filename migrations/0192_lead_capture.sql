-- 0192_lead_capture.sql — lead capture dedupe and caps (#2377 U3: `lead.capture`).
--
-- Expand-only. Every captured lead writes one card and one row here; the row carries the
-- normalised address and source the 10-minute dedupe and the rolling 24-hour caps (3 per address,
-- 20 per source) count. Addresses are stored lower-case because the action normalises before
-- both the dedupe lookup and the insert.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern), and every statement in
-- the action layer also binds `tenant_id` explicitly.

CREATE TABLE lead_capture (
    id         uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id  uuid NOT NULL DEFAULT app_current_tenant(),
    card_id    uuid NOT NULL,
    address    text NOT NULL CHECK (address <> '' AND address = lower(address)),
    source     text NOT NULL CHECK (btrim(source) <> ''),
    created_at timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_capture_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_capture_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id)
);

CREATE INDEX lead_capture_address_created_idx
    ON lead_capture (tenant_id, address, created_at DESC, id);
CREATE INDEX lead_capture_source_created_idx
    ON lead_capture (tenant_id, source, created_at DESC, id);

ALTER TABLE lead_capture ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_capture FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_capture FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
