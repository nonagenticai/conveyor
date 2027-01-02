#![forbid(unsafe_code)]
//! Erase one website prospect's personal data (#4773): what belongs to the person, and the SQL
//! that replaces it.
//!
//! [`PLACES`] is the one list of places. The preview counts from it, the plan hashes it and the
//! erasure runs it, so the three cannot disagree. Every `find` statement takes the same nine
//! parameters ([`Scope`]); every `apply` statement takes the tenant and the ids that were found.
//!
//! The tables that the application may not change are replaced by `lead_erasure_apply_locked`
//! (migration 0349) instead; their places have no `apply` statement here.
//! `tests/lead_erasure_coverage.rs` fails when a text or JSON column of the schema is in neither
//! list nor named as outside.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

use chrono::{DateTime, Utc};
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use crate::scope::begin_scoped;

/// The job that does what a database transaction cannot do.
pub const FINISH_KIND: &str = "lead.erase.finish";
/// The approval gate of an erasure: the name of the action.
pub const GATE: &str = "lead.erase";
/// What replaces a name or a text.
pub const ERASED: &str = "Erased";

/// How a place takes part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Hashed into the plan: a change after the approval refuses the erasure.
    Planned,
    /// Counted only: these rows come and go by themselves (queues, replies, messages, events) or
    /// hang under a planned row.
    Counted,
}

/// One place where a prospect's data is kept.
pub struct Place {
    /// The table, which is also the name in the receipt.
    pub name: &'static str,
    /// Whether the rows are part of the approved plan.
    pub part: Part,
    /// Returns `(id uuid, keep boolean)`; `keep` rows are listed and not changed.
    pub find: &'static str,
    /// Run with `$1` tenant and `$2` the ids to erase.
    pub apply: &'static [&'static str],
}

const fn planned(name: &'static str, find: &'static str, apply: &'static [&'static str]) -> Place {
    Place {
        name,
        part: Part::Planned,
        find,
        apply,
    }
}

const fn counted(name: &'static str, find: &'static str, apply: &'static [&'static str]) -> Place {
    Place {
        name,
        part: Part::Counted,
        find,
        apply,
    }
}

/// The documents of commercial records: of a sent or accepted proposal or contract, a quote, a
/// price, a template or an agreed deal, whoever they belong to. They stay as they are.
macro_rules! commercial_documents {
    () => {
        "
        SELECT p.document_id AS id FROM sales_proposal p
         WHERE p.tenant_id = $1 AND p.sent_at IS NOT NULL
        UNION SELECT c.document_id FROM sales_contract c
         WHERE c.tenant_id = $1 AND c.sent_at IS NOT NULL
        UNION SELECT document_id FROM sales_proposal_acceptance WHERE tenant_id = $1
        UNION SELECT document_id FROM sales_contract_acceptance WHERE tenant_id = $1
        UNION SELECT basis_document_id FROM sales_quote WHERE tenant_id = $1
        UNION SELECT basis_document_id FROM sales_proposal_line WHERE tenant_id = $1
        UNION SELECT document_id FROM pricing_basis WHERE tenant_id = $1
        UNION SELECT document_id FROM sales_document_template WHERE tenant_id = $1
        UNION SELECT document_id FROM erp_contract WHERE tenant_id = $1
        UNION SELECT proposal_document_id FROM deal WHERE tenant_id = $1
        UNION SELECT contract_document_id FROM deal WHERE tenant_id = $1
        UNION SELECT document_id FROM sales_step
         WHERE tenant_id = $1 AND stage = 'contract' AND status IN ('approved', 'completed')"
    };
}

