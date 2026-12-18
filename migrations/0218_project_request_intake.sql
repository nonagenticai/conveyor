-- 0218_project_request_intake.sql — S1 (intake): the request conversation's intake fields on
-- the existing `project_request` table (0007).
--
-- Forward only: expand/contract (migrations/README.md). The request keeps its idempotent
-- `status` lifecycle (`draft|approved|rejected|promoted|expired`, 0106) untouched; `stage` is
-- the separate intake phase (opened -> clarifying -> scoping -> proposed -> accepted|declined)
-- and every existing row becomes `stage = 'opened'` by the constant DEFAULT (no UPDATE needed,
-- which FORCE RLS would hide from the owner).
--
--   * `conversation_id` links the intake to the conversation that produced it; ON DELETE SET NULL
--     so conversation retention (0018's 90-day rule) never deletes or blocks a request.
--   * `requested_by` is the requesting user (app_user; no code path deletes one).
--   * `objective`, `size_estimate`, `complexity`, `autonomy` are nullable until the intake sets
--     them — the `approve` action validates them, not a CHECK. The vocabularies match the S1
--     contract: size xs|s|m|l|xl, complexity low|moderate|high|unknown, autonomy off|assist|
--     approval|automatic (the `capability_autonomy.ceiling` set of 0189).
--   * `outputs` defaults to an empty JSON array; existing rows get `[]`.
--   * `scope_kind` + `scope_id` name the promoted target (programme or project). `scope_id` is
--     polymorphic, so no FK; the kind and id are set together or both NULL (the `andon_state` /
--     `position_scope` rule), and existing rows carry both NULL.
--
-- RLS is unchanged: `project_request` keeps its 0007 `tenant_isolation` policy (ENABLE + FORCE)
-- and the new columns inherit it. The schema-wide runtime GRANT already covers the table.
--
-- Expand-only: nullable columns or columns with defaults, plus CHECKs every existing row
-- satisfies.

ALTER TABLE project_request
    ADD COLUMN conversation_id uuid,
    ADD COLUMN requested_by    uuid,
    ADD COLUMN objective       text,
    ADD COLUMN size_estimate   text,
    ADD COLUMN complexity      text,
    ADD COLUMN autonomy        text,
    ADD COLUMN outputs         jsonb NOT NULL DEFAULT '[]'::jsonb,
    ADD COLUMN stage           text NOT NULL DEFAULT 'opened',
    ADD COLUMN scope_kind      text,
    ADD COLUMN scope_id        uuid;

ALTER TABLE project_request
    ADD CONSTRAINT project_request_size_estimate_check
        CHECK (size_estimate IS NULL OR size_estimate IN ('xs', 's', 'm', 'l', 'xl')),
    ADD CONSTRAINT project_request_complexity_check
        CHECK (complexity IS NULL OR complexity IN ('low', 'moderate', 'high', 'unknown')),
    ADD CONSTRAINT project_request_autonomy_check
        CHECK (autonomy IS NULL OR autonomy IN ('off', 'assist', 'approval', 'automatic')),
    ADD CONSTRAINT project_request_stage_check
        CHECK (stage IN ('opened', 'clarifying', 'scoping', 'proposed', 'accepted',
                         'declined')),
    ADD CONSTRAINT project_request_scope_kind_check
        CHECK (scope_kind IS NULL OR scope_kind IN ('programme', 'project')),
    ADD CONSTRAINT project_request_scope_pair_check
        CHECK ((scope_kind IS NULL) = (scope_id IS NULL)),
    ADD CONSTRAINT project_request_conversation_fk FOREIGN KEY (conversation_id)
        REFERENCES conversation (id) ON DELETE SET NULL,
    ADD CONSTRAINT project_request_requested_by_fk FOREIGN KEY (requested_by)
        REFERENCES app_user (id);
