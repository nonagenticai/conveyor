//! Which cards a public surface may describe (the card part of #4599).
//!
//! [`described_cards_tx`] is the one rule for the text of a card. The snapshot asks it, and every
//! public file of the pack is made from the snapshot. A card is described only when its type was
//! reviewed and its origin is known, or when a reader reviewed the card itself, and never when it
//! came from an enquiry. Everything else is withheld: a rule that lists what is private misses the
//! next type, the next connector and the next import.

use std::collections::{HashMap, HashSet};

use conveyor_domain::TenantId;
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgConnection;
use uuid::Uuid;

/// The card types whose text a public surface may carry (#4599).
///
/// The list is a file because `scripts/ci/check-public-cards.py` reads the same one; there is no
/// second copy.
/// It is an allow-list: a type that is not named here is private, including one a tenant or a
/// later seed adds. Add a type only after reviewing what people write in its title. Types whose
/// title names a person, a customer or a conversation do not belong here.
pub(crate) const PUBLIC_CARD_TYPES: &str = include_str!("public_card_types.txt");

/// Whether `name` is a line of an allow-list file; `#` starts a comment line.
pub(crate) fn listed(list: &str, name: &str) -> bool {
    !name.starts_with('#') && !name.is_empty() && list.lines().any(|line| line == name)
}

/// The cards without a listed type or a known origin whose text a reader reviewed, one by one.
///
/// A line is `<card id> <checksum> <date> <role of the reader>`. The checksum is
/// [`card_text_checksum`] of the text that was read, so a later change is withheld again until it
/// is reviewed again. The file is public: it names cards that are public and never a withheld one.
pub(crate) const REVIEWED_CARDS: &str = include_str!("public_reviewed_cards.txt");

/// The checksum of the public text of a card, an array of JSON values in a fixed order.
/// `scripts/ci/check-public-cards.py` makes the same one from the rows of a pack.
pub fn card_text_checksum(text: &Value) -> String {
    let digest = Sha256::digest(text.to_string().as_bytes());
    digest.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Whether a line of `list` names the card with the checksum of this text.
fn is_reviewed(list: &str, card: Uuid, text: &Value) -> bool {
    let id = card.to_string();
    list.lines().any(|line| {
        let mut words = line.split_whitespace();
        words.next() == Some(id.as_str()) && words.next() == Some(card_text_checksum(text).as_str())
    })
}

/// Why a table refers to a card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardTable {
    /// A row makes the card an enquiry or a customer record: the card is never described.
    Enquiry,
    /// A row of our own work, or one that the projection does not publish.
    Work,
}

/// Every column that refers to a card, `(table, column, class)`.
///
/// `crates/store/tests/snapshot_card_text.rs` compares the list with the schema, so a migration
/// that adds such a column fails until somebody decides what it says about the card. At run time a
/// table that is not listed does not change the decision on a known card; its rows are not
/// published, and [`unclassified_tables_tx`] counts them for the report of the build.
pub const CARD_TABLES: &[(&str, &str, CardTable)] = &[
    ("approval", "card_id", CardTable::Work),
    ("book_coaching_session", "card_id", CardTable::Enquiry),
    ("book_request", "lead_card_id", CardTable::Enquiry),
    ("campaign", "lead_card_id", CardTable::Enquiry),
    ("card", "parent_card_id", CardTable::Work),
    ("card_label", "card_id", CardTable::Work),
    ("card_ledger", "card_id", CardTable::Work),
    ("coach_interruption", "coach_card_id", CardTable::Work),
    ("coach_interruption", "interrupted_card_id", CardTable::Work),
    ("collaboration_request", "card_id", CardTable::Work),
    ("comment", "card_id", CardTable::Work),
    ("company", "card_id", CardTable::Enquiry),
    ("compliance_capa_action", "card_id", CardTable::Work),
    ("contact", "card_id", CardTable::Enquiry),
    (
        "contact_company_link",
        "company_card_id",
        CardTable::Enquiry,
    ),
    (
        "contact_company_link",
        "contact_card_id",
        CardTable::Enquiry,
    ),
    ("custom_field_value", "card_id", CardTable::Work),
    ("decision", "card_id", CardTable::Work),
    ("demand_sequence_enrollment", "card_id", CardTable::Enquiry),
    ("document", "card_id", CardTable::Work),
    ("lead", "card_id", CardTable::Enquiry),
    ("lead_capture", "card_id", CardTable::Enquiry),
    ("lead_handover", "card_id", CardTable::Enquiry),
    ("lead_link", "lead_card_id", CardTable::Enquiry),
    ("lead_qualification", "card_id", CardTable::Enquiry),
    ("meeting", "card_id", CardTable::Work),
    ("metric_reconciliation", "incident_card_id", CardTable::Work),
    ("opportunity", "card_id", CardTable::Enquiry),
    ("run", "card_id", CardTable::Work),
    ("sales_step", "card_id", CardTable::Enquiry),
    ("sales_transition", "card_id", CardTable::Enquiry),
    ("sdr_handover", "card_id", CardTable::Enquiry),
    ("sdr_qualification", "card_id", CardTable::Enquiry),
    ("task_list", "card_id", CardTable::Work),
    ("tool_call", "card_id", CardTable::Work),
    ("wbs_node", "card_id", CardTable::Work),
    ("work_package_memory", "card_id", CardTable::Work),
    ("work_package_spec", "card_id", CardTable::Work),
];

