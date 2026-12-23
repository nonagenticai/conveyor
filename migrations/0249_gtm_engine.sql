-- 0249_gtm_engine.sql — Wave E.7 (U8): the GTM engine plan, cadence, loop run, step and
-- measurement rows.
--
-- Local build-out of the GTM engine (owner lifted ruling 26 on 2026-12-22 for local Wave E
-- definitions only; live clauses stay live-pending). The engine is a governed loop over the
-- existing strategy, research/analysis, content, placement, campaign/lead and diagnostics
-- actions:
--
--   * `gtm_plan` anchors one subject's GTM engine to an approved strategy set, a programme and a
--     project (the existing strategy/window anchors, never a second registry);
--   * `gtm_cadence` names the cron that drives a plan (validated by the existing schedule cron
--     parser in the action layer);
--   * `gtm_run` records one governed loop run, pinning the one canonical published procedure
--     `gtm.loop` (never a per-tenant fork) and the existing governed `run` row;
--   * `gtm_run_step` records one step from the real `action_invocation` row that performed it
--     (never a fabricated step); the stage vocabulary stops at qualification and handover
--     (ruling 26) — there is no sales stage and no `sales.*` step;
--   * `gtm_measurement` records the `analyse.*` action invocation that closes publish -> proof
--     for a campaign (one measurement per action invocation per tenant).
--
-- Expand-only (new tables, indexes and two unique keys on existing tables; no existing row is
-- altered). Forward only: never edit after this slice closes (migrations/README.md). Every
-- table carries tenant_id and ENABLE + FORCE ROW LEVEL SECURITY on `app_current_tenant()`
-- (the 0156/0192/0200 pattern), and every store statement also binds tenant_id explicitly. The
-- schema-wide runtime GRANT in scripts/grants-runtime.sql covers the new tables; no explicit
-- grant line is needed.
--
-- Tenant-composite FKs (`(tenant_id, x)` -> `(tenant_id, id)`) bind `gtm_run` to `gtm_plan`,
-- `gtm_cadence` and `run` (all carry a `(tenant_id, id)` unique key; `run_tenant_id_key` is
-- 0238:51); `gtm_plan`/`gtm_run` bind `strategy_set`, `programme` and `project` the same way.
-- `programme` and `project` (0002) carry no `(tenant_id, id)` key yet — the two keys are added
-- below before their first consumer (0270 runs after this migration). Existing tables that
-- carry no tenant-composite unique key (`procedure`, `action_invocation`, `campaign`,
-- `document`) keep the single-column FK plus explicit tenant-scoped reads in the store/action
-- layer (the 0208/0212/0247 pattern).

-- ── Tenant-composite unique keys required by the FKs below ────────────────────────────────
-- Expand-only: every existing row satisfies them because `id` is already the primary key.
-- `strategy_set_tenant_id_key` already exists (0200_strategy_capability.sql).
ALTER TABLE programme ADD CONSTRAINT programme_tenant_id_key UNIQUE (tenant_id, id);
ALTER TABLE project   ADD CONSTRAINT project_tenant_id_key   UNIQUE (tenant_id, id);

-- ── gtm_plan — one subject's GTM engine plan ──────────────────────────────────────────────
CREATE TABLE gtm_plan (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    subject          text NOT NULL CHECK (btrim(subject) <> ''),
    title            text NOT NULL CHECK (btrim(title) <> ''),
    strategy_set_id  uuid NOT NULL,
    programme_id     uuid NOT NULL,
    project_id       uuid NOT NULL,
    accountable_seat uuid NOT NULL,
    status           text NOT NULL DEFAULT 'active'
                     CHECK (status IN ('active', 'retired')),
    version          bigint NOT NULL DEFAULT 1,
    created_by       uuid,
    updated_by       uuid,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gtm_plan_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT gtm_plan_strategy_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id),
    CONSTRAINT gtm_plan_programme_fk
        FOREIGN KEY (tenant_id, programme_id)
        REFERENCES programme (tenant_id, id),
    CONSTRAINT gtm_plan_project_fk
        FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT gtm_plan_accountable_seat_fk
        FOREIGN KEY (accountable_seat) REFERENCES app_user (id),
    CONSTRAINT gtm_plan_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT gtm_plan_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT gtm_plan_tenant_id_key UNIQUE (tenant_id, id)
);

