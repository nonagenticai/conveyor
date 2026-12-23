-- 0249_research_evidence.sql — R3 of the research capability: the evidence spine
-- (docs/plans/research-capability/README.md §4.3 items 3, 5 and 6; tracking issue #3423).
--
-- Every accepted observation and claim resolves to an immutable source version and an exact,
-- hash-pinned evidence location (or is explicitly an expert assertion). Four tenant-scoped
-- tables, all ENABLE + FORCE RLS with tenant-composite FKs:
--
--   research_evidence         — append-only evidence location: the target it names
--                               (research_source / document / source / source_passage), its
--                               locator text and typed selector, the quote, the content hash the
--                               target resolved to at capture, and the rights snapshot in force.
--                               Grants make it append-only: a correction is a new row.
--   research_observation      — a typed extracted value (protocol_version, evidence, subject,
--                               field, value) whose lifecycle is `proposed -> accepted |
--                               rejected` and `accepted -> superseded`. Acceptance is an
--                               approved `research.observation.accept` gate (human-only); the
--                               supersede is the `research.observation.supersede` gate. The
--                               content columns are immutable (runtime UPDATE is restricted to
--                               the lifecycle columns) and the trigger below refuses any
--                               content rewrite or illegal transition.
--   research_claim            — a typed assertion (finding, recommendation, interpretation,
--                               mapping, hypothesis) with `assertion_basis` (`evidence` or
--                               `expert_assertion` + required `basis_text`) and a nullable
--                               `interpretation_state` (`machine_proposed |
--                               non_authoritative_summary | authoritative`). Acceptance is the
--                               human-only `research.claim.accept` gate, which enforces the
--                               interpretation ceiling; a correction supersedes through the
--                               `research.claim.supersede` gate. Same immutability trigger.
--   research_claim_evidence   — the claim -> evidence link (`supports | refutes | context`).
--                               Append-only, and the trigger below freezes a claim's evidence
--                               set once the claim leaves `proposed`.
--
-- Expand-only: four new tenant-scoped tables, the `(tenant_id, id)` unique target
-- `source_passage` needs for the composite evidence FK (the 0238/0239/0240 pattern), and two
-- immutability triggers. Forward only: never edit after this slice closes (CONTRACT §2).

-- ── composite-FK unique target on the reused table ───────────────────────────────────────
ALTER TABLE source_passage
    ADD CONSTRAINT source_passage_tenant_id_key UNIQUE (tenant_id, id);

-- ── research_evidence — the exact, hash-pinned evidence location ─────────────────────────
CREATE TABLE research_evidence (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    research_source_id uuid,
    document_id        uuid,
    source_id          uuid,
    passage_id         uuid,
    locator            text NOT NULL DEFAULT '',
    selector           jsonb NOT NULL DEFAULT '{}'::jsonb
                       CHECK (jsonb_typeof(selector) = 'object'),
    quote              text NOT NULL DEFAULT '',
    content_hash       text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    rights             jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(rights) = 'object'),
    meta               jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    captured_by        uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_evidence_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_evidence_research_source_fk FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_evidence_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_evidence_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES source (tenant_id, id),
    CONSTRAINT research_evidence_passage_fk FOREIGN KEY (tenant_id, passage_id)
        REFERENCES source_passage (tenant_id, id),
    CONSTRAINT research_evidence_captured_by_fk FOREIGN KEY (captured_by) REFERENCES app_user (id),
    CONSTRAINT research_evidence_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_evidence_target_check CHECK (
        research_source_id IS NOT NULL OR document_id IS NOT NULL
        OR source_id IS NOT NULL OR passage_id IS NOT NULL
    ),
    CONSTRAINT research_evidence_locator_check CHECK (
        btrim(locator) <> '' OR selector <> '{}'::jsonb
    )
);
CREATE INDEX research_evidence_source_idx
    ON research_evidence (tenant_id, research_source_id, created_at DESC, id DESC)
    WHERE research_source_id IS NOT NULL;
CREATE INDEX research_evidence_document_idx
    ON research_evidence (tenant_id, document_id, created_at DESC, id DESC)
    WHERE document_id IS NOT NULL;

