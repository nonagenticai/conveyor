-- 0122_collaboration.sql — T20 U4: the collaboration layer's data store (SPEC_V2 §4.7, §10.3;
-- docs/plans/T20-org-charts-and-chain-of-command.md §4, §6, §8 U4; issue #1169).
--
-- Forward only: never edited after this slice closes (CONTRACT §2).
--
-- Three layers, one rule (§4.7): only an `approval` decides.
--
-- `collaboration_request` is the structured layer. A request names a requester seat and an
-- addressee seat (both NOT NULL), a subject (the artefact a review judges), a verdict and, for a
-- handoff, the card that carries the work — "a handoff is still a card" (SPEC_V2 §6.6 rule 1),
-- enforced by `collaboration_request_handoff_card`. `kind` is a closed set because §4.7
-- enumerates it; `verdict` is open text because §4.7 does not enumerate verdicts (the 0119
-- `decision_class` precedent), and NULL until the addressee answers.
--
-- `message_thread` is the messaging layer's subject anchor. The thread's subject is a **card or
-- an approval** and the CHECK is the schema's whole part of "a thread resolves into a card or an
-- approval, never into a second decision store": there is no subject kind that a decision store
-- could occupy, and no other decision table is writable from here. `position_id` is the seat the
-- thread belongs to.
--
-- `message` (S06) gains the seat-addressing columns: `from_position_id` and `to_position_id`
-- (nullable, so a delivery message carries neither), `intent` (nullable for the same reason,
-- closed set when present) and `thread_id` (nullable: at most one thread per message; fan-out is
-- the `delivery` rows, never multiple memberships). `thread_id` is the sole message→thread link.
-- §10.3's DDL paragraph names no storage for `refs`, and `message.meta` already carries free-form
-- references, so no `refs` column is added. The user sender already exists as `sender_id`, and
-- user-addressed delivery already rides `delivery.recipient_ref`.
--
-- A thread records how it settled: `resolution_kind ∈ card|approval` and `resolution_id` name the
-- work it resolves into — the subject itself when it settles in place — never a decision store,
-- and `resolved_by_position_id`/`resolved_at` name the resolving seat and instant. The
-- status/resolution CHECK keeps the two states in step: `resolved` iff both resolution fields are
-- set. `resolution_id` is polymorphic (a card or an approval), so it has no FK; the store
-- validates it in the tenant.
--
-- A seat is addressable when it has a holder OR a job binding: a bound execution seat has an
-- agent to read the note. Only a seat with neither is vacant (`409 position_vacant`, a store
-- rule — a CHECK cannot read another row).
--
-- Every new table is ENABLE/FORCE ROW LEVEL SECURITY with `tenant_isolation` on
-- `app_current_tenant()` (the 0074/0119/0121 pattern). `message` already carries that policy
-- from 0005.
--
-- The seat FKs are validated in the store as well as by the FK, because an FK bypasses RLS: a
-- caller naming another tenant's seat would otherwise insert a row pointing at it. The addressee
-- vacancy rule (`409 position_vacant`) is a store rule — a CHECK cannot read another table.

CREATE TABLE collaboration_request (
    id               uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id        uuid NOT NULL DEFAULT app_current_tenant(),
    kind             text NOT NULL
                     CHECK (kind IN ('consultation', 'review', 'handoff', 'co_assignment')),
    from_position_id uuid NOT NULL,
    to_position_id   uuid NOT NULL,
    subject_kind     text NOT NULL CHECK (btrim(subject_kind) <> ''),
    subject_id       uuid NOT NULL,
    verdict          text,
    card_id          uuid,
    meta             jsonb NOT NULL DEFAULT '{}'::jsonb,
    version          bigint NOT NULL DEFAULT 1,
    created_at       timestamptz NOT NULL DEFAULT now(),
    updated_at       timestamptz NOT NULL DEFAULT now(),
    -- "A handoff is still a card" (§6.6 rule 1): the request names the card, never a handoff
    -- without one.
    CONSTRAINT collaboration_request_handoff_card
        CHECK (kind <> 'handoff' OR card_id IS NOT NULL),
    CONSTRAINT collaboration_request_verdict_not_blank
        CHECK (verdict IS NULL OR btrim(verdict) <> ''),
    CONSTRAINT collaboration_request_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT collaboration_request_from_fk FOREIGN KEY (from_position_id)
        REFERENCES position (id) ON DELETE RESTRICT,
    CONSTRAINT collaboration_request_to_fk FOREIGN KEY (to_position_id)
        REFERENCES position (id) ON DELETE RESTRICT,
    CONSTRAINT collaboration_request_card_fk FOREIGN KEY (card_id)
        REFERENCES card (id) ON DELETE RESTRICT
);

