-- 0203_governance_compliance.sql — governance & compliance domain (#2983).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Framework-neutral compliance records: obligations, controls and their mapping, assessments
-- with control tests, findings with CAPA actions, and time-boxed exceptions opened against an
-- existing approval row. Every table is tenant scoped with ENABLE + FORCE RLS, a UUID primary
-- key, a `version` for If-Match, and created/updated timestamps.
--
-- Also completes the governance lifecycle on existing tables: `architecture_waiver` gains the
-- closure evidence, actor and timestamps; `approval_policy` gains review metadata (`meta`) and a
-- version (for If-Match); `meeting_type` gains review metadata (`meta`). No second policy table.
--
-- Vocabulary (lowercase machine codes; prose lives in the actions and docs):
--   compliance_obligation.status    active | review_due | retired
--   compliance_control.status       draft | active | retired
--   compliance_assessment.status    in_progress | complete | closed
--   compliance_control_test.result  pass | fail | partial | not_tested | not_applicable | unmeasured
--   compliance_finding.severity     low | medium | high | critical
--   compliance_finding.status       open | in_remediation | closed
--   compliance_capa_action.status   open | in_progress | done | verified
--   compliance_exception.risk_level low | medium | high | critical
--   compliance_exception.status     open | active | closed (expiring/expired/rejected computed at read)

-- ── 1. compliance_obligation — a cited external or internal requirement ───────────────────
CREATE TABLE compliance_obligation (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    framework     text NOT NULL,
    clause        text NOT NULL,
    source_ref    text NOT NULL DEFAULT '',
    title         text NOT NULL,
    statement     text NOT NULL DEFAULT '',
    owner_user_id uuid NOT NULL,
    programme_id  uuid,
    project_id    uuid,
    review_at     date NOT NULL,
    status        text NOT NULL DEFAULT 'active'
                  CHECK (status IN ('active', 'review_due', 'retired')),
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_obligation_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_obligation_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_obligation_programme_fk FOREIGN KEY (programme_id) REFERENCES programme (id),
    CONSTRAINT compliance_obligation_project_fk FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT compliance_obligation_framework_not_blank CHECK (btrim(framework) <> ''),
    CONSTRAINT compliance_obligation_clause_not_blank CHECK (btrim(clause) <> ''),
    CONSTRAINT compliance_obligation_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT compliance_obligation_unique UNIQUE (tenant_id, framework, clause)
);
CREATE INDEX compliance_obligation_scope_idx
    ON compliance_obligation (tenant_id, programme_id, project_id, review_at);
ALTER TABLE compliance_obligation ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_obligation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_obligation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 2. compliance_control — the control library ───────────────────────────────────────────
CREATE TABLE compliance_control (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    title                text NOT NULL,
    description          text NOT NULL DEFAULT '',
    owner_user_id        uuid NOT NULL,
    test_frequency       text NOT NULL,
    implementation_notes text NOT NULL DEFAULT '',
    evidence             jsonb NOT NULL DEFAULT '[]'::jsonb,
    status               text NOT NULL DEFAULT 'active'
                         CHECK (status IN ('draft', 'active', 'retired')),
    version              bigint NOT NULL DEFAULT 1,
    created_at           timestamptz NOT NULL DEFAULT now(),
    updated_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_control_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_control_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT compliance_control_frequency_not_blank CHECK (btrim(test_frequency) <> '')
);
CREATE INDEX compliance_control_owner_idx
    ON compliance_control (tenant_id, owner_user_id, status);
ALTER TABLE compliance_control ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_control FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_control FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 3. compliance_control_obligation — control ↔ obligation mapping ───────────────────────
CREATE TABLE compliance_control_obligation (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    control_id    uuid NOT NULL,
    obligation_id uuid NOT NULL,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_control_obligation_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_obligation_control_fk FOREIGN KEY (control_id) REFERENCES compliance_control (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_obligation_obligation_fk FOREIGN KEY (obligation_id) REFERENCES compliance_obligation (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_obligation_unique UNIQUE (tenant_id, control_id, obligation_id)
);
CREATE INDEX compliance_control_obligation_obligation_idx
    ON compliance_control_obligation (tenant_id, obligation_id);
ALTER TABLE compliance_control_obligation ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_control_obligation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_control_obligation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 4. compliance_assessment — a scoped assessment period ────────────────────────────────
CREATE TABLE compliance_assessment (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    programme_id     uuid,
    project_id       uuid,
    period_start     date NOT NULL,
    period_end       date NOT NULL,
    criteria         text NOT NULL,
    status           text NOT NULL DEFAULT 'in_progress'
                     CHECK (status IN ('in_progress', 'complete', 'closed')),
    assessor_user_id uuid NOT NULL,
    started_at       timestamptz NOT NULL DEFAULT now(),
    completed_at     timestamptz,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_assessment_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_assessment_programme_fk FOREIGN KEY (programme_id) REFERENCES programme (id),
    CONSTRAINT compliance_assessment_project_fk FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT compliance_assessment_assessor_fk FOREIGN KEY (assessor_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_assessment_criteria_not_blank CHECK (btrim(criteria) <> ''),
    CONSTRAINT compliance_assessment_period CHECK (period_end >= period_start),
    CONSTRAINT compliance_assessment_scope CHECK (programme_id IS NOT NULL OR project_id IS NOT NULL)
);
CREATE INDEX compliance_assessment_scope_idx
    ON compliance_assessment (tenant_id, programme_id, project_id, status);
ALTER TABLE compliance_assessment ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_assessment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_assessment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 5. compliance_control_test — one control's result in an assessment ───────────────────
-- The six-value vocabulary keeps `unmeasured` distinct: absence of measurement is never 0 or
-- a pass.
CREATE TABLE compliance_control_test (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    assessment_id  uuid NOT NULL,
    control_id     uuid NOT NULL,
    result         text NOT NULL
                   CHECK (result IN ('pass', 'fail', 'partial', 'not_tested',
                                     'not_applicable', 'unmeasured')),
    evidence_ref   text NOT NULL DEFAULT '',
    evidence_notes text NOT NULL DEFAULT '',
    tested_by      uuid NOT NULL,
    tested_at      timestamptz NOT NULL DEFAULT now(),
    version        bigint NOT NULL DEFAULT 1,
    created_at     timestamptz NOT NULL DEFAULT now(),
    updated_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_control_test_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_test_assessment_fk FOREIGN KEY (assessment_id) REFERENCES compliance_assessment (id) ON DELETE CASCADE,
    CONSTRAINT compliance_control_test_control_fk FOREIGN KEY (control_id) REFERENCES compliance_control (id),
    CONSTRAINT compliance_control_test_tested_by_fk FOREIGN KEY (tested_by) REFERENCES app_user (id),
    CONSTRAINT compliance_control_test_unique UNIQUE (tenant_id, assessment_id, control_id)
);
CREATE INDEX compliance_control_test_assessment_idx
    ON compliance_control_test (tenant_id, assessment_id, result);
ALTER TABLE compliance_control_test ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_control_test FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_control_test FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 6. compliance_finding — a raised finding with independent closure ─────────────────────
CREATE TABLE compliance_finding (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    assessment_id    uuid,
    control_id       uuid,
    title            text NOT NULL,
    description      text NOT NULL DEFAULT '',
    severity         text NOT NULL
                     CHECK (severity IN ('low', 'medium', 'high', 'critical')),
    status           text NOT NULL DEFAULT 'open'
                     CHECK (status IN ('open', 'in_remediation', 'closed')),
    owner_user_id    uuid NOT NULL,
    due_on           date NOT NULL,
    root_cause       text NOT NULL DEFAULT '',
    closure_evidence jsonb,
    closed_by        uuid,
    closed_at        timestamptz,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_finding_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_finding_assessment_fk FOREIGN KEY (assessment_id) REFERENCES compliance_assessment (id),
    CONSTRAINT compliance_finding_control_fk FOREIGN KEY (control_id) REFERENCES compliance_control (id),
    CONSTRAINT compliance_finding_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_finding_closed_by_fk FOREIGN KEY (closed_by) REFERENCES app_user (id),
    CONSTRAINT compliance_finding_title_not_blank CHECK (btrim(title) <> ''),
    CONSTRAINT compliance_finding_closed_fields CHECK (
        status <> 'closed' OR (closed_by IS NOT NULL AND closed_at IS NOT NULL)
    )
);
CREATE INDEX compliance_finding_status_idx
    ON compliance_finding (tenant_id, status, severity, due_on);
ALTER TABLE compliance_finding ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_finding FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_finding FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 7. compliance_capa_action — remediation linked to a live card/WBS work package ───────
CREATE TABLE compliance_capa_action (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    finding_id      uuid NOT NULL,
    description     text NOT NULL,
    owner_user_id   uuid NOT NULL,
    due_on          date NOT NULL,
    status          text NOT NULL DEFAULT 'open'
                    CHECK (status IN ('open', 'in_progress', 'done', 'verified')),
    work_package_id uuid,
    card_id         uuid,
    evidence        jsonb,
    verified_by     uuid,
    verified_at     timestamptz,
    version         bigint NOT NULL DEFAULT 1,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_capa_action_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_capa_action_finding_fk FOREIGN KEY (finding_id) REFERENCES compliance_finding (id) ON DELETE CASCADE,
    CONSTRAINT compliance_capa_action_owner_fk FOREIGN KEY (owner_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_capa_action_work_package_fk FOREIGN KEY (work_package_id) REFERENCES wbs_node (id),
    CONSTRAINT compliance_capa_action_card_fk FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT compliance_capa_action_verified_by_fk FOREIGN KEY (verified_by) REFERENCES app_user (id),
    CONSTRAINT compliance_capa_action_description_not_blank CHECK (btrim(description) <> '')
);
CREATE INDEX compliance_capa_action_finding_idx
    ON compliance_capa_action (tenant_id, finding_id, status);
ALTER TABLE compliance_capa_action ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_capa_action FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_capa_action FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 8. compliance_exception — a time-boxed deviation against an approval ─────────────────
CREATE TABLE compliance_exception (
    id                      uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id               uuid NOT NULL DEFAULT app_current_tenant(),
    project_id              uuid,
    control_id              uuid,
    obligation_id           uuid,
    accepting_owner_user_id uuid NOT NULL,
    requested_by            uuid NOT NULL,
    reason                  text NOT NULL,
    compensating_control    text NOT NULL,
    risk_level              text NOT NULL
                            CHECK (risk_level IN ('low', 'medium', 'high', 'critical')),
    expires_on              date NOT NULL,
    status                  text NOT NULL DEFAULT 'open'
                            CHECK (status IN ('open', 'active', 'closed')),
    approval_id             uuid,
    closure_evidence        jsonb,
    closed_by               uuid,
    closed_at               timestamptz,
    version                 bigint NOT NULL DEFAULT 1,
    created_at              timestamptz NOT NULL DEFAULT now(),
    updated_at              timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT compliance_exception_tenant_fk FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT compliance_exception_project_fk FOREIGN KEY (project_id) REFERENCES project (id),
    CONSTRAINT compliance_exception_control_fk FOREIGN KEY (control_id) REFERENCES compliance_control (id),
    CONSTRAINT compliance_exception_obligation_fk FOREIGN KEY (obligation_id) REFERENCES compliance_obligation (id),
    CONSTRAINT compliance_exception_owner_fk FOREIGN KEY (accepting_owner_user_id) REFERENCES app_user (id),
    CONSTRAINT compliance_exception_requested_by_fk FOREIGN KEY (requested_by) REFERENCES app_user (id),
    CONSTRAINT compliance_exception_approval_fk FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT compliance_exception_closed_by_fk FOREIGN KEY (closed_by) REFERENCES app_user (id),
    CONSTRAINT compliance_exception_reason_not_blank CHECK (btrim(reason) <> ''),
    CONSTRAINT compliance_exception_compensating_not_blank CHECK (btrim(compensating_control) <> '')
);
CREATE INDEX compliance_exception_scope_idx
    ON compliance_exception (tenant_id, project_id, status, expires_on);
ALTER TABLE compliance_exception ENABLE ROW LEVEL SECURITY;
ALTER TABLE compliance_exception FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON compliance_exception FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── 9. Governance lifecycle completion on existing tables ────────────────────────────────
-- Waiver closure evidence, actor and timestamp. `waivers_close` writes all three with the
-- status; a closed waiver is never reopened. Additive only, so existing rows remain valid.
ALTER TABLE architecture_waiver
    ADD COLUMN closure_evidence jsonb,
    ADD COLUMN closed_by        uuid,
    ADD COLUMN closed_at        timestamptz;
ALTER TABLE architecture_waiver
    ADD CONSTRAINT architecture_waiver_closed_by_fk FOREIGN KEY (closed_by) REFERENCES app_user (id);

-- Policy review metadata: `governance.policies_list` / `governance.policies_set_review` read
-- and write `meta.review_at` / `meta.owner` / `meta.note` on the existing policy rows. No new
-- policy table. `decision_policy` already carries `meta` and `version`; `approval_policy` gains
-- both, `meeting_type` gains `meta`.
ALTER TABLE approval_policy
    ADD COLUMN meta    jsonb NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN version bigint NOT NULL DEFAULT 1;
ALTER TABLE meeting_type
    ADD COLUMN meta jsonb NOT NULL DEFAULT '{}'::jsonb;
