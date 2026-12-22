-- 0241_authoring_classify.sql — evidence-checked classification and provenance (issue #3353 P3).
--
-- 1. `conversation.subject_kind` gains `authoring_intake` (the seventh kind was
--    `project_request`, 0223): an authoring conversation anchors to the intake it drives.
--    Adding a CHECK value is expand-only (every prior row satisfies the widened check).
-- 2. `authoring_intake.conversation_id` links an intake to its conversation, nullable so the
--    existing rows and the brief-only path are untouched.
-- 3. `authoring_suggestion` stores each validated classification candidate and each proposed
--    field value with its source (`platform_default` | `tenant_evidence`), verbatim-validated
--    evidence, and confidence in 0..1. Accepting a suggestion drafts an asset through the
--    existing `asset_draft_tx` and stamps `asset_id` on the row it came from; nothing here
--    publishes.

ALTER TABLE conversation DROP CONSTRAINT IF EXISTS conversation_subject_kind_check;
ALTER TABLE conversation
    ADD CONSTRAINT conversation_subject_kind_check
        CHECK (subject_kind IS NULL OR subject_kind IN
               ('project', 'programme', 'portfolio', 'card', 'approval', 'meeting',
                'project_request', 'authoring_intake'));

ALTER TABLE authoring_intake
    ADD COLUMN conversation_id uuid,
    ADD CONSTRAINT authoring_intake_conversation_fk FOREIGN KEY (conversation_id)
        REFERENCES conversation (id) ON DELETE SET NULL;

CREATE TABLE authoring_suggestion (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    intake_id   uuid NOT NULL,
    field_path  text NOT NULL,
    value       jsonb NOT NULL,
    source      text NOT NULL
                CHECK (source IN ('platform_default', 'tenant_evidence')),
    evidence    jsonb,
    confidence  double precision NOT NULL
                CHECK (confidence >= 0 AND confidence <= 1),
    asset_id    uuid,
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT authoring_suggestion_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT authoring_suggestion_intake_fk FOREIGN KEY (intake_id)
        REFERENCES authoring_intake (id) ON DELETE CASCADE,
    CONSTRAINT authoring_suggestion_asset_fk FOREIGN KEY (asset_id)
        REFERENCES authoring_asset (id) ON DELETE SET NULL,
    CONSTRAINT authoring_suggestion_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT authoring_suggestion_field_path_not_blank CHECK (btrim(field_path) <> '')
);
CREATE INDEX authoring_suggestion_intake_idx
    ON authoring_suggestion (tenant_id, intake_id, created_at ASC, id ASC);
CREATE INDEX authoring_suggestion_asset_idx
    ON authoring_suggestion (tenant_id, asset_id)
    WHERE asset_id IS NOT NULL;

ALTER TABLE authoring_suggestion ENABLE ROW LEVEL SECURITY;
ALTER TABLE authoring_suggestion FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON authoring_suggestion FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
