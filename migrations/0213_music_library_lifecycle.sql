-- 0213_music_library_lifecycle.sql (renumbered from 0181 over #2416's 0181_narration.sql at the 2026-12-14 merge, from 0182 over main's 0182_schedule_identity.sql–0185_tool_retirement.sql and from 0186 over main's 0186_conversation_external.sql at the 2026-12-15 merges) — conveyor#2434: the tenant music library's whole lifecycle
-- (M5A: attested upload, update, retire, audition and the categorized manifest;
-- `docs/plans/w2v-gap/issues/U2-music-library.md` P1–P3; the behaviour source is
-- `w2v_orchestrator@7826376` `src/api/routes/tenancy/music.py` and
-- `src/api/schemas/tenant_music.py`).
--
-- Forward only: never edited after this slice closes (CONTRACT §2). Expand-only: every new column
-- is nullable or carries a default, so the prior release's `music.register` insert keeps working
-- against this schema (README "Expand/contract is mandatory"). A prior-release row gets the
-- default category `music`, an empty description and the zero measurements it never took.
--
-- The library row is a stored audio document plus the tenant's recorded human claim of rights.
-- `category`, `description`, the sniffed container (`format`, `content_type`), the measured
-- `duration_s` and `byte_len`, and `rights_attested_by` carry the manifest the pipeline selects
-- from. A retired track (`retired_at` non-null) leaves `music.list` at once while an attachment
-- that already pinned it still resolves through the join — the snapshot semantics of 0155 are
-- unchanged.

ALTER TABLE music_track
    ADD COLUMN sound_id text,
    ADD COLUMN category text NOT NULL DEFAULT 'music'
        CONSTRAINT music_track_category_check
        CHECK (category IN ('music', 'ambient', 'accent', 'transition')),
    ADD COLUMN description text NOT NULL DEFAULT ''
        CONSTRAINT music_track_description_length_check
        CHECK (char_length(description) <= 500),
    ADD COLUMN content_type text NOT NULL DEFAULT '',
    ADD COLUMN format text NOT NULL DEFAULT '',
    ADD COLUMN duration_s double precision NOT NULL DEFAULT 0,
    ADD COLUMN byte_len bigint NOT NULL DEFAULT 0,
    ADD COLUMN rights_attested_by uuid,
    ADD COLUMN updated_at timestamptz NOT NULL DEFAULT now(),
    ADD COLUMN retired_at timestamptz;

-- Every tenant catalogue id carries the `tenant_` prefix so it can never shadow a built-in
-- catalogue id. The unique index admits the prior release's NULL sound_id inserts and refuses a
-- duplicate live or retired id within one tenant (w2v: a retired id is never reused while a run
-- may still resolve it).
CREATE UNIQUE INDEX ux_music_track_tenant_sound ON music_track (tenant_id, sound_id);

-- Both `music_track` and `document` are FORCE ROW LEVEL SECURITY and a migration has no tenant
-- context, so a bare UPDATE would match ZERO rows (`tenant_id = app_current_tenant()` is NULL).
-- The force is lifted for the statement and restored immediately; the ALTER takes an ACCESS
-- EXCLUSIVE lock, so no application read or write can observe the window. sqlx runs a migration
-- in one transaction, so a failure rolls the restore back with the statement.
ALTER TABLE music_track NO FORCE ROW LEVEL SECURITY;
ALTER TABLE document NO FORCE ROW LEVEL SECURITY;

UPDATE music_track t
   SET sound_id = 'tenant_' || replace(t.id::text, '-', ''),
       content_type = COALESCE(d.meta->>'content_type', ''),
       byte_len = CASE
                      WHEN d.meta->>'size_bytes' ~ '^[0-9]+$'
                      THEN (d.meta->>'size_bytes')::bigint
                      ELSE 0
                  END,
       rights_attested_by = t.created_by,
       format = CASE d.meta->>'content_type'
                    WHEN 'audio/mpeg' THEN 'mp3'
                    WHEN 'audio/wav' THEN 'wav'
                    WHEN 'audio/ogg' THEN 'ogg'
                    WHEN 'audio/flac' THEN 'flac'
                    ELSE ''
                END
  FROM document d
 WHERE d.id = t.document_id
   AND d.tenant_id = t.tenant_id;

-- A row whose document is already gone still names its attestor; duration stays 0 (never
-- invented).
UPDATE music_track
   SET sound_id = COALESCE(sound_id, 'tenant_' || replace(id::text, '-', '')),
       rights_attested_by = COALESCE(rights_attested_by, created_by)
 WHERE sound_id IS NULL OR rights_attested_by IS NULL;

ALTER TABLE music_track FORCE ROW LEVEL SECURITY;
ALTER TABLE document FORCE ROW LEVEL SECURITY;

ALTER TABLE music_track
    ADD CONSTRAINT music_track_rights_attested_by_fk FOREIGN KEY (rights_attested_by)
        REFERENCES app_user (id) ON DELETE RESTRICT;
