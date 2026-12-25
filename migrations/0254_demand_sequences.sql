-- 0254_demand_sequences.sql — WP-M4 (C2 demand generation): local newsletter/nurture sequences.
--
-- Expand-only: four new tenant-scoped tables beside the existing campaign/lead capture, email
-- sender/suppression/send and governed document primitives. No existing table is altered, no
-- old row changes meaning, and the schema-wide runtime GRANT in scripts/grants-runtime.sql
-- (re-applied after every migration) covers the new tables.
--
--   * `demand_sequence` — a sequence of engagement steps with its status and cap settings: the
--     step cap (`max_steps`), the per-enrollment step/send cap (`max_sends_per_enrollment`), the
--     rolling-day send cap (`max_sends_per_day`) and the minimum gap between steps
--     (`min_hours_between_steps`).
--   * `demand_sequence_step` — one ordered step of a sequence. A step is either an `email` step
--     naming an `email_template_ref` (the `meta.key` of an active governed `document` whose
--     `meta.kind` is `email_template`, carrying `meta.subject` and `meta.body`) or an `action`
--     step naming an existing registered action (`action_name`) and its JSON `step_input`; the
--     shape CHECK keeps exactly one reference per step.
--   * `demand_sequence_enrollment` — one lead/contact enrolled in a sequence, with the
--     normalised email address captured from the lead, its state, the next pending step
--     position, the last step instant and the executed step count. One card enrolls once per
--     sequence.
--   * `demand_sequence_step_execution` — the append-only step-execution record: one row per
--     executed or refused step carrying the outcome (`succeeded`, `refused`, `failed`), the
--     named refusal code, the dispatched action name and the nested action_invocation id (and
--     email_send id for an email step). A refused step leaves the enrollment untouched and
--     records its named outcome here, never silently skips it.
--
-- Every table carries tenant_id and ENABLE + FORCE ROW LEVEL SECURITY with one
-- `tenant_isolation` policy on `app_current_tenant()`; every statement in the store and action
-- layers also binds `tenant_id` explicitly. The tenant-composite uniqueness (`(tenant_id, id)`)
-- backs the composite tenant FKs between the four tables; existing tables without a
-- `(tenant_id, id)` unique key (`lead`, `card`, `app_user`) keep the single-column FK plus
-- explicit tenant-scoped validation in the action layer (the 0208/0212/0247/0253 pattern).

