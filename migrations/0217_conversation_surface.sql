-- 0217_conversation_surface.sql — S1: a conversation bound to a subject and a seat.
--
-- Forward only: expand/contract (migrations/README.md). Three nullable columns on the existing
-- `conversation` table (0018 + 0186):
--
--   * `subject_kind` + `subject_id` anchor the conversation to the work it is about. The subject
--     is polymorphic, so there is no FK; the store validates it inside the tenant (the
--     `message_thread` rule of 0122). Both columns are set together or both NULL — existing rows
--     carry both NULL (no subject), which the pair CHECK admits.
--   * `position_id` binds the conversation to a seat: when set, the turn compiles from that
--     seat's binding release instead of the generic copilot. `ON DELETE SET NULL` follows the
--     0122 seat-reference convention: removing a seat leaves the conversation history in place
--     and drops it back to the generic path (position_id NULL).
--
-- No `intent` column: the draft's column had no reader and is deliberately dropped (plan §2).
--
-- RLS is unchanged: `conversation` keeps its 0018 `tenant_isolation` policy (ENABLE + FORCE) and
-- the new columns inherit it. The schema-wide runtime GRANT in scripts/grants-runtime.sql
-- already covers the table, so no grant is added here.
--
-- Expand-only: nullable columns, a new index and CHECKs every existing row satisfies.

ALTER TABLE conversation
    ADD COLUMN subject_kind text,
    ADD COLUMN subject_id   uuid,
    ADD COLUMN position_id  uuid;

ALTER TABLE conversation
    ADD CONSTRAINT conversation_subject_kind_check
        CHECK (subject_kind IS NULL OR subject_kind IN
               ('project', 'programme', 'portfolio', 'card', 'approval', 'meeting',
                'project_request')),
    ADD CONSTRAINT conversation_subject_pair_check
        CHECK ((subject_kind IS NULL) = (subject_id IS NULL)),
    ADD CONSTRAINT conversation_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE SET NULL;

CREATE INDEX conversation_subject_updated_idx
    ON conversation (tenant_id, subject_kind, subject_id, updated_at DESC);