ALTER TABLE research_evidence ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_evidence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_evidence FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_observation — a typed extracted value ───────────────────────────────────────
CREATE TABLE research_observation (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id   uuid,
    evidence_id           uuid NOT NULL,
    subject               text NOT NULL CHECK (btrim(subject) <> ''),
    field                 text NOT NULL CHECK (btrim(field) <> ''),
    value                 jsonb NOT NULL,
    content_hash          text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    state                 text NOT NULL DEFAULT 'proposed'
                          CONSTRAINT research_observation_state_vocab_check
                          CHECK (state IN ('proposed', 'accepted', 'rejected', 'superseded')),
    proposed_by           uuid,
    proposed_by_kind      text NOT NULL DEFAULT 'user'
                          CHECK (proposed_by_kind IN ('user', 'agent', 'service')),
    accepted_by           uuid,
    accepted_at           timestamptz,
    approval_id           uuid,
    rejected_by           uuid,
    rejected_at           timestamptz,
    rejection_reason      text NOT NULL DEFAULT '',
    supersedes_id         uuid,
    superseded_by         uuid,
    superseded_at         timestamptz,
    supersede_approval_id uuid,
    meta                  jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    version               bigint NOT NULL DEFAULT 1,
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_observation_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_observation_protocol_version_fk
        FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_observation_evidence_fk FOREIGN KEY (tenant_id, evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT research_observation_proposed_by_fk FOREIGN KEY (proposed_by)
        REFERENCES app_user (id),
    CONSTRAINT research_observation_accepted_by_fk FOREIGN KEY (accepted_by)
        REFERENCES app_user (id),
    CONSTRAINT research_observation_rejected_by_fk FOREIGN KEY (rejected_by)
        REFERENCES app_user (id),
    CONSTRAINT research_observation_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_observation_supersedes_fk FOREIGN KEY (tenant_id, supersedes_id)
        REFERENCES research_observation (tenant_id, id),
    CONSTRAINT research_observation_superseded_by_fk FOREIGN KEY (tenant_id, superseded_by)
        REFERENCES research_observation (tenant_id, id),
    CONSTRAINT research_observation_supersede_approval_fk FOREIGN KEY (supersede_approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_observation_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_observation_state_check CHECK (
        (state = 'proposed')
        OR (state = 'rejected' AND rejected_by IS NOT NULL AND rejected_at IS NOT NULL)
        OR (state = 'accepted' AND accepted_by IS NOT NULL AND accepted_at IS NOT NULL
            AND approval_id IS NOT NULL)
        OR (state = 'superseded' AND accepted_by IS NOT NULL AND accepted_at IS NOT NULL
            AND approval_id IS NOT NULL AND superseded_by IS NOT NULL
            AND superseded_at IS NOT NULL AND supersede_approval_id IS NOT NULL)
    ),
    CONSTRAINT research_observation_supersedes_not_self CHECK (
        supersedes_id IS NULL OR supersedes_id <> id
    )
);
CREATE INDEX research_observation_state_idx
    ON research_observation (tenant_id, state, created_at DESC, id DESC);
CREATE INDEX research_observation_protocol_idx
    ON research_observation (tenant_id, protocol_version_id)
    WHERE protocol_version_id IS NOT NULL;
CREATE INDEX research_observation_evidence_idx
    ON research_observation (tenant_id, evidence_id);

ALTER TABLE research_observation ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_observation FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_observation FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_claim — a typed assertion ───────────────────────────────────────────────────
CREATE TABLE research_claim (
    id                    uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id             uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_version_id   uuid,
    kind                  text NOT NULL
                          CHECK (kind IN ('finding', 'recommendation', 'interpretation',
                                          'mapping', 'hypothesis')),
    statement             text NOT NULL CHECK (btrim(statement) <> ''),
    assertion_basis       text NOT NULL DEFAULT 'evidence'
                          CHECK (assertion_basis IN ('evidence', 'expert_assertion')),
    basis_text            text NOT NULL DEFAULT '',
    interpretation_state  text CHECK (interpretation_state IS NULL OR interpretation_state IN
                                      ('machine_proposed', 'non_authoritative_summary',
                                       'authoritative')),
    content_hash          text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    state                 text NOT NULL DEFAULT 'proposed'
                          CONSTRAINT research_observation_state_vocab_check
                          CHECK (state IN ('proposed', 'accepted', 'rejected', 'superseded')),
    proposed_by           uuid,
    proposed_by_kind      text NOT NULL DEFAULT 'user'
                          CHECK (proposed_by_kind IN ('user', 'agent', 'service')),
    accepted_by           uuid,
    accepted_at           timestamptz,
    approval_id           uuid,
    rejected_by           uuid,
    rejected_at           timestamptz,
    rejection_reason      text NOT NULL DEFAULT '',
    supersedes_id         uuid,
    superseded_by         uuid,
    superseded_at         timestamptz,
    supersede_approval_id uuid,
    meta                  jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    version               bigint NOT NULL DEFAULT 1,
    created_at            timestamptz NOT NULL DEFAULT now(),
    updated_at            timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_claim_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_claim_protocol_version_fk FOREIGN KEY (tenant_id, protocol_version_id)
        REFERENCES research_protocol_version (tenant_id, id),
    CONSTRAINT research_claim_proposed_by_fk FOREIGN KEY (proposed_by) REFERENCES app_user (id),
    CONSTRAINT research_claim_accepted_by_fk FOREIGN KEY (accepted_by) REFERENCES app_user (id),
    CONSTRAINT research_claim_rejected_by_fk FOREIGN KEY (rejected_by) REFERENCES app_user (id),
    CONSTRAINT research_claim_approval_fk FOREIGN KEY (approval_id) REFERENCES approval (id),
    CONSTRAINT research_claim_supersedes_fk FOREIGN KEY (tenant_id, supersedes_id)
        REFERENCES research_claim (tenant_id, id),
    CONSTRAINT research_claim_superseded_by_fk FOREIGN KEY (tenant_id, superseded_by)
        REFERENCES research_claim (tenant_id, id),
    CONSTRAINT research_claim_supersede_approval_fk FOREIGN KEY (supersede_approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_claim_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_claim_basis_check CHECK (
        assertion_basis = 'evidence' OR btrim(basis_text) <> ''
    ),
    CONSTRAINT research_claim_interpretation_kind_check CHECK (
        kind <> 'interpretation' OR interpretation_state IS NOT NULL
    ),
    CONSTRAINT research_claim_state_check CHECK (
        (state = 'proposed')
        OR (state = 'rejected' AND rejected_by IS NOT NULL AND rejected_at IS NOT NULL)
        OR (state = 'accepted' AND accepted_by IS NOT NULL AND accepted_at IS NOT NULL
            AND approval_id IS NOT NULL)
        OR (state = 'superseded' AND accepted_by IS NOT NULL AND accepted_at IS NOT NULL
            AND approval_id IS NOT NULL AND superseded_by IS NOT NULL
            AND superseded_at IS NOT NULL AND supersede_approval_id IS NOT NULL)
    ),
    CONSTRAINT research_claim_supersedes_not_self CHECK (
        supersedes_id IS NULL OR supersedes_id <> id
    )
);
CREATE INDEX research_claim_state_idx
    ON research_claim (tenant_id, state, created_at DESC, id DESC);
CREATE INDEX research_claim_protocol_idx
    ON research_claim (tenant_id, protocol_version_id) WHERE protocol_version_id IS NOT NULL;
CREATE INDEX research_claim_kind_idx ON research_claim (tenant_id, kind, created_at DESC, id DESC);

ALTER TABLE research_claim ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_claim FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_claim FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_claim_evidence — the claim -> evidence link ─────────────────────────────────
CREATE TABLE research_claim_evidence (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    claim_id    uuid NOT NULL,
    evidence_id uuid NOT NULL,
    relation    text NOT NULL DEFAULT 'supports'
                CHECK (relation IN ('supports', 'refutes', 'context')),
    note        text NOT NULL DEFAULT '',
    created_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_claim_evidence_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_claim_evidence_claim_fk FOREIGN KEY (tenant_id, claim_id)
        REFERENCES research_claim (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_claim_evidence_evidence_fk FOREIGN KEY (tenant_id, evidence_id)
        REFERENCES research_evidence (tenant_id, id),
    CONSTRAINT research_claim_evidence_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_claim_evidence_unique UNIQUE (tenant_id, claim_id, evidence_id, relation),
    CONSTRAINT research_claim_evidence_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_claim_evidence_claim_idx
    ON research_claim_evidence (tenant_id, claim_id, created_at, id);
CREATE INDEX research_claim_evidence_evidence_idx
    ON research_claim_evidence (tenant_id, evidence_id);

ALTER TABLE research_claim_evidence ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_claim_evidence FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_claim_evidence FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── observation immutability: content is frozen; only the legal transitions move ─────────
CREATE FUNCTION refuse_research_observation_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.evidence_id, NEW.subject, NEW.field,
        NEW.value, NEW.content_hash, NEW.proposed_by, NEW.proposed_by_kind, NEW.supersedes_id,
        NEW.meta, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.evidence_id, OLD.subject, OLD.field,
        OLD.value, OLD.content_hash, OLD.proposed_by, OLD.proposed_by_kind, OLD.supersedes_id,
        OLD.meta, OLD.created_at)
    THEN
        RAISE EXCEPTION
            'research observation % content is immutable: a correction is a superseding observation',
            OLD.id
            USING ERRCODE = '23514',
                  HINT = 'accepted rows are append-only; propose a new observation and supersede this one';
    END IF;
    IF NOT (
        (OLD.state = 'proposed' AND NEW.state IN ('proposed', 'accepted', 'rejected'))
        OR (OLD.state = 'accepted' AND NEW.state IN ('accepted', 'superseded'))
        OR (OLD.state IN ('rejected', 'superseded') AND NEW.state = OLD.state)
    ) THEN
        RAISE EXCEPTION 'research observation % cannot move from % to %',
            OLD.id, OLD.state, NEW.state
            USING ERRCODE = '23514',
                  HINT = 'proposed -> accepted | rejected; accepted -> superseded';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_observation_immutable
    BEFORE UPDATE ON research_observation
    FOR EACH ROW EXECUTE FUNCTION refuse_research_observation_rewrite();

-- ── claim immutability: content is frozen; only the legal transitions move ───────────────
CREATE FUNCTION refuse_research_claim_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF (NEW.tenant_id, NEW.protocol_version_id, NEW.kind, NEW.statement, NEW.assertion_basis,
        NEW.basis_text, NEW.interpretation_state, NEW.content_hash, NEW.proposed_by,
        NEW.proposed_by_kind, NEW.supersedes_id, NEW.meta, NEW.created_at)
       IS DISTINCT FROM
       (OLD.tenant_id, OLD.protocol_version_id, OLD.kind, OLD.statement, OLD.assertion_basis,
        OLD.basis_text, OLD.interpretation_state, OLD.content_hash, OLD.proposed_by,
        OLD.proposed_by_kind, OLD.supersedes_id, OLD.meta, OLD.created_at)
    THEN
        RAISE EXCEPTION
            'research claim % content is immutable: a correction is a superseding claim',
            OLD.id
            USING ERRCODE = '23514',
                  HINT = 'accepted rows are append-only; propose a new claim and supersede this one';
    END IF;
    IF NOT (
        (OLD.state = 'proposed' AND NEW.state IN ('proposed', 'accepted', 'rejected'))
        OR (OLD.state = 'accepted' AND NEW.state IN ('accepted', 'superseded'))
        OR (OLD.state IN ('rejected', 'superseded') AND NEW.state = OLD.state)
    ) THEN
        RAISE EXCEPTION 'research claim % cannot move from % to %', OLD.id, OLD.state, NEW.state
            USING ERRCODE = '23514',
                  HINT = 'proposed -> accepted | rejected; accepted -> superseded';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_claim_immutable
    BEFORE UPDATE ON research_claim
    FOR EACH ROW EXECUTE FUNCTION refuse_research_claim_rewrite();

-- ── claim evidence freeze: links attach to a proposed claim only ─────────────────────────
CREATE FUNCTION refuse_claim_evidence_on_settled_claim() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    claim_state text;
BEGIN
    SELECT state INTO claim_state
      FROM research_claim
     WHERE tenant_id = NEW.tenant_id AND id = NEW.claim_id;
    IF claim_state IS DISTINCT FROM 'proposed' THEN
        RAISE EXCEPTION
            'research claim % is % and its evidence set is frozen: a correction is a superseding claim',
            NEW.claim_id, COALESCE(claim_state, 'missing')
            USING ERRCODE = '23514',
                  HINT = 'evidence links attach to a proposed claim only';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_claim_evidence_frozen
    BEFORE INSERT ON research_claim_evidence
    FOR EACH ROW EXECUTE FUNCTION refuse_claim_evidence_on_settled_claim();
