-- 0349_lead_erasure.sql — erase one website prospect's personal data on request (#4773).
--
-- Four tables. None of them holds a name, an address or a message:
--   * `lead_erasure`             the receipt: one row per approved erasure.
--   * `lead_erasure_item`        the exact plan a second person approved: which row in which place
--                                is erased or kept, as ids only.
--   * `lead_erasure_followup`    what a database transaction cannot do itself (files, the copy in
--                                the knowledge service, stream entries, the receipt copy).
--   * `erased_address_fingerprint` a keyed fingerprint of an erased address, so that the person is
--                                not contacted again. It cannot be read back or guessed without the
--                                service's own key, which is never in the database.
--
-- `scripts/grants-runtime.sql` keeps twelve tables with prospect data closed to changes by the
-- application's role. `lead_erasure_apply_locked` is the one exception. It takes one erasure id and
-- replaces a fixed list of columns with neutral values, only in the rows of that erasure's plan,
-- only when a second person approved exactly that plan, only once and only in the caller's tenant.
-- The application's role gets no right to change those tables itself.
--
-- Expand-only: new tables, one new function, and one more permitted case in the discovery record's
-- append-only trigger. RLS is ENABLE + FORCE on `app_current_tenant()` (the 0156 pattern).

CREATE TABLE lead_erasure (
    id           uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    subject_id   uuid NOT NULL,
    plan_code    text NOT NULL CHECK (plan_code ~ '^[0-9a-f]{64}$'),
    approval_id  uuid NOT NULL,
    executed_by  uuid NOT NULL,
    erased       jsonb NOT NULL CHECK (jsonb_typeof(erased) = 'object'),
    kept         jsonb NOT NULL CHECK (jsonb_typeof(kept) = 'object'),
    created_at   timestamptz NOT NULL DEFAULT now(),
    applied_at   timestamptz,
    CONSTRAINT lead_erasure_tenant_fk
        FOREIGN KEY (tenant_id) REFERENCES tenant (id) ON DELETE CASCADE,
    CONSTRAINT lead_erasure_approval_fk
        FOREIGN KEY (tenant_id, approval_id) REFERENCES approval (tenant_id, id),
    CONSTRAINT lead_erasure_approval_once UNIQUE (tenant_id, approval_id),
    CONSTRAINT lead_erasure_plan_once UNIQUE (tenant_id, plan_code),
    CONSTRAINT lead_erasure_tenant_id_key UNIQUE (tenant_id, id)
);

CREATE TABLE lead_erasure_item (
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    erasure_id  uuid NOT NULL,
    place       text NOT NULL CHECK (place ~ '^[a-z][a-z_]{1,62}$'),
    row_id      uuid NOT NULL,
    outcome     text NOT NULL CHECK (outcome IN ('erase', 'keep')),
    PRIMARY KEY (erasure_id, place, row_id),
    CONSTRAINT lead_erasure_item_erasure_fk
        FOREIGN KEY (tenant_id, erasure_id) REFERENCES lead_erasure (tenant_id, id) ON DELETE CASCADE
);

CREATE INDEX lead_erasure_item_row_idx ON lead_erasure_item (tenant_id, place, row_id);

CREATE TABLE lead_erasure_followup (
    id          uuid PRIMARY KEY DEFAULT uuidv7(),
    tenant_id   uuid NOT NULL DEFAULT app_current_tenant(),
    erasure_id  uuid NOT NULL,
    kind        text NOT NULL CHECK (kind IN
                    ('file', 'knowledge', 'knowledge_document', 'event_stream', 'receipt_copy')),
    ref         text NOT NULL CHECK (btrim(ref) <> ''),
    state       text NOT NULL DEFAULT 'open' CHECK (state IN ('open', 'done')),
    done_at     timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CONSTRAINT lead_erasure_followup_erasure_fk
        FOREIGN KEY (tenant_id, erasure_id) REFERENCES lead_erasure (tenant_id, id) ON DELETE CASCADE,
    CONSTRAINT lead_erasure_followup_once UNIQUE (erasure_id, kind, ref),
    CONSTRAINT lead_erasure_followup_done_check CHECK ((state = 'done') = (done_at IS NOT NULL))
);

CREATE TABLE erased_address_fingerprint (
    tenant_id    uuid NOT NULL DEFAULT app_current_tenant(),
    fingerprint  text NOT NULL CHECK (fingerprint ~ '^[0-9a-f]{64}$'),
    key_id       text NOT NULL CHECK (key_id ~ '^[0-9a-f]{16}$'),
    erasure_id   uuid NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (tenant_id, fingerprint),
    CONSTRAINT erased_address_fingerprint_erasure_fk
        FOREIGN KEY (tenant_id, erasure_id) REFERENCES lead_erasure (tenant_id, id) ON DELETE CASCADE
);