-- One active plan per subject inside a tenant; a retired plan frees the subject.
CREATE UNIQUE INDEX uq_gtm_plan_active_subject
    ON gtm_plan (tenant_id, subject) WHERE status = 'active';
CREATE INDEX gtm_plan_created_idx ON gtm_plan (tenant_id, created_at DESC, id);
CREATE INDEX gtm_plan_strategy_set_idx ON gtm_plan (tenant_id, strategy_set_id);

ALTER TABLE gtm_plan ENABLE ROW LEVEL SECURITY;
ALTER TABLE gtm_plan FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON gtm_plan FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── gtm_cadence — the cron cadence of one plan ────────────────────────────────────────────
CREATE TABLE gtm_cadence (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    plan_id     uuid NOT NULL,
    name        text NOT NULL DEFAULT 'default' CHECK (btrim(name) <> ''),
    cron        text NOT NULL CHECK (btrim(cron) <> ''),
    enabled     boolean NOT NULL DEFAULT true,
    next_run_at timestamptz NOT NULL,
    last_run_at timestamptz,
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    updated_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gtm_cadence_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT gtm_cadence_plan_fk
        FOREIGN KEY (tenant_id, plan_id)
        REFERENCES gtm_plan (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT gtm_cadence_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT gtm_cadence_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT gtm_cadence_plan_name_key UNIQUE (tenant_id, plan_id, name),
    CONSTRAINT gtm_cadence_tenant_id_key UNIQUE (tenant_id, id)
);

CREATE INDEX gtm_cadence_due_idx
    ON gtm_cadence (tenant_id, next_run_at) WHERE enabled;

ALTER TABLE gtm_cadence ENABLE ROW LEVEL SECURITY;
ALTER TABLE gtm_cadence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON gtm_cadence FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── gtm_run — one governed GTM loop run ───────────────────────────────────────────────────
CREATE TABLE gtm_run (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    plan_id         uuid NOT NULL,
    cadence_id      uuid,
    strategy_set_id uuid NOT NULL,
    programme_id    uuid NOT NULL,
    project_id      uuid NOT NULL,
    procedure_id    uuid NOT NULL,
    procedure_key   text NOT NULL
                    CONSTRAINT gtm_run_procedure_key_canonical
                    CHECK (procedure_key = 'gtm.loop'),
    run_id          uuid,
    status          text NOT NULL DEFAULT 'running'
                    CHECK (status IN ('running', 'completed', 'failed', 'cancelled')),
    current_stage   text NOT NULL DEFAULT 'strategy'
                    CHECK (current_stage IN ('strategy', 'research', 'content_plan',
                                             'placement', 'demand', 'handover', 'diagnostics',
                                             'complete')),
    campaign_id     uuid,
    error_class     text,
    error_message   text,
    started_at      timestamptz NOT NULL DEFAULT now(),
    completed_at    timestamptz,
    version         bigint NOT NULL DEFAULT 1,
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gtm_run_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT gtm_run_plan_fk
        FOREIGN KEY (tenant_id, plan_id)
        REFERENCES gtm_plan (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT gtm_run_cadence_fk
        FOREIGN KEY (tenant_id, cadence_id)
        REFERENCES gtm_cadence (tenant_id, id) ON DELETE SET NULL (cadence_id),
    CONSTRAINT gtm_run_strategy_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id),
    CONSTRAINT gtm_run_programme_fk
        FOREIGN KEY (tenant_id, programme_id)
        REFERENCES programme (tenant_id, id),
    CONSTRAINT gtm_run_project_fk
        FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id),
    CONSTRAINT gtm_run_procedure_fk
        FOREIGN KEY (procedure_id) REFERENCES procedure (id),
    CONSTRAINT gtm_run_run_fk
        FOREIGN KEY (tenant_id, run_id)
        REFERENCES run (tenant_id, id) ON DELETE SET NULL (run_id),
    CONSTRAINT gtm_run_campaign_fk
        FOREIGN KEY (campaign_id) REFERENCES campaign (id),
    CONSTRAINT gtm_run_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT gtm_run_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT gtm_run_completed_at_shape CHECK (
        status NOT IN ('completed', 'failed') OR completed_at IS NOT NULL
    )
);

-- At most one live run per plan, enforced by the database under concurrency.
CREATE UNIQUE INDEX uq_gtm_run_live_plan
    ON gtm_run (tenant_id, plan_id) WHERE status = 'running';