/// Every place, in the order it is erased.
///
/// Parameters of `find`: `$1` tenant, `$2` addresses, `$3` cards, `$4` opportunities, `$5`
/// conversations, `$6` runs, `$7` documents to erase, `$8` LIKE patterns of every id and address,
/// `$9` LIKE patterns of the addresses alone.
pub const PLACES: &[Place] = &[
    // ── the enquiry and the card ────────────────────────────────────────────
    planned(
        "lead_held_enquiry",
        "SELECT id, false FROM lead_held_enquiry
          WHERE tenant_id = $1 AND status = 'held' AND lower(btrim(address)) = ANY($2)",
        &[],
    ),
    planned(
        "card",
        "SELECT id, false FROM card WHERE tenant_id = $1 AND id = ANY($3)",
        &[
            "DELETE FROM custom_field_value WHERE tenant_id = $1 AND card_id = ANY($2)",
            "UPDATE card
                SET name = 'Erased', description = '',
                    meta = CASE WHEN meta ? 'lead_reference'
                                THEN jsonb_build_object('lead_reference', meta->'lead_reference')
                                ELSE '{}'::jsonb END,
                    archived_at = coalesce(archived_at, now()),
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = ANY($2)",
        ],
    ),
    planned(
        "custom_field_value",
        "SELECT md5(card_id::text || custom_field_id::text)::uuid, false
           FROM custom_field_value WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "comment",
        "SELECT id, false FROM comment WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE comment SET body = 'Erased', version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "card_ledger",
        "SELECT id, false FROM card_ledger WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE card_ledger SET body = 'Erased', source = '{}'::jsonb, verdict = NULL
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "task_list",
        "SELECT id, false FROM task_list WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE task_list SET name = 'Erased', version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "task",
        "SELECT t.id, false FROM task t JOIN task_list l ON l.id = t.task_list_id
          WHERE t.tenant_id = $1 AND l.tenant_id = $1 AND l.card_id = ANY($3)",
        &["UPDATE task
              SET name = 'Erased', blocker = CASE WHEN blocker IS NULL THEN NULL ELSE 'Erased' END,
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "work_package_spec",
        "SELECT id, false FROM work_package_spec WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE work_package_spec
              SET story_persona = 'Erased', story_action = 'Erased', story_benefit = 'Erased',
                  feature = 'Erased', dor = '{}'::jsonb, version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "work_package_memory",
        "SELECT id, false FROM work_package_memory WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "lead_capture",
        "SELECT id, false FROM lead_capture WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "lead_qualification",
        "SELECT id, false FROM lead_qualification WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "lead_handover",
        "SELECT id, false FROM lead_handover WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "lead",
        "SELECT id, false FROM lead WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE lead
              SET name = 'Erased', email = NULL, consent_to_contact = false,
                  consent_recorded_at = NULL, qualification = '{}'::jsonb,
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "contact",
        "SELECT id, false FROM contact WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE contact
              SET name = 'Erased', email = NULL, title = NULL, attributes = '{}'::jsonb,
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "contact_company_link",
        "SELECT id, false FROM contact_company_link
          WHERE tenant_id = $1 AND contact_card_id = ANY($3)",
        &[],
    ),
    planned(
        "discovery_record",
        "SELECT r.id, false FROM discovery_record r
          WHERE r.tenant_id = $1 AND jsonb_typeof(r.payload->'contacts') = 'array'
            AND EXISTS (SELECT 1 FROM jsonb_array_elements(r.payload->'contacts') AS entry(value)
                         WHERE entry.value->>'card_id' = ANY(($3::uuid[])::text[]))",
        &[],
    ),
    // ── chat ────────────────────────────────────────────────────────────────
    planned(
        "conversation",
        "SELECT id, false FROM conversation WHERE tenant_id = $1 AND id = ANY($5)",
        &["UPDATE conversation
              SET title = 'Erased', external_id = NULL, external_customer_ref = NULL,
                  meta = '{}'::jsonb, status = 'archived', updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "conversation_turn",
        "SELECT id, false FROM conversation_turn WHERE tenant_id = $1 AND conversation_id = ANY($5)",
        &[
            "UPDATE run_context_call c
                SET entries = '[]'::jsonb, eligible_sources = '[]'::jsonb,
                    eligible_memory = '[]'::jsonb, missing = '[]'::jsonb
               FROM run_context_manifest m
              WHERE c.tenant_id = $1 AND m.tenant_id = $1 AND m.id = c.manifest_id
                AND m.conversation_turn_id = ANY($2)",
            "UPDATE conversation_turn
                SET body = 'Erased', meta = '{}'::jsonb, client_msg_id = NULL,
                    client_turn_id = NULL, request_hash = NULL, updated_at = now()
              WHERE tenant_id = $1 AND id = ANY($2)",
        ],
    ),
    planned(
        "sdr_conversation_export",
        "SELECT id, false FROM sdr_conversation_export
          WHERE tenant_id = $1 AND conversation_id = ANY($5)",
        &[],
    ),
    planned(
        "sdr_qualification",
        "SELECT id, false FROM sdr_qualification WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    planned(
        "sdr_handover",
        "SELECT id, false FROM sdr_handover WHERE tenant_id = $1 AND card_id = ANY($3)",
        &[],
    ),
    // ── mail ────────────────────────────────────────────────────────────────
    planned(
        "demand_sequence_enrollment",
        "SELECT id, false FROM demand_sequence_enrollment
          WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE demand_sequence_enrollment
              SET email = 'erased', state = 'stopped', version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "demand_sequence_step_execution",
        "SELECT x.id, false FROM demand_sequence_step_execution x
           JOIN demand_sequence_enrollment e ON e.tenant_id = x.tenant_id AND e.id = x.enrollment_id
          WHERE x.tenant_id = $1 AND e.card_id = ANY($3)",
        &[],
    ),
    planned(
        "email_send",
        "SELECT id, false FROM email_send
          WHERE tenant_id = $1
            AND (lower(btrim(to_address)) = ANY($2)
                 OR lower(metadata::text) LIKE ANY($8)
                 OR lower(concat_ws(' ', subject, body_text, body_html)) LIKE ANY($9))",
        &[],
    ),
    planned(
        "email_suppression",
        "SELECT id, false FROM email_suppression
          WHERE tenant_id = $1 AND lower(btrim(address)) = ANY($2)",
        &[],
    ),
    // ── sales ───────────────────────────────────────────────────────────────
    planned(
        "opportunity",
        "SELECT id, false FROM opportunity WHERE tenant_id = $1 AND id = ANY($4)",
        &["UPDATE opportunity
              SET next_action = NULL, attributes = '{}'::jsonb, source = 'erased',
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "deal",
        "SELECT id, false FROM deal WHERE tenant_id = $1 AND opportunity_id = ANY($4)",
        &["UPDATE deal SET note = NULL, version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "sales_step",
        "SELECT id, false FROM sales_step WHERE tenant_id = $1 AND opportunity_id = ANY($4)",
        &["UPDATE sales_step SET evidence = '{}'::jsonb, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "sales_transition",
        "SELECT id, false FROM sales_transition WHERE tenant_id = $1 AND card_id = ANY($3)",
        &["UPDATE sales_transition SET evidence = '{}'::jsonb
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    // `sales_proposal_sent_shape` forces `sent_to` NULL while `sent_at` is NULL, so a non-null
    // `sent_to` only ever exists on a sent row, which is kept whole (row 32). The CASE keeps the
    // invariant true if that constraint is ever relaxed.
    planned(
        "sales_proposal",
        "SELECT p.id, p.sent_at IS NOT NULL OR EXISTS (
                    SELECT 1 FROM sales_proposal_acceptance a
                     WHERE a.tenant_id = $1 AND a.proposal_id = p.id)
           FROM sales_proposal p
          WHERE p.tenant_id = $1
            AND (p.opportunity_id = ANY($4) OR lower(btrim(p.sent_to)) = ANY($2))",
        &["UPDATE sales_proposal
              SET title = 'Erased',
                  sent_to = CASE WHEN sent_at IS NULL THEN NULL ELSE sent_to END,
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    planned(
        "sales_contract",
        "SELECT c.id, c.sent_at IS NOT NULL OR EXISTS (
                    SELECT 1 FROM sales_contract_acceptance a
                     WHERE a.tenant_id = $1 AND a.contract_id = c.id)
           FROM sales_contract c
          WHERE c.tenant_id = $1
            AND (c.opportunity_id = ANY($4) OR lower(btrim(c.sent_to)) = ANY($2)
                 OR c.proposal_id IN (SELECT id FROM sales_proposal
                                       WHERE tenant_id = $1 AND opportunity_id = ANY($4)))",
        &["UPDATE sales_contract
              SET title = 'Erased',
                  sent_to = CASE WHEN sent_at IS NULL THEN NULL ELSE sent_to END,
                  version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    // ── documents; the file itself is a later job ───────────────────────────
    planned(
        "document",
        concat!(
            "WITH commercial(id) AS (",
            commercial_documents!(),
            ")
            SELECT id, NOT id = ANY($7) FROM document
             WHERE tenant_id = $1
               AND (id = ANY($7) OR (id IN (SELECT id FROM commercial) AND (
                    card_id = ANY($3)
                    OR lower(concat_ws(' ', title, body, meta::text)) LIKE ANY($9)
                    OR id IN (SELECT document_id FROM sales_proposal
                               WHERE tenant_id = $1 AND (opportunity_id = ANY($4)
                                                         OR lower(btrim(sent_to)) = ANY($2))
                              UNION SELECT document_id FROM sales_contract
                               WHERE tenant_id = $1 AND (opportunity_id = ANY($4)
                                                         OR lower(btrim(sent_to)) = ANY($2))
                              UNION SELECT unnest(ARRAY[proposal_document_id, contract_document_id])
                                FROM deal WHERE tenant_id = $1 AND opportunity_id = ANY($4)))))"
        ),
        &[
            "DELETE FROM revision
              WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = ANY($2)",
            "UPDATE document
                SET title = 'Erased', body = NULL, meta = '{}'::jsonb, external_ref = NULL,
                    content_hash = NULL, publishable = false, status = 'deleted',
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = ANY($2)",
        ],
    ),
    // ── process runs ────────────────────────────────────────────────────────
    planned(
        "run",
        "SELECT id, false FROM run WHERE tenant_id = $1 AND id = ANY($6)",
        &[
            "UPDATE run_step
                SET input = '{}'::jsonb, output = '{}'::jsonb, error = NULL, judge = NULL,
                    pddl_state_before = NULL, pddl_state_after = NULL, updated_at = now()
              WHERE tenant_id = $1 AND run_id = ANY($2)",
            "UPDATE run_context_call c
                SET entries = '[]'::jsonb, eligible_sources = '[]'::jsonb,
                    eligible_memory = '[]'::jsonb, missing = '[]'::jsonb
               FROM run_context_manifest m
              WHERE c.tenant_id = $1 AND m.tenant_id = $1 AND m.id = c.manifest_id
                AND m.run_id = ANY($2)",
            "UPDATE run_annotation
                SET body = 'Erased',
                    dismiss_reason = CASE WHEN dismiss_reason IS NULL THEN NULL ELSE 'Erased' END,
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND run_id = ANY($2)",
            "UPDATE run_nudge SET message = 'Erased' WHERE tenant_id = $1 AND run_id = ANY($2)",
            "UPDATE run_step_gate SET reason = NULL WHERE tenant_id = $1 AND run_id = ANY($2)",
            "UPDATE review_item SET dismiss_reason = 'Erased', updated_at = now()
              WHERE tenant_id = $1 AND run_id = ANY($2) AND dismiss_reason IS NOT NULL",
            "UPDATE gtm_run SET error_message = NULL, updated_at = now()
              WHERE tenant_id = $1 AND run_id = ANY($2) AND error_message IS NOT NULL",
            "UPDATE run
                SET inputs = '{}'::jsonb, error_message = NULL, external_ref = NULL,
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = ANY($2)",
        ],
    ),
    planned(
        "tool_call",
        "SELECT id, false FROM tool_call
          WHERE tenant_id = $1 AND (run_id = ANY($6) OR card_id = ANY($3))",
        &[],
    ),
    planned(
        "decision",
        "SELECT id, false FROM decision
          WHERE tenant_id = $1 AND (run_id = ANY($6) OR card_id = ANY($3))",
        &["UPDATE decision
              SET question = 'Erased', answer = CASE WHEN answer IS NULL THEN NULL ELSE 'Erased' END,
                  meta = '{}'::jsonb, version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    // ── rows that come and go by themselves ─────────────────────────────────
    counted(
        "job",
        "SELECT id, false FROM job
          WHERE tenant_id = $1 AND kind <> 'lead.erase.finish'
            AND lower(concat_ws(' ', payload::text, last_error, dedupe_key)) LIKE ANY($8)",
        // One that started a moment ago stays and makes the erasure busy.
        &["DELETE FROM job WHERE tenant_id = $1 AND id = ANY($2) AND status <> 'running'"],
    ),
    counted(
        "delivery",
        "SELECT id, false FROM delivery
          WHERE tenant_id = $1
            AND lower(concat_ws(' ', recipient_ref, channel_kind, state, last_error)) LIKE ANY($8)",
        &["DELETE FROM delivery WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    counted(
        "message",
        "SELECT id, false FROM message
          WHERE tenant_id = $1 AND lower(concat_ws(' ', body, meta::text)) LIKE ANY($8)",
        &[
            "DELETE FROM delivery WHERE tenant_id = $1 AND message_id = ANY($2)",
            "DELETE FROM message WHERE tenant_id = $1 AND id = ANY($2)",
        ],
    ),
    counted(
        "event",
        "SELECT id, false FROM event
          WHERE tenant_id = $1 AND type <> 'lead.erased'
            AND lower(concat_ws(' ', aggregate_id::text, topic, payload::text)) LIKE ANY($8)",
        &[],
    ),
    counted(
        "idempotency_key",
        "SELECT md5(scope || ':' || key)::uuid, false FROM idempotency_key
          WHERE tenant_id = $1 AND scope NOT IN ('lead.erase', 'lead.erasure_preview')
            AND lower(concat_ws(' ', key, response::text)) LIKE ANY($8)",
        // The row stays, so a repeated request is still not executed a second time. A key with an
        // address in it cannot stay.
        &[
            "DELETE FROM idempotency_key
              WHERE tenant_id = $1 AND md5(scope || ':' || key)::uuid = ANY($2) AND key LIKE '%@%'",
            "UPDATE idempotency_key
                SET response = '{\"erased\": true}'::jsonb, updated_at = now()
              WHERE tenant_id = $1 AND md5(scope || ':' || key)::uuid = ANY($2)",
        ],
    ),
    counted(
        "async_invocation",
        "SELECT id, false FROM async_invocation
          WHERE tenant_id = $1 AND lower(response_body::text) LIKE ANY($8)",
        &["DELETE FROM async_invocation WHERE tenant_id = $1 AND id = ANY($2)"],
    ),
    // ── other people's records that mention the person; see `redact_shared_tx` ──
    counted(
        "shared_document",
        concat!(
            "WITH commercial(id) AS (",
            commercial_documents!(),
            ")
            SELECT id, false FROM document
             WHERE tenant_id = $1 AND NOT id = ANY($7)
               AND lower(concat_ws(' ', title, body, meta::text)) LIKE ANY($9)
               AND NOT EXISTS (SELECT 1 FROM commercial c WHERE c.id = document.id)"
        ),
        &[],
    ),
    counted(
        "shared_revision",
        concat!(
            "WITH commercial(id) AS (",
            commercial_documents!(),
            ")
            SELECT id, false FROM revision
             WHERE tenant_id = $1 AND lower(content::text) LIKE ANY($9)
               AND NOT (entity_type = 'document' AND entity_id = ANY($7))
               AND NOT EXISTS (SELECT 1 FROM commercial c
                                WHERE entity_type = 'document' AND c.id = entity_id)"
        ),
        &[],
    ),
    counted(
        "shared_run_data",
        "SELECT id, false FROM run
          WHERE tenant_id = $1 AND NOT id = ANY($6)
            AND (lower(inputs::text) LIKE ANY($8) OR lower(error_message) LIKE ANY($9))
         UNION SELECT id, false FROM run_step
          WHERE tenant_id = $1 AND NOT run_id = ANY($6)
            AND (lower(concat_ws(' ', input::text, output::text, judge::text,
                                 pddl_state_before::text, pddl_state_after::text)) LIKE ANY($8)
                 OR lower(error) LIKE ANY($9))
         UNION SELECT c.id, false FROM run_context_call c
           JOIN run_context_manifest m ON m.id = c.manifest_id
          WHERE c.tenant_id = $1 AND (m.run_id IS NULL OR NOT m.run_id = ANY($6))
            AND (m.conversation_turn_id IS NULL OR m.conversation_turn_id NOT IN (
                 SELECT id FROM conversation_turn
                  WHERE tenant_id = $1 AND conversation_id = ANY($5)))
            AND lower(concat_ws(' ', c.entries::text, c.eligible_sources::text,
                                c.eligible_memory::text, c.missing::text)) LIKE ANY($8)
         UNION SELECT id, false FROM decision
          WHERE tenant_id = $1 AND (run_id IS NULL OR NOT run_id = ANY($6))
            AND (card_id IS NULL OR NOT card_id = ANY($3))
            AND lower(meta::text) LIKE ANY($8)",
        &[],
    ),
    // ── commercial records and records of decisions: listed, never changed ──
    planned(
        "sales_quote",
        "SELECT id, true FROM sales_quote
          WHERE tenant_id = $1
            AND (opportunity_id = ANY($4)
                 OR proposal_id IN (SELECT id FROM sales_proposal
                                     WHERE tenant_id = $1 AND opportunity_id = ANY($4))
                 OR contract_id IN (SELECT id FROM sales_contract
                                     WHERE tenant_id = $1 AND opportunity_id = ANY($4)))",
        &[],
    ),
    planned(
        "sales_quote_line",
        "SELECT l.id, true FROM sales_quote_line l
           JOIN sales_quote q ON q.tenant_id = l.tenant_id AND q.id = l.quote_id
          WHERE l.tenant_id = $1
            AND (q.opportunity_id = ANY($4)
                 OR q.proposal_id IN (SELECT id FROM sales_proposal
                                       WHERE tenant_id = $1 AND opportunity_id = ANY($4))
                 OR q.contract_id IN (SELECT id FROM sales_contract
                                       WHERE tenant_id = $1 AND opportunity_id = ANY($4)))",
        &[],
    ),
    planned(
        "sales_proposal_line",
        "SELECT l.id, true FROM sales_proposal_line l
           JOIN sales_proposal p ON p.tenant_id = l.tenant_id AND p.id = l.proposal_id
          WHERE l.tenant_id = $1
            AND (p.opportunity_id = ANY($4)
                 OR lower(btrim(p.sent_to)) = ANY($2))",
        &[],
    ),
    planned(
        "sales_proposal_acceptance",
        "SELECT a.id, true FROM sales_proposal_acceptance a
           JOIN sales_proposal p ON p.tenant_id = a.tenant_id AND p.id = a.proposal_id
          WHERE a.tenant_id = $1 AND p.opportunity_id = ANY($4)",
        &[],
    ),
    planned(
        "sales_contract_acceptance",
        "SELECT a.id, true FROM sales_contract_acceptance a
           JOIN sales_contract c ON c.tenant_id = a.tenant_id AND c.id = a.contract_id
          WHERE a.tenant_id = $1 AND c.opportunity_id = ANY($4)",
        &[],
    ),
    planned(
        "erp_party",
        "SELECT id, true FROM erp_party
          WHERE tenant_id = $1 AND (lower(btrim(contact_email)) = ANY($2)
                                    OR lower(extra::text) LIKE ANY($8))",
        &[],
    ),
    planned(
        "erp_contract",
        "SELECT c.id, true FROM erp_contract c
          WHERE c.tenant_id = $1
            AND (lower(c.extra::text) LIKE ANY($8)
                 OR c.document_id IN (SELECT document_id FROM sales_contract
                                       WHERE tenant_id = $1 AND opportunity_id = ANY($4))
                 OR c.party_id IN (SELECT id FROM erp_party
                                    WHERE tenant_id = $1 AND lower(btrim(contact_email)) = ANY($2)))",
        &[],
    ),
    planned(
        "erp_invoice",
        "SELECT i.id, true FROM erp_invoice i
          WHERE i.tenant_id = $1
            AND (lower(i.extra::text) LIKE ANY($8)
                 OR i.sales_contract_acceptance_id IN (
                        SELECT a.id FROM sales_contract_acceptance a
                          JOIN sales_contract c ON c.tenant_id = a.tenant_id AND c.id = a.contract_id
                         WHERE a.tenant_id = $1 AND c.opportunity_id = ANY($4))
                 OR i.contract_id IN (
                        SELECT c.id FROM erp_contract c JOIN erp_party p ON p.id = c.party_id
                         WHERE c.tenant_id = $1 AND lower(btrim(p.contact_email)) = ANY($2)))",
        &[],
    ),
    counted(
        "approval",
        "SELECT id, true FROM approval
          WHERE tenant_id = $1 AND gate <> 'lead.erase'
            AND (card_id = ANY($3) OR run_id = ANY($6) OR lower(meta::text) LIKE ANY($8))",
        &["UPDATE approval SET status = 'voided', version = version + 1, updated_at = now()
            WHERE tenant_id = $1 AND status = 'pending' AND id = ANY($2)"],
    ),
    // `content.newsletter_send` wrote the recipient into the request id until #4773. The audit
    // trail may not be changed, so what is there is counted and reported.
    counted(
        "audit_event",
        "SELECT id, true FROM audit_event
          WHERE tenant_id = $1 AND lower(request_id) LIKE ANY($9)",
        &[],
    ),
];

/// Places no statement of this service can reach. Every preview and receipt names them.
pub const UNREACHABLE: &[(&str, &str)] = &[
    (
        "database_backups",
        "The newest three nightly copies in each place still hold the data until they are \
         replaced. Restoring one brings the data back: repeat the erasure.",
    ),
    (
        "webhook_receivers",
        "Systems that already received a card. They get one lead.erased message with ids; someone \
         must ask their owners to delete the data.",
    ),
    (
        "sent_mail",
        "Messages at the mail provider and in mailboxes. A person removes them there.",
    ),
    (
        "other_systems",
        "The AI model provider, the website and its form, and server logs.",
    ),
    (
        "staff_chats",
        "Assistant conversations of staff that quote the enquiry cannot be linked to a person.",
    ),
    (
        "free_text_elsewhere",
        "A name or message that somebody typed on a record that is not linked to the person.",
    ),
    (
        "book_downloads_coaching_signups",
        "Not erased by this action (#4775). Check them separately for the same person.",
    ),
];

/// What belongs to the person.
#[derive(Clone, Debug, Default)]
pub struct Scope {
    /// The addresses of the record the erasure starts from, normalised.
    pub addresses: Vec<String>,
    /// Every card of those addresses, and the cards of their opportunities.
    pub cards: Vec<Uuid>,
    /// Their opportunities.
    pub opportunities: Vec<Uuid>,
    /// Their website conversations.
    pub conversations: Vec<Uuid>,
    /// The process runs on their cards, with every run below them.
    pub runs: Vec<Uuid>,
    /// Their documents, without those of a sent or accepted proposal or contract.
    pub documents: Vec<Uuid>,
    /// Further addresses on the same cards. They are erased from the cards, but nothing is
    /// searched by them and they are not remembered as erased.
    pub other_addresses: usize,
    ids: Vec<String>,
}

impl Scope {
    /// Whether nothing at all was found.
    pub fn is_empty(&self) -> bool {
        self.cards.is_empty() && self.addresses.is_empty()
    }

    fn patterns(&self) -> (Vec<String>, Vec<String>) {
        let addresses: Vec<String> = self
            .addresses
            .iter()
            .map(|address| {
                let escaped = address
                    .replace('\\', "\\\\")
                    .replace('%', "\\%")
                    .replace('_', "\\_");
                format!("%{escaped}%")
            })
            .collect();
        let mut all: Vec<String> = self.ids.iter().map(|id| format!("%{id}%")).collect();
        all.extend(addresses.iter().cloned());
        (all, addresses)
    }
}

/// `(card, address)` for every place that ties an address to a card. `$1` is the tenant.
pub const CARD_ADDRESSES: &str = "
    SELECT card_id, address FROM lead_capture WHERE tenant_id = $1
    UNION ALL SELECT card_id, address FROM lead_qualification WHERE tenant_id = $1
    UNION ALL SELECT card_id, address FROM lead_handover WHERE tenant_id = $1
    UNION ALL SELECT card_id, email FROM demand_sequence_enrollment WHERE tenant_id = $1
    UNION ALL SELECT card_id, email FROM lead WHERE tenant_id = $1
    UNION ALL SELECT card_id, email FROM contact WHERE tenant_id = $1
    UNION ALL SELECT id, meta->>'address' FROM card WHERE tenant_id = $1
    UNION ALL SELECT id, meta->>'email' FROM card WHERE tenant_id = $1
    UNION ALL SELECT v.card_id, v.content #>> '{}'
      FROM custom_field_value v
      JOIN custom_field f ON f.tenant_id = v.tenant_id AND f.id = v.custom_field_id
     WHERE v.tenant_id = $1 AND lower(f.name) IN ('email', 'address')
    UNION ALL SELECT (entry.value->>'card_id')::uuid, entry.value->>'email'
      FROM discovery_record r
     CROSS JOIN LATERAL jsonb_array_elements(
           CASE jsonb_typeof(r.payload->'contacts') WHEN 'array' THEN r.payload->'contacts'
                ELSE '[]'::jsonb END) AS entry(value)
     WHERE r.tenant_id = $1
       AND entry.value->>'card_id' ~ '^[0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12}$'";

/// The cards an erasure may start from. `$2` is a prospect's card or a held enquiry.
pub const START_CARDS: &str = "
    SELECT c.id FROM card c
      JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
     WHERE c.tenant_id = $1
       AND (c.id = $2
            OR c.id IN (SELECT card_id FROM lead_held_enquiry WHERE tenant_id = $1 AND id = $2)
            OR c.id IN (SELECT l.card_id FROM opportunity o JOIN lead l ON l.id = o.lead_id
                         WHERE o.tenant_id = $1 AND o.card_id = $2)
            OR c.id IN (SELECT p.card_id FROM opportunity o JOIN contact p ON p.id = o.contact_id
                         WHERE o.tenant_id = $1 AND o.card_id = $2))
       AND (t.code = 'lead'
            OR EXISTS (SELECT 1 FROM lead_capture x WHERE x.tenant_id = $1 AND x.card_id = c.id)
            OR EXISTS (SELECT 1 FROM lead x WHERE x.tenant_id = $1 AND x.card_id = c.id)
            OR EXISTS (SELECT 1 FROM contact x WHERE x.tenant_id = $1 AND x.card_id = c.id)
            OR EXISTS (SELECT 1 FROM opportunity x WHERE x.tenant_id = $1 AND x.card_id = c.id))";

/// The opportunities of the cards in `$2`, with their own cards.
pub const OPPORTUNITIES: &str = "
    SELECT o.id, o.card_id FROM opportunity o
     WHERE o.tenant_id = $1
       AND (o.card_id = ANY($2)
            OR o.lead_id IN (SELECT id FROM lead WHERE tenant_id = $1 AND card_id = ANY($2))
            OR o.contact_id IN (SELECT id FROM contact WHERE tenant_id = $1 AND card_id = ANY($2)))";

/// The conversations of the cards in `$2` and the addresses in `$3`.
pub const CONVERSATIONS: &str = "
    SELECT id FROM conversation
     WHERE tenant_id = $1
       AND ((subject_kind = 'card' AND subject_id = ANY($2))
            OR lower(btrim(external_customer_ref)) = ANY($3)
            OR id IN (SELECT conversation_id FROM sdr_qualification
                       WHERE tenant_id = $1 AND card_id = ANY($2)
                      UNION SELECT conversation_id FROM sdr_handover
                       WHERE tenant_id = $1 AND card_id = ANY($2)))";

/// The runs on the cards in `$2`, and every run below them.
pub const RUNS: &str = "
    WITH RECURSIVE tree AS (
        SELECT id FROM run WHERE tenant_id = $1 AND card_id = ANY($2)
        UNION SELECT r.id FROM run r JOIN tree t ON r.parent_run_id = t.id WHERE r.tenant_id = $1)
    SELECT id FROM tree";

/// The documents to erase: of the cards in `$2` and of the unsent proposals and contracts of the
/// opportunities in `$3`, with their children, without any document a commercial record needs.
pub const DOCUMENTS: &str = concat!(
    "
    WITH RECURSIVE kept AS (",
    commercial_documents!(),
    "), tree AS (
        SELECT d.id FROM document d
         WHERE d.tenant_id = $1
           AND (d.card_id = ANY($2)
                OR d.id IN (SELECT document_id FROM sales_proposal
                             WHERE tenant_id = $1 AND opportunity_id = ANY($3)
                            UNION SELECT document_id FROM sales_contract
                             WHERE tenant_id = $1 AND opportunity_id = ANY($3)))
        UNION SELECT d.id FROM document d JOIN tree t ON d.parent_document_id = t.id
         WHERE d.tenant_id = $1)
    SELECT id FROM tree WHERE id NOT IN (SELECT id FROM kept WHERE id IS NOT NULL)"
);

/// Ids that identify the person in other rows: typed leads, contacts, enrolments and captures.
pub const SATELLITE_IDS: &str = "
    SELECT id FROM lead WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM contact WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM demand_sequence_enrollment WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM lead_capture WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM lead_qualification WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM lead_handover WHERE tenant_id = $1 AND card_id = ANY($2)
    UNION SELECT id FROM comment WHERE tenant_id = $1 AND card_id = ANY($2)";

/// Find everything that belongs to the person of one card or held enquiry; an empty scope when
/// there is no such prospect in this tenant.
///
/// The addresses come from the start record only. Following every further address on a found card
/// could pull a colleague or a shared mailbox into the erasure.
pub async fn scope_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Uuid,
) -> Result<Scope, sqlx::Error> {
    let start: Vec<Uuid> = sqlx::query_scalar(START_CARDS)
        .bind(tenant.as_uuid())
        .bind(subject)
        .fetch_all(&mut *conn)
        .await?;
    let held: Option<String> = sqlx::query_scalar(
        "SELECT lower(btrim(address)) FROM lead_held_enquiry
          WHERE tenant_id = $1 AND id = $2 AND status = 'held'",
    )
    .bind(tenant.as_uuid())
    .bind(subject)
    .fetch_optional(&mut *conn)
    .await?;
    if start.is_empty() && held.is_none() {
        return Ok(Scope::default());
    }

    let mut addresses = addresses_tx(&mut *conn, tenant, &start).await?;
    addresses.extend(held);
    let addresses: Vec<String> = addresses.into_iter().collect();

    // A company card may carry a person's address; the company is not the person.
    let sql = format!(
        "SELECT DISTINCT found.card_id FROM ({CARD_ADDRESSES}) AS found(card_id, address)
          WHERE lower(btrim(found.address)) = ANY($2)
            AND NOT EXISTS (SELECT 1 FROM company c
                             WHERE c.tenant_id = $1 AND c.card_id = found.card_id)"
    );
    let found: Vec<Uuid> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(&addresses)
        .fetch_all(&mut *conn)
        .await?;
    let mut cards: BTreeSet<Uuid> = start.into_iter().chain(found).collect();

    let rows: Vec<(Uuid, Uuid)> = sqlx::query_as(OPPORTUNITIES)
        .bind(tenant.as_uuid())
        .bind(cards.iter().copied().collect::<Vec<_>>())
        .fetch_all(&mut *conn)
        .await?;
    let opportunities: BTreeSet<Uuid> = rows.iter().map(|row| row.0).collect();
    cards.extend(rows.iter().map(|row| row.1));
    let cards: Vec<Uuid> = cards.into_iter().collect();
    let opportunities: Vec<Uuid> = opportunities.into_iter().collect();

    let conversations: Vec<Uuid> = sqlx::query_scalar(CONVERSATIONS)
        .bind(tenant.as_uuid())
        .bind(&cards)
        .bind(&addresses)
        .fetch_all(&mut *conn)
        .await?;
    let runs: Vec<Uuid> = sqlx::query_scalar(RUNS)
        .bind(tenant.as_uuid())
        .bind(&cards)
        .fetch_all(&mut *conn)
        .await?;
    let documents: Vec<Uuid> = sqlx::query_scalar(DOCUMENTS)
        .bind(tenant.as_uuid())
        .bind(&cards)
        .bind(&opportunities)
        .fetch_all(&mut *conn)
        .await?;
    let satellites: Vec<Uuid> = sqlx::query_scalar(SATELLITE_IDS)
        .bind(tenant.as_uuid())
        .bind(&cards)
        .fetch_all(&mut *conn)
        .await?;
    let other_addresses = addresses_tx(&mut *conn, tenant, &cards)
        .await?
        .iter()
        .filter(|address| !addresses.contains(address))
        .count();
    let ids = [
        &cards,
        &opportunities,
        &conversations,
        &runs,
        &documents,
        &satellites,
    ]
    .into_iter()
    .flatten()
    .map(Uuid::to_string)
    .collect();
    Ok(Scope {
        addresses,
        cards,
        opportunities,
        conversations,
        runs,
        documents,
        other_addresses,
        ids,
    })
}

async fn addresses_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cards: &[Uuid],
) -> Result<BTreeSet<String>, sqlx::Error> {
    let sql = format!(
        "SELECT DISTINCT lower(btrim(found.address))
           FROM ({CARD_ADDRESSES}) AS found(card_id, address)
          WHERE found.card_id = ANY($2) AND position('@' in found.address) > 1"
    );
    let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .bind(cards)
        .fetch_all(&mut *conn)
        .await?;
    Ok(rows.into_iter().collect())
}

/// What an erasure would do, place by place.
#[derive(Clone, Debug, Default)]
pub struct Plan {
    /// Rows to erase, per place.
    pub erase: BTreeMap<&'static str, Vec<Uuid>>,
    /// Rows that stay, per place.
    pub keep: BTreeMap<&'static str, Vec<Uuid>>,
    /// The hash of every planned row and its outcome, 64 hex characters.
    pub code: String,
}

impl Plan {
    /// The planned rows as `(place, row, outcome)`.
    fn items(&self) -> Vec<(&'static str, Uuid, &'static str)> {
        let mut items = Vec::new();
        for place in PLACES.iter().filter(|place| place.part == Part::Planned) {
            for (rows, outcome) in [(&self.erase, "erase"), (&self.keep, "keep")] {
                for id in rows.get(place.name).into_iter().flatten() {
                    items.push((place.name, *id, outcome));
                }
            }
        }
        items
    }

    /// The ids to erase in one place.
    pub fn to_erase(&self, place: &str) -> &[Uuid] {
        self.erase.get(place).map_or(&[], Vec::as_slice)
    }

    /// Row counts per place, without empty places.
    pub fn counts(rows: &BTreeMap<&'static str, Vec<Uuid>>) -> BTreeMap<String, i64> {
        rows.iter()
            .filter(|(_, ids)| !ids.is_empty())
            .map(|(place, ids)| ((*place).to_owned(), ids.len() as i64))
            .collect()
    }
}

/// The plan code: the same text and hash `lead_erasure_apply_locked` computes from the stored rows.
pub fn plan_code(items: &[(&str, Uuid, &str)]) -> String {
    let mut lines: Vec<(String, String, &str)> = items
        .iter()
        .map(|(place, id, outcome)| ((*place).to_owned(), id.to_string(), *outcome))
        .collect();
    lines.sort();
    let text: Vec<String> = lines
        .into_iter()
        .map(|(place, id, outcome)| format!("{place}:{id}:{outcome}"))
        .collect();
    Sha256::digest(text.join("\n").as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Find the rows of every place.
pub async fn plan_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<Plan, sqlx::Error> {
    let mut plan = Plan::default();
    for place in PLACES {
        let rows = find_tx(&mut *conn, tenant, scope, place).await?;
        for (id, keep) in rows {
            let side = if keep {
                &mut plan.keep
            } else {
                &mut plan.erase
            };
            side.entry(place.name).or_default().push(id);
        }
    }
    plan.code = plan_code(&plan.items());
    Ok(plan)
}

async fn find_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
    place: &Place,
) -> Result<Vec<(Uuid, bool)>, sqlx::Error> {
    let (all, addresses) = scope.patterns();
    sqlx::query_as(place.find)
        .bind(tenant.as_uuid())
        .bind(&scope.addresses)
        .bind(&scope.cards)
        .bind(&scope.opportunities)
        .bind(&scope.conversations)
        .bind(&scope.runs)
        .bind(&scope.documents)
        .bind(&all)
        .bind(&addresses)
        .fetch_all(&mut *conn)
        .await
}

/// The rows to change in one place, by name.
async fn place_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
    name: &str,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let Some(place) = PLACES.iter().find(|place| place.name == name) else {
        return Ok(Vec::new());
    };
    Ok(find_tx(&mut *conn, tenant, scope, place)
        .await?
        .into_iter()
        .filter(|(_, keep)| !keep)
        .map(|(id, _)| id)
        .collect())
}

/// Records a person should look at: companies of the contact, cards below the person's cards, and
/// other cards that contain the address. They are not changed. `(kind, id)`.
pub async fn to_check_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<Vec<(String, Uuid)>, sqlx::Error> {
    let (_, addresses) = scope.patterns();
    sqlx::query_as(TO_CHECK)
        .bind(tenant.as_uuid())
        .bind(&scope.cards)
        .bind(&scope.opportunities)
        .bind(&addresses)
        .fetch_all(&mut *conn)
        .await
}

/// See [`to_check_tx`].
pub const TO_CHECK: &str = "
    SELECT 'company', l.company_card_id FROM contact_company_link l
     WHERE l.tenant_id = $1 AND l.contact_card_id = ANY($2)
    UNION SELECT 'company', c.card_id FROM opportunity o JOIN company c ON c.id = o.company_id
     WHERE o.tenant_id = $1 AND o.id = ANY($3)
    UNION SELECT 'card', c.id FROM card c
     WHERE c.tenant_id = $1 AND NOT c.id = ANY($2)
       AND (c.parent_card_id = ANY($2)
            OR lower(concat_ws(' ', c.name, c.description, c.meta::text)) LIKE ANY($4))
    UNION SELECT 'card', m.card_id FROM comment m
     WHERE m.tenant_id = $1 AND NOT m.card_id = ANY($2) AND lower(m.body) LIKE ANY($4)
    ORDER BY 1, 2
    LIMIT 200";

/// Lock the person's cards, so nothing new can be linked to them until the erasure ends.
pub async fn lock_cards_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    cards: &[Uuid],
) -> Result<(), sqlx::Error> {
    sqlx::query("SELECT id FROM card WHERE tenant_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE")
        .bind(tenant.as_uuid())
        .bind(cards)
        .execute(&mut *conn)
        .await?;
    Ok(())
}

/// What is under way for the person right now: a job, a run step or an asynchronous call.
pub async fn busy_with_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<Option<String>, sqlx::Error> {
    let (all, _) = scope.patterns();
    sqlx::query_scalar(BUSY)
        .bind(tenant.as_uuid())
        .bind(&scope.runs)
        .bind(&all)
        .fetch_optional(&mut *conn)
        .await
}

/// See [`busy_with_tx`]. An asynchronous call stores its reply after it ended, and its input is
/// not recorded, so any running call that may read a prospect counts.
pub const BUSY: &str = "
    SELECT what FROM (
        SELECT 'job ' || kind AS what FROM job
         WHERE tenant_id = $1 AND status = 'running' AND kind <> 'lead.erase.finish'
           AND lower(payload::text) LIKE ANY($3)
        UNION ALL SELECT 'process run' FROM run
         WHERE tenant_id = $1 AND id = ANY($2) AND status = 'running'
        UNION ALL SELECT 'process step' FROM run_step
         WHERE tenant_id = $1 AND run_id = ANY($2) AND status = 'running'
        UNION ALL SELECT 'call ' || action FROM async_invocation
         WHERE tenant_id = $1 AND status = 'running' AND expires_at > now()
           AND action NOT IN ('lead.erase', 'lead.erasure_preview')
           AND action ~ '^(lead|sdr|sequence|email|campaign|discovery|sales|cards|comments|contacts|opportunities|conversations|messages|documents|runs|content\\.newsletter)'
    ) AS work
    LIMIT 1";

/// A new erasure to store.
pub struct NewErasure<'a> {
    /// The card or held enquiry it was asked for.
    pub subject: Uuid,
    /// The approval of exactly this plan.
    pub approval: Uuid,
    /// Who runs it.
    pub executor: Uuid,
    /// The plan as it is now.
    pub plan: &'a Plan,
}

/// Store the erasure and its plan; returns its id.
pub async fn insert_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    new: &NewErasure<'_>,
) -> Result<Uuid, sqlx::Error> {
    let id = Uuid::now_v7();
    let kept: BTreeMap<&str, &Vec<Uuid>> = new
        .plan
        .keep
        .iter()
        .filter(|(_, ids)| !ids.is_empty())
        .map(|(place, ids)| (*place, ids))
        .collect();
    sqlx::query(
        "INSERT INTO lead_erasure
             (id, tenant_id, subject_id, plan_code, approval_id, executed_by, erased, kept)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
    )
    .bind(id)
    .bind(tenant.as_uuid())
    .bind(new.subject)
    .bind(&new.plan.code)
    .bind(new.approval)
    .bind(new.executor)
    .bind(json!(Plan::counts(&new.plan.erase)))
    .bind(json!(kept))
    .execute(&mut *conn)
    .await?;
    let items = new.plan.items();
    let places: Vec<&str> = items.iter().map(|item| item.0).collect();
    let rows: Vec<Uuid> = items.iter().map(|item| item.1).collect();
    let outcomes: Vec<&str> = items.iter().map(|item| item.2).collect();
    sqlx::query(
        "INSERT INTO lead_erasure_item (tenant_id, erasure_id, place, row_id, outcome)
         SELECT $1, $2, place, row_id, outcome
           FROM unnest($3::text[], $4::uuid[], $5::text[]) AS item(place, row_id, outcome)",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(&places)
    .bind(&rows)
    .bind(&outcomes)
    .execute(&mut *conn)
    .await?;
    Ok(id)
}

/// Replace the columns the application may not change, through the one function that may.
pub async fn apply_locked_tx(conn: &mut PgConnection, erasure: Uuid) -> Result<i32, sqlx::Error> {
    sqlx::query_scalar("SELECT lead_erasure_apply_locked($1)")
        .bind(erasure)
        .fetch_one(&mut *conn)
        .await
}

/// Run the statements of every place, and delete what the plan does not name row by row.
///
/// Memory rows go by card: cancelling a run has just written one more.
pub async fn apply_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
    plan: &Plan,
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM work_package_memory WHERE tenant_id = $1 AND card_id = ANY($2)")
        .bind(tenant.as_uuid())
        .bind(&scope.cards)
        .execute(&mut *conn)
        .await?;
    for place in PLACES {
        // Rows that come and go are read again: cancelling runs queued and announced more.
        let ids: Vec<Uuid> = if place.part == Part::Counted && !place.apply.is_empty() {
            find_tx(&mut *conn, tenant, scope, place)
                .await?
                .into_iter()
                .map(|(id, _)| id)
                .collect()
        } else {
            plan.to_erase(place.name).to_vec()
        };
        if ids.is_empty() {
            continue;
        }
        for statement in place.apply {
            sqlx::query(*statement)
                .bind(tenant.as_uuid())
                .bind(&ids)
                .execute(&mut *conn)
                .await?;
        }
    }
    Ok(())
}

/// Delete the person's events and return the ids of those that were published: copies of them are
/// still in the event stream.
///
/// The rows are locked first, in the relay's order, so an event that is being published right now
/// is waited for.
pub async fn delete_events_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<Vec<Uuid>, sqlx::Error> {
    let ids = place_ids_tx(&mut *conn, tenant, scope, "event").await?;
    sqlx::query(
        "SELECT id FROM event WHERE tenant_id = $1 AND id = ANY($2) ORDER BY seq FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(&ids)
    .execute(&mut *conn)
    .await?;
    sqlx::query_scalar(
        "WITH gone AS (
             DELETE FROM event WHERE tenant_id = $1 AND id = ANY($2)
             RETURNING id, published_at)
         SELECT id FROM gone WHERE published_at IS NOT NULL",
    )
    .bind(tenant.as_uuid())
    .bind(&ids)
    .fetch_all(&mut *conn)
    .await
}

/// Whether the event stream has ever been used for this tenant.
pub async fn has_published_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM event WHERE tenant_id = $1 AND published_at IS NOT NULL)",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *conn)
    .await
}

/// Files and copies outside the database that belong to rows about to be erased: `(kind, ref)`.
/// Read before [`apply_tx`], which removes the pointers.
pub async fn outside_copies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    let (all, _) = scope.patterns();
    sqlx::query_as(OUTSIDE_COPIES)
        .bind(tenant.as_uuid())
        .bind(&scope.cards)
        .bind(&scope.documents)
        .bind(&all)
        .fetch_all(&mut *conn)
        .await
}

/// See [`outside_copies_tx`].
pub const OUTSIDE_COPIES: &str = "
    SELECT 'file', 'document:' || id::text FROM document
     WHERE tenant_id = $1 AND id = ANY($3) AND object_key IS NOT NULL
    UNION SELECT 'file', 'object:' || a.object_key
      FROM runner_artefact a
      JOIN runner_run r ON r.id = a.run_id
      JOIN job j ON j.id = r.job_id
     WHERE a.tenant_id = $1 AND j.tenant_id = $1
       AND lower(concat_ws(' ', j.payload::text, j.last_error, j.dedupe_key)) LIKE ANY($4)
    UNION SELECT 'knowledge_document', 'document:' || id::text FROM document
     WHERE tenant_id = $1 AND id = ANY($3) AND external_ref IS NOT NULL
    UNION SELECT 'knowledge', 'card:' || card_id::text FROM work_package_memory
     WHERE tenant_id = $1 AND card_id = ANY($2) AND kind = 'digest'";

/// Record what is still to be done outside the database.
pub async fn add_followups_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    erasure: Uuid,
    followups: &[(String, String)],
) -> Result<(), sqlx::Error> {
    let (kinds, refs): (Vec<&str>, Vec<&str>) = followups
        .iter()
        .map(|(kind, reference)| (kind.as_str(), reference.as_str()))
        .unzip();
    sqlx::query(
        "INSERT INTO lead_erasure_followup (tenant_id, erasure_id, kind, ref)
         SELECT $1, $2, kind, ref FROM unnest($3::text[], $4::text[]) AS item(kind, ref)
         ON CONFLICT (erasure_id, kind, ref) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(erasure)
    .bind(&kinds)
    .bind(&refs)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The open work of one erasure that a job can do: `(id, kind, ref)`. A document that somebody sent
/// to the knowledge service stays open for a person: where it went is not recorded.
pub async fn open_followups_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    erasure: Uuid,
) -> Result<Vec<(Uuid, String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, kind, ref FROM lead_erasure_followup
          WHERE tenant_id = $1 AND erasure_id = $2 AND state = 'open'
            AND kind <> 'knowledge_document'
          ORDER BY kind, ref",
    )
    .bind(tenant.as_uuid())
    .bind(erasure)
    .fetch_all(&mut *conn)
    .await
}

/// The ids by which the erased person can still be recognised in copies outside the database.
pub async fn erased_ids_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    erasure: Uuid,
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT DISTINCT row_id FROM lead_erasure_item
          WHERE tenant_id = $1 AND erasure_id = $2 AND outcome = 'erase'
            AND place IN ('card', 'lead', 'contact', 'opportunity', 'conversation', 'run',
                          'document', 'lead_capture', 'lead_qualification', 'lead_handover',
                          'demand_sequence_enrollment', 'comment')",
    )
    .bind(tenant.as_uuid())
    .bind(erasure)
    .fetch_all(&mut *conn)
    .await
}

/// Clear stored replies that name the erased records once more. A call that read a card just
/// before the erasure may have stored its reply just after it.
pub async fn clear_late_replies_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    let patterns: Vec<String> = ids.iter().map(|id| format!("%{id}%")).collect();
    for statement in [
        "UPDATE idempotency_key SET response = '{\"erased\": true}'::jsonb, updated_at = now()
          WHERE tenant_id = $1 AND scope NOT IN ('lead.erase', 'lead.erasure_preview')
            AND response::text LIKE ANY($2)",
        "DELETE FROM async_invocation
          WHERE tenant_id = $1 AND status <> 'running' AND response_body::text LIKE ANY($2)
            AND action NOT IN ('lead.erase', 'lead.erasure_preview')",
    ] {
        sqlx::query(statement)
            .bind(tenant.as_uuid())
            .bind(&patterns)
            .execute(&mut *conn)
            .await?;
    }
    Ok(())
}

/// Mark follow-up work as done.
pub async fn close_followups(
    pool: &PgPool,
    tenant: TenantId,
    ids: &[Uuid],
) -> Result<(), sqlx::Error> {
    let mut tx = begin_scoped(pool, tenant).await?;
    sqlx::query(
        "UPDATE lead_erasure_followup SET state = 'done', done_at = now()
          WHERE tenant_id = $1 AND id = ANY($2) AND state = 'open'",
    )
    .bind(tenant.as_uuid())
    .bind(ids)
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// A stored erasure.
#[derive(Clone, Debug, sqlx::FromRow)]
pub struct Erasure {
    /// Its id.
    pub id: Uuid,
    /// The card or held enquiry it was asked for.
    pub subject_id: Uuid,
    /// The approved plan.
    pub plan_code: String,
    /// The approval.
    pub approval_id: Uuid,
    /// Who ran it.
    pub executed_by: Uuid,
    /// Erased rows per place.
    pub erased: Value,
    /// Ids of the rows that stayed, per place.
    pub kept: Value,
    /// When it was applied.
    pub applied_at: Option<DateTime<Utc>>,
}

/// The checked-in registration of accounts operated by AI agents or automated tests (#4616/#4717).
///
/// It is embedded at compile time: a missing file fails the build. A malformed file fails closed
/// (every caller gets an error, never a person). #4717's `approval::account_is_person_tx` reads
/// the same `seed/agent_operated_accounts.json`; when it lands this check delegates to it without
/// loosening: the registration list is the same file and this check stays at least as strict.
const AGENT_OPERATED_ACCOUNTS_JSON: &str =
    include_str!("../../../seed/agent_operated_accounts.json");

/// One row of `seed/agent_operated_accounts.json`.
#[derive(serde::Deserialize)]
struct AgentOperatedAccountRow {
    id: String,
    display_name: String,
    why: String,
}

/// The registration file the parser reads.
#[derive(serde::Deserialize)]
struct AgentOperatedAccountsFile {
    schema: String,
    accounts: Vec<AgentOperatedAccountRow>,
}

/// Parse the agent-operated accounts registration, refusing a malformed file and a file that
/// names no account.
pub fn parse_agent_operated_accounts(json: &str) -> Result<BTreeSet<Uuid>, String> {
    let file: AgentOperatedAccountsFile = serde_json::from_str(json)
        .map_err(|error| format!("agent-operated accounts registration is malformed: {error}"))?;
    if file.schema != "agent-operated-accounts/v1" {
        return Err(format!(
            "agent-operated accounts registration has schema {:?}, expected \"agent-operated-accounts/v1\"",
            file.schema
        ));
    }
    if file.accounts.is_empty() {
        return Err("agent-operated accounts registration names no account".to_owned());
    }
    let mut ids = BTreeSet::new();
    for row in file.accounts {
        let id = Uuid::parse_str(row.id.trim()).map_err(|error| {
            format!(
                "agent-operated accounts registration id {:?} is not a uuid: {error}",
                row.id
            )
        })?;
        if row.display_name.trim().is_empty() {
            return Err(format!(
                "agent-operated accounts registration account {id} has no display_name"
            ));
        }
        if row.why.trim().is_empty() {
            return Err(format!(
                "agent-operated accounts registration account {id} has no why"
            ));
        }
        if !ids.insert(id) {
            return Err(format!(
                "agent-operated accounts registration lists account {id} twice"
            ));
        }
    }
    Ok(ids)
}

/// The registered agent-operated account ids, parsed once from the embedded file.
fn agent_operated_accounts() -> Result<&'static BTreeSet<Uuid>, String> {
    static ACCOUNTS: OnceLock<Result<BTreeSet<Uuid>, String>> = OnceLock::new();
    ACCOUNTS
        .get_or_init(|| parse_agent_operated_accounts(AGENT_OPERATED_ACCOUNTS_JSON))
        .as_ref()
        .map_err(|error| error.clone())
}

/// The ids registered as operated by AI agents or automated tests. A malformed file fails closed.
pub fn agent_operated_account_ids() -> Result<Vec<Uuid>, String> {
    Ok(agent_operated_accounts()?.iter().copied().collect())
}

/// Whether an account belongs to a person who uses it themselves.
///
/// The one place that answers this for an erasure, and it fails closed: an account on the
/// checked-in agent-operated registration is never a person, whatever `app_user.kind` says
/// (#4616/#4717); the account must exist, be active and be registered as `human`; a missing or
/// malformed registration is an error, never a person. #4717's `approval::account_is_person_tx`
/// reads the same `seed/agent_operated_accounts.json`; once it lands this function delegates to
/// it without loosening. The remaining gap until then is an account registered `human` that is
/// operated by an agent or a test and is not on the registration list: it still passes, and the
/// list in `seed/agent_operated_accounts.json` is what closes it.
pub async fn approver_is_person_tx(
    conn: &mut PgConnection,
    user: Uuid,
) -> Result<bool, sqlx::Error> {
    let registered = agent_operated_accounts().map_err(sqlx::Error::Protocol)?;
    if registered.contains(&user) {
        return Ok(false);
    }
    Ok(crate::approval::app_user_principal_tx(conn, user)
        .await?
        .is_some_and(|account| account.kind == "human" && account.active))
}

/// Whether a person took this decision themselves, signed in to the application.
///
/// Not an agent, a service, a rule or a standing delegation, and not a call that was made in the
/// person's name: by a run, the chat assistant, the operator command, a meeting or a connector.
pub async fn is_persons_decision_tx(
    conn: &mut PgConnection,
    approver: Uuid,
    decided_by_kind: &str,
    via: Option<&Value>,
) -> Result<bool, sqlx::Error> {
    let Some(via) = via else {
        return Ok(false);
    };
    let themselves = decided_by_kind == "human"
        && via["channel"] == "web"
        && ["automated", "delegation_ref", "sole_holder_waiver"]
            .iter()
            .all(|key| via.get(key).is_none());
    Ok(themselves && approver_is_person_tx(conn, approver).await?)
}

/// Whether a person who neither asked for this approval nor runs the erasure approved it.
///
/// Read again when the approval is used: a decision that reached the table another way, or from an
/// account that is no longer a person's, does not count.
pub async fn second_person_approved_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    approval: Uuid,
    executor: Uuid,
) -> Result<bool, sqlx::Error> {
    let decisions: Vec<(Uuid, String, Option<Value>)> = sqlx::query_as(
        "SELECT d.approver_id, d.decided_by_kind, d.via
           FROM approval a
           JOIN approval_decision d ON d.tenant_id = a.tenant_id AND d.approval_id = a.id
          WHERE a.tenant_id = $1 AND a.id = $2 AND d.decision = 'approve'
            AND d.approver_id <> $3 AND d.approver_id <> a.requested_by",
    )
    .bind(tenant.as_uuid())
    .bind(approval)
    .bind(executor)
    .fetch_all(&mut *conn)
    .await?;
    for (approver, kind, via) in decisions {
        if is_persons_decision_tx(&mut *conn, approver, &kind, via.as_ref()).await? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The newest erasure that included a card or held enquiry, or that used an approval.
pub async fn find_erasure_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    subject: Option<Uuid>,
    approval: Option<Uuid>,
) -> Result<Option<Erasure>, sqlx::Error> {
    sqlx::query_as(
        "SELECT e.id, e.subject_id, e.plan_code, e.approval_id, e.executed_by, e.erased, e.kept,
                e.applied_at
           FROM lead_erasure e
          WHERE e.tenant_id = $1
            AND (e.approval_id = $3 OR e.subject_id = $2 OR EXISTS (
                 SELECT 1 FROM lead_erasure_item i
                  WHERE i.tenant_id = $1 AND i.erasure_id = e.id AND i.row_id = $2
                    AND i.place IN ('card', 'lead_held_enquiry')))
          ORDER BY e.created_at DESC
          LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(subject)
    .bind(approval)
    .fetch_optional(&mut *conn)
    .await
}

/// `(kind, open, done)` for the follow-up work of one erasure.
pub async fn followup_counts_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    erasure: Uuid,
) -> Result<Vec<(String, i64, i64)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT kind, count(*) FILTER (WHERE state = 'open'), count(*) FILTER (WHERE state = 'done')
           FROM lead_erasure_followup
          WHERE tenant_id = $1 AND erasure_id = $2
          GROUP BY kind ORDER BY kind",
    )
    .bind(tenant.as_uuid())
    .bind(erasure)
    .fetch_all(&mut *conn)
    .await
}

