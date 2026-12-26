-- 0248_research_protocol_corpus.sql — R2 of the research capability: the protocol, the
-- corpus and the bibliographic research source (docs/plans/research-capability/README.md §4.3
-- items 1–3; tracking issue #3423).
--
-- A research protocol is a tenant-scoped identity (`research_protocol`) whose content is its
-- versions (`research_protocol_version`). A version is written once with its canonical content
-- hash and never edited; the only in-place transitions are the lifecycle — `draft -> locked ->
-- superseded` — and the lock is an approved `research.protocol.lock` gate (the effect rides
-- `approvals.decide`'s transaction). `scripts/grants-runtime.sql` withdraws UPDATE on the
-- content columns from the runtime role, so the database upholds that. One locked version per
-- protocol (the partial unique index); a later amendment is a new version that, once locked,
-- supersedes the prior locked one.
--
-- A research corpus is a versioned set of source records and document versions
-- (`research_corpus`, `research_corpus_version`, `research_corpus_member`). A version is `open`
-- while members are added and `sealed` once `research.corpus_seal` pins every member's content
-- hash into `member_hashes` and the version's `content_hash`. Sealing is the freeze: the
-- trigger below refuses any change to a sealed version or to a member of a sealed version, so
-- the database — not only the action — upholds "a sealed corpus version refuses member
-- changes"; an amendment is a new version.
--
-- A research source (`research_source`) is the bibliographic identity of a work — DOI/PMID/
-- arXiv/ISBN in `meta`, title, authors, year, kind, rights class, origin — optionally linked
-- to the conveyor `source` row and the immutable `document` whose bytes it names. Its
-- `content_hash` is the canonical hash of the bibliographic record as registered. It is
-- append-only (grants): a correction is a new record.
--
-- Expand-only: six new tenant-scoped tables (ENABLE + FORCE RLS, composite tenant FKs), the
-- `(tenant_id, id)` unique targets `document` and `source` need for the composite member FKs
-- (the 0238/0239 pattern), and two immutability triggers. Forward only: never edit after this
-- slice closes (CONTRACT §2).

-- ── composite-FK unique targets on the reused tables ─────────────────────────────────────
-- The ICP/GTM migrations (0261, 0264, 0265) add document_tenant_id_key earlier when the
-- architecture buildout migrations are present; add each unique target only when absent (the
-- 2026-12-25 merge renumbered this lane after main's 0247-0266).
DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
         WHERE conrelid = 'document'::regclass AND conname = 'document_tenant_id_key'
    ) THEN
        ALTER TABLE document ADD CONSTRAINT document_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
         WHERE conrelid = 'source'::regclass AND conname = 'source_tenant_id_key'
    ) THEN
        ALTER TABLE source ADD CONSTRAINT source_tenant_id_key UNIQUE (tenant_id, id);
    END IF;
END $$;

-- ── research_source — the bibliographic record ───────────────────────────────────────────
CREATE TABLE research_source (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    kind         text NOT NULL
                 CHECK (kind IN ('journal_article', 'book', 'book_chapter', 'report',
                                 'guideline', 'regulation', 'statute', 'standard', 'preprint',
                                 'dataset', 'web_page', 'other')),
    title        text NOT NULL CHECK (btrim(title) <> ''),
    authors      jsonb NOT NULL DEFAULT '[]'::jsonb CHECK (jsonb_typeof(authors) = 'array'),
    year         integer CHECK (year IS NULL OR (year >= 1000 AND year <= 9999)),
    meta         jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    rights       jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(rights) = 'object'),
    origin       jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(origin) = 'object'),
    source_id    uuid,
    document_id  uuid,
    content_hash text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    created_by   uuid,
    created_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_source_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_source_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES source (tenant_id, id),
    CONSTRAINT research_source_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_source_created_by_fk FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT research_source_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_source_kind_idx
    ON research_source (tenant_id, kind, created_at DESC, id DESC);
CREATE INDEX research_source_document_idx
    ON research_source (tenant_id, document_id) WHERE document_id IS NOT NULL;

ALTER TABLE research_source ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_source FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_source FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_protocol — the protocol identity per tenant ─────────────────────────────────
CREATE TABLE research_protocol (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    key         text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_-]{1,63}$'),
    title       text NOT NULL CHECK (btrim(title) <> ''),
    description text NOT NULL DEFAULT '',
    project_id  uuid,
    status      text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    updated_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_protocol_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_protocol_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_protocol_created_by_fk FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT research_protocol_updated_by_fk FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT research_protocol_tenant_key UNIQUE (tenant_id, key),
    CONSTRAINT research_protocol_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_protocol_status_idx ON research_protocol (tenant_id, status, key);
CREATE INDEX research_protocol_project_idx
    ON research_protocol (tenant_id, project_id) WHERE project_id IS NOT NULL;