/// Every column of the schema that refers to a card: a foreign key to `card`, or a uuid that is
/// named `card_id` or `<role>_card_id`.
pub async fn card_columns_tx(
    conn: &mut PgConnection,
) -> Result<Vec<(String, String)>, sqlx::Error> {
    sqlx::query_as(
        "SELECT DISTINCT c.relname::text, a.attname::text
           FROM pg_class c
           JOIN pg_namespace n ON n.oid = c.relnamespace AND n.nspname = 'public'
           JOIN pg_attribute a ON a.attrelid = c.oid AND a.attnum > 0 AND NOT a.attisdropped
          WHERE c.relkind IN ('r', 'p') AND a.atttypid = 'uuid'::regtype
            AND a.attname <> 'id' AND a.attname <> 'tenant_id'
            AND (a.attname ~ '(^|_)card_id$'
                 OR EXISTS (SELECT 1 FROM pg_constraint k
                             WHERE k.conrelid = c.oid AND k.contype = 'f'
                               AND k.confrelid = 'public.card'::regclass
                               AND a.attnum = ANY(k.conkey)))
          ORDER BY 1, 2",
    )
    .fetch_all(&mut *conn)
    .await
}

/// The columns of [`card_columns_tx`] that [`CARD_TABLES`] does not classify.
pub fn unclassified(columns: Vec<(String, String)>) -> Vec<(String, String)> {
    columns
        .into_iter()
        .filter(|(table, column)| {
            !CARD_TABLES
                .iter()
                .any(|(known, name, _)| known == table && name == column)
        })
        .collect()
}

/// The rows that an unclassified table has for this tenant, per table. The rows stay out of the
/// projection, which publishes a table only by a query of its own. A table that the reader of the
/// projection may not read is reported with no number.
pub(crate) async fn unclassified_tables_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<Vec<(String, Option<u64>)>, sqlx::Error> {
    let mut tables: Vec<String> = unclassified(card_columns_tx(&mut *conn).await?)
        .into_iter()
        .map(|(table, _)| table)
        .collect();
    tables.dedup();
    let mut counted = Vec::with_capacity(tables.len());
    for table in tables {
        let (name, readable, per_tenant): (String, bool, bool) = sqlx::query_as(
            "SELECT quote_ident(c.relname), has_table_privilege(c.oid, 'SELECT'),
                    EXISTS (SELECT 1 FROM pg_attribute a
                             WHERE a.attrelid = c.oid AND a.attname = 'tenant_id'
                               AND NOT a.attisdropped)
               FROM pg_class c
              WHERE c.relnamespace = 'public'::regnamespace AND c.relname = $1",
        )
        .bind(&table)
        .fetch_one(&mut *conn)
        .await?;
        let rows = if readable {
            let filter = if per_tenant {
                "tenant_id = $1"
            } else {
                "$1::uuid IS NOT NULL"
            };
            let sql = format!("SELECT count(*) FROM public.{name} WHERE {filter}");
            let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
                .bind(tenant.as_uuid())
                .fetch_one(&mut *conn)
                .await?;
            Some(count.unsigned_abs())
        } else {
            None
        };
        counted.push((table, rows));
    }
    Ok(counted)
}

