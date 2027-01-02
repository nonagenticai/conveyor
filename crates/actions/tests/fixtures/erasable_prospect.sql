-- One row in every store that `lead.erase` touches (erased or kept), for one prospect's card (#4773).
--
-- The word {mark} stands in every free text, and {mark}@example.test is the address. Foreign keys
-- and triggers are off while this runs, so a row needs no campaign, tool or policy around it; the
-- checks stay on.
DO $$
DECLARE
    t      uuid := '{tenant}';
    b      uuid := '{board}';
    l      uuid := '{list}';
    u      uuid := '{user}';
    c      uuid := '{card}';
    mark   text := '{mark}';
    mail   text := '{mark}@example.test';
    say    text := 'Call {mark} on Monday';
    bag    jsonb := jsonb_build_object('note', 'Call {mark} on Monday');
    bags   jsonb := jsonb_build_array(jsonb_build_object('key', 'need', 'evidence', 'Call {mark} on Monday'));
    hash   text := repeat('ab', 32);
    other  uuid := gen_random_uuid();
    lead_  uuid := gen_random_uuid();
    qual   uuid := gen_random_uuid();
    hand   uuid := gen_random_uuid();
    person uuid := gen_random_uuid();
    chat   uuid := gen_random_uuid();
    turn   uuid := gen_random_uuid();
    enrol  uuid := gen_random_uuid();
    sales  uuid := gen_random_uuid();
    deal_c uuid := gen_random_uuid();
    prop   uuid := gen_random_uuid();
    sprop  uuid := gen_random_uuid();
    scon   uuid := gen_random_uuid();
    sdoc   uuid := gen_random_uuid();
    doc    uuid := gen_random_uuid();
    todo   uuid := gen_random_uuid();
    proj   uuid := gen_random_uuid();
    r      uuid := gen_random_uuid();
    note   uuid := gen_random_uuid();
    note2  uuid := gen_random_uuid();
    frame  uuid := gen_random_uuid();
    field  uuid := gen_random_uuid();
    gtm    uuid := gen_random_uuid();
    review uuid := gen_random_uuid();
    sg     uuid := gen_random_uuid();
    job_   uuid := gen_random_uuid();
    rrun   uuid := gen_random_uuid();
