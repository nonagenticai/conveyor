//! The action manifest (`GET /api/actions`) and its idempotency rule.
//!
//! The manifest is the authority on what the caller's role may invoke and on which writes are
//! safe to repeat (`apps/walk/src/api/idempotency.js` is the JS client's same rule, #1028).
//! A write the manifest does not declare idempotent carries a fresh `Idempotency-Key`; an
//! action absent from the manifest has never been granted, so the answer is irrelevant.

/// One manifest entry: the fields this bridge reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestEntry {
    /// The action name (`decisions.create`).
    pub name: String,
    /// Whether repeating the call is safe (the server's claim, never the client's).
    pub idempotent: bool,
    /// `internal` or a public kind.
    pub kind: String,
    /// `read`, `write`, `destructive`, …; empty when the manifest does not say.
    pub effect: String,
}

/// Parses the `/api/actions` envelope (`{"actions": [...]}`). Unknown entries are skipped,
/// never fabricated: a manifest that cannot be read is an empty grant, not a full one.
pub fn parse(json: &str) -> Vec<ManifestEntry> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else {
        return Vec::new();
    };
    let Some(actions) = value.get("actions").and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    actions
        .iter()
        .filter_map(|action| {
            let name = action.get("name")?.as_str()?.to_string();
            if name.is_empty() {
                return None;
            }
            Some(ManifestEntry {
                name,
                idempotent: action
                    .get("idempotent")
                    .and_then(serde_json::Value::as_bool)
                    .unwrap_or(false),
                kind: action
                    .get("kind")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                effect: action
                    .get("effect")
                    .and_then(serde_json::Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            })
        })
        .collect()
}

/// Whether `name` needs a fresh `Idempotency-Key`: it is in the manifest and not declared
/// idempotent. An action the manifest does not carry returns `false` — it cannot be invoked
/// at all, so a key would suggest a call the server would refuse.
pub fn needs_idempotency_key(entries: &[ManifestEntry], name: &str) -> bool {
    match entries.iter().find(|entry| entry.name == name) {
        Some(entry) => !entry.idempotent,
        None => false,
    }
}

/// Whether `name` changes something. An idempotent action can still be a write
/// (`messages.resolve`), so the declared effect decides; without one, a call that is not safe
/// to repeat counts as a write.
pub fn is_write(entries: &[ManifestEntry], name: &str) -> bool {
    entries
        .iter()
        .find(|entry| entry.name == name)
        .is_some_and(|entry| match entry.effect.as_str() {
            "" => !entry.idempotent,
            effect => effect != "read",
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
        "actions": [
            {"name": "decisions.create", "kind": "internal", "idempotent": false},
            {"name": "decisions.list", "kind": "internal", "idempotent": true},
            {"name": "cards.get"}
        ]
    }"#;

    #[test]
    fn parses_the_manifest_envelope() {
        let entries = parse(SAMPLE);
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].name, "decisions.create");
        assert!(!entries[0].idempotent);
        assert!(entries[1].idempotent);
        // A missing `idempotent` is not a promise: it reads as false.
        assert!(!entries[2].idempotent);
    }

    #[test]
    fn an_unreadable_manifest_grants_nothing() {
        assert!(parse("not json").is_empty());
        assert!(parse("{}").is_empty());
        assert!(parse(r#"{"actions": "nope"}"#).is_empty());
        assert!(parse(r#"{"actions": [{"kind": "internal"}]}"#).is_empty());
    }

    #[test]
    fn only_non_idempotent_manifest_actions_need_a_key() {
        let entries = parse(SAMPLE);
        assert!(needs_idempotency_key(&entries, "decisions.create"));
        assert!(!needs_idempotency_key(&entries, "decisions.list"));
        // Absent from the manifest: never granted, so no key — the call is not made.
        assert!(!needs_idempotency_key(&entries, "decisions.archive"));
        assert!(!needs_idempotency_key(&[], "decisions.create"));
    }

    #[test]
    fn the_declared_effect_tells_a_write_from_a_read() {
        let entries = parse(
            r#"{"actions": [
                {"name": "messages.list", "idempotent": true, "effect": "read"},
                {"name": "messages.resolve", "idempotent": true, "effect": "write"},
                {"name": "research.screen_score", "idempotent": false, "effect": "read"}
            ]}"#,
        );
        assert!(!is_write(&entries, "messages.list"));
        assert!(is_write(&entries, "messages.resolve"));
        assert!(!is_write(&entries, "research.screen_score"));
        let silent = parse(SAMPLE);
        assert!(is_write(&silent, "decisions.create"));
        assert!(!is_write(&silent, "decisions.list"));
        assert!(!is_write(&silent, "decisions.archive"));
    }
}