CREATE INDEX ix_collaboration_request_to ON collaboration_request
    (tenant_id, to_position_id, created_at, id);
CREATE INDEX ix_collaboration_request_from ON collaboration_request
    (tenant_id, from_position_id, created_at, id);
CREATE INDEX ix_collaboration_request_subject ON collaboration_request
    (tenant_id, subject_kind, subject_id);

CREATE TABLE message_thread (
    id                     uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id              uuid NOT NULL DEFAULT app_current_tenant(),
    -- The resolvable work the thread is about. A decision store is not a subject: the closed
    -- set is the schema's half of "resolves into a card or an approval, never a decision".
    subject_kind           text NOT NULL CHECK (subject_kind IN ('card', 'approval')),
    subject_id             uuid NOT NULL,
    position_id            uuid NOT NULL,
    status                 text NOT NULL DEFAULT 'open'
                           CHECK (status IN ('open', 'resolved', 'closed')),
    -- How the thread settled: the card or approval it resolves into (the subject itself when it
    -- settles in place), and the seat/instant that resolved it. Polymorphic, so no FK.
    resolution_kind         text CHECK (resolution_kind IN ('card', 'approval')),
    resolution_id           uuid,
    resolved_by_position_id uuid,
    resolved_at             timestamptz,
    meta                   jsonb NOT NULL DEFAULT '{}'::jsonb,
    version                bigint NOT NULL DEFAULT 1,
    created_at             timestamptz NOT NULL DEFAULT now(),
    updated_at             timestamptz NOT NULL DEFAULT now(),
    -- `resolved` iff a resolution is recorded; `open`/`closed` carry none.
    CONSTRAINT message_thread_resolution
        CHECK ((status = 'resolved') = (resolution_kind IS NOT NULL AND resolution_id IS NOT NULL)),
    CONSTRAINT message_thread_tenant_fk FOREIGN KEY (tenant_id)
        REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT message_thread_position_fk FOREIGN KEY (position_id)
        REFERENCES position (id) ON DELETE CASCADE,
    CONSTRAINT message_thread_resolved_by_fk FOREIGN KEY (resolved_by_position_id)
        REFERENCES position (id) ON DELETE SET NULL
);

CREATE INDEX ix_message_thread_subject ON message_thread
    (tenant_id, subject_kind, subject_id, status);
CREATE INDEX ix_message_thread_position ON message_thread
    (tenant_id, position_id, status, created_at);
-- The resolution's own lookup: "what did this card/approval settle?".
CREATE INDEX ix_message_thread_resolution ON message_thread
    (tenant_id, resolution_kind, resolution_id) WHERE resolution_id IS NOT NULL;