ALTER TABLE lead_erasure ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_erasure FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_erasure FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE lead_erasure_item ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_erasure_item FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_erasure_item FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE lead_erasure_followup ENABLE ROW LEVEL SECURITY;
ALTER TABLE lead_erasure_followup FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON lead_erasure_followup FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

ALTER TABLE erased_address_fingerprint ENABLE ROW LEVEL SECURITY;
ALTER TABLE erased_address_fingerprint FORCE ROW LEVEL SECURITY;
CREATE POLICY tenant_isolation ON erased_address_fingerprint FOR ALL
    USING (tenant_id = app_current_tenant())
    WITH CHECK (tenant_id = app_current_tenant());

-- The one permitted update: an approved erasure that is being applied takes a person's entry out of
-- the payload of a discovery record its plan names. Every other column must stay as it was.
CREATE OR REPLACE FUNCTION refuse_discovery_record_rewrite() RETURNS trigger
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
    IF TG_OP = 'UPDATE'
       AND current_user = 'conveyor_migrate'
       AND to_jsonb(NEW) - 'payload' = to_jsonb(OLD) - 'payload'
       AND EXISTS (
        SELECT 1
          FROM public.lead_erasure_item i
          JOIN public.lead_erasure e ON e.tenant_id = i.tenant_id AND e.id = i.erasure_id
         WHERE i.tenant_id = OLD.tenant_id
           AND i.place = 'discovery_record'
           AND i.row_id = OLD.id
           AND i.outcome = 'erase'
           AND e.applied_at IS NULL
    ) THEN
        RETURN NEW;
    END IF;
    RAISE EXCEPTION 'discovery_record is append-only: update and delete are refused'
        USING ERRCODE = '23514';
END;
$$;

CREATE FUNCTION lead_erasure_apply_locked(p_erasure uuid) RETURNS integer
    LANGUAGE plpgsql
    SECURITY DEFINER
    SET search_path = pg_catalog, public, pg_temp
AS $$
DECLARE
    v_tenant   uuid := public.app_current_tenant();
    v_erasure  public.lead_erasure%ROWTYPE;
    v_code     text;
    v_changed  integer;
    v_total    integer := 0;
