-- 0214_signup_approvals.sql — conveyor#2441 (P3): the early-access signup queue.
--
-- Ported from fr's 202_signup_approvals.sql / 210_signup_removal.sql as conveyor's own
-- platform table. One row per request (and per super-admin invite, source 'invite'):
--
--   * one PENDING row per address: the partial unique index on lower(email) WHERE
--     status = 'pending' makes a re-submit a silent no-op; a decided row never blocks a
--     later request;
--   * `locale` is the email's language (NULL = English); `steps` records every
--     provisioning step outcome and `reject_repair` the cleanup of an aborted approve;
--   * `approving_until` + `approving_claim` are the one-approver claim across replicas;
--   * `tenant_slug` is RESERVED before anything is created (partial unique index) so two
--     signups cannot found the same workspace; `tenant_id` is the "founded by this signup"
--     record written when provisioning returned its tenant;
--   * `removal` and `retention_until` are additive P5 columns (removal lifecycle and the
--     90-day retention purge); P3 only records the state, the purge job is a later slice.
--
-- No RLS: this is a platform table read by super-admin surfaces and the two service doors.
-- The schema-wide runtime GRANT in scripts/grants-runtime.sql makes the table visible to
-- conveyor_runtime after the migration container re-runs it.
--
-- Expand-only: new table, new indexes; no existing read or write changes.

CREATE TABLE signup_approvals (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    email                text NOT NULL,
    name                 text NOT NULL,
    company              text NULL,
    message              text NULL CHECK (message IS NULL OR char_length(message) <= 2000),
    locale               text NULL CHECK (locale IS NULL OR locale IN ('ar', 'de', 'en', 'es', 'fr', 'he', 'nl', 'pl')),
    source               text NOT NULL CHECK (source IN ('web', 'chat', 'invite')),
    intake_client        text NULL,
    status               text NOT NULL DEFAULT 'pending'
                         CHECK (status IN ('pending', 'approved', 'rejected', 'removed')),
    created_at           timestamptz NOT NULL DEFAULT now(),
    decided_at           timestamptz NULL,
    decided_by           text NULL,
    decided_via          text NULL CHECK (decided_via IS NULL OR decided_via IN ('onboarding', 'telegram')),
    decider_actor        text NULL,
    approving_until      timestamptz NULL,
    approving_claim      uuid NULL,
    tenant_name          text NULL,
    tenant_slug          text NULL CHECK (tenant_slug IS NULL OR tenant_slug ~ '^[a-z0-9-]{2,40}$'),
    tenant_id            uuid NULL,
    kc_user_id           uuid NULL,
    identity_minted      boolean NOT NULL DEFAULT false,
    steps                jsonb NOT NULL DEFAULT '{}'::jsonb,
    steps_lease_until    timestamptz NULL,
    steps_lease_token    uuid NULL,
    steps_next_attempt_at timestamptz NULL,
    steps_attempts       integer NOT NULL DEFAULT 0 CHECK (steps_attempts >= 0),
    reject_repair        jsonb NULL,
    removal              jsonb NULL,
    retention_until      timestamptz NULL
);

CREATE UNIQUE INDEX signup_approvals_pending_email
    ON signup_approvals (lower(email)) WHERE status = 'pending';
CREATE UNIQUE INDEX signup_approvals_tenant_slug_key
    ON signup_approvals (tenant_slug) WHERE tenant_slug IS NOT NULL;
CREATE INDEX signup_approvals_status_created_idx
    ON signup_approvals (status, created_at DESC);
CREATE INDEX signup_approvals_steps_due_idx
    ON signup_approvals (steps_next_attempt_at) WHERE steps_next_attempt_at IS NOT NULL;
CREATE INDEX signup_approvals_reject_repair_state_idx
    ON signup_approvals ((reject_repair->>'state')) WHERE reject_repair IS NOT NULL;
CREATE INDEX signup_approvals_removal_state_idx
    ON signup_approvals ((removal->>'state')) WHERE removal IS NOT NULL;
CREATE INDEX signup_approvals_retention_idx
    ON signup_approvals (retention_until) WHERE retention_until IS NOT NULL;