/// What [`described_cards_tx`] reads of a card.
#[derive(sqlx::FromRow)]
struct OriginCard {
    id: Uuid,
    project_id: Uuid,
    type_code: String,
    parent_id: Option<Uuid>,
    interrupted_id: Option<String>,
    from_enquiry: bool,
    known_origin: bool,
    text: Value,
}

/// The one decision: may a public surface describe this card of this project?
///
/// - An enquiry or a customer record that names the card, or a key an enquiry writes in its
///   `meta`, always withholds it. The type alone does not tell: a book request files its lead
///   under a type the caller chooses.
/// - A card that [`REVIEWED_CARDS`] names with the text it has now is described, also when its
///   type is not listed or its origin is not known.
/// - Any other card needs a type in [`PUBLIC_CARD_TYPES`] and a known origin: a plan node names
///   it, it carries a programme key or a work-package spec, or a person who is a member of the
///   tenant created it. A service writes no creator and an agent may act for a connector, so
///   neither is an origin by itself. A coach card is named after the card it interrupted and has
///   the origin of that card; [`described_cards_by_tx`] follows that reference.
///
/// Nothing depends on the project yet. A later condition on the project belongs here, so that the
/// text of a card, its copies and its approval evidence keep following one answer.
fn may_describe(card: &OriginCard, _project: Uuid, reviewed: bool) -> bool {
    !card.from_enquiry
        && (reviewed
            || (listed(PUBLIC_CARD_TYPES, &card.type_code)
                && (card.known_origin || card.type_code == "coach")))
}

/// The cards of a tenant with what [`may_describe`] asks. It follows a `WITH enquiry`.
const CARDS: &str = "
         SELECT c.id, b.project_id, t.code AS type_code, c.parent_card_id AS parent_id,
                c.meta ->> 'interrupted_card_id' AS interrupted_id,
                (EXISTS (SELECT 1 FROM enquiry e WHERE e.card_id = c.id)
                 OR c.meta ?| ARRAY['lead_source', 'book_request_id', 'book_followup',
                                    'book_followup_request_id', 'email', 'address',
                                    'consent_to_contact']) AS from_enquiry,
                (EXISTS (SELECT 1 FROM wbs_node n
                          WHERE n.tenant_id = c.tenant_id AND n.card_id = c.id)
                 OR NULLIF(btrim(c.meta ->> 'unit_key'), '') IS NOT NULL
                 OR NULLIF(btrim(c.meta ->> 'rework_key'), '') IS NOT NULL
                 OR EXISTS (SELECT 1 FROM work_package_spec s
                             WHERE s.tenant_id = c.tenant_id AND s.card_id = c.id)
                 OR EXISTS (SELECT 1 FROM app_user u
                              JOIN membership m
                                ON m.user_id = u.id AND m.tenant_id = c.tenant_id
                             WHERE u.id = c.created_by AND u.kind = 'human')) AS known_origin,
                -- Every text the pack takes from the card itself, and the number of its lists.
                jsonb_build_array(
                    c.name, c.meta ->> 'rule', c.meta ->> 'severity', c.meta -> 'issue',
                    c.meta ->> 'process_key', c.meta ->> 'plan',
                    (SELECT count(*) FROM task_list l
                      WHERE l.tenant_id = c.tenant_id AND l.card_id = c.id),
                    CASE WHEN t.code = 'incident' THEN jsonb_build_array(
                        c.meta ->> 'service', c.meta ->> 'detected_at', c.meta ->> 'triaged_at',
                        c.meta ->> 'mitigated_at', c.meta ->> 'resolved_at',
                        c.meta ->> 'runbook_procedure_id', c.meta ->> 'postmortem_asset_id')
                    END) AS text
           FROM card c
           JOIN card_type t ON t.id = c.card_type_id AND t.tenant_id = c.tenant_id
           JOIN board b ON b.id = c.board_id AND b.tenant_id = c.tenant_id
          WHERE c.tenant_id = $1";

/// The cards whose text a public surface may carry, by [`may_describe`].
///
/// Two references carry a title across cards, so they are followed: the interrupted card and the
/// parent. A coach card that names no card is withheld, unless it was reviewed: nothing here can
/// tell what its title repeats.
pub(crate) async fn described_cards_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
) -> Result<HashSet<Uuid>, sqlx::Error> {
    described_cards_by_tx(conn, tenant, REVIEWED_CARDS).await
}

