-- 0201_lead_qualification_handover.sql — M4 Wave D D4: lead qualification and handover record.
--
-- Expand-only. A qualification is an append-only snapshot of weighted criteria, the computed
-- score, the threshold and the band; a handover is one immutable record per lead card carrying
-- the qualification snapshot, the address/source, the named owner and the evidence the manual
-- sales process starts from. Both tables are append-only for `conveyor_runtime` (see
-- `scripts/grants-runtime.sql`).
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156/0192 pattern), and every statement
-- in the action layer also binds `tenant_id` explicitly.

CREATE TABLE lead_qualification (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    card_id             uuid NOT NULL,
    score               smallint NOT NULL CHECK (score BETWEEN 0 AND 100),
    threshold           smallint NOT NULL CHECK (threshold BETWEEN 0 AND 100),
    band                text NOT NULL CHECK (band IN ('qualified', 'unqualified')),
    criteria            jsonb NOT NULL,
    evidence            jsonb NOT NULL,
    address             text NOT NULL CHECK (address <> '' AND address = lower(address)),
    source              text NOT NULL CHECK (btrim(source) <> ''),
    consent_to_contact  boolean NOT NULL DEFAULT false,
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_qualification_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_qualification_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT lead_qualification_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE INDEX lead_qualification_card_idx
    ON lead_qualification (tenant_id, card_id, created_at DESC, id DESC);

ALTER TABLE lead_qualification ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_qualification FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_qualification FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE lead_handover (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    card_id             uuid NOT NULL,
    qualification_id    uuid NOT NULL,
    score               smallint NOT NULL CHECK (score BETWEEN 0 AND 100),
    threshold           smallint NOT NULL CHECK (threshold BETWEEN 0 AND 100),
    band                text NOT NULL CHECK (band = 'qualified'),
    criteria            jsonb NOT NULL,
    evidence            jsonb NOT NULL,
    address             text NOT NULL CHECK (address <> '' AND address = lower(address)),
    source              text NOT NULL CHECK (btrim(source) <> ''),
    owner_id            uuid NOT NULL,
    note                text,
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_handover_tenant_card_key UNIQUE (tenant_id, card_id),
    CONSTRAINT lead_handover_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_handover_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT lead_handover_qualification_fk
        FOREIGN KEY (qualification_id) REFERENCES lead_qualification (id),
    CONSTRAINT lead_handover_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id),
    CONSTRAINT lead_handover_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE INDEX lead_handover_owner_idx
    ON lead_handover (tenant_id, owner_id, created_at DESC, id DESC);
CREATE INDEX lead_handover_qualification_idx
    ON lead_handover (tenant_id, qualification_id);

ALTER TABLE lead_handover ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_handover FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_handover FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