ALTER TABLE research_protocol ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_protocol FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_protocol FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_protocol_version — one immutable protocol statement per version number ──────
CREATE TABLE research_protocol_version (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    protocol_id  uuid NOT NULL,
    version_no   integer NOT NULL CHECK (version_no >= 1),
    definition   jsonb NOT NULL CHECK (jsonb_typeof(definition) = 'object'),
    content_hash text NOT NULL CHECK (content_hash ~ '^[0-9a-f]{64}$'),
    status       text NOT NULL DEFAULT 'draft'
                 CHECK (status IN ('draft', 'locked', 'superseded')),
    locked_by    uuid,
    locked_at    timestamptz,
    approval_id  uuid,
    created_by   uuid,
    version      bigint NOT NULL DEFAULT 1,
    created_at   timestamptz NOT NULL DEFAULT now(),
    updated_at   timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_protocol_version_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_protocol_version_protocol_fk FOREIGN KEY (tenant_id, protocol_id)
        REFERENCES research_protocol (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_protocol_version_locked_by_fk FOREIGN KEY (locked_by)
        REFERENCES app_user (id),
    CONSTRAINT research_protocol_version_approval_fk FOREIGN KEY (approval_id)
        REFERENCES approval (id),
    CONSTRAINT research_protocol_version_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_protocol_version_number UNIQUE (tenant_id, protocol_id, version_no),
    CONSTRAINT research_protocol_version_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_protocol_version_locked_check CHECK (
        status = 'draft'
        OR (locked_by IS NOT NULL AND locked_at IS NOT NULL AND approval_id IS NOT NULL)
    )
);
-- One locked version per protocol: locking a new version supersedes the prior locked one.
CREATE UNIQUE INDEX research_protocol_version_one_locked
    ON research_protocol_version (tenant_id, protocol_id) WHERE status = 'locked';
CREATE INDEX research_protocol_version_protocol_idx
    ON research_protocol_version (tenant_id, protocol_id, version_no DESC);

ALTER TABLE research_protocol_version ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_protocol_version FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_protocol_version FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_corpus — the corpus identity per tenant ─────────────────────────────────────
CREATE TABLE research_corpus (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    key         text NOT NULL CHECK (key ~ '^[a-z][a-z0-9_-]{1,63}$'),
    title       text NOT NULL CHECK (btrim(title) <> ''),
    description text NOT NULL DEFAULT '',
    project_id  uuid,
    status      text NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'retired')),
    meta        jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    version     bigint NOT NULL DEFAULT 1,
    created_by  uuid,
    updated_by  uuid,
    created_at  timestamptz NOT NULL DEFAULT now(),
    updated_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_corpus_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_project_fk FOREIGN KEY (tenant_id, project_id)
        REFERENCES project (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_created_by_fk FOREIGN KEY (created_by) REFERENCES app_user (id),
    CONSTRAINT research_corpus_updated_by_fk FOREIGN KEY (updated_by) REFERENCES app_user (id),
    CONSTRAINT research_corpus_tenant_key UNIQUE (tenant_id, key),
    CONSTRAINT research_corpus_tenant_id_key UNIQUE (tenant_id, id)
);
CREATE INDEX research_corpus_status_idx ON research_corpus (tenant_id, status, key);
CREATE INDEX research_corpus_project_idx
    ON research_corpus (tenant_id, project_id) WHERE project_id IS NOT NULL;

ALTER TABLE research_corpus ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_corpus FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_corpus FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_corpus_version — an open (amendable) or sealed (frozen) corpus version ──────
CREATE TABLE research_corpus_version (
    id            uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id     uuid NOT NULL DEFAULT app_current_tenant(),
    corpus_id     uuid NOT NULL,
    version_no    integer NOT NULL CHECK (version_no >= 1),
    status        text NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'sealed')),
    member_hashes jsonb NOT NULL DEFAULT '[]'::jsonb
                  CHECK (jsonb_typeof(member_hashes) = 'array'),
    content_hash  text CHECK (content_hash IS NULL OR content_hash ~ '^[0-9a-f]{64}$'),
    sealed_by     uuid,
    sealed_at     timestamptz,
    created_by    uuid,
    version       bigint NOT NULL DEFAULT 1,
    created_at    timestamptz NOT NULL DEFAULT now(),
    updated_at    timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_corpus_version_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_version_corpus_fk FOREIGN KEY (tenant_id, corpus_id)
        REFERENCES research_corpus (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_version_sealed_by_fk FOREIGN KEY (sealed_by)
        REFERENCES app_user (id),
    CONSTRAINT research_corpus_version_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_corpus_version_number UNIQUE (tenant_id, corpus_id, version_no),
    CONSTRAINT research_corpus_version_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_corpus_version_sealed_check CHECK (
        status = 'open'
        OR (sealed_by IS NOT NULL AND sealed_at IS NOT NULL AND content_hash IS NOT NULL)
    ),
    CONSTRAINT research_corpus_version_open_check CHECK (
        status = 'sealed'
        OR (content_hash IS NULL AND jsonb_array_length(member_hashes) = 0)
    )
);
-- At most one open (amendable) version per corpus; sealing opens the door to the next one.
CREATE UNIQUE INDEX research_corpus_version_one_open
    ON research_corpus_version (tenant_id, corpus_id) WHERE status = 'open';
