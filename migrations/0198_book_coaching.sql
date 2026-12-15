-- 0198_book_coaching.sql — coaching over the existing conversation/chat channel (#2377 U2).
--
-- One conversation per reader: `book_coaching_conversation` maps (tenant, product, reader_ref)
-- to exactly one `conversation` row, which already owns the `conversation_turn` chat channel.
-- One live session per reader is a partial unique index on `book_coaching_session`. The
-- coaching turn flags (`client_msg_id`, `partial`, `truncated`) are additive columns on the
-- existing `conversation_turn`; the client id is unique per conversation, so a retried message
-- lands once. `summary_epoch`/`revive_count`/`analysis_attempts` carry the finalisation fence the
-- original service used: a terminal session that is revived bumps `revive_count`, so a stale
-- finalisation cannot write a summary over a live conversation.

ALTER TABLE conversation_turn
    ADD COLUMN partial       boolean NOT NULL DEFAULT false,
    ADD COLUMN truncated     boolean NOT NULL DEFAULT false,
    ADD COLUMN client_msg_id text;

CREATE UNIQUE INDEX conversation_turn_client_msg_id_key
    ON conversation_turn (tenant_id, conversation_id, client_msg_id)
    WHERE client_msg_id IS NOT NULL;

CREATE TABLE book_coaching_conversation (
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    product_key     text NOT NULL CHECK (product_key ~ '^[a-z][a-z0-9_-]*$'),
    reader_ref      text NOT NULL CHECK (btrim(reader_ref) <> ''),
    conversation_id uuid NOT NULL,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT book_coaching_conversation_pkey
        PRIMARY KEY (tenant_id, product_key, reader_ref),
    CONSTRAINT book_coaching_conversation_conversation_key
        UNIQUE (tenant_id, conversation_id),
    CONSTRAINT book_coaching_conversation_conversation_fk
        FOREIGN KEY (conversation_id) REFERENCES conversation (id) ON DELETE CASCADE
);

ALTER TABLE book_coaching_conversation ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_coaching_conversation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_coaching_conversation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE book_coaching_session (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    product_key            text NOT NULL CHECK (product_key ~ '^[a-z][a-z0-9_-]*$'),
    reader_ref             text NOT NULL CHECK (btrim(reader_ref) <> ''),
    conversation_id        uuid NOT NULL,
    request_id             uuid REFERENCES book_request (id) ON DELETE SET NULL,
    card_id                uuid REFERENCES card (id) ON DELETE SET NULL,
    language               text NOT NULL DEFAULT 'en'
                           CHECK (language IN ('en', 'nl', 'pl', 'fr', 'es', 'de', 'ar', 'he')),
    status                 text NOT NULL DEFAULT 'in_progress'
                           CHECK (status IN ('in_progress', 'complete', 'abandoned')),
    completion_detected_at timestamptz,
    summary                text,
    analysis               jsonb,
    revive_count           integer NOT NULL DEFAULT 0,
    revived_at             timestamptz,
    analysis_attempts      integer NOT NULL DEFAULT 0,
    analysis_attempted_at  timestamptz,
    notified_at            timestamptz,
    notified_epoch         integer,
    summary_epoch          integer,
    ended_at               timestamptz,
    turn_lock_at           timestamptz,
    turn_lock_owner        text,
    version                bigint NOT NULL DEFAULT 1,
    created_at             timestamptz NOT NULL DEFAULT now(),
    updated_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT book_coaching_session_conversation_fk
        FOREIGN KEY (conversation_id) REFERENCES conversation (id) ON DELETE CASCADE
);

-- One live interview per reader, enforced rather than assumed (0005's rule).
CREATE UNIQUE INDEX book_coaching_session_one_live
    ON book_coaching_session (tenant_id, product_key, reader_ref)
    WHERE status = 'in_progress';
CREATE INDEX book_coaching_session_status_idx
    ON book_coaching_session (tenant_id, status, created_at);

ALTER TABLE book_coaching_session ENABLE ROW LEVEL SECURITY;
ALTER TABLE book_coaching_session FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON book_coaching_session FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