/// The waiting runs of the person, to cancel.
pub async fn waiting_runs_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    runs: &[Uuid],
) -> Result<Vec<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT id FROM run
          WHERE tenant_id = $1 AND id = ANY($2) AND status IN ('queued', 'waiting_approval')
          ORDER BY id",
    )
    .bind(tenant.as_uuid())
    .bind(runs)
    .fetch_all(&mut *conn)
    .await
}

// ── other people's records that mention the person ─────────────────────────

/// Take the person out of JSON that belongs to somebody else's record.
///
/// A list entry that is the address goes; an address inside a text is replaced. With `objects`,
/// an object that holds one of the person's ids or the address as a value is replaced whole,
/// because the name stands beside it. Returns whether anything changed.
pub fn redact(value: &mut Value, scope: &Scope, objects: bool) -> bool {
    match value {
        Value::String(text) => match redact_text(text, scope) {
            Some(clean) => {
                *text = clean;
                true
            }
            None => false,
        },
        Value::Array(items) => {
            let before = items.len();
            items.retain(|item| !is_address(item, scope));
            let mut changed = items.len() != before;
            for item in items {
                changed |= redact(item, scope, objects);
            }
            changed
        }
        Value::Object(map) => {
            let names_person = |item: &Value| {
                is_address(item, scope)
                    || item
                        .as_str()
                        .is_some_and(|text| scope.ids.iter().any(|id| id == text))
            };
            if objects && map.values().any(names_person) {
                *value = json!({"erased": true});
                return true;
            }
            let mut changed = false;
            for item in map.values_mut() {
                changed |= redact(item, scope, objects);
            }
            changed
        }
        _ => false,
    }
}

