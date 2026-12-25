-- 0248_sdr_conversation.sql — Wave E.1 (merqi conversational SDR, local build-out).
--
-- Expand-only: four new tenant-scoped tables the local SDR procedure needs. No existing table
-- is altered and no old row changes meaning.
--
--   * `sdr_policy` — the tenant's SDR conversation policy: the weighted-criteria qualification
--     threshold, the channels the SDR accepts and the criterion keys the qualification loop
--     requires. `no_outbound_send` is pinned true by CHECK: the SDR boundary issues no
--     outbound send, so the column cannot record a send capability.
--   * `sdr_conversation_export` — one immutable export snapshot per
--     `(tenant, conversation, content hash)`: an identical replay of the transcript finds the
--     existing row and writes nothing, a changed transcript is a new content hash and a new
--     snapshot. The transcript itself stays in `conversation` / `conversation_turn` (0018,
--     0186, 0223); this is the export receipt, not a second conversation store.
--   * `sdr_qualification` — append-only qualification-loop snapshots. Each snapshot names the
--     reused `lead_qualification` row the existing `lead.handover` seam reads (0212), so the
--     conversation-derived lead qualifies through the same record.
--   * `sdr_handover` — the conversation→handover procedure record: one per conversation, linking
--     the conversation, the SDR qualification, the `lead_qualification` and the one immutable
--     `lead_handover` row (0212). `no_outbound_send` is pinned true here too.
--
-- RLS is ENABLE + FORCE on `app_current_tenant()` (the 0018/0192/0212 pattern), and every
-- statement in the action layer also binds `tenant_id` explicitly.
--
-- The three record tables (`sdr_conversation_export`, `sdr_qualification`, `sdr_handover`) are
-- append-only for `conveyor_runtime`: the schema-wide GRANT in `scripts/grants-runtime.sql`
-- covers them and the append-only revoke block names them (guarded by `to_regclass`, so a
-- partial migration that stops before 0248 stays valid).