CREATE INDEX gtm_run_created_idx ON gtm_run (tenant_id, created_at DESC, id);
CREATE INDEX gtm_run_plan_idx ON gtm_run (tenant_id, plan_id, created_at DESC, id);

ALTER TABLE gtm_run ENABLE ROW LEVEL SECURITY;
ALTER TABLE gtm_run FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON gtm_run FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── gtm_run_step — one step, proven by its action_invocation row ──────────────────────────
CREATE TABLE gtm_run_step (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    run_id               uuid NOT NULL,
    stage                text NOT NULL
                         CHECK (stage IN ('strategy', 'research', 'content_plan',
                                          'placement', 'demand', 'handover', 'diagnostics')),
    action               text NOT NULL
                         CHECK (action ~ '^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$'),
    action_invocation_id uuid,
    input_hash           text NOT NULL CHECK (btrim(input_hash) <> ''),
    outcome              text NOT NULL DEFAULT 'ok' CHECK (outcome = 'ok'),
    ref_kind             text
                         CHECK (ref_kind IS NULL OR ref_kind IN
                                ('campaign', 'lead_card', 'handover', 'document',
                                 'model_element', 'strategy_set')),
    ref_id               uuid,
    created_by           uuid,
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gtm_run_step_ref_shape CHECK ((ref_kind IS NULL) = (ref_id IS NULL)),
    CONSTRAINT gtm_run_step_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT gtm_run_step_run_fk
        FOREIGN KEY (tenant_id, run_id)
        REFERENCES gtm_run (tenant_id, id) ON DELETE CASCADE,
    -- action_invocation.prune (30 days) deletes older invocations; the step keeps the copied
    -- action/input_hash/outcome and the link detaches (SET NULL) instead of pinning the prune.
    CONSTRAINT gtm_run_step_invocation_fk
        FOREIGN KEY (action_invocation_id) REFERENCES action_invocation (id)
        ON DELETE SET NULL,
    CONSTRAINT gtm_run_step_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

CREATE UNIQUE INDEX uq_gtm_run_step_invocation
    ON gtm_run_step (tenant_id, run_id, action_invocation_id)
    WHERE action_invocation_id IS NOT NULL;
CREATE INDEX gtm_run_step_run_idx
    ON gtm_run_step (tenant_id, run_id, created_at, id);

ALTER TABLE gtm_run_step ENABLE ROW LEVEL SECURITY;
ALTER TABLE gtm_run_step FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON gtm_run_step FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── gtm_measurement — the analyse.* invocation closing publish -> proof ───────────────────
CREATE TABLE gtm_measurement (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    run_id               uuid NOT NULL,
    campaign_id          uuid NOT NULL,
    action_invocation_id uuid,
    action               text NOT NULL CHECK (action LIKE 'analyse.%'),
    input_hash           text NOT NULL CHECK (btrim(input_hash) <> ''),
    outcome              text NOT NULL DEFAULT 'ok' CHECK (outcome = 'ok'),
    document_id          uuid,
    metric               jsonb NOT NULL DEFAULT '{}'::jsonb
                         CHECK (jsonb_typeof(metric) = 'object'),
    note                 text,
    created_by           uuid,
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT gtm_measurement_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT gtm_measurement_run_fk
        FOREIGN KEY (tenant_id, run_id)
        REFERENCES gtm_run (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT gtm_measurement_campaign_fk
        FOREIGN KEY (campaign_id) REFERENCES campaign (id),
    CONSTRAINT gtm_measurement_invocation_fk
        FOREIGN KEY (action_invocation_id) REFERENCES action_invocation (id)
        ON DELETE SET NULL,
    CONSTRAINT gtm_measurement_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id) ON DELETE SET NULL,
    CONSTRAINT gtm_measurement_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);

-- One measurement per `analyse.*` action invocation in a tenant: provenance is a fact of the
-- invocation and is measured once, even if a later run names the same invocation.
CREATE UNIQUE INDEX uq_gtm_measurement_invocation
    ON gtm_measurement (tenant_id, action_invocation_id)
    WHERE action_invocation_id IS NOT NULL;
CREATE INDEX gtm_measurement_run_idx
    ON gtm_measurement (tenant_id, run_id, created_at, id);
CREATE INDEX gtm_measurement_campaign_idx
    ON gtm_measurement (tenant_id, campaign_id);

ALTER TABLE gtm_measurement ENABLE ROW LEVEL SECURITY;
ALTER TABLE gtm_measurement FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON gtm_measurement FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
