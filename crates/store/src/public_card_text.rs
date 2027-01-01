//! Which cards a public surface may describe (the card part of #4599).
//!
//! [`described_cards_tx`] is the one rule for the text of a card. The snapshot asks it, and every
//! public file of the pack is made from the snapshot. A card is described only when its type was
//! reviewed, its origin is known and it did not come from an enquiry. Everything else is withheld:
//! a rule that lists what is private misses the next type, the next connector and the next import.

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

/// The cards without a known origin whose text a reader reviewed, one by one.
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

/// What [`described_cards_tx`] reads of a card.
#[derive(sqlx::FromRow)]
struct OriginCard {
    id: Uuid,
    type_code: String,
    parent_id: Option<Uuid>,
    interrupted_id: Option<String>,
    from_enquiry: bool,
    known_origin: bool,
    text: Value,
}

/// The cards whose text a public surface may carry.
///
/// - The type is in [`PUBLIC_CARD_TYPES`].
/// - No enquiry or customer record names the card, and its `meta` has no key an enquiry writes.
///   The type alone does not tell: a book request files its lead under a type the caller chooses.
/// - The origin is known: a plan node names the card, it carries a programme key or a
///   work-package spec, or a person who is a member of the tenant created it. A service writes no
///   creator and an agent may act for a connector, so neither is an origin by itself. A coach card
///   is named after the card it interrupted, and has the origin of that card.
/// - A card without a known origin is described when [`REVIEWED_CARDS`] names it with the text it
///   has now. The type, the enquiry and the two references below still count.
/// - Two references carry a title across cards, so they are followed: the interrupted card and
///   the parent. A coach card that names no card is withheld, unless it was reviewed: nothing here
///   can tell what its title repeats.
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
    let cards: Vec<OriginCard> = sqlx::query_as(
        "WITH enquiry AS (
             SELECT card_id FROM lead_capture WHERE tenant_id = $1
             UNION SELECT card_id FROM lead WHERE tenant_id = $1
             UNION SELECT lead_card_id FROM campaign WHERE tenant_id = $1
             UNION SELECT lead_card_id FROM lead_link WHERE tenant_id = $1
             UNION SELECT lead_card_id FROM book_request WHERE tenant_id = $1
             UNION SELECT card_id FROM book_coaching_session WHERE tenant_id = $1
             UNION SELECT card_id FROM lead_qualification WHERE tenant_id = $1
             UNION SELECT card_id FROM lead_handover WHERE tenant_id = $1
             UNION SELECT card_id FROM sales_transition WHERE tenant_id = $1
             UNION SELECT card_id FROM sales_step WHERE tenant_id = $1
             UNION SELECT card_id FROM opportunity WHERE tenant_id = $1
             UNION SELECT card_id FROM company WHERE tenant_id = $1
             UNION SELECT card_id FROM contact WHERE tenant_id = $1
             UNION SELECT card_id FROM sdr_qualification WHERE tenant_id = $1
             UNION SELECT card_id FROM sdr_handover WHERE tenant_id = $1
             UNION SELECT card_id FROM demand_sequence_enrollment WHERE tenant_id = $1
         )
         SELECT c.id, t.code AS type_code, c.parent_card_id AS parent_id,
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
          WHERE c.tenant_id = $1",
    )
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
        .filter(|card| {
            listed(PUBLIC_CARD_TYPES, &card.type_code)
                && !card.from_enquiry
                && (card.known_origin || card.type_code == "coach" || reviewed.contains(&card.id))
        })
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
        assert!(!is_reviewed(&format!("{card}\n#{list}"), card, &text));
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