-- ── demand_sequence ──────────────────────────────────────────────────────────────────────
CREATE TABLE demand_sequence (
    id                       uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                uuid NOT NULL DEFAULT app_current_tenant(),
    name                     text NOT NULL CHECK (btrim(name) <> ''),
    status                   text NOT NULL DEFAULT 'draft'
                             CHECK (status IN ('draft', 'active', 'paused', 'archived')),
    max_steps                integer NOT NULL DEFAULT 10
                             CHECK (max_steps BETWEEN 1 AND 50),
    max_sends_per_enrollment integer NOT NULL DEFAULT 3
                             CHECK (max_sends_per_enrollment BETWEEN 1 AND 50),
    max_sends_per_day        integer NOT NULL DEFAULT 100
                             CHECK (max_sends_per_day BETWEEN 1 AND 100000),
    min_hours_between_steps  integer NOT NULL DEFAULT 0
                             CHECK (min_hours_between_steps BETWEEN 0 AND 8760),
    version                  bigint NOT NULL DEFAULT 1,
    created_by               uuid,
    created_at               timestamptz NOT NULL DEFAULT now(),
    updated_at               timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT demand_sequence_tenant_name_key UNIQUE (tenant_id, name),
    CONSTRAINT demand_sequence_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT demand_sequence_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX demand_sequence_tenant_created_idx
    ON demand_sequence (tenant_id, created_at DESC, id);

ALTER TABLE demand_sequence ENABLE ROW LEVEL SECURITY;
ALTER TABLE demand_sequence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON demand_sequence FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── demand_sequence_step ─────────────────────────────────────────────────────────────────
CREATE TABLE demand_sequence_step (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    sequence_id        uuid NOT NULL,
    position           integer NOT NULL CHECK (position BETWEEN 1 AND 50),
    delay_hours        integer NOT NULL DEFAULT 0 CHECK (delay_hours BETWEEN 0 AND 8760),
    step_kind          text NOT NULL CHECK (step_kind IN ('email', 'action')),
    email_template_ref text,
    action_name        text,
    step_input         jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(step_input) = 'object'),
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT demand_sequence_step_tenant_position_key
        UNIQUE (tenant_id, sequence_id, position),
    CONSTRAINT demand_sequence_step_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT demand_sequence_step_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_sequence_fk
        FOREIGN KEY (tenant_id, sequence_id)
        REFERENCES demand_sequence (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT demand_sequence_step_shape CHECK (
        (step_kind = 'email'
         AND email_template_ref IS NOT NULL AND btrim(email_template_ref) <> ''
         AND action_name IS NULL)
        OR
        (step_kind = 'action'
         AND action_name IS NOT NULL AND btrim(action_name) <> ''
         AND email_template_ref IS NULL)
    )
);
CREATE INDEX demand_sequence_step_sequence_idx
    ON demand_sequence_step (tenant_id, sequence_id, position);

ALTER TABLE demand_sequence_step ENABLE ROW LEVEL SECURITY;
ALTER TABLE demand_sequence_step FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON demand_sequence_step FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── demand_sequence_enrollment ───────────────────────────────────────────────────────────
CREATE TABLE demand_sequence_enrollment (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    sequence_id        uuid NOT NULL,
    lead_id            uuid,
    card_id            uuid NOT NULL,
    email              text NOT NULL
                       CHECK (email <> '' AND email = lower(email)),
    state              text NOT NULL DEFAULT 'active'
                       CHECK (state IN ('active', 'completed', 'stopped', 'suppressed')),
    next_step_position integer NOT NULL DEFAULT 1 CHECK (next_step_position >= 1),
    last_step_at       timestamptz,
    step_count         integer NOT NULL DEFAULT 0 CHECK (step_count >= 0),
    version            bigint NOT NULL DEFAULT 1,
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT demand_sequence_enrollment_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT demand_sequence_enrollment_tenant_sequence_card_key
        UNIQUE (tenant_id, sequence_id, card_id),
    CONSTRAINT demand_sequence_enrollment_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_enrollment_sequence_fk
        FOREIGN KEY (tenant_id, sequence_id)
        REFERENCES demand_sequence (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_enrollment_lead_fk
        FOREIGN KEY (lead_id) REFERENCES lead (id),
    CONSTRAINT demand_sequence_enrollment_card_fk
        FOREIGN KEY (card_id) REFERENCES card (id),
    CONSTRAINT demand_sequence_enrollment_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id)
);
CREATE INDEX demand_sequence_enrollment_sequence_state_idx
    ON demand_sequence_enrollment (tenant_id, sequence_id, state, created_at DESC, id);
CREATE INDEX demand_sequence_enrollment_email_idx
    ON demand_sequence_enrollment (tenant_id, email);

ALTER TABLE demand_sequence_enrollment ENABLE ROW LEVEL SECURITY;
ALTER TABLE demand_sequence_enrollment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON demand_sequence_enrollment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── demand_sequence_step_execution ───────────────────────────────────────────────────────
CREATE TABLE demand_sequence_step_execution (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    sequence_id          uuid NOT NULL,
    enrollment_id        uuid NOT NULL,
    step_id              uuid NOT NULL,
    step_position        integer NOT NULL CHECK (step_position >= 1),
    outcome              text NOT NULL
                         CHECK (outcome IN ('succeeded', 'refused', 'failed')),
    outcome_code         text,
    action_name          text,
    action_invocation_id uuid,
    email_send_id        uuid,
    detail               text,
    created_by           uuid,
    created_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT demand_sequence_step_execution_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT demand_sequence_step_execution_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_execution_sequence_fk
        FOREIGN KEY (tenant_id, sequence_id)
        REFERENCES demand_sequence (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_execution_enrollment_fk
        FOREIGN KEY (tenant_id, enrollment_id)
        REFERENCES demand_sequence_enrollment (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_execution_step_fk
        FOREIGN KEY (tenant_id, step_id)
        REFERENCES demand_sequence_step (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT demand_sequence_step_execution_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT demand_sequence_step_execution_outcome_code_shape CHECK (
        (outcome = 'refused' AND outcome_code IS NOT NULL AND btrim(outcome_code) <> '')
        OR (outcome <> 'refused' AND outcome_code IS NULL)
    )
);
CREATE INDEX demand_sequence_step_execution_sequence_idx
    ON demand_sequence_step_execution (tenant_id, sequence_id, created_at DESC, id);
CREATE INDEX demand_sequence_step_execution_enrollment_idx
    ON demand_sequence_step_execution (tenant_id, enrollment_id, step_id);

ALTER TABLE demand_sequence_step_execution ENABLE ROW LEVEL SECURITY;
ALTER TABLE demand_sequence_step_execution FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON demand_sequence_step_execution FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
