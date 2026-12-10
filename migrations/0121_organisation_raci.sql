-- 0121_organisation_raci.sql — T20 U3: the RACI assignment surface and its three refusals
-- (SPEC_V2 §4.7; docs/plans/T20-org-charts-and-chain-of-command.md §4, §8 U3; issue #1141).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- A RACI row names a **position**, never a user, on one subject of §4.7 — a capability, a
-- department, a programme, a project or a work package — so a letter cannot escape the chain; the
-- position names its holder. The partial unique index `uq_raci_accountable` IS D72's "exactly one
-- A per subject". The other two rules are joins over rows and live in the store: an R with no A on
-- its subject is `422 responsible_required` (the plan's "R alone"), and one holder as A and R is
-- `422 dual_control_same_holder`.
--
-- `subject_id` cannot be a foreign key: the subject table depends on `subject_kind` (a polymorphic
-- pair). An FK bypasses RLS, so a foreign id would otherwise insert cleanly; the store refuses a
-- subject that does not resolve in this tenant, and a work-package subject must be a `wbs_node`
-- row of kind `work_package`.
--
-- `tenant_id` is carried even though §4's sketch omits it: the plan's "every table is FORCE RLS
-- with tenant_isolation" rule needs a tenant predicate without a join into the subject table.
--
-- U2 owns the resolver and the authority actions; this migration adds no other table and no new
-- event kind — a RACI change is an `audit_event` row like any other governed write.

CREATE TABLE raci_assignment (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    subject_kind text NOT NULL
                 CHECK (subject_kind IN ('capability', 'department', 'programme', 'project',
                                         'work_package')),
    subject_id   uuid NOT NULL,
    letter       text NOT NULL CHECK (letter IN ('R', 'A', 'C', 'I')),
    position_id  uuid NOT NULL,
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT raci_assignment_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT raci_assignment_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE CASCADE
);

-- D72's "exactly one A per subject" — tenant-scoped, so two tenants may each name their own.
CREATE UNIQUE INDEX uq_raci_accountable ON raci_assignment
    (tenant_id, subject_kind, subject_id)
    WHERE letter = 'A';

-- One row per (subject, position, letter): a replayed assign is the same cell, never a second row.
CREATE UNIQUE INDEX uq_raci_cell ON raci_assignment
    (tenant_id, subject_kind, subject_id, position_id, letter);

CREATE INDEX ix_raci_position ON raci_assignment (tenant_id, position_id);

ALTER TABLE raci_assignment ENABLE ROW LEVEL SECURITY;
ALTER TABLE raci_assignment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON raci_assignment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
