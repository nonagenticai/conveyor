-- 0240_authoring_questions.sql — first-class authoring questions (issue #3353 P2).
--
-- A doubt raised while authoring an intake is a countable `authoring_question` row, and its
-- decision stays an ordinary `approval` row (kind/gate `authoring.question`, meta
-- `requires_answer = true`) — no second decision store (SPEC_V2 §6.6 rule 3).
--
-- State: `asked` → `answered` | `waived`. A blocking question that is still `asked` blocks
-- `authoring.review` for any asset citing the same intake (409 `authoring_question_open`),
-- before the review approval is consumed. A waiver is recorded on the row — state, answered_by
-- and answered_at — never deleted, and a fixed blocking question no longer blocks.
--
-- Expand-only: one new table, tenant-scoped with `app_current_tenant()`, FORCE RLS and a
-- `tenant_isolation` policy, matching 0064.

CREATE TABLE authoring_question (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    intake_id       uuid NOT NULL,
    conversation_id uuid,
    field           text NOT NULL,
    prompt          text NOT NULL,
    blocking        boolean NOT NULL DEFAULT true,
    state           text NOT NULL DEFAULT 'asked'
                    CHECK (state IN ('asked', 'answered', 'waived')),
    answer          text,
    approval_id     uuid,
    answered_by     uuid,
    answered_at     timestamptz,
    version         bigint NOT NULL DEFAULT 1,
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT authoring_question_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT authoring_question_intake_fk FOREIGN KEY (intake_id)
        REFERENCES authoring_intake (id) ON DELETE CASCADE,
    CONSTRAINT authoring_question_conversation_fk FOREIGN KEY (conversation_id)
        REFERENCES conversation (id) ON DELETE SET NULL,
    CONSTRAINT authoring_question_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id) ON DELETE SET NULL,
    CONSTRAINT authoring_question_answered_by_fk FOREIGN KEY (answered_by)
        REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT authoring_question_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id) ON DELETE SET NULL,
    CONSTRAINT authoring_question_field_not_blank CHECK (btrim(field) <> ''),
    CONSTRAINT authoring_question_prompt_not_blank CHECK (btrim(prompt) <> ''),
    CONSTRAINT authoring_question_settled_is_recorded CHECK (
        state = 'asked'
        OR (answered_by IS NOT NULL AND answered_at IS NOT NULL)
    ),
    CONSTRAINT authoring_question_answered_has_answer CHECK (
        state <> 'answered' OR (answer IS NOT NULL AND btrim(answer) <> '')
    )
);
CREATE INDEX authoring_question_intake_idx
    ON authoring_question (tenant_id, intake_id, created_at ASC, id ASC);
CREATE INDEX authoring_question_open_blocking_idx
    ON authoring_question (tenant_id, intake_id)
    WHERE blocking AND state = 'asked';
CREATE INDEX authoring_question_approval_idx
    ON authoring_question (tenant_id, approval_id)
    WHERE approval_id IS NOT NULL;

ALTER TABLE authoring_question ENABLE ROW LEVEL SECURITY;
ALTER TABLE authoring_question FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON authoring_question FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
