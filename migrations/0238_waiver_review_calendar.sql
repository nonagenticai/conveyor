-- 0238_waiver_review_calendar.sql — (renumbered from 0235 at the 2026-12-21 merge over main's 0235_slot_sync_outbox.sql) conveyor#3153 P3: the waiver/PDCA review calendar.
--
-- Expand only: one new tenant-scoped table. It stores the scheduled waiver reassessment and
-- its PDCA stage (plan | do | check | act), the review cadence, the accepting asset owner and
-- the reviewer, and a lifecycle status. The waiver lifecycle owns the row: `waivers` grant
-- records it at `plan` and advances it to `do` when the waiver is recorded, renewal advances it
-- to `check` with the new reassessment date, and closure advances it to `act` as `completed`.
-- No existing table is altered. Forward only:
-- never edit after this slice closes (migrations/README.md).

CREATE TABLE architecture_review_calendar (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    waiver_id        uuid NOT NULL,
    next_review_at   timestamptz NOT NULL,
    pdca_stage       text NOT NULL DEFAULT 'plan'
                     CHECK (pdca_stage IN ('plan', 'do', 'check', 'act')),
    cadence          text NOT NULL DEFAULT 'per_reassessment',
    owner_user_id    uuid NOT NULL,
    reviewer_user_id uuid,
    status           text NOT NULL DEFAULT 'scheduled'
                     CHECK (status IN ('scheduled', 'active', 'completed', 'cancelled')),
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT architecture_review_calendar_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT architecture_review_calendar_waiver_fk FOREIGN KEY (waiver_id)
        REFERENCES architecture_waiver (id) ON DELETE CASCADE,
    CONSTRAINT architecture_review_calendar_owner_fk FOREIGN KEY (owner_user_id)
        REFERENCES app_user (id),
    CONSTRAINT architecture_review_calendar_reviewer_fk FOREIGN KEY (reviewer_user_id)
        REFERENCES app_user (id),
    CONSTRAINT architecture_review_calendar_cadence_not_blank CHECK (btrim(cadence) <> ''),
    CONSTRAINT architecture_review_calendar_tenant_waiver UNIQUE (tenant_id, waiver_id)
);
CREATE INDEX architecture_review_calendar_due_idx
    ON architecture_review_calendar (tenant_id, next_review_at, id);

ALTER TABLE architecture_review_calendar ENABLE ROW LEVEL SECURITY;
ALTER TABLE architecture_review_calendar FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON architecture_review_calendar FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
