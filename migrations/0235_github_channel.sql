-- 0235_github_channel.sql — T6: the GitHub channel (SPEC_V2 §9.1, §12 row T6; conveyor#3177).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- The conveyor ingests a registered repository's GitHub facts once through
-- `development_projects.sync_github` and reads them back from these tenant-scoped rows:
--
--   * `github_issue_fact`        — one issue per (tenant, repository, number), keyed also by
--                                  GitHub's numeric issue id.
--   * `github_branch_fact`       — one branch per (tenant, repository, name) with its head SHA.
--   * `github_pull_request_fact` — one PR per (tenant, repository, number) with its head/base,
--                                  state, merge flag, merge commit SHA and body (for the unit's
--                                  closing reference).
--   * `github_check_run_fact`    — one check run per (tenant, repository, GitHub check-run id),
--                                  carrying the commit SHA it ran on and its conclusion.
--   * `github_merge_fact`        — one merge per (tenant, repository, merge SHA) and per pull
--                                  number: the merge commit SHA, its PR and its merge time.
--   * `github_fact_history`      — append-only history: every changed fact writes its previous
--                                  and current snapshot, so a repeated sync never loses the
--                                  prior fact while the current row updates in place.
--
-- A repeated sync is idempotent: the unique keys make one current row per fact, and an unchanged
-- fact writes nothing. The runtime role holds no UPDATE or DELETE on `github_fact_history`
-- (`scripts/grants-runtime.sql`).

-- ── github_issue_fact ───────────────────────────────────────────────────────────────────────
CREATE TABLE github_issue_fact (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    github_id     bigint NOT NULL,
    number        bigint NOT NULL,
    title         text NOT NULL,
    state         text NOT NULL,
    html_url      text NOT NULL DEFAULT '',
    synced_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_issue_fact_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_issue_fact_number_key UNIQUE (tenant_id, repository_id, number),
    CONSTRAINT github_issue_fact_github_id_key UNIQUE (tenant_id, repository_id, github_id),
    CONSTRAINT github_issue_fact_number_positive CHECK (number > 0),
    CONSTRAINT github_issue_fact_state_vocabulary CHECK (state IN ('open', 'closed'))
);
CREATE INDEX github_issue_fact_repo_idx ON github_issue_fact (tenant_id, repository_id, number);

ALTER TABLE github_issue_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_issue_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_issue_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── github_branch_fact ─────────────────────────────────────────────────────────────────────
CREATE TABLE github_branch_fact (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    name          text NOT NULL,
    head_sha      text NOT NULL,
    synced_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_branch_fact_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_branch_fact_name_key UNIQUE (tenant_id, repository_id, name),
    CONSTRAINT github_branch_fact_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT github_branch_fact_head_sha_hex CHECK (head_sha ~ '^[0-9a-f]{7,64}$')
);

ALTER TABLE github_branch_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_branch_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_branch_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── github_pull_request_fact ───────────────────────────────────────────────────────────────
CREATE TABLE github_pull_request_fact (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id    uuid NOT NULL,
    github_id        bigint NOT NULL,
    number           bigint NOT NULL,
    title            text NOT NULL,
    body             text NOT NULL DEFAULT '',
    state            text NOT NULL,
    head_ref         text NOT NULL,
    head_sha         text NOT NULL,
    base_ref         text NOT NULL,
    merged           boolean NOT NULL DEFAULT false,
    merged_at        timestamptz,
    merge_commit_sha text,
    html_url         text NOT NULL DEFAULT '',
    synced_at        timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_pull_request_fact_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_pull_request_fact_number_key UNIQUE (tenant_id, repository_id, number),
    CONSTRAINT github_pull_request_fact_github_id_key UNIQUE (tenant_id, repository_id, github_id),
    CONSTRAINT github_pull_request_fact_number_positive CHECK (number > 0),
    CONSTRAINT github_pull_request_fact_head_sha_hex CHECK (head_sha ~ '^[0-9a-f]{7,64}$'),
    CONSTRAINT github_pull_request_fact_merged_at_when_merged
        CHECK (NOT merged OR merged_at IS NOT NULL)
);
CREATE INDEX github_pull_request_fact_head_idx
    ON github_pull_request_fact (tenant_id, repository_id, head_sha);
CREATE INDEX github_pull_request_fact_head_ref_idx
    ON github_pull_request_fact (tenant_id, repository_id, head_ref);

ALTER TABLE github_pull_request_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_pull_request_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_pull_request_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── github_check_run_fact ──────────────────────────────────────────────────────────────────
CREATE TABLE github_check_run_fact (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    github_id     bigint NOT NULL,
    head_sha      text NOT NULL,
    name          text NOT NULL,
    status        text NOT NULL,
    conclusion    text,
    pull_number   bigint,
    synced_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_check_run_fact_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_check_run_fact_github_id_key UNIQUE (tenant_id, repository_id, github_id),
    CONSTRAINT github_check_run_fact_head_sha_hex CHECK (head_sha ~ '^[0-9a-f]{7,64}$'),
    CONSTRAINT github_check_run_fact_name_not_blank CHECK (btrim(name) <> ''),
    CONSTRAINT github_check_run_fact_status_vocabulary
        CHECK (status IN ('queued', 'in_progress', 'completed', 'waiting', 'requested', 'pending'))
);
CREATE INDEX github_check_run_fact_head_idx
    ON github_check_run_fact (tenant_id, repository_id, head_sha);
CREATE INDEX github_check_run_fact_pull_idx
    ON github_check_run_fact (tenant_id, repository_id, pull_number);

ALTER TABLE github_check_run_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_check_run_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_check_run_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── github_merge_fact ──────────────────────────────────────────────────────────────────────
CREATE TABLE github_merge_fact (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    pull_number   bigint NOT NULL,
    merge_sha     text NOT NULL,
    head_sha      text NOT NULL,
    base_ref      text NOT NULL,
    merged_at     timestamptz NOT NULL,
    synced_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_merge_fact_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_merge_fact_merge_sha_key UNIQUE (tenant_id, repository_id, merge_sha),
    CONSTRAINT github_merge_fact_pull_number_positive CHECK (pull_number > 0),
    CONSTRAINT github_merge_fact_merge_sha_hex CHECK (merge_sha ~ '^[0-9a-f]{40}$'),
    CONSTRAINT github_merge_fact_head_sha_hex CHECK (head_sha ~ '^[0-9a-f]{7,64}$')
);
CREATE INDEX github_merge_fact_sha_idx
    ON github_merge_fact (tenant_id, repository_id, merge_sha);
CREATE INDEX github_merge_fact_pull_idx
    ON github_merge_fact (tenant_id, repository_id, pull_number);

ALTER TABLE github_merge_fact ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_merge_fact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_merge_fact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── github_fact_history — append-only history of every changed fact ─────────────────────────
CREATE TABLE github_fact_history (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    repository_id uuid NOT NULL,
    fact_kind     text NOT NULL
                  CHECK (fact_kind IN ('issue', 'branch', 'pull_request', 'check_run', 'merge')),
    fact_key      text NOT NULL,
    previous      jsonb NOT NULL,
    current       jsonb NOT NULL,
    recorded_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT github_fact_history_repository_fk FOREIGN KEY (repository_id)
        REFERENCES repository (id) ON DELETE CASCADE,
    CONSTRAINT github_fact_history_previous_is_object CHECK (jsonb_typeof(previous) = 'object'),
    CONSTRAINT github_fact_history_current_is_object CHECK (jsonb_typeof(current) = 'object'),
    CONSTRAINT github_fact_history_fact_key_not_blank CHECK (btrim(fact_key) <> '')
);
CREATE INDEX github_fact_history_fact_idx
    ON github_fact_history (tenant_id, repository_id, fact_kind, fact_key, recorded_at DESC, id DESC);

ALTER TABLE github_fact_history ENABLE ROW LEVEL SECURITY;
ALTER TABLE github_fact_history FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON github_fact_history FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
