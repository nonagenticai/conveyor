-- 0259_icp_gtm_campaign_management.sql — WP-IGC: ICP/profiling, GTM strategy artefacts and
-- campaign management lifecycle (local build-out).
--
-- Expand-only and forward-only: six new tenant-scoped tables, additive campaign management
-- columns over the existing `campaign` row, additive tenant-composite keys where an existing
-- table lacked one, and one deterministic backfill of the new `lifecycle_status` column from the
-- existing `status` column. No existing table changes meaning and no existing row is rewritten
-- beyond that backfill (FORCE is lifted only for the backfill and restored in the same file,
-- the 0200 pattern). The schema-wide runtime GRANT in `scripts/grants-runtime.sql` covers the
-- new tables after every migration.
--
-- Every table carries `tenant_id` defaulting to `app_current_tenant()`, the tenant FK, ENABLE +
-- FORCE ROW LEVEL SECURITY with one `tenant_isolation` policy on `app_current_tenant()`, and
-- every store/action statement binds `tenant_id` explicitly. Tenant-composite FKs
-- (`(tenant_id, x) -> (tenant_id, id)`) back every new cross-table reference so an FK check
-- cannot cross tenants.
--
-- A. ICP profile and profiling definitions:
--   * `icp_profile` — one evidence-backed ideal-customer profile linked to a strategy set. Every
--     profile cites an active, published tenant document (`source_document_id`) and carries its
--     structured `firmographics` / `criteria` and a monotonically increasing `version`.
--   * `icp_persona` — a persona inside an ICP profile (role, needs, pains, triggers), each
--     evidence-backed by a cited tenant document and versioned.
--   * `icp_segment` — a segment inside an ICP profile (description, criteria), evidence-backed
--     by a cited tenant document and versioned.
--   * `icp_claim_link` — the link between an ICP profile and an approved strategy claim of the
--     same strategy set; the action layer refuses an unapproved claim using the canonical
--     `strategy.claim_use` approval holds.
--
-- B. GTM strategy artefacts (the seven strategic output-standard categories seeded 2026-12-22:
--   `business-model-canvas`, `target-operating-model`, `go-to-market`, `three-horizon-planning`,
--   `enterprise-continuum`, `swot-balanced-scorecard`, `strategic-workshop-sequence`).
--   * `strategy_artefact` — one governed, versioned record per (strategy set, category). The
--     authored content stays in the existing document store (`document` + `revision`, linked by
--     `document_id` and tagged with the promoted `category`); this table stores the record
--     metadata (`title`, `structure`, `version`) beside it and never duplicates the document
--     store.
--   * `strategy_artefact_claim` — the claims an artefact cites; the action layer refuses an
--     unapproved claim using the canonical `strategy.claim_use` approval holds.
--
-- C. Campaign management over the existing `campaign` row:
--   * additive columns on `campaign`: `lifecycle_status` (`draft | active | paused | closed |
--     archived`, default `active`, backfilled from the legacy `status`), the schedule window
--     (`schedule_start_at`, `schedule_end_at`, with `schedule_end_at >= schedule_start_at`),
--     `budget_id` (nullable forward-compatible reference for the campaign budget work package;
--     no second budget table is created here), `icp_profile_id` (nullable tenant-composite FK
--     to `icp_profile`), and `lifecycle_updated_at`.
--   * `campaign_transition` — the append-only lifecycle transition log (`from_status`,
--     `to_status`, `action` in `update | pause | resume | close | archive`, actor, reason, meta);
--     a trigger refuses every UPDATE and DELETE.
--   * `campaign_target` — a typed target assignment on a campaign (exactly one of `target_id`
--     or `target_ref`; unique per campaign/kind/slot).
--   * `campaign_member` — a member assignment on a campaign (active tenant member user + role;
--     unique per campaign/user/role).

-- ── tenant-composite key on strategy_claim (additive) ─────────────────────────────────────
ALTER TABLE strategy_claim
    ADD CONSTRAINT strategy_claim_tenant_id_key UNIQUE (tenant_id, id);

-- ── A. icp_profile ────────────────────────────────────────────────────────────────────────
CREATE TABLE icp_profile (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_set_id    uuid NOT NULL,
    name               text NOT NULL CHECK (btrim(name) <> ''),
    summary            text NOT NULL DEFAULT '',
    firmographics      jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(firmographics) = 'object'),
    criteria           jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(criteria) = 'object'),
    source_document_id uuid NOT NULL,
    source_ref         text,
    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by         uuid,
    updated_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT icp_profile_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT icp_profile_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT icp_profile_source_document_fk
        FOREIGN KEY (source_document_id) REFERENCES document (id),
    CONSTRAINT icp_profile_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT icp_profile_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT icp_profile_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT icp_profile_tenant_set_name_key
        UNIQUE (tenant_id, strategy_set_id, name)
);
CREATE INDEX icp_profile_set_idx
    ON icp_profile (tenant_id, strategy_set_id, created_at DESC, id DESC);