BEGIN
    SET LOCAL session_replication_role = replica;

    -- The card.
    UPDATE card SET name = mark, description = say,
                    meta = meta || jsonb_build_object('address', mail, 'phone', mark)
     WHERE id = c;
    INSERT INTO custom_field (id, tenant_id, board_id, name, kind) VALUES (field, t, b, 'email', 'text')
        ON CONFLICT DO NOTHING;
    INSERT INTO custom_field_value (tenant_id, card_id, custom_field_id, content)
        SELECT t, c, f.id, to_jsonb(mail) FROM custom_field f
         WHERE f.tenant_id = t AND f.board_id = b AND f.name = 'email';
    INSERT INTO comment (tenant_id, card_id, author_id, body) VALUES (t, c, u, say);
    INSERT INTO card_ledger (tenant_id, card_id, kind, body, source, verdict, created_by)
        VALUES (t, c, 'fact', say, bag, bag, u);
    INSERT INTO task_list (id, tenant_id, card_id, name) VALUES (todo, t, c, say);
    INSERT INTO task (tenant_id, task_list_id, name, status, blocker) VALUES (t, todo, say, 'blocked', say);
    INSERT INTO work_package_spec (tenant_id, card_id, story_persona, story_action, story_benefit, feature, dor)
        VALUES (t, c, say, say, say, say, bag);
    INSERT INTO work_package_memory (tenant_id, project_id, card_id, kind, source, body, meta)
        VALUES (t, proj, c, 'digest', 'agent', say, bag);

    -- The enquiry and its qualification.
    INSERT INTO lead_held_enquiry (tenant_id, source, reason, address, content, content_sha256)
        VALUES (t, 'site-one', 'address_limit', mail, jsonb_build_object('name', mark, 'message', say), hash);
    INSERT INTO lead_qualification (id, tenant_id, card_id, score, threshold, band, criteria, evidence, address, source)
        VALUES (qual, t, c, 75, 60, 'qualified', bags, bag, mail, 'site-one');
    INSERT INTO lead_handover (id, tenant_id, card_id, qualification_id, score, threshold, band, criteria,
                               evidence, address, source, owner_id, note)
        VALUES (hand, t, c, qual, 75, 60, 'qualified', bags, bag, mail, 'site-one', u, say);
    INSERT INTO lead (id, tenant_id, card_id, name, email, accountable_seat, consent_to_contact,
                      consent_recorded_at, qualification)
        VALUES (lead_, t, c, mark, mail, other, true, now(), bag);
    INSERT INTO contact (id, tenant_id, card_id, name, email, title, owner_id, attributes)
        VALUES (person, t, c, mark, mail, mark, u, bag);
    INSERT INTO contact_company_link (tenant_id, contact_card_id, company_card_id, role_title)
        VALUES (t, c, other, mark);
    INSERT INTO discovery_record (tenant_id, campaign_id, icp_profile_id, board_id, list_id, owner_id, payload)
        VALUES (t, other, other, b, l, u, jsonb_build_object('contacts', jsonb_build_array(
            jsonb_build_object('card_id', c, 'name', mark, 'email', mail),
            jsonb_build_object('card_id', other, 'name', 'Somebody Else', 'email', 'else@example.test'))));

    -- The website chat.
    INSERT INTO conversation (id, tenant_id, title, external_id, external_customer_ref, meta)
        VALUES (chat, t, say, mark, mail, bag);
    INSERT INTO conversation_turn (id, tenant_id, conversation_id, seq, role, body, meta, client_msg_id)
        VALUES (turn, t, chat, 1, 'user', say, bag, mark);
    INSERT INTO sdr_qualification (id, tenant_id, conversation_id, card_id, policy_id, policy_version,
                                   lead_qualification_id, score, threshold, band, criteria, evidence)
        VALUES (other, t, chat, c, other, 1, qual, 75, 60, 'qualified', bags, bag);
    INSERT INTO sdr_handover (tenant_id, conversation_id, card_id, sdr_qualification_id, lead_qualification_id,
                              lead_handover_id, owner_id, policy_id, note)
        VALUES (t, chat, c, other, qual, hand, u, other, say);
    INSERT INTO sdr_conversation_export (tenant_id, conversation_id, content_hash, format, turn_count, payload)
        VALUES (t, chat, hash, 'json', 1, bag);

    -- Mail.
    INSERT INTO demand_sequence_enrollment (id, tenant_id, sequence_id, card_id, email)
        VALUES (enrol, t, other, c, mail);
    INSERT INTO demand_sequence_step_execution (tenant_id, sequence_id, enrollment_id, step_id, step_position,
                                                outcome, outcome_code, detail)
        VALUES (t, other, enrol, other, 1, 'refused', 'recipient_suppressed', say);
    INSERT INTO email_send (tenant_id, sender_id, to_address, subject, body_text, body_html, provider_message_id,
                            metadata)
        VALUES (t, other, mail, say, say, say, mark, bag);
    INSERT INTO email_suppression (tenant_id, address) VALUES (t, mail);

    -- Sales.
    INSERT INTO card (id, tenant_id, board_id, list_id, card_type_id, name, description, meta, position, created_by)
        SELECT deal_c, t, b, l, card_type_id, mark, say, bag, position + 1, created_by FROM card WHERE id = c;
    INSERT INTO opportunity (id, tenant_id, card_id, lead_id, contact_id, owner_id, source, next_action, attributes)
        VALUES (sales, t, deal_c, lead_, person, u, mark, say, bag);
    INSERT INTO deal (tenant_id, opportunity_id, owner_id, note) VALUES (t, sales, u, say);
    INSERT INTO sales_step (tenant_id, opportunity_id, card_id, stage, position, evidence)
        VALUES (t, sales, deal_c, 'demo', 1, bag);
    INSERT INTO sales_transition (tenant_id, card_id, process_id, process_key, step_position, from_list_id,
                                  to_list_id, from_state, to_state, evidence, accountable_seat, actor_id)
        VALUES (t, deal_c, other, 'sales', 1, l, l, 'new', 'qualified', bag, other, u);
    INSERT INTO document (id, tenant_id, title, body, meta, card_id) VALUES (doc, t, say, say, bag, c);
    INSERT INTO document (tenant_id, title, meta, object_key, external_ref, card_id)
        VALUES (t, say, bag, 'tenant/' || t || '/' || doc || '/file', mark, c);
    INSERT INTO revision (tenant_id, entity_type, entity_id, seq, content, content_hash)
        VALUES (t, 'document', doc, 1, bag, hash);
    -- The unsent draft: the schema forces its sent_to to NULL (sent_proposal_sent_shape).
    INSERT INTO sales_proposal (id, tenant_id, title, document_id, opportunity_id)
        VALUES (prop, t, say, doc, sales);
    INSERT INTO sales_contract (tenant_id, title, document_id, opportunity_id)
        VALUES (t, say, doc, sales);
    -- A sent proposal and contract, with a non-null sent_to: kept whole and listed (row 32).
    INSERT INTO document (id, tenant_id, title, body, meta, card_id)
        VALUES (sdoc, t, 'Sent ' || say, 'Sent ' || say, bag, c);
    INSERT INTO sales_proposal (id, tenant_id, title, document_id, opportunity_id, sent_at, sent_to)
        VALUES (sprop, t, 'Sent ' || say, sdoc, sales, now(), mail);
    INSERT INTO sales_contract (id, tenant_id, title, document_id, proposal_id, opportunity_id,
                                sent_at, sent_to)
        VALUES (scon, t, 'Sent ' || say, sdoc, sprop, sales, now(), mail);

    -- Process runs: one on the card, and one of somebody else that listed the person.
    -- The project row exists so the run's foreign key is valid: an erasure updates the run in
    -- its transaction, and PostgreSQL re-checks a foreign key on a row already touched there.
    INSERT INTO portfolio (tenant_id, key, name, status)
        VALUES (t, 'default', 'Default portfolio', 'active')
        ON CONFLICT (tenant_id, key) DO NOTHING;
    INSERT INTO project (id, tenant_id, key, name, portfolio_id)
        VALUES (proj, t, 'fixture-' || proj::text, 'Fixture project',
                (SELECT id FROM portfolio WHERE tenant_id = t AND key = 'default'));
    INSERT INTO run (id, tenant_id, card_id, project_id, status, inputs, error_message)
        VALUES (r, t, c, proj, 'failed', bag, say), (other, t, NULL, proj, 'failed',
                jsonb_build_object('leads', jsonb_build_array(jsonb_build_object('address', mail, 'name', mark))), NULL);
    INSERT INTO run_step (tenant_id, run_id, position, action, status, input, output, error)
        VALUES (t, r, 1, 'lead.qualify', 'failed', bag, bag, say);
    INSERT INTO run_annotation (tenant_id, run_id, body, author_id) VALUES (t, r, say, u);
    INSERT INTO run_nudge (tenant_id, run_id, message, requested_by) VALUES (t, r, say, u);
    INSERT INTO review_item (id, tenant_id, run_id, requested_by, state, dismiss_reason,
                             dismissed_by, dismissed_at)
        VALUES (review, t, r, 'tester', 'dismissed', say, 'tester', now());
    INSERT INTO run_step_gate (id, tenant_id, run_id, position, verdict, reason)
        VALUES (sg, t, r, 1, 'deny', say);
    INSERT INTO gtm_run (id, tenant_id, plan_id, strategy_set_id, programme_id, project_id,
                         procedure_id, procedure_key, run_id, status, error_message, created_by,
                         completed_at)
        VALUES (gtm, t, other, other, other, proj, other, 'gtm.loop', r, 'failed', say, u, now());
    INSERT INTO run_context_manifest (id, tenant_id, run_id) VALUES (frame, t, r);
    INSERT INTO run_context_call (tenant_id, manifest_id, call_index, prompt_ref, prompt_version, prompt_sha256, entries)
        VALUES (t, frame, 1, 'qualify', '1', hash, bags);
    INSERT INTO tool_call (tenant_id, run_id, tool_id, tool_key, toolkit_key, toolkit_version, input_hash, status,
                           latency_ms, error_message, input)
        VALUES (t, r, other, 'mail', 'mail', 1, hash, 'ok', 1, say, bag);
    INSERT INTO decision (tenant_id, kind, card_id, question, answer, meta, rung, actor_kind)
        VALUES (t, 'note', c, say, say, bag, 'human', 'user');

    -- Queues, replies, messages and events.
    INSERT INTO job (id, tenant_id, kind, dedupe_key, status, payload, last_error)
        VALUES (job_, t, 'webhook.deliver', 'deliver:' || c, 'failed',
                jsonb_build_object('body', jsonb_build_object('data', jsonb_build_object('id', c, 'name', mark))), say);
    INSERT INTO runner_run (id, tenant_id, job_id, attempt, image, namespace, job_name,
                            instruction, status, progress, result)
        VALUES (rrun, t, job_, 1, 'image-' || mark, 'ns', 'job-' || mark, bag, 'failed',
                jsonb_build_object('note', say), jsonb_build_object('out', say));
    INSERT INTO runner_artefact (tenant_id, run_id, name, sha256, bytes, content_type, object_key)
        VALUES (t, rrun, mark, hash, 12, 'text/plain', 'tenant/' || t || '/runner/' || rrun);
    INSERT INTO message (id, tenant_id, channel_kind, body, meta)
        VALUES (note, t, 'in_app', say, jsonb_build_object('card_id', c, 'name', mark));
    INSERT INTO delivery (tenant_id, message_id, channel_kind, recipient_ref, last_error)
        VALUES (t, note, 'email', mail, say);
    -- A delivery whose message holds no personal data: only the delivery row carries the
    -- address, so it is the delivery place itself that erases it.
    INSERT INTO message (id, tenant_id, channel_kind, body, meta)
        VALUES (note2, t, 'in_app', 'Notice', '{}'::jsonb);
    INSERT INTO delivery (tenant_id, message_id, channel_kind, recipient_ref, last_error)
        VALUES (t, note2, 'email', mail, say);
    INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id, payload, published_at)
        VALUES (t, 'board:' || b, 'card.updated', 'card', c, jsonb_build_object('name', mark), now());
    INSERT INTO idempotency_key (tenant_id, scope, key, request_hash, status_code, response, expires_at)
        VALUES (t, 'cards.get', mail, hash, 200, jsonb_build_object('id', c, 'name', mark), now() + interval '1 day');
    INSERT INTO async_invocation (id, tenant_id, action, actor_id, input_hash, status, response_status,
                                  response_body, expires_at)
        VALUES (gen_random_uuid(), t, 'cards.get', u, hash, 'done', 200,
                jsonb_build_object('id', c, 'name', mark), now() + interval '1 day');

    -- Somebody else's newsletter issue that goes to the person.
    doc := gen_random_uuid();
    INSERT INTO document (id, tenant_id, title, body, meta)
        VALUES (doc, t, 'March issue', 'Hello', jsonb_build_object('recipients', jsonb_build_array(
            mail, 'else@example.test')));
    INSERT INTO revision (tenant_id, entity_type, entity_id, seq, content, content_hash)
        VALUES (t, 'document', doc, 1,
                jsonb_build_object('recipients', jsonb_build_array(mail, 'else@example.test')), hash);

    -- Records that stay: a decision somebody took, and an old newsletter request id.
    INSERT INTO approval (tenant_id, gate, kind, status, card_id, meta) VALUES (t, 'cards.update', 'action', 'approved', c, bag);
    INSERT INTO audit_event (tenant_id, action, status, request_id) VALUES (t, 'email.send', 'ok', 'newsletter:' || mail);
END $$;
