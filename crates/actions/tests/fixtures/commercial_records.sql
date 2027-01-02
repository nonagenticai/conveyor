-- What an accepted offer leaves behind for the opportunity of one prospect's card (#4773). These
-- records stay when the prospect is erased. Run after `erasable_prospect.sql`.
DO $$
DECLARE
    t      uuid := '{tenant}';
    c      uuid := '{card}';
    u      uuid := '{user}';
    mark   text := '{mark}';
    mail   text := '{mark}@example.test';
    say    text := 'Offer for {mark}';
    hash   text := repeat('cd', 32);
    other  uuid := gen_random_uuid();
    doc    uuid := gen_random_uuid();
    prop   uuid := gen_random_uuid();
    con    uuid := gen_random_uuid();
    quote  uuid := gen_random_uuid();
    party  uuid := gen_random_uuid();
    deal_  uuid := gen_random_uuid();
    yes    uuid := gen_random_uuid();
    sales  uuid;
BEGIN
    SET LOCAL session_replication_role = replica;
    SELECT o.id INTO STRICT sales FROM opportunity o JOIN lead l ON l.id = o.lead_id
     WHERE o.tenant_id = t AND l.card_id = c;
    INSERT INTO document (id, tenant_id, title, body, card_id) VALUES (doc, t, say, say, c);
    INSERT INTO sales_proposal (id, tenant_id, title, document_id, opportunity_id, sent_at, sent_to)
        VALUES (prop, t, say, doc, sales, now(), mail);
    INSERT INTO sales_contract (id, tenant_id, title, document_id, proposal_id, opportunity_id, sent_at, sent_to)
        VALUES (con, t, say, doc, prop, sales, now(), mail);
    INSERT INTO sales_quote (id, tenant_id, title, pricing_basis_id, basis_document_id, basis_document_version,
                             proposal_id, opportunity_id, currency, subtotal_cents, total_cents, line_count,
                             content_hash)
        VALUES (quote, t, say, other, doc, 1, prop, sales, 'EUR', 1000, 1000, 1, hash);
    INSERT INTO sales_quote_line (tenant_id, quote_id, position, description, quantity, unit_amount_cents,
                                  line_total_cents)
        VALUES (t, quote, 1, say, 1, 1000, 1000);
    INSERT INTO sales_proposal_line (tenant_id, proposal_id, position, pricing_basis_id, basis_document_id,
                                     basis_document_version, description, quantity, unit_amount_cents,
                                     line_total_cents)
        VALUES (t, prop, 1, other, doc, 1, say, 1, 1000, 1000);
    INSERT INTO sales_proposal_acceptance (tenant_id, proposal_id, proposal_version, document_id, document_version,
                                           approval_id, decision_id, accepted_by, accepted_by_role,
                                           terms_snapshot, content_hash, note)
        VALUES (t, prop, 1, doc, 1, other, other, u, 'admin', say, hash, say);
    INSERT INTO sales_contract_acceptance (id, tenant_id, contract_id, contract_version, document_id,
                                           document_version, approval_id, decision_id, accepted_by,
                                           accepted_by_role, terms_snapshot, content_hash, note)
        VALUES (yes, t, con, 1, doc, 1, other, other, u, 'admin', say, hash, say);
    INSERT INTO erp_party (id, tenant_id, kind, name, contact_name, contact_email)
        VALUES (party, t, 'customer', 'Example Company', mark, mail);
    INSERT INTO erp_contract (id, tenant_id, party_id, title, document_id) VALUES (deal_, t, party, say, doc);
    INSERT INTO erp_invoice (tenant_id, contract_id, direction, amount_minor, currency, sales_contract_acceptance_id)
        VALUES (t, deal_, 'receivable', 1000, 'EUR', yes);
END $$;