/// [`described_cards_tx`] with another list of reviewed cards, so that a test can bring its own.
#[doc(hidden)]
pub async fn described_cards_by_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    reviewed_cards: &str,
) -> Result<HashSet<Uuid>, sqlx::Error> {
    let enquiry: Vec<String> = CARD_TABLES
        .iter()
        .filter(|(.., class)| *class == CardTable::Enquiry)
        .map(|(table, column, _)| {
            format!("SELECT {column} AS card_id FROM {table} WHERE tenant_id = $1")
        })
        .collect();
    let sql = format!(
        "WITH enquiry AS ({enquiry}) {CARDS}",
        enquiry = enquiry.join(" UNION ")
    );
    let cards: Vec<OriginCard> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .bind(tenant.as_uuid())
        .fetch_all(&mut *conn)
        .await?;

    let reviewed: HashSet<Uuid> = cards
        .iter()
        .filter(|card| is_reviewed(reviewed_cards, card.id, &card.text))
        .map(|card| card.id)
        .collect();
    let mut described: HashMap<Uuid, &OriginCard> = cards
        .iter()
        .filter(|card| may_describe(card, card.project_id, reviewed.contains(&card.id)))
        .map(|card| (card.id, card))
        .collect();
    // Each pass removes at least one card, so the loop ends.
    loop {
        let hidden: Vec<Uuid> = described
            .values()
            .filter(|card| {
                let source_public = match &card.interrupted_id {
                    Some(id) => Uuid::parse_str(id).is_ok_and(|id| described.contains_key(&id)),
                    None => card.type_code != "coach" || reviewed.contains(&card.id),
                };
                let parent_public = card.parent_id.is_none_or(|id| described.contains_key(&id));
                !(source_public && parent_public)
            })
            .map(|card| card.id)
            .collect();
        if hidden.is_empty() {
            break;
        }
        for id in hidden {
            described.remove(&id);
        }
    }
    Ok(described.into_keys().collect())
}

#[cfg(test)]
mod tests {
    use super::{PUBLIC_CARD_TYPES, REVIEWED_CARDS, card_text_checksum, is_reviewed, listed};
    use serde_json::json;
    use uuid::Uuid;

    #[test]
    fn a_type_is_public_only_as_a_whole_line_of_the_list() {
        assert!(listed(PUBLIC_CARD_TYPES, "development_chore"));
        for code in ["", "development", "crm_lead", "lead", "meeting", "feature"] {
            assert!(!listed(PUBLIC_CARD_TYPES, code), "{code}");
        }
        assert!(!listed("# note\nchore", "# note"));
    }

    /// `scripts/ci/tests/public_cards.sh` holds the same text and the same checksum.
    #[test]
    fn a_reviewed_card_is_named_with_the_text_it_had() {
        let text = json!(["Sweep \u{2014} \"caf\u{e9}\"\n", null, "sev2", {"b": 1, "a": [76]}, null, null, 0, null]);
        let sum = "37ff80ed1d55276050e43775076711cd03dd4fd8ce9ac0ab7836abdbc59e7ff5";
        assert_eq!(card_text_checksum(&text), sum);
        let card = Uuid::from_u128(7);
        let list = format!("# note\n{card} {sum} 2026-12-31 reader\n");
        assert!(is_reviewed(&list, card, &text));
        assert!(!is_reviewed(&list, Uuid::from_u128(8), &text));
        assert!(!is_reviewed(&list, card, &json!(["Swept"])));
        assert!(!is_reviewed(&format!("{card}\n"), card, &text));
        assert!(!is_reviewed(
            &format!("# {card} {sum} 2026-12-31 reader\n"),
            card,
            &text
        ));
    }

    #[test]
    fn every_reviewed_line_is_a_card_a_checksum_a_date_and_a_role() {
        for line in REVIEWED_CARDS.lines().filter(|line| !line.starts_with('#')) {
            let words: Vec<&str> = line.split(' ').collect();
            let [card, sum, date, role] = words.as_slice() else {
                panic!("not four words: {line}");
            };
            assert!(
                Uuid::parse_str(card).is_ok_and(|id| id.to_string() == *card),
                "{line}"
            );
            assert!(
                sum.len() == 64 && sum.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "{line}"
            );
            assert!(date.len() == 10 && !role.is_empty(), "{line}");
        }
    }
}