-- ── the message seat-addressing columns (S06's message) ─────────────────────────────────────
ALTER TABLE message
    ADD COLUMN from_position_id uuid,
    ADD COLUMN to_position_id   uuid,
    ADD COLUMN thread_id        uuid,
    ADD COLUMN intent           text
        CHECK (intent IS NULL OR intent IN ('inform', 'ask', 'answer', 'notify')),
    ADD CONSTRAINT message_from_position_fk FOREIGN KEY (from_position_id)
        REFERENCES position (id) ON DELETE SET NULL,
    ADD CONSTRAINT message_to_position_fk FOREIGN KEY (to_position_id)
        REFERENCES position (id) ON DELETE SET NULL,
    -- At most one thread per message; the thread cannot be deleted under a posted note.
    ADD CONSTRAINT message_thread_fk FOREIGN KEY (thread_id)
        REFERENCES message_thread (id) ON DELETE RESTRICT;

-- The addressee's inbox read.
CREATE INDEX ix_message_seat ON message (tenant_id, to_position_id, created_at, id)
    WHERE to_position_id IS NOT NULL;
-- A thread's log read: the notes of one thread in posting order.
CREATE INDEX ix_message_thread_log ON message (tenant_id, thread_id, created_at, id)
    WHERE thread_id IS NOT NULL;

ALTER TABLE collaboration_request ENABLE ROW LEVEL SECURITY;
ALTER TABLE collaboration_request FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON collaboration_request FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE message_thread ENABLE ROW LEVEL SECURITY;
ALTER TABLE message_thread FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON message_thread FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- ── the three queues: one predicate, three reads (SPEC_V2 §4.7, §10.3) ──────────────────────
--
-- The queues are computed, never stored: a table would let the surface disagree with the work.
-- One membership predicate: a card belongs to seat p when `card.assignee_id = p.holder_user_id`
-- OR `card.job_binding_id = p.binding_id`. Its project is `board.project_id`. Its lease is live
-- while `lease_token` is set and `lease_expires_at > now()` (the pair is CHECKed together). Its
-- run is live while `status ∈ queued|running|waiting_approval`, and `uq_run_live` guarantees at
-- most one. `position_queue` is that predicate for one seat; `working_set` adds "leased or live
-- run"; `team_queue` applies it to the `chain_of_command` descendants of a seat and unions the
-- cards on a descendant's project where that seat holds `R` or `A` (`raci_assignment` names a
-- position, so the letter cannot escape the chain). All three exclude `archived_at` cards and
-- `done`/`archive` lists by default. `team_queue` keeps a vacant seat's rows so the row can say
-- why it is there (`vacant`); the store excludes them by default. The views are
-- `security_invoker`, so the caller's RLS on every base table is what they see.
--
-- The store reads apply the ordering (a view has no order of its own): `due_at NULLS LAST,
-- board.position, list.position, card.position, card.id`; `working_set` leads with
-- `lease_expires_at`; `team_queue` leads with `depth`.

-- `card_assignee_lease_idx` (0002) and `uq_run_live` already serve the holder/lease/run half.
CREATE INDEX card_job_binding_live_idx ON card (tenant_id, job_binding_id)
    WHERE job_binding_id IS NOT NULL AND archived_at IS NULL;
CREATE INDEX ix_raci_subject_letter ON raci_assignment
    (tenant_id, subject_kind, subject_id, letter);

CREATE VIEW position_queue
    WITH (security_invoker = true)
AS
SELECT
    p.id               AS root_position_id,
    p.id               AS position_id,
    c.id               AS card_id,
    c.name             AS card_name,
    b.id               AS board_id,
    b.project_id       AS project_id,
    b.position         AS board_position,
    l.id               AS list_id,
    l.kind             AS list_kind,
    l.position         AS list_position,
    c.position         AS card_position,
    c.due_at           AS due_at,
    c.assignee_id      AS assignee_id,
    c.job_binding_id   AS job_binding_id,
    c.lease_expires_at AS lease_expires_at,
    (c.lease_token IS NOT NULL AND c.lease_expires_at > now()) AS leased,
    r.id               AS run_id,
    r.status           AS run_status,
    r.started_at       AS run_started_at,
    NULL::text         AS raci_letter,
    (p.holder_user_id IS NULL AND p.binding_id IS NULL) AS vacant,
    0                  AS depth
  FROM position p
  JOIN card c
    ON c.tenant_id = p.tenant_id
   AND (c.assignee_id = p.holder_user_id OR c.job_binding_id = p.binding_id)
  JOIN board b
    ON b.tenant_id = c.tenant_id
   AND b.id = c.board_id
  JOIN list l
    ON l.tenant_id = c.tenant_id
   AND l.id = c.list_id
  LEFT JOIN run r
    ON r.tenant_id = c.tenant_id
   AND r.card_id = c.id
   AND r.status IN ('queued', 'running', 'waiting_approval')
 WHERE p.tenant_id = app_current_tenant()
   AND c.archived_at IS NULL
   AND l.kind NOT IN ('done', 'archive');

CREATE VIEW working_set
    WITH (security_invoker = true)
