-- 0250_research_screening.sql — R4 of the research capability: the PRISMA screening kernel
-- (docs/plans/research-capability/README.md §4.3 item 4, §4.5; PLAN.md § R4; tracking issue
-- #3423).
--
-- Protocol-locked, seat-assigned, blinded screening with conflict unblinding and adjudication,
-- computed PRISMA flow counts, the tenant auto-exclusion policy and its proposal-only score
-- stream, the screening-completion snapshot, and the duplicate-cluster proposal/resolution port
-- of the archived evidence-review service. Ten tenant-scoped tables, all ENABLE + FORCE RLS with
-- tenant-composite FKs:
--
--   research_screening_policy     — the tenant auto-exclusion policy (protocol-scoped, or the
--                                   tenant default when protocol_id IS NULL): validation_set,
--                                   error_thresholds, monitoring, verification_policy and the
--                                   reversible-audit flag. draft -> active -> revoked; default
--                                   absent (auto-exclusion off). A row cannot be active without
--                                   every required field and reversible_audit = true.
--   research_screening_assignment — one reviewer seat's assignment to screen one research
--                                   source at one stage (title_abstract | full_text) in one
--                                   round under one locked protocol version. Unique per seat,
--                                   item, stage and round; status assigned -> completed|withdrawn.
--   research_screening_decision   — append-only decision (include | exclude | maybe) written by
--                                   a member holding the assigned seat (or, with an active
--                                   auto-exclusion policy, a machine exclude naming the policy).
--                                   An exclude requires a reason_code; a correction is a new row
--                                   naming the current leaf in supersedes_decision_id.
--   research_screening_conflict   — opened when the current decisions of two seats at one
--                                   (protocol_version, source, stage, round) disagree; open ->
--                                   unblinded -> adjudicated | resolved_consensus. The unblinding
--                                   names the adjudicator seat (disclosure target) and reason.
--   research_screening_adjudication — append-only adjudication of an unblinded conflict by a
--                                   seat that is not a reviewer seat of the item; one per
--                                   conflict; rationale required.
--   research_screening_score      — append-only proposal-only prioritisation score (machine or
--                                   human); never a decision row.
--   research_screening_result     — one screening-completion snapshot per protocol version:
--                                   the computed PRISMA flow counts, their canonical hash and
--                                   the human-only research.screening.complete approval. Once a
--                                   result exists the protocol version's screening is frozen.
--   research_dedupe_cluster       — one proposed duplicate cluster over research sources of a
--                                   protocol version (unique cluster_key).
--   research_dedupe_member        — append-only cluster membership (>= 2 members a cluster).
--   research_dedupe_resolution    — append-only human resolution of a cluster (merge | split |
--                                   no_match, merge names the survivor member); a correction is a
--                                   superseding row.
--
-- Expand-only: ten new tenant-scoped tables, partial unique indexes and immutability triggers.
-- Forward only: never edit after this slice closes (CONTRACT §2).

-- ── research_screening_policy — the tenant auto-exclusion policy ─────────────────────────
CREATE TABLE research_screening_policy (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_id         uuid,
    status              text NOT NULL DEFAULT 'draft'
                        CHECK (status IN ('draft', 'active', 'revoked')),
    validation_set      jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(validation_set) = 'object'),
    error_thresholds    jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(error_thresholds) = 'object'),
    monitoring          jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(monitoring) = 'object'),
    verification_policy jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(verification_policy) = 'object'),
    reversible_audit    boolean NOT NULL DEFAULT false,
    created_by          uuid,
    activated_by        uuid,
    activated_at        timestamptz,
    revoked_by          uuid,
    revoked_at          timestamptz,
    version             bigint NOT NULL DEFAULT 1,
    created_at          timestamptz NOT NULL DEFAULT now(),
    updated_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_policy_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_policy_protocol_fk FOREIGN KEY (tenant_id, protocol_id)
        REFERENCES research_protocol (tenant_id, id),
    CONSTRAINT research_screening_policy_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_policy_activated_by_fk FOREIGN KEY (activated_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_policy_revoked_by_fk FOREIGN KEY (revoked_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_policy_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_policy_active_check CHECK (
        status <> 'active'
        OR (
            activated_at IS NOT NULL
            AND reversible_audit
            AND validation_set <> '{}'::jsonb
            AND error_thresholds <> '{}'::jsonb
            AND monitoring <> '{}'::jsonb
            AND verification_policy <> '{}'::jsonb
        )
    ),
    CONSTRAINT research_screening_policy_revoked_check CHECK (
        status <> 'revoked' OR revoked_at IS NOT NULL
    )
);
CREATE UNIQUE INDEX research_screening_policy_tenant_scope
    ON research_screening_policy (tenant_id) WHERE protocol_id IS NULL;
CREATE UNIQUE INDEX research_screening_policy_protocol_scope
    ON research_screening_policy (tenant_id, protocol_id) WHERE protocol_id IS NOT NULL;

ALTER TABLE research_screening_policy ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_policy FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_policy FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_assignment — one reviewer seat's screening assignment ─────────────
CREATE TABLE research_screening_assignment (
    id                   uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id            uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id  uuid NOT NULL,
    source_id            uuid NOT NULL,
    stage                text NOT NULL CHECK (stage IN ('title_abstract', 'full_text')),
    round_number         integer NOT NULL DEFAULT 1 CHECK (round_number BETWEEN 1 AND 1000),
    reviewer_position_id uuid NOT NULL,
    status               text NOT NULL DEFAULT 'assigned'
                         CHECK (status IN ('assigned', 'completed', 'withdrawn')),
    assigned_by          uuid,
    version              bigint NOT NULL DEFAULT 1,
    created_at           timestamptz NOT NULL DEFAULT now(),
    updated_at           timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_assignment_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_assignment_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_screening_assignment_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_screening_assignment_reviewer_position_fk
        FOREIGN KEY (tenant_id, reviewer_position_id)
        REFERENCES position (tenant_id, id),
    CONSTRAINT research_screening_assignment_assigned_by_fk FOREIGN KEY (assigned_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_assignment_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_assignment_once UNIQUE (
        tenant_id, protocol_version_id, source_id, stage, round_number, reviewer_position_id
    )
);
CREATE INDEX research_screening_assignment_protocol_idx
    ON research_screening_assignment (tenant_id, protocol_version_id, stage, status);
CREATE INDEX research_screening_assignment_source_idx
    ON research_screening_assignment (tenant_id, source_id);
CREATE INDEX research_screening_assignment_reviewer_idx
    ON research_screening_assignment (tenant_id, reviewer_position_id, status);

ALTER TABLE research_screening_assignment ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_assignment FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_assignment FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_decision — append-only blinded decision ───────────────────────────
CREATE TABLE research_screening_decision (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    assignment_id          uuid NOT NULL,
    protocol_version_id    uuid NOT NULL,
    source_id              uuid NOT NULL,
    stage                  text NOT NULL CHECK (stage IN ('title_abstract', 'full_text')),
    round_number           integer NOT NULL DEFAULT 1 CHECK (round_number BETWEEN 1 AND 1000),
    reviewer_position_id   uuid NOT NULL,
    decision               text NOT NULL CHECK (decision IN ('include', 'exclude', 'maybe')),
    reason_code            text NOT NULL DEFAULT '',
    rationale              text NOT NULL DEFAULT '',
    decided_by_user_id     uuid,
    decided_by_kind        text NOT NULL DEFAULT 'user'
                           CHECK (decided_by_kind IN ('user', 'agent', 'service')),
    screening_policy_id    uuid,
    supersedes_decision_id uuid,
    created_at             timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_decision_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_decision_assignment_fk FOREIGN KEY (tenant_id, assignment_id)
        REFERENCES research_screening_assignment (tenant_id, id),
    CONSTRAINT research_screening_decision_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_screening_decision_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_screening_decision_reviewer_position_fk
        FOREIGN KEY (tenant_id, reviewer_position_id)
        REFERENCES position (tenant_id, id),
    CONSTRAINT research_screening_decision_decided_by_fk FOREIGN KEY (decided_by_user_id)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_decision_policy_fk FOREIGN KEY (tenant_id, screening_policy_id)
        REFERENCES research_screening_policy (tenant_id, id),
    CONSTRAINT research_screening_decision_supersedes_fk
        FOREIGN KEY (tenant_id, supersedes_decision_id)
        REFERENCES research_screening_decision (tenant_id, id),
    CONSTRAINT research_screening_decision_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_decision_exclude_reason_check CHECK (
        decision <> 'exclude' OR btrim(reason_code) <> ''
    ),
    CONSTRAINT research_screening_decision_machine_policy_check CHECK (
        decided_by_kind = 'user' OR (decision = 'exclude' AND screening_policy_id IS NOT NULL)
    ),
    CONSTRAINT research_screening_decision_supersedes_not_self CHECK (
        supersedes_decision_id IS NULL OR supersedes_decision_id <> id
    )
);
CREATE INDEX research_screening_decision_assignment_idx
    ON research_screening_decision (tenant_id, assignment_id, created_at, id);
CREATE INDEX research_screening_decision_item_idx
    ON research_screening_decision (tenant_id, protocol_version_id, source_id, stage, round_number);

ALTER TABLE research_screening_decision ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_decision FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_decision FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_conflict — one disagreement per item/stage/round ──────────────────
CREATE TABLE research_screening_conflict (
    id                       uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id      uuid NOT NULL,
    source_id                uuid NOT NULL,
    stage                    text NOT NULL CHECK (stage IN ('title_abstract', 'full_text')),
    round_number             integer NOT NULL DEFAULT 1 CHECK (round_number BETWEEN 1 AND 1000),
    status                   text NOT NULL DEFAULT 'open'
                             CHECK (status IN ('open', 'unblinded', 'adjudicated',
                                               'resolved_consensus')),
    opened_at                timestamptz NOT NULL DEFAULT now(),
    unblinded_at             timestamptz,
    unblinded_by             uuid,
    unblinded_by_position_id uuid,
    unblinding_reason        text NOT NULL DEFAULT '',
    resolved_at              timestamptz,
    closed_by_position_id    uuid,
    version                  bigint NOT NULL DEFAULT 1,
    updated_at               timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_conflict_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_conflict_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_screening_conflict_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_screening_conflict_unblinded_by_fk FOREIGN KEY (unblinded_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_conflict_unblinded_by_position_fk
        FOREIGN KEY (tenant_id, unblinded_by_position_id)
        REFERENCES position (tenant_id, id),
    CONSTRAINT research_screening_conflict_closed_by_position_fk
        FOREIGN KEY (tenant_id, closed_by_position_id)
        REFERENCES position (tenant_id, id),
    CONSTRAINT research_screening_conflict_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_conflict_item_unique UNIQUE (
        tenant_id, protocol_version_id, source_id, stage, round_number
    ),
    CONSTRAINT research_screening_conflict_unblinded_check CHECK (
        status IN ('open', 'resolved_consensus')
        OR (unblinded_at IS NOT NULL AND unblinded_by_position_id IS NOT NULL
            AND btrim(unblinding_reason) <> '')
    ),
    CONSTRAINT research_screening_conflict_resolved_check CHECK (
        status NOT IN ('adjudicated', 'resolved_consensus') OR resolved_at IS NOT NULL
    )
);
CREATE INDEX research_screening_conflict_protocol_idx
    ON research_screening_conflict (tenant_id, protocol_version_id, status);

ALTER TABLE research_screening_conflict ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_conflict FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_conflict FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_adjudication — append-only adjudication of a conflict ─────────────
CREATE TABLE research_screening_adjudication (
    id                      uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id               uuid NOT NULL DEFAULT app_current_tenant(),
    conflict_id             uuid NOT NULL,
    decision                text NOT NULL CHECK (decision IN ('include', 'exclude', 'maybe')),
    reason_code             text NOT NULL DEFAULT '',
    rationale               text NOT NULL CHECK (btrim(rationale) <> ''),
    adjudicator_position_id uuid NOT NULL,
    decided_by_user_id      uuid NOT NULL,
    created_at              timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_adjudication_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_adjudication_conflict_fk FOREIGN KEY (tenant_id, conflict_id)
        REFERENCES research_screening_conflict (tenant_id, id),
    CONSTRAINT research_screening_adjudication_position_fk
        FOREIGN KEY (tenant_id, adjudicator_position_id)
        REFERENCES position (tenant_id, id),
    CONSTRAINT research_screening_adjudication_decided_by_fk FOREIGN KEY (decided_by_user_id)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_adjudication_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_adjudication_conflict_unique UNIQUE (tenant_id, conflict_id),
    CONSTRAINT research_screening_adjudication_exclude_reason_check CHECK (
        decision <> 'exclude' OR btrim(reason_code) <> ''
    )
);

ALTER TABLE research_screening_adjudication ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_adjudication FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_adjudication FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_score — append-only proposal-only prioritisation score ────────────
CREATE TABLE research_screening_score (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id uuid NOT NULL,
    source_id           uuid NOT NULL,
    stage               text NOT NULL CHECK (stage IN ('title_abstract', 'full_text')),
    round_number        integer NOT NULL DEFAULT 1 CHECK (round_number BETWEEN 1 AND 1000),
    score               numeric(6, 5) NOT NULL CHECK (score >= 0 AND score <= 1),
    rank                integer CHECK (rank IS NULL OR rank >= 1),
    scorer              text NOT NULL CHECK (btrim(scorer) <> ''),
    rationale           text NOT NULL DEFAULT '',
    features            jsonb NOT NULL DEFAULT '{}'::jsonb
                        CHECK (jsonb_typeof(features) = 'object'),
    proposed_by         uuid,
    proposed_by_kind    text NOT NULL DEFAULT 'agent'
                        CHECK (proposed_by_kind IN ('user', 'agent', 'service')),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_score_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_score_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_screening_score_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_screening_score_proposed_by_fk FOREIGN KEY (proposed_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_score_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_screening_score_protocol_idx
    ON research_screening_score (tenant_id, protocol_version_id, source_id, stage);

ALTER TABLE research_screening_score ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_score FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_score FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_screening_result — the screening-completion snapshot ────────────────────────
CREATE TABLE research_screening_result (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id uuid NOT NULL,
    flow                jsonb NOT NULL CHECK (jsonb_typeof(flow) = 'object'),
    content_hash        text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    approval_id         uuid NOT NULL,
    decided_by          uuid,
    decided_at          timestamptz NOT NULL DEFAULT now(),
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_screening_result_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_screening_result_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_screening_result_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_screening_result_decided_by_fk FOREIGN KEY (decided_by)
        REFERENCES app_user (id),
    CONSTRAINT research_screening_result_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_screening_result_one_unique UNIQUE (tenant_id, protocol_version_id)
);

ALTER TABLE research_screening_result ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_screening_result FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_screening_result FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_dedupe_cluster / member / resolution — the duplicate-cluster port ───────────
CREATE TABLE research_dedupe_cluster (
    id                  uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id           uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id uuid NOT NULL,
    cluster_key         text NOT NULL CHECK (btrim(cluster_key) <> ''),
    created_by          uuid,
    created_at          timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_dedupe_cluster_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_dedupe_cluster_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_dedupe_cluster_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_dedupe_cluster_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_dedupe_cluster_key_unique UNIQUE (tenant_id, protocol_version_id,
                                                          cluster_key)
);
CREATE INDEX research_dedupe_cluster_protocol_idx
    ON research_dedupe_cluster (tenant_id, protocol_version_id);

ALTER TABLE research_dedupe_cluster ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_dedupe_cluster FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_dedupe_cluster FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE research_dedupe_member (
    cluster_id         uuid NOT NULL,
    research_source_id uuid NOT NULL,
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    score              numeric(6, 5) CHECK (score IS NULL OR (score >= 0 AND score <= 1)),
    matched_on         text NOT NULL DEFAULT '',
    created_at         timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (cluster_id, research_source_id),
    CONSTRAINT research_dedupe_member_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_dedupe_member_cluster_fk FOREIGN KEY (tenant_id, cluster_id)
        REFERENCES research_dedupe_cluster (tenant_id, id),
    CONSTRAINT research_dedupe_member_source_fk FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id)
);
CREATE INDEX research_dedupe_member_source_idx
    ON research_dedupe_member (tenant_id, research_source_id);

ALTER TABLE research_dedupe_member ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_dedupe_member FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_dedupe_member FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

CREATE TABLE research_dedupe_resolution (
    id                       uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id                uuid NOT NULL DEFAULT app_current_tenant(),
    cluster_id               uuid NOT NULL,
    resolution               text NOT NULL
                             CHECK (resolution IN ('merge', 'split', 'no_match')),
    survivor_source_id       uuid,
    rationale                text NOT NULL CHECK (btrim(rationale) <> ''),
    decided_by               uuid,
    supersedes_resolution_id uuid,
    created_at               timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_dedupe_resolution_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_dedupe_resolution_cluster_fk FOREIGN KEY (tenant_id, cluster_id)
        REFERENCES research_dedupe_cluster (tenant_id, id),
    CONSTRAINT research_dedupe_resolution_survivor_fk FOREIGN KEY (tenant_id, survivor_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_dedupe_resolution_decided_by_fk FOREIGN KEY (decided_by)
        REFERENCES app_user (id),
    CONSTRAINT research_dedupe_resolution_supersedes_fk
        FOREIGN KEY (tenant_id, supersedes_resolution_id)
        REFERENCES research_dedupe_resolution (tenant_id, id),
    CONSTRAINT research_dedupe_resolution_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_dedupe_resolution_survivor_check CHECK (
        (resolution = 'merge' AND survivor_source_id IS NOT NULL)
        OR (resolution <> 'merge' AND survivor_source_id IS NULL)
    ),
    CONSTRAINT research_dedupe_resolution_supersedes_not_self CHECK (
        supersedes_resolution_id IS NULL OR supersedes_resolution_id <> id
    )
);
CREATE INDEX research_dedupe_resolution_cluster_idx
    ON research_dedupe_resolution (tenant_id, cluster_id, created_at, id);

ALTER TABLE research_dedupe_resolution ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_dedupe_resolution FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_dedupe_resolution FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── append-only rows: refuse UPDATE and DELETE at the database too ───────────────────────
CREATE FUNCTION refuse_research_screening_append_only() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    RAISE EXCEPTION '% on % is refused: the row is append-only, a correction is a new row',
        TG_OP, TG_TABLE_NAME
        USING ERRCODE = '23514',
              HINT = 'insert a new row (superseding where the model allows) instead of editing';
END;
$$;

CREATE TRIGGER research_screening_decision_immutable
    BEFORE UPDATE OR DELETE ON research_screening_decision
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

CREATE TRIGGER research_screening_adjudication_immutable
    BEFORE UPDATE OR DELETE ON research_screening_adjudication
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

CREATE TRIGGER research_screening_score_immutable
    BEFORE UPDATE OR DELETE ON research_screening_score
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

CREATE TRIGGER research_screening_result_immutable
    BEFORE UPDATE OR DELETE ON research_screening_result
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

CREATE TRIGGER research_dedupe_member_immutable
    BEFORE UPDATE OR DELETE ON research_dedupe_member
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

CREATE TRIGGER research_dedupe_resolution_immutable
    BEFORE UPDATE OR DELETE ON research_dedupe_resolution
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_append_only();

-- ── assignment: content is immutable; only the lifecycle columns move ────────────────────
CREATE FUNCTION refuse_research_screening_assignment_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'research screening assignment % cannot be deleted: withdraw it instead',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.source_id, NEW.stage, NEW.round_number,
        NEW.reviewer_position_id, NEW.assigned_by, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.source_id, OLD.stage, OLD.round_number,
        OLD.reviewer_position_id, OLD.assigned_by, OLD.created_at)
    THEN
        RAISE EXCEPTION
            'research screening assignment % content is immutable: reassign or withdraw instead',
            OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF NOT (
        (OLD.status = 'assigned' AND NEW.status IN ('assigned', 'completed', 'withdrawn'))
        OR (OLD.status = 'completed' AND NEW.status IN ('completed', 'withdrawn'))
        OR (OLD.status = 'withdrawn' AND NEW.status = 'withdrawn')
    ) THEN
        RAISE EXCEPTION 'research screening assignment % cannot move from % to %',
            OLD.id, OLD.status, NEW.status
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_screening_assignment_rewrite
    BEFORE UPDATE OR DELETE ON research_screening_assignment
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_assignment_rewrite();

-- ── conflict: only the lifecycle/disclosure columns move; adjudicated is final ───────────
CREATE FUNCTION refuse_research_screening_conflict_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'DELETE' THEN
        RAISE EXCEPTION 'research screening conflict % cannot be deleted', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.source_id, NEW.stage, NEW.round_number,
        NEW.opened_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.source_id, OLD.stage, OLD.round_number,
        OLD.opened_at)
    THEN
        RAISE EXCEPTION 'research screening conflict % identity is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.status = 'adjudicated' AND NEW.status <> 'adjudicated' THEN
        RAISE EXCEPTION 'research screening conflict % is adjudicated and final', OLD.id
            USING ERRCODE = '23514';
    END IF;
    -- The state machine: open -> unblinded | resolved_consensus; unblinded -> adjudicated |
    -- resolved_consensus; resolved_consensus -> open (a fresh disagreement re-opens it).
    IF OLD.status <> NEW.status AND NOT (
        (OLD.status = 'open' AND NEW.status IN ('unblinded', 'resolved_consensus'))
        OR (OLD.status = 'unblinded' AND NEW.status IN ('adjudicated', 'resolved_consensus'))
        OR (OLD.status = 'resolved_consensus' AND NEW.status = 'open')
    ) THEN
        RAISE EXCEPTION 'research screening conflict % cannot move from % to %',
            OLD.id, OLD.status, NEW.status
            USING ERRCODE = '23514';
    END IF;
    -- Once disclosed, the unblinding record is frozen.
    IF OLD.unblinded_at IS NOT NULL AND (
        NEW.unblinded_at IS DISTINCT FROM OLD.unblinded_at
        OR NEW.unblinded_by IS DISTINCT FROM OLD.unblinded_by
        OR NEW.unblinded_by_position_id IS DISTINCT FROM OLD.unblinded_by_position_id
        OR NEW.unblinding_reason IS DISTINCT FROM OLD.unblinding_reason
    ) THEN
        RAISE EXCEPTION 'research screening conflict % unblinding record is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    IF OLD.closed_by_position_id IS NOT NULL
       AND NEW.closed_by_position_id IS DISTINCT FROM OLD.closed_by_position_id THEN
        RAISE EXCEPTION 'research screening conflict % adjudicator is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    -- resolved_at is set on resolution and cleared only when resolved_consensus re-opens.
    IF OLD.resolved_at IS NOT NULL
       AND NEW.status <> 'open'
       AND NEW.resolved_at IS DISTINCT FROM OLD.resolved_at THEN
        RAISE EXCEPTION 'research screening conflict % resolved_at is immutable', OLD.id
            USING ERRCODE = '23514';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_screening_conflict_rewrite
    BEFORE UPDATE OR DELETE ON research_screening_conflict
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_conflict_rewrite();

-- ── completion freezes the protocol version's screening ──────────────────────────────────
CREATE FUNCTION refuse_research_screening_after_result() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    v_protocol_version uuid;
BEGIN
    IF TG_TABLE_NAME = 'research_screening_adjudication' THEN
        SELECT c.protocol_version_id INTO v_protocol_version
          FROM research_screening_conflict c
         WHERE c.tenant_id = NEW.tenant_id AND c.id = NEW.conflict_id;
    ELSIF TG_TABLE_NAME IN ('research_dedupe_member', 'research_dedupe_resolution') THEN
        SELECT c.protocol_version_id INTO v_protocol_version
          FROM research_dedupe_cluster c
         WHERE c.tenant_id = NEW.tenant_id AND c.id = NEW.cluster_id;
    ELSE
        v_protocol_version := NEW.protocol_version_id;
    END IF;
    IF EXISTS (
        SELECT 1 FROM research_screening_result r
         WHERE r.tenant_id = NEW.tenant_id
           AND r.protocol_version_id = v_protocol_version
    ) THEN
        RAISE EXCEPTION
            'research screening for protocol version % is complete and frozen',
            v_protocol_version
            USING ERRCODE = '23514',
                  HINT = 'the screening-completion snapshot is final; a new protocol version is a new screening';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_screening_assignment_frozen
    BEFORE INSERT OR UPDATE ON research_screening_assignment
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_screening_decision_frozen
    BEFORE INSERT ON research_screening_decision
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_screening_conflict_frozen
    BEFORE UPDATE ON research_screening_conflict
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_screening_adjudication_frozen
    BEFORE INSERT ON research_screening_adjudication
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_dedupe_cluster_frozen
    BEFORE INSERT ON research_dedupe_cluster
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_dedupe_member_frozen
    BEFORE INSERT ON research_dedupe_member
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();

CREATE TRIGGER research_dedupe_resolution_frozen
    BEFORE INSERT ON research_dedupe_resolution
    FOR EACH ROW EXECUTE FUNCTION refuse_research_screening_after_result();
