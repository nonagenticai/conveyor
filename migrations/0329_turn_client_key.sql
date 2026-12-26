-- 0290_turn_client_key.sql — copilot turn idempotency key (#3765).
--
-- Expand only: two nullable columns on `conversation_turn` and one partial unique index that
-- makes one client turn key identify one accepted turn per conversation. A failed, refused or
-- interrupted turn releases its key by nulling `client_turn_id`, so a retry after a failed turn
-- creates a fresh turn; a completed turn keeps its key and replays the stored terminal turn.
-- No existing column or row changes shape. Forward only: never edit after this slice closes
-- (migrations/README.md).

ALTER TABLE conversation_turn
    ADD COLUMN client_turn_id text,
    ADD COLUMN request_hash text;

CREATE UNIQUE INDEX conversation_turn_client_key_idx
    ON conversation_turn (tenant_id, conversation_id, client_turn_id)
    WHERE client_turn_id IS NOT NULL;
