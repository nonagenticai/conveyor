//! The tenant rule (issue #1546): when a signed-in caller must choose, and which membership a
//! choice names.
//!
//! The server never guesses a tenant (`crates/auth/src/authn.rs` `select_membership`): a caller
//! with several memberships and no `X-Active-Tenant` is refused with 400
//! `active_tenant_required`. The game must therefore ask. This module is the rule half — native
//! and tested — so the runtime only carries the state and the panel only draws what it says.

use serde_json::Value;

/// One tenant the principal belongs to, as `/api/me` names it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Membership {
    /// The tenant id sent as `X-Active-Tenant`.
    pub id: String,
    /// The tenant's slug (display and the e2e's key).
    pub slug: String,
    /// The tenant's display name.
    pub name: String,
    /// `owner | admin | member | viewer`.
    pub role: String,
}

/// The memberships `/api/me` answered, in its order. A row without a `tenant_id` is not a
/// membership and is skipped rather than guessed at.
pub fn memberships_from(me: &Value) -> Vec<Membership> {
    me.get("memberships")
        .and_then(Value::as_array)
        .map(|rows| {
            rows.iter()
                .filter_map(|row| {
                    let id = row.get("tenant_id").and_then(Value::as_str)?;
                    Some(Membership {
                        id: id.to_string(),
                        slug: row
                            .get("slug")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        name: row
                            .get("name")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                        role: row
                            .get("role")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string(),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// The tenant a sign-in resolves to without asking: the server's active tenant when it named
/// one, else the only membership when there is exactly one.
pub fn choose_active(active: Option<&str>, memberships: &[Membership]) -> Option<String> {
    if let Some(active) = active.filter(|value| !value.is_empty()) {
        return Some(active.to_string());
    }
    match memberships {
        [one] => Some(one.id.clone()),
        _ => None,
    }
}

/// Whether the caller must choose: several memberships and no active tenant. This is the one
/// case the server refuses to resolve, and the game must not call `/api/actions` before it is.
pub fn needs_choice(active: Option<&str>, memberships: &[Membership]) -> bool {
    active.filter(|value| !value.is_empty()).is_none() && memberships.len() > 1
}

/// The membership a choice names, or `None` when the id is not one of the caller's own rows.
pub fn find<'a>(memberships: &'a [Membership], id: &str) -> Option<&'a Membership> {
    memberships.iter().find(|row| row.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_me_document_names_every_membership() {
        let me = json!({
            "principal": { "display_name": "georgiedekker", "subject": "sub-1" },
            "active_tenant": Value::Null,
            "memberships": [
                { "tenant_id": "t-1", "slug": "nonagentic", "name": "Nonagentic", "role": "owner" },
                { "tenant_id": "t-2", "slug": "demo", "name": "Demo", "role": "viewer" },
                { "slug": "no-id" },
            ],
        });
        let rows = memberships_from(&me);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].id, "t-1");
        assert_eq!(rows[1].slug, "demo");
        assert_eq!(rows[1].role, "viewer");
    }

    #[test]
    fn a_named_tenant_is_kept_and_a_single_membership_is_picked() {
        let one = vec![Membership {
            id: "t-1".to_string(),
            ..Default::default()
        }];
        assert_eq!(choose_active(Some("t-9"), &one), Some("t-9".to_string()));
        assert_eq!(choose_active(None, &one), Some("t-1".to_string()));
    }

    #[test]
    fn several_memberships_and_no_active_tenant_must_choose() {
        let rows = vec![
            Membership {
                id: "t-1".to_string(),
                ..Default::default()
            },
            Membership {
                id: "t-2".to_string(),
                ..Default::default()
            },
        ];
        // The measured failure: this caller got 400 active_tenant_required on /api/actions.
        assert!(needs_choice(None, &rows));
        assert!(!needs_choice(Some("t-2"), &rows));
        assert_eq!(choose_active(None, &rows), None);
    }

    #[test]
    fn a_choice_must_name_one_of_the_callers_own_rows() {
        let rows = vec![Membership {
            id: "t-1".to_string(),
            slug: "nonagentic".to_string(),
            ..Default::default()
        }];
        assert_eq!(
            find(&rows, "t-1").map(|row| row.slug.as_str()),
            Some("nonagentic")
        );
        assert!(find(&rows, "t-2").is_none());
        assert!(find(&rows, "nonagentic").is_none());
    }

    #[test]
    fn no_memberships_is_not_a_choice() {
        // Since #4430 a 200 /api/me can mean zero memberships for an authenticated human (a
        // workspace-less platform admin). The rule still treats it as nothing to choose — the
        // picker is for several rows; zero rows is the separate no-workspace state
        // (`session_flow::tenant_state`).
        assert!(!needs_choice(None, &[]));
        assert_eq!(choose_active(None, &[]), None);
    }
}