CREATE INDEX icp_profile_source_idx
    ON icp_profile (tenant_id, source_document_id);

ALTER TABLE icp_profile ENABLE ROW LEVEL SECURITY;
ALTER TABLE icp_profile FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON icp_profile FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── A. icp_persona ────────────────────────────────────────────────────────────────────────
CREATE TABLE icp_persona (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    icp_profile_id     uuid NOT NULL,
    name               text NOT NULL CHECK (btrim(name) <> ''),
    role_title         text,
    needs              jsonb NOT NULL DEFAULT '[]'::jsonb
                       CHECK (jsonb_typeof(needs) = 'array'),
    pains              jsonb NOT NULL DEFAULT '[]'::jsonb
                       CHECK (jsonb_typeof(pains) = 'array'),
    triggers           jsonb NOT NULL DEFAULT '[]'::jsonb
                       CHECK (jsonb_typeof(triggers) = 'array'),
    source_document_id uuid NOT NULL,
    source_ref         text,
    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by         uuid,
    updated_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT icp_persona_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT icp_persona_profile_fk
        FOREIGN KEY (tenant_id, icp_profile_id)
        REFERENCES icp_profile (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT icp_persona_source_document_fk
        FOREIGN KEY (source_document_id) REFERENCES document (id),
    CONSTRAINT icp_persona_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT icp_persona_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT icp_persona_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT icp_persona_tenant_profile_name_key
        UNIQUE (tenant_id, icp_profile_id, name)
);
CREATE INDEX icp_persona_profile_idx
    ON icp_persona (tenant_id, icp_profile_id, created_at, id);

ALTER TABLE icp_persona ENABLE ROW LEVEL SECURITY;
ALTER TABLE icp_persona FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON icp_persona FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── A. icp_segment ────────────────────────────────────────────────────────────────────────
CREATE TABLE icp_segment (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    icp_profile_id     uuid NOT NULL,
    name               text NOT NULL CHECK (btrim(name) <> ''),
    description        text NOT NULL DEFAULT '',
    criteria           jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(criteria) = 'object'),
    source_document_id uuid NOT NULL,
    source_ref         text,
    version            bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by         uuid,
    updated_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    updated_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT icp_segment_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT icp_segment_profile_fk
        FOREIGN KEY (tenant_id, icp_profile_id)
        REFERENCES icp_profile (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT icp_segment_source_document_fk
        FOREIGN KEY (source_document_id) REFERENCES document (id),
    CONSTRAINT icp_segment_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT icp_segment_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT icp_segment_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT icp_segment_tenant_profile_name_key
        UNIQUE (tenant_id, icp_profile_id, name)
);
CREATE INDEX icp_segment_profile_idx
    ON icp_segment (tenant_id, icp_profile_id, created_at, id);

ALTER TABLE icp_segment ENABLE ROW LEVEL SECURITY;
ALTER TABLE icp_segment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON icp_segment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── A. icp_claim_link ─────────────────────────────────────────────────────────────────────
CREATE TABLE icp_claim_link (
    id             uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id      uuid NOT NULL DEFAULT app_current_tenant(),
    icp_profile_id uuid NOT NULL,
    claim_id       uuid NOT NULL,
    created_by     uuid,
    created_at     timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT icp_claim_link_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT icp_claim_link_profile_fk
        FOREIGN KEY (tenant_id, icp_profile_id)
        REFERENCES icp_profile (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT icp_claim_link_claim_fk
        FOREIGN KEY (tenant_id, claim_id)
        REFERENCES strategy_claim (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT icp_claim_link_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT icp_claim_link_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT icp_claim_link_tenant_profile_claim_key
        UNIQUE (tenant_id, icp_profile_id, claim_id)
);
CREATE INDEX icp_claim_link_profile_idx
    ON icp_claim_link (tenant_id, icp_profile_id, created_at, id);

ALTER TABLE icp_claim_link ENABLE ROW LEVEL SECURITY;
ALTER TABLE icp_claim_link FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON icp_claim_link FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── B. strategy_artefact ──────────────────────────────────────────────────────────────────
CREATE TABLE strategy_artefact (
    id              uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id       uuid NOT NULL DEFAULT app_current_tenant(),
    strategy_set_id uuid NOT NULL,
    category        text NOT NULL CHECK (category IN (
        'business-model-canvas',
        'target-operating-model',
        'go-to-market',
        'three-horizon-planning',
        'enterprise-continuum',
        'swot-balanced-scorecard',
        'strategic-workshop-sequence'
    )),
    title           text NOT NULL CHECK (btrim(title) <> ''),
    document_id     uuid NOT NULL,
    structure       jsonb NOT NULL DEFAULT '{}'::jsonb
                    CHECK (jsonb_typeof(structure) = 'object'),
    version         bigint NOT NULL DEFAULT 1 CHECK (version > 0),
    created_by      uuid,
    updated_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_artefact_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_artefact_set_fk
        FOREIGN KEY (tenant_id, strategy_set_id)
        REFERENCES strategy_set (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_artefact_document_fk
        FOREIGN KEY (document_id) REFERENCES document (id),
    CONSTRAINT strategy_artefact_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT strategy_artefact_updated_by_fk
        FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT strategy_artefact_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT strategy_artefact_tenant_set_category_key
        UNIQUE (tenant_id, strategy_set_id, category)
);
CREATE INDEX strategy_artefact_set_idx
    ON strategy_artefact (tenant_id, strategy_set_id, category);
CREATE INDEX strategy_artefact_document_idx
    ON strategy_artefact (tenant_id, document_id);

ALTER TABLE strategy_artefact ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_artefact FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_artefact FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── B. strategy_artefact_claim ────────────────────────────────────────────────────────────
CREATE TABLE strategy_artefact_claim (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    artefact_id uuid NOT NULL,
    claim_id    uuid NOT NULL,
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT strategy_artefact_claim_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT strategy_artefact_claim_artefact_fk
        FOREIGN KEY (tenant_id, artefact_id)
        REFERENCES strategy_artefact (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_artefact_claim_claim_fk
        FOREIGN KEY (tenant_id, claim_id)
        REFERENCES strategy_claim (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT strategy_artefact_claim_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT strategy_artefact_claim_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT strategy_artefact_claim_tenant_artefact_claim_key
        UNIQUE (tenant_id, artefact_id, claim_id)
);
CREATE INDEX strategy_artefact_claim_artefact_idx
    ON strategy_artefact_claim (tenant_id, artefact_id, created_at, id);

ALTER TABLE strategy_artefact_claim ENABLE ROW LEVEL SECURITY;
ALTER TABLE strategy_artefact_claim FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON strategy_artefact_claim FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── C. campaign management columns (additive, nullable/defaulted) ─────────────────────────
ALTER TABLE campaign
    ADD COLUMN lifecycle_status text NOT NULL DEFAULT 'active',
    ADD COLUMN schedule_start_at timestamptz,
    ADD COLUMN schedule_end_at timestamptz,
    ADD COLUMN budget_id uuid,
    ADD COLUMN icp_profile_id uuid,
    ADD COLUMN lifecycle_updated_at timestamptz;

ALTER TABLE campaign
    ADD CONSTRAINT campaign_lifecycle_status_check
        CHECK (lifecycle_status IN ('draft', 'active', 'paused', 'closed', 'archived')),
    ADD CONSTRAINT campaign_schedule_window_check
        CHECK (schedule_start_at IS NULL
               OR schedule_end_at IS NULL
               OR schedule_end_at >= schedule_start_at),
    ADD CONSTRAINT campaign_icp_profile_fk
        FOREIGN KEY (tenant_id, icp_profile_id)
        REFERENCES icp_profile (tenant_id, id);

CREATE INDEX campaign_lifecycle_idx
    ON campaign (tenant_id, lifecycle_status);
CREATE INDEX campaign_icp_profile_idx
    ON campaign (tenant_id, icp_profile_id)
    WHERE icp_profile_id IS NOT NULL;

-- Backfill the additive lifecycle column from the legacy status column so every existing row
-- keeps its meaning. FORCE is lifted for the tenant-unscoped data move only and restored in the
-- same transaction (0200 pattern).
ALTER TABLE campaign NO FORCE ROW LEVEL SECURITY;
UPDATE campaign
   SET lifecycle_status = CASE status
           WHEN 'draft' THEN 'draft'
           WHEN 'archived' THEN 'archived'
           ELSE 'active'
       END,
       lifecycle_updated_at = updated_at;
ALTER TABLE campaign FORCE ROW LEVEL SECURITY;

-- ── C. campaign_transition (append-only lifecycle log) ────────────────────────────────────
CREATE TABLE campaign_transition (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id uuid NOT NULL,
    from_status text NOT NULL
                CHECK (from_status IN ('draft', 'active', 'paused', 'closed', 'archived')),
    to_status   text NOT NULL
                CHECK (to_status IN ('draft', 'active', 'paused', 'closed', 'archived')),
    action      text NOT NULL
                CHECK (action IN ('update', 'pause', 'resume', 'close', 'archive')),
    actor_id    uuid,
    reason      text,
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb
                CHECK (jsonb_typeof(meta) = 'object'),
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_transition_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_transition_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id),
    CONSTRAINT campaign_transition_actor_fk
        FOREIGN KEY (actor_id) REFERENCES app_user (id),
    CONSTRAINT campaign_transition_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX campaign_transition_campaign_idx
    ON campaign_transition (tenant_id, campaign_id, created_at DESC, id DESC);

ALTER TABLE campaign_transition ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_transition FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_transition FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE FUNCTION refuse_campaign_transition_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    -- A tenant removal (signup_approvals in-flight removal) cascades the tenant DELETE into
    -- this table; the cascade is the one permitted delete, and the lifecycle gate on
    -- platform_delete_tenant already proved the removal (PRV.P3).
    IF TG_OP = 'DELETE' AND EXISTS (
        SELECT 1
          FROM public.signup_approvals s
         WHERE s.tenant_id = OLD.tenant_id
           AND s.removal IS NOT NULL
           AND s.removal->>'kind' = 'removal'
           AND s.removal->>'state' IN ('pending', 'failed', 'blocked')
    ) THEN
        RETURN OLD;
    END IF;
    RAISE EXCEPTION 'campaign_transition is append-only: update and delete are refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE TRIGGER campaign_transition_append_only
    BEFORE UPDATE OR DELETE ON campaign_transition
    FOR EACH ROW
    EXECUTE FUNCTION refuse_campaign_transition_rewrite();

-- ── C. campaign_target ────────────────────────────────────────────────────────────────────
CREATE TABLE campaign_target (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id uuid NOT NULL,
    target_kind text NOT NULL CHECK (target_kind IN (
        'icp_profile',
        'persona',
        'segment',
        'company',
        'contact',
        'lead',
        'card',
        'custom'
    )),
    target_id   uuid,
    target_ref  text,
    label       text NOT NULL DEFAULT '',
    source      text NOT NULL DEFAULT 'manual' CHECK (btrim(source) <> ''),
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_target_shape CHECK (
        (target_id IS NOT NULL AND target_ref IS NULL)
        OR (target_id IS NULL AND target_ref IS NOT NULL AND btrim(target_ref) <> '')
    ),
    CONSTRAINT campaign_target_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_target_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT campaign_target_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT campaign_target_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE UNIQUE INDEX campaign_target_id_key
    ON campaign_target (tenant_id, campaign_id, target_kind, target_id)
    WHERE target_id IS NOT NULL;
CREATE UNIQUE INDEX campaign_target_ref_key
    ON campaign_target (tenant_id, campaign_id, target_kind, target_ref)
    WHERE target_ref IS NOT NULL;
CREATE INDEX campaign_target_campaign_idx
    ON campaign_target (tenant_id, campaign_id, created_at DESC, id DESC);

ALTER TABLE campaign_target ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_target FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_target FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── C. campaign_member ────────────────────────────────────────────────────────────────────
CREATE TABLE campaign_member (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    campaign_id uuid NOT NULL,
    user_id     uuid NOT NULL,
    role        text NOT NULL DEFAULT 'member' CHECK (btrim(role) <> ''),
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT campaign_member_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT campaign_member_campaign_fk
        FOREIGN KEY (tenant_id, campaign_id)
        REFERENCES campaign (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT campaign_member_user_fk
        FOREIGN KEY (user_id) REFERENCES app_user (id),
    CONSTRAINT campaign_member_created_by_fk
        FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT campaign_member_slot_key
        UNIQUE (tenant_id, campaign_id, user_id, role),
    CONSTRAINT campaign_member_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX campaign_member_campaign_idx
    ON campaign_member (tenant_id, campaign_id, created_at DESC, id DESC);

ALTER TABLE campaign_member ENABLE ROW LEVEL SECURITY;
ALTER TABLE campaign_member FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON campaign_member FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());