fn is_address(value: &Value, scope: &Scope) -> bool {
    value.as_str().is_some_and(|text| {
        scope
            .addresses
            .contains(&crate::suppression::normalised(text))
    })
}

/// Replace every address in a text, in any case; `None` when there is none.
pub fn redact_text(text: &str, scope: &Scope) -> Option<String> {
    let mut clean = text.to_owned();
    let mut changed = false;
    for address in scope.addresses.iter().filter(|address| !address.is_empty()) {
        let mut out = String::with_capacity(clean.len());
        let mut rest = clean.as_str();
        'text: while !rest.is_empty() {
            // Compare character by character: lower case can change the length of a text.
            let mut lowered = String::new();
            for (at, character) in rest.char_indices() {
                lowered.extend(character.to_lowercase());
                if lowered == *address {
                    out.push_str("erased");
                    rest = &rest[at + character.len_utf8()..];
                    changed = true;
                    continue 'text;
                }
                if !address.starts_with(&lowered) {
                    break;
                }
            }
            let first = rest.chars().next().map_or(rest.len(), char::len_utf8);
            out.push_str(&rest[..first]);
            rest = &rest[first..];
        }
        clean = out;
    }
    changed.then_some(clean)
}

/// The JSON columns of other people's run records: `(table, column)`.
pub const SHARED_RUN_COLUMNS: &[(&str, &str)] = &[
    ("run", "inputs"),
    ("run_step", "input"),
    ("run_step", "output"),
    ("run_step", "judge"),
    ("run_step", "pddl_state_before"),
    ("run_step", "pddl_state_after"),
    ("run_context_call", "entries"),
    ("run_context_call", "eligible_sources"),
    ("run_context_call", "eligible_memory"),
    ("run_context_call", "missing"),
    ("decision", "meta"),
];