AS
SELECT *
  FROM position_queue
 WHERE leased OR run_id IS NOT NULL;

CREATE VIEW team_queue
    WITH (security_invoker = true)
AS
WITH team AS (
    SELECT c.position_id AS seat_id,
           c.ancestor_id AS root_position_id,
           c.depth       AS depth
      FROM chain_of_command c
)
SELECT
    t.root_position_id AS root_position_id,
    p.id               AS position_id,
    c.id               AS card_id,
    c.name             AS card_name,
    b.id               AS board_id,
    b.project_id       AS project_id,
    b.position         AS board_position,
    l.id               AS list_id,
    l.kind             AS list_kind,
    l.position         AS list_position,
    c.position         AS card_position,
    c.due_at           AS due_at,
    c.assignee_id      AS assignee_id,
    c.job_binding_id   AS job_binding_id,
    c.lease_expires_at AS lease_expires_at,
    (c.lease_token IS NOT NULL AND c.lease_expires_at > now()) AS leased,
    r.id               AS run_id,
    r.status           AS run_status,
    r.started_at       AS run_started_at,
    NULL::text         AS raci_letter,
    (p.holder_user_id IS NULL AND p.binding_id IS NULL) AS vacant,
    t.depth            AS depth
  FROM team t
  JOIN position p
    ON p.tenant_id = app_current_tenant()
   AND p.id = t.seat_id
  JOIN card c
    ON c.tenant_id = p.tenant_id
   AND (c.assignee_id = p.holder_user_id OR c.job_binding_id = p.binding_id)
  JOIN board b
    ON b.tenant_id = c.tenant_id
   AND b.id = c.board_id
  JOIN list l
    ON l.tenant_id = c.tenant_id
   AND l.id = c.list_id
  LEFT JOIN run r
    ON r.tenant_id = c.tenant_id
   AND r.card_id = c.id
   AND r.status IN ('queued', 'running', 'waiting_approval')
 WHERE c.archived_at IS NULL
   AND l.kind NOT IN ('done', 'archive')
UNION
SELECT
    t.root_position_id AS root_position_id,
    p.id               AS position_id,
    c.id               AS card_id,
    c.name             AS card_name,
    b.id               AS board_id,
    b.project_id       AS project_id,
    b.position         AS board_position,
    l.id               AS list_id,
    l.kind             AS list_kind,
    l.position         AS list_position,
    c.position         AS card_position,
    c.due_at           AS due_at,
    c.assignee_id      AS assignee_id,
    c.job_binding_id   AS job_binding_id,
    c.lease_expires_at AS lease_expires_at,
    (c.lease_token IS NOT NULL AND c.lease_expires_at > now()) AS leased,
    r.id               AS run_id,
    r.status           AS run_status,
    r.started_at       AS run_started_at,
    ra.letter          AS raci_letter,
    (p.holder_user_id IS NULL AND p.binding_id IS NULL) AS vacant,
    t.depth            AS depth
  FROM team t
  JOIN position p
    ON p.tenant_id = app_current_tenant()
   AND p.id = t.seat_id
  JOIN raci_assignment ra
    ON ra.tenant_id = p.tenant_id
   AND ra.position_id = p.id
   AND ra.subject_kind = 'project'
   AND ra.letter IN ('R', 'A')
  JOIN board b
    ON b.tenant_id = ra.tenant_id
   AND b.project_id = ra.subject_id
  JOIN card c
    ON c.tenant_id = b.tenant_id
   AND c.board_id = b.id
  JOIN list l
    ON l.tenant_id = c.tenant_id
   AND l.id = c.list_id
  LEFT JOIN run r
    ON r.tenant_id = c.tenant_id
   AND r.card_id = c.id
   AND r.status IN ('queued', 'running', 'waiting_approval')
 WHERE c.archived_at IS NULL
   AND l.kind NOT IN ('done', 'archive')
   -- The predicate already listed this card for this seat; the overlay adds only the rest.
   -- COALESCE: an unset holder/binding compares NULL, which is "no predicate match", not a
   -- match to suppress — a vacant seat's R/A cards must still surface.
   AND NOT COALESCE(c.assignee_id = p.holder_user_id OR c.job_binding_id = p.binding_id, false);
