-- 0122_collaboration.sql — T20 U4: the collaboration layer's data store (SPEC_V2 §4.7, §10.3;
-- docs/plans/T20-org-charts-and-chain-of-command.md §4, §6, §8 U4; issue #1169).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Three layers, one rule (§4.7): only an `approval` decides.
--
-- `collaboration_request` is the structured layer. A request names a requester seat and an
-- addressee seat (both NOT NULL), a subject (the artefact a review judges), a verdict and, for a
-- handoff, the card that carries the work — "a handoff is still a card" (SPEC_V2 §6.6 rule 1),
-- enforced by `collaboration_request_handoff_card`. `kind` is a closed set because §4.7
-- enumerates it; `verdict` is open text because §4.7 does not enumerate verdicts (the 0119
-- `decision_class` precedent), and NULL until the addressee answers.
--
-- `message_thread` is the messaging layer's subject anchor. The thread's subject is a **card or
-- an approval** and the CHECK is the schema's whole part of "a thread resolves into a card or an
-- approval, never into a second decision store": there is no subject kind that a decision store
-- could occupy, and no other decision table is writable from here. `position_id` is the seat the
-- thread belongs to.
--
-- `message` (S06) gains the seat-addressing columns: `from_position_id` and `to_position_id`
-- (nullable, so a delivery message carries neither) and `intent` (nullable for the same reason,
-- closed set when present). SPEC_V2 §10.3's messaging row also names `refs` and a `to_user_id`
-- alternative; §10.3's own DDL paragraph adds only the two seat columns to `message`, and no
-- storage for `refs` is named anywhere. They are deliberately NOT invented here — the question
-- is returned on the issue. The user sender already exists as `sender_id`, and user-addressed
-- delivery already rides `delivery.recipient_ref`.
--
-- Every new table is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on
-- `app_current_tenant()` (the 0074/0119/0121 pattern). `message` already carries that policy
-- from 0005.
--
-- The seat FKs are validated in the store as well as by the FK, because an FK bypasses RLS: a
-- caller naming another tenant's seat would otherwise insert a row pointing at it. The addressee
-- vacancy rule (`409 position_vacant`) is a store rule — a CHECK cannot read another table.

CREATE TABLE collaboration_request (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    kind             text NOT NULL
                     CHECK (kind IN ('consultation', 'review', 'handoff', 'co_assignment')),
    from_position_id uuid NOT NULL,
    to_position_id   uuid NOT NULL,
    subject_kind     text NOT NULL CHECK (btrim(subject_kind) <> ''),
    subject_id       uuid NOT NULL,
    verdict          text,
    card_id          uuid,
    meta             jsonb NOT NULL DEFAULT '{}'::jsonb,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    -- "A handoff is still a card" (§6.6 rule 1): the request names the card, never a handoff
    -- without one.
    CONSTRAINT collaboration_request_handoff_card
        CHECK (kind <> 'handoff' OR card_id IS NOT NULL),
    CONSTRAINT collaboration_request_verdict_not_blank
        CHECK (verdict IS NULL OR btrim(verdict) <> ''),
    CONSTRAINT collaboration_request_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT collaboration_request_from_fk FOREIGN KEY (from_position_id)
        REFERENCES position (id) ON DELETE RESTRICT,
    CONSTRAINT collaboration_request_to_fk FOREIGN KEY (to_position_id)
        REFERENCES position (id) ON DELETE RESTRICT,
    CONSTRAINT collaboration_request_card_fk FOREIGN KEY (card_id)
        REFERENCES card (id) ON DELETE RESTRICT
);

CREATE INDEX ix_collaboration_request_to ON collaboration_request
    (tenant_id, to_position_id, created_at, id);
CREATE INDEX ix_collaboration_request_from ON collaboration_request
    (tenant_id, from_position_id, created_at, id);
CREATE INDEX ix_collaboration_request_subject ON collaboration_request
    (tenant_id, subject_kind, subject_id);

CREATE TABLE message_thread (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    -- The resolvable work the thread is about. A decision store is not a subject: the closed
    -- set is the schema's half of "resolves into a card or an approval, never a decision".
    subject_kind text NOT NULL CHECK (subject_kind IN ('card', 'approval')),
    subject_id   uuid NOT NULL,
    position_id  uuid NOT NULL,
    status       text NOT NULL DEFAULT 'open'
                 CHECK (status IN ('open', 'resolved', 'closed')),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT message_thread_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT message_thread_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE CASCADE
);

CREATE INDEX ix_message_thread_subject ON message_thread
    (tenant_id, subject_kind, subject_id, status);
CREATE INDEX ix_message_thread_position ON message_thread
    (tenant_id, position_id, status, created_at);

-- ── the message seat-addressing columns (S06's message) ─────────────────────────────────────
ALTER TABLE message
    ADD COLUMN from_position_id uuid,
    ADD COLUMN to_position_id   uuid,
    ADD COLUMN intent           text
        CHECK (intent IS NULL OR intent IN ('inform', 'ask', 'answer', 'notify')),
    ADD CONSTRAINT message_from_position_fk FOREIGN KEY (from_position_id)
        REFERENCES position (id) ON DELETE SET NULL,
    ADD CONSTRAINT message_to_position_fk FOREIGN KEY (to_position_id)
        REFERENCES position (id) ON DELETE SET NULL;

-- The addressee's inbox read.
CREATE INDEX ix_message_seat ON message (tenant_id, to_position_id, created_at, id)
    WHERE to_position_id IS NOT NULL;

ALTER TABLE collaboration_request ENABLE ROW LEVEL SECURITY;
ALTER TABLE collaboration_request FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON collaboration_request FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE message_thread ENABLE ROW LEVEL SECURITY;
ALTER TABLE message_thread FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON message_thread FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
