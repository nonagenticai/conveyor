//! The manifest-driven `Idempotency-Key` rule for console writes (conveyor#2723).
//!
//! `GET /api/actions` is the console's contract: an action it declares `idempotent = false`
//! (or leaves the flag off, which reads as false) is not safe to repeat and every invocation
//! carries a fresh `Idempotency-Key`. An action declared `idempotent = true` — a read or an
//! idempotent write — carries none, and an action absent from the manifest is never granted so
//! a key would only suggest a call the server refuses. This is the same rule the walk applies
//! (`crates/walk-game/src/platform/manifest.rs::needs_idempotency_key`,
//! `apps/walk/src/api/idempotency.js`, #1028).
//!
//! Pure Rust with no DOM, so the rule compiles on the host target and is unit-tested without a
//! browser (`cargo test -p conveyor-web --lib`).
#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

/// One manifest row's idempotency declaration, as `GET /api/actions` carries it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdempotencyEntry {
    /// The action name (`cards.create`).
    pub name: String,
    /// Whether repeating the call is safe (the server's claim, never the client's).
    pub idempotent: bool,
}

/// Whether `name` needs a fresh `Idempotency-Key`: it is in the manifest and not declared
/// idempotent. An action absent from the manifest returns `false` — it is not granted, so a key
/// would suggest a call the server would refuse.
pub fn needs_idempotency_key(entries: &[IdempotencyEntry], name: &str) -> bool {
    entries
        .iter()
        .find(|entry| entry.name == name)
        .is_some_and(|entry| !entry.idempotent)
}

/// The key one invocation sends. A caller-supplied key is kept; otherwise a manifest action
/// that is not declared idempotent gets a fresh key from `mint`, and an idempotent read gets
/// none.
pub fn resolve_idempotency_key(
    entries: &[IdempotencyEntry],
    name: &str,
    supplied: Option<String>,
    mint: impl FnOnce() -> String,
) -> Option<String> {
    if supplied.is_some() {
        return supplied;
    }
    if needs_idempotency_key(entries, name) {
        return Some(mint());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<IdempotencyEntry> {
        vec![
            IdempotencyEntry {
                name: "cards.create".to_owned(),
                idempotent: false,
            },
            IdempotencyEntry {
                name: "boards.get".to_owned(),
                idempotent: true,
            },
            IdempotencyEntry {
                name: "meetings.schedule".to_owned(),
                idempotent: false,
            },
        ]
    }

    #[test]
    fn only_non_idempotent_manifest_actions_need_a_key() {
        let entries = entries();
        assert!(needs_idempotency_key(&entries, "cards.create"));
        assert!(!needs_idempotency_key(&entries, "boards.get"));
        // Absent from the manifest: never granted, so no key.
        assert!(!needs_idempotency_key(&entries, "cards.archive"));
        assert!(!needs_idempotency_key(&[], "cards.create"));
    }

    #[test]
    fn a_non_idempotent_write_gets_a_fresh_key() {
        let key =
            resolve_idempotency_key(&entries(), "cards.create", None, || "fresh-key".to_owned());
        assert_eq!(key.as_deref(), Some("fresh-key"));
    }

    #[test]
    fn an_idempotent_read_gets_no_key() {
        let key = resolve_idempotency_key(&entries(), "boards.get", None, || {
            "must-not-be-used".to_owned()
        });
        assert_eq!(key, None);
    }

    #[test]
    fn a_caller_supplied_key_is_kept_without_minting() {
        let key = resolve_idempotency_key(
            &entries(),
            "boards.get",
            Some("caller-key".to_owned()),
            || panic!("the caller supplied the key"),
        );
        assert_eq!(key.as_deref(), Some("caller-key"));
    }
}