BEGIN
    SELECT * INTO v_erasure
      FROM public.lead_erasure e
     WHERE e.id = p_erasure AND e.tenant_id = v_tenant AND e.applied_at IS NULL
       FOR UPDATE;
    IF NOT FOUND THEN
        RAISE EXCEPTION 'no open erasure with this id in this tenant' USING ERRCODE = '42501';
    END IF;

    -- The plan is what the second person approved: the code is computed again from the rows.
    SELECT encode(sha256(convert_to(
               string_agg(i.place || ':' || i.row_id::text || ':' || i.outcome, E'\n'
                          ORDER BY i.place COLLATE "C", i.row_id::text COLLATE "C"), 'UTF8')), 'hex')
      INTO v_code
      FROM public.lead_erasure_item i
     WHERE i.tenant_id = v_tenant AND i.erasure_id = p_erasure;
    IF v_code IS DISTINCT FROM v_erasure.plan_code THEN
        RAISE EXCEPTION 'the rows of this erasure are not its plan' USING ERRCODE = '42501';
    END IF;

    -- An account operated by an agent or a test is never a person, whatever app_user.kind says
    -- (#4616/#4717, seed/agent_operated_accounts.json). The action layer reads the embedded
    -- registration; the three ids below are the same rows. When that registration grows, a
    -- follow-up migration mirrors it here, and the executor is held to the same rule.
    IF v_erasure.executed_by IN (
        '01a1e8a7-8b23-76a9-9114-aafb95f7a545',
        '01a1e607-17d9-77d3-98d3-a43a87c4633d',
        '01a1cf1e-09dd-7580-99cc-de395f3e86cc'
    ) THEN
        RAISE EXCEPTION 'the executor is an agent-operated account' USING ERRCODE = '42501';
    END IF;

    IF NOT EXISTS (
        SELECT 1
          FROM public.approval a
          JOIN public.approval_decision d ON d.tenant_id = a.tenant_id AND d.approval_id = a.id
          JOIN public.app_user u ON u.id = d.approver_id
              AND u.kind = 'human' AND u.status = 'active'
              AND u.id NOT IN (
                  '01a1e8a7-8b23-76a9-9114-aafb95f7a545',
                  '01a1e607-17d9-77d3-98d3-a43a87c4633d',
                  '01a1cf1e-09dd-7580-99cc-de395f3e86cc'
              )
         WHERE a.tenant_id = v_tenant
           AND a.id = v_erasure.approval_id
           AND a.status = 'approved'
           AND a.gate = 'lead.erase'
           AND a.meta->>'target' = 'lead-erasure/' || v_erasure.plan_code
           AND d.decision = 'approve'
           AND d.decided_by_kind = 'human'
           AND d.via->>'channel' = 'web'
           AND NOT d.via ?| ARRAY['automated', 'delegation_ref', 'sole_holder_waiver']
           AND d.approver_id <> v_erasure.executed_by
           AND d.approver_id <> a.requested_by
    ) THEN
        RAISE EXCEPTION 'no second person approved this plan' USING ERRCODE = '42501';
    END IF;

    UPDATE public.lead_capture t
       SET address = 'erased', content_sha256 = NULL
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'lead_capture' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.lead_qualification t
       SET address = 'erased',
           criteria = CASE jsonb_typeof(t.criteria) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END,
           evidence = CASE jsonb_typeof(t.evidence) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'lead_qualification' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.lead_handover t
       SET address = 'erased', note = NULL,
           criteria = CASE jsonb_typeof(t.criteria) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END,
           evidence = CASE jsonb_typeof(t.evidence) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'lead_handover' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.contact_company_link t
       SET role_title = NULL
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'contact_company_link' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.contact_card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.sdr_qualification t
       SET criteria = CASE jsonb_typeof(t.criteria) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END,
           evidence = CASE jsonb_typeof(t.evidence) WHEN 'array' THEN '[]'::jsonb ELSE '{}'::jsonb END
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'sdr_qualification' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.sdr_handover t
       SET note = NULL
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'sdr_handover' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'card' AND c.row_id = t.card_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    -- The transcript of a conversation that is erased by the same plan. The hash of the content
    -- goes too; a random value keeps the row's shape.
    UPDATE public.sdr_conversation_export t
       SET payload = '{}'::jsonb,
           content_hash = encode(sha256(convert_to(gen_random_uuid()::text, 'UTF8')), 'hex')
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'sdr_conversation_export' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'conversation' AND c.row_id = t.conversation_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.demand_sequence_step_execution t
       SET detail = NULL
      FROM public.lead_erasure_item i, public.lead_erasure_item c
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'demand_sequence_step_execution' AND i.row_id = t.id
       AND c.erasure_id = p_erasure AND c.place = 'demand_sequence_enrollment'
       AND c.row_id = t.enrollment_id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.email_send t
       SET to_address = 'erased', subject = 'Erased', body_text = '', body_html = NULL,
           provider_message_id = NULL, metadata = '{}'::jsonb
      FROM public.lead_erasure_item i
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'email_send' AND i.row_id = t.id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.tool_call t
       SET input = NULL, error_message = NULL, resume_token = NULL
      FROM public.lead_erasure_item i
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'tool_call' AND i.row_id = t.id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    -- Only the entries of the cards in the plan leave a discovery record; others stay.
    UPDATE public.discovery_record t
       SET payload = jsonb_set(t.payload, '{contacts}', coalesce((
               SELECT jsonb_agg(entry.value ORDER BY entry.ordinality)
                 FROM jsonb_array_elements(t.payload->'contacts') WITH ORDINALITY AS entry
                WHERE NOT EXISTS (
                    SELECT 1 FROM public.lead_erasure_item c
                     WHERE c.erasure_id = p_erasure AND c.place = 'card'
                       AND c.row_id::text = entry.value->>'card_id')
           ), '[]'::jsonb))
      FROM public.lead_erasure_item i
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'discovery_record' AND i.row_id = t.id
       AND jsonb_typeof(t.payload->'contacts') = 'array';
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    DELETE FROM public.email_suppression t
     USING public.lead_erasure_item i
     WHERE t.tenant_id = v_tenant AND i.erasure_id = p_erasure AND i.outcome = 'erase'
       AND i.place = 'email_suppression' AND i.row_id = t.id;
    GET DIAGNOSTICS v_changed = ROW_COUNT; v_total := v_total + v_changed;

    UPDATE public.lead_erasure SET applied_at = now() WHERE id = p_erasure AND tenant_id = v_tenant;
    RETURN v_total;
END;
$$;

ALTER FUNCTION lead_erasure_apply_locked(uuid) OWNER TO conveyor_migrate;
REVOKE ALL ON FUNCTION lead_erasure_apply_locked(uuid) FROM PUBLIC;
GRANT EXECUTE ON FUNCTION lead_erasure_apply_locked(uuid) TO conveyor_runtime;