/// Take the person out of records that belong to somebody else: newsletter issues and their
/// reports and history, and process runs that listed them. Returns the changed rows per table.
///
/// A changed document gets a new version, so an approval of the old one no longer fits it.
pub async fn redact_shared_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<BTreeMap<String, i64>, sqlx::Error> {
    let (all, addresses) = scope.patterns();
    let mut changed: BTreeMap<String, i64> = BTreeMap::new();
    for (table, column) in SHARED_RUN_COLUMNS {
        let rows: Vec<(Uuid, Value)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT id, {column} FROM {table}
              WHERE tenant_id = $1 AND lower({column}::text) LIKE ANY($2)
              ORDER BY id FOR UPDATE"
        )))
        .bind(tenant.as_uuid())
        .bind(&all)
        .fetch_all(&mut *conn)
        .await?;
        for (id, mut value) in rows {
            let list = value.is_array();
            if !redact(&mut value, scope, true) {
                continue;
            }
            if list != value.is_array() {
                value = json!([]);
            }
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE {table} SET {column} = $3 WHERE tenant_id = $1 AND id = $2"
            )))
            .bind(tenant.as_uuid())
            .bind(id)
            .bind(value)
            .execute(&mut *conn)
            .await?;
            *changed.entry((*table).to_owned()).or_default() += 1;
        }
    }
    for (table, column) in [("run", "error_message"), ("run_step", "error")] {
        let rows: Vec<(Uuid, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "SELECT id, {column} FROM {table}
              WHERE tenant_id = $1 AND lower({column}) LIKE ANY($2)
              ORDER BY id FOR UPDATE"
        )))
        .bind(tenant.as_uuid())
        .bind(&addresses)
        .fetch_all(&mut *conn)
        .await?;
        for (id, text) in rows {
            let Some(text) = redact_text(&text, scope) else {
                continue;
            };
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE {table} SET {column} = $3 WHERE tenant_id = $1 AND id = $2"
            )))
            .bind(tenant.as_uuid())
            .bind(id)
            .bind(text)
            .execute(&mut *conn)
            .await?;
            *changed.entry(table.to_owned()).or_default() += 1;
        }
    }
    let documents = redact_documents_tx(&mut *conn, tenant, scope).await?;
    changed.extend(documents);
    Ok(changed)
}