-- ── sdr_policy ───────────────────────────────────────────────────────────────────────────
CREATE TABLE sdr_policy (
    id                      uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id               uuid NOT NULL DEFAULT app_current_tenant(),
    policy_key              text NOT NULL CHECK (btrim(policy_key) <> ''),
    qualification_threshold smallint NOT NULL DEFAULT 60
        CHECK (qualification_threshold BETWEEN 0 AND 100),
    allowed_channels        jsonb NOT NULL DEFAULT '["web_chat"]'::jsonb
        CHECK (jsonb_typeof(allowed_channels) = 'array'
               AND jsonb_array_length(allowed_channels) >= 1),
    required_criteria       jsonb NOT NULL DEFAULT '[]'::jsonb
        CHECK (jsonb_typeof(required_criteria) = 'array'),
    no_outbound_send        boolean NOT NULL DEFAULT true CHECK (no_outbound_send),
    version                 integer NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by              uuid,
    created_at              timestamptz NOT NULL DEFAULT now(),
    updated_at              timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sdr_policy_tenant_key_key UNIQUE (tenant_id, policy_key),
    CONSTRAINT sdr_policy_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sdr_policy_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

ALTER TABLE sdr_policy ENABLE ROW LEVEL SECURITY;
ALTER TABLE sdr_policy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sdr_policy FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sdr_conversation_export ──────────────────────────────────────────────────────────────
CREATE TABLE sdr_conversation_export (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    conversation_id uuid NOT NULL,
    content_hash    text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    format          text NOT NULL CHECK (format IN ('json', 'jsonl')),
    turn_count      integer NOT NULL CHECK (turn_count >= 0),
    payload         jsonb NOT NULL,
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sdr_conversation_export_tenant_hash_key
        UNIQUE (tenant_id, conversation_id, content_hash),
    CONSTRAINT sdr_conversation_export_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sdr_conversation_export_conversation_fk
        FOREIGN KEY (conversation_id) REFERENCES conversation (id),
    CONSTRAINT sdr_conversation_export_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE INDEX sdr_conversation_export_conversation_idx
    ON sdr_conversation_export (tenant_id, conversation_id, created_at DESC, id DESC);

ALTER TABLE sdr_conversation_export ENABLE ROW LEVEL SECURITY;
ALTER TABLE sdr_conversation_export FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sdr_conversation_export FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sdr_qualification ────────────────────────────────────────────────────────────────────
CREATE TABLE sdr_qualification (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    conversation_id       uuid NOT NULL,
    card_id               uuid NOT NULL,
    policy_id             uuid NOT NULL,
    policy_version        integer NOT NULL CHECK (policy_version > 0),
    lead_qualification_id uuid NOT NULL,
    score                 smallint NOT NULL CHECK (score BETWEEN 0 AND 100),
    threshold             smallint NOT NULL CHECK (threshold BETWEEN 0 AND 100),
    band                  text NOT NULL CHECK (band IN ('qualified', 'unqualified')),
    criteria              jsonb NOT NULL,
    evidence              jsonb NOT NULL,
    consent_to_contact    boolean NOT NULL DEFAULT false,
    created_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sdr_qualification_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sdr_qualification_conversation_fk
        FOREIGN KEY (conversation_id) REFERENCES conversation (id),
    CONSTRAINT sdr_qualification_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT sdr_qualification_policy_fk
        FOREIGN KEY (policy_id) REFERENCES sdr_policy (id),
    CONSTRAINT sdr_qualification_lead_qualification_fk
        FOREIGN KEY (lead_qualification_id) REFERENCES lead_qualification (id),
    CONSTRAINT sdr_qualification_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE INDEX sdr_qualification_conversation_idx
    ON sdr_qualification (tenant_id, conversation_id, created_at DESC, id DESC);
CREATE INDEX sdr_qualification_card_idx
    ON sdr_qualification (tenant_id, card_id, created_at DESC, id DESC);

ALTER TABLE sdr_qualification ENABLE ROW LEVEL SECURITY;
ALTER TABLE sdr_qualification FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sdr_qualification FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── sdr_handover ─────────────────────────────────────────────────────────────────────────
CREATE TABLE sdr_handover (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    conversation_id       uuid NOT NULL,
    card_id               uuid NOT NULL,
    sdr_qualification_id  uuid NOT NULL,
    lead_qualification_id uuid NOT NULL,
    lead_handover_id      uuid NOT NULL,
    owner_id              uuid NOT NULL,
    policy_id             uuid NOT NULL,
    note                  text,
    no_outbound_send      boolean NOT NULL DEFAULT true CHECK (no_outbound_send),
    created_by            uuid,
    created_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT sdr_handover_tenant_conversation_key
        UNIQUE (tenant_id, conversation_id),
    CONSTRAINT sdr_handover_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT sdr_handover_conversation_fk
        FOREIGN KEY (conversation_id) REFERENCES conversation (id),
    CONSTRAINT sdr_handover_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT sdr_handover_sdr_qualification_fk
        FOREIGN KEY (sdr_qualification_id) REFERENCES sdr_qualification (id),
    CONSTRAINT sdr_handover_lead_qualification_fk
        FOREIGN KEY (lead_qualification_id) REFERENCES lead_qualification (id),
    CONSTRAINT sdr_handover_lead_handover_fk
        FOREIGN KEY (lead_handover_id) REFERENCES lead_handover (id),
    CONSTRAINT sdr_handover_owner_fk
        FOREIGN KEY (owner_id) REFERENCES app_user (id),
    CONSTRAINT sdr_handover_policy_fk
        FOREIGN KEY (policy_id) REFERENCES sdr_policy (id),
    CONSTRAINT sdr_handover_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE INDEX sdr_handover_card_idx
    ON sdr_handover (tenant_id, card_id);
CREATE INDEX sdr_handover_owner_idx
    ON sdr_handover (tenant_id, owner_id, created_at DESC, id DESC);

ALTER TABLE sdr_handover ENABLE ROW LEVEL SECURITY;
ALTER TABLE sdr_handover FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON sdr_handover FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