CREATE INDEX research_corpus_version_corpus_idx
    ON research_corpus_version (tenant_id, corpus_id, version_no DESC);

ALTER TABLE research_corpus_version ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_corpus_version FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_corpus_version FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── research_corpus_member — one member of a corpus version ──────────────────────────────
CREATE TABLE research_corpus_member (
    id                 uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id          uuid NOT NULL DEFAULT app_current_tenant(),
    corpus_version_id  uuid NOT NULL,
    ordinal            integer NOT NULL CHECK (ordinal >= 0),
    research_source_id uuid,
    document_id        uuid,
    source_id          uuid,
    content_hash       text CHECK (content_hash IS NULL OR content_hash ~ '^[0-9a-f]{64}$'),
    note               text NOT NULL DEFAULT '',
    meta               jsonb NOT NULL DEFAULT '{}'::jsonb CHECK (jsonb_typeof(meta) = 'object'),
    created_by         uuid,
    created_at         timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT research_corpus_member_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_member_version_fk FOREIGN KEY (tenant_id, corpus_version_id)
        REFERENCES research_corpus_version (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT research_corpus_member_source_record_fk FOREIGN KEY (tenant_id, research_source_id)
        REFERENCES research_source (tenant_id, id),
    CONSTRAINT research_corpus_member_document_fk FOREIGN KEY (tenant_id, document_id)
        REFERENCES document (tenant_id, id),
    CONSTRAINT research_corpus_member_source_fk FOREIGN KEY (tenant_id, source_id)
        REFERENCES source (tenant_id, id),
    CONSTRAINT research_corpus_member_created_by_fk FOREIGN KEY (created_by)
        REFERENCES app_user (id),
    CONSTRAINT research_corpus_member_ordinal UNIQUE (tenant_id, corpus_version_id, ordinal),
    CONSTRAINT research_corpus_member_tenant_id_key UNIQUE (tenant_id, id),
    CONSTRAINT research_corpus_member_target_check CHECK (
        research_source_id IS NOT NULL OR document_id IS NOT NULL OR source_id IS NOT NULL
    )
);
CREATE INDEX research_corpus_member_version_idx
    ON research_corpus_member (tenant_id, corpus_version_id, ordinal);

ALTER TABLE research_corpus_member ENABLE ROW LEVEL SECURITY;
ALTER TABLE research_corpus_member FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON research_corpus_member FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── seal immutability: a sealed version and its members are frozen ───────────────────────
-- The grants withdraw DELETE on the version and restrict its UPDATE to the lifecycle/seal
-- columns; the trigger is what stops a second seal from rewriting what the first pinned.
CREATE FUNCTION refuse_sealed_corpus_rewrite() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF OLD.status = 'sealed'
       AND (NEW.status, NEW.tenant_id, NEW.corpus_id, NEW.version_no, NEW.member_hashes,
            NEW.content_hash, NEW.sealed_by, NEW.sealed_at)
           IS DISTINCT FROM
           ('sealed', OLD.tenant_id, OLD.corpus_id, OLD.version_no, OLD.member_hashes,
            OLD.content_hash, OLD.sealed_by, OLD.sealed_at)
    THEN
        RAISE EXCEPTION
            'research corpus version % is sealed and immutable: an amendment is a new version',
            OLD.id
            USING ERRCODE = '23514',
                  HINT = 'a sealed corpus version is frozen; open a new corpus version';
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_corpus_version_sealed_immutable
    BEFORE UPDATE ON research_corpus_version
    FOR EACH ROW EXECUTE FUNCTION refuse_sealed_corpus_rewrite();

CREATE FUNCTION refuse_sealed_corpus_member_change() RETURNS trigger
LANGUAGE plpgsql AS $$
DECLARE
    target_version uuid;
    sealed boolean;
BEGIN
    IF TG_OP = 'DELETE' THEN
        target_version := OLD.corpus_version_id;
    ELSE
        target_version := NEW.corpus_version_id;
    END IF;
    SELECT status = 'sealed' INTO sealed
      FROM research_corpus_version
     WHERE id = target_version;
    IF sealed IS TRUE
       OR (TG_OP = 'UPDATE' AND OLD.corpus_version_id IS DISTINCT FROM NEW.corpus_version_id)
    THEN
        RAISE EXCEPTION
            'research corpus version % is sealed: its members are immutable',
            target_version
            USING ERRCODE = '23514',
                  HINT = 'a sealed corpus version refuses member changes; an amendment is a new version';
    END IF;
    IF TG_OP = 'DELETE' THEN
        RETURN OLD;
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER research_corpus_member_sealed_immutable
    BEFORE INSERT OR UPDATE OR DELETE ON research_corpus_member
    FOR EACH ROW EXECUTE FUNCTION refuse_sealed_corpus_member_change();