async fn redact_documents_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    scope: &Scope,
) -> Result<BTreeMap<String, i64>, sqlx::Error> {
    let documents = place_ids_tx(&mut *conn, tenant, scope, "shared_document").await?;
    let revisions = place_ids_tx(&mut *conn, tenant, scope, "shared_revision").await?;
    let mut changed: BTreeMap<String, i64> = BTreeMap::new();
    let rows: Vec<(Uuid, String, Option<String>, Value)> = sqlx::query_as(
        "SELECT id, title, body, meta FROM document
          WHERE tenant_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(&documents)
    .fetch_all(&mut *conn)
    .await?;
    for (id, title, body, mut meta) in rows {
        let clean_title = redact_text(&title, scope).unwrap_or(title);
        let clean_body = body.as_deref().and_then(|text| redact_text(text, scope));
        redact(&mut meta, scope, false);
        let body_changed = clean_body.is_some();
        sqlx::query(
            "UPDATE document
                SET title = $3, body = CASE WHEN $5 THEN $4 ELSE body END, meta = $6,
                    content_hash = CASE WHEN $5 AND content_hash IS NOT NULL
                                        THEN encode(sha256(convert_to($4, 'UTF8')), 'hex')
                                        ELSE content_hash END,
                    version = version + 1, updated_at = now()
              WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(clean_title)
        .bind(clean_body)
        .bind(body_changed)
        .bind(meta)
        .execute(&mut *conn)
        .await?;
        *changed.entry("document".to_owned()).or_default() += 1;
    }
    let revisions: Vec<(Uuid, Value)> = sqlx::query_as(
        "SELECT id, content FROM revision
          WHERE tenant_id = $1 AND id = ANY($2) ORDER BY id FOR UPDATE",
    )
    .bind(tenant.as_uuid())
    .bind(&revisions)
    .fetch_all(&mut *conn)
    .await?;
    for (id, mut content) in revisions {
        if !redact(&mut content, scope, false) {
            continue;
        }
        let hash = conveyor_domain::compare::content_hash(&content);
        sqlx::query(
            "UPDATE revision SET content = $3, content_hash = $4 WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .bind(content)
        .bind(hash)
        .execute(&mut *conn)
        .await?;
        *changed.entry("revision".to_owned()).or_default() += 1;
    }
    Ok(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope() -> Scope {
        Scope {
            addresses: vec!["a.b@example.com".to_owned()],
            ids: vec!["11111111-1111-1111-1111-111111111111".to_owned()],
            ..Scope::default()
        }
    }

    #[test]
    fn a_text_loses_the_address_in_any_case_and_nothing_else() {
        assert_eq!(
            redact_text(
                "İ to A.B@Example.com, a.b@example.com; aa.b@example.co",
                &scope()
            ),
            Some("İ to erased, erased; aa.b@example.co".to_owned())
        );
        assert_eq!(redact_text("nothing here", &scope()), None);
    }

    #[test]
    fn a_list_loses_its_entry_and_an_object_with_the_person_goes_whole() {
        let mut issue = json!({"recipients": ["A.B@example.com", "c@example.com"], "subject": "s"});
        assert!(redact(&mut issue, &scope(), false));
        assert_eq!(
            issue,
            json!({"recipients": ["c@example.com"], "subject": "s"})
        );

        let mut output = json!({"cards": [
            {"id": "11111111-1111-1111-1111-111111111111", "name": "A B"},
            {"id": "22222222-2222-2222-2222-222222222222", "name": "C D"},
        ]});
        assert!(redact(&mut output, &scope(), true));
        assert_eq!(
            output,
            json!({"cards": [
                {"erased": true},
                {"id": "22222222-2222-2222-2222-222222222222", "name": "C D"},
            ]})
        );
        let mut other = json!({"cards": [{"id": "x"}]});
        assert!(!redact(&mut other, &scope(), true));
    }

    #[test]
    fn the_plan_code_ignores_the_order_and_sees_every_change() {
        let (a, b) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let code = plan_code(&[("card", a, "erase"), ("comment", b, "erase")]);
        assert_eq!(
            code,
            plan_code(&[("comment", b, "erase"), ("card", a, "erase")])
        );
        assert_ne!(code, plan_code(&[("card", a, "erase")]));
        assert_ne!(
            code,
            plan_code(&[("card", a, "erase"), ("comment", b, "keep")])
        );
    }

    #[test]
    fn place_names_are_unique() {
        let names: BTreeSet<&str> = PLACES.iter().map(|place| place.name).collect();
        assert_eq!(names.len(), PLACES.len());
    }

    #[test]
    fn the_agent_operated_registration_fails_closed_and_names_the_known_accounts() {
        for bad in [
            "not json",
            "{}",
            r#"{"schema":"other","accounts":[]}"#,
            r#"{"schema":"agent-operated-accounts/v1","accounts":[]}"#,
            r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"not-a-uuid","display_name":"x","why":"y"}]}"#,
            r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"","why":"y"}]}"#,
            r#"{"schema":"agent-operated-accounts/v1","accounts":[{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"x","why":"y"},{"id":"01a1e8a7-8b23-76a9-9114-aafb95f7a545","display_name":"x","why":"y"}]}"#,
        ] {
            assert!(parse_agent_operated_accounts(bad).is_err(), "{bad}");
        }
        let ids = parse_agent_operated_accounts(AGENT_OPERATED_ACCOUNTS_JSON)
            .expect("the embedded registration");
        for raw in [
            "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
            "01a1e607-17d9-77d3-98d3-a43a87c4633d",
            "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
        ] {
            assert!(
                ids.contains(&Uuid::parse_str(raw).expect("a uuid")),
                "{raw}"
            );
        }
    }
}
