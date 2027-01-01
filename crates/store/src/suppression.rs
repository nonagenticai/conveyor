#![forbid(unsafe_code)]
//! Who may not be contacted (#4773): one check for every path that sends or hands over.
//!
//! Two tables say no. `email_suppression` holds addresses somebody put on the list.
//! `erased_address_fingerprint` holds people whose data was erased on request: only a keyed
//! fingerprint, because a plain hash of an address can be guessed by hashing known addresses.
//!
//! ```text
//! key   = base64(CONVEYOR_ERASURE_FINGERPRINT_KEY)   32 bytes, from the environment, never stored
//! print = HKDF-SHA256(ikm = key, salt = tenant id, info = "conveyor-erasure-v1:" ‖ address)
//! ```
//!
//! The variable may hold several keys separated by commas. The first one makes new fingerprints;
//! the others still recognise old ones, which cannot be made again because the address is gone.
//!
//! The check fails closed: a tenant with a fingerprint whose key is missing gets
//! [`KeyUnavailable`], never "not suppressed".

use std::sync::Mutex;

use base64::Engine as _;
use conveyor_domain::TenantId;
use hkdf::Hkdf;
use sha2::Sha256;
use sqlx::PgConnection;
use uuid::Uuid;

/// The environment variable that holds the key.
pub const FINGERPRINT_KEY_ENV: &str = "CONVEYOR_ERASURE_FINGERPRINT_KEY";

/// The reason reported for an erased person. It names no one.
pub const ERASED_REASON: &str = "erased on request";

/// The fingerprint key is missing, malformed, or not the one a stored fingerprint was made with.
#[derive(Debug, thiserror::Error)]
#[error("the erasure fingerprint key is not available (CONVEYOR_ERASURE_FINGERPRINT_KEY)")]
pub struct KeyUnavailable;

impl KeyUnavailable {
    /// Whether a database error carries this refusal (see [`reason_tx`]).
    pub fn is_in(error: &sqlx::Error) -> bool {
        matches!(error, sqlx::Error::Configuration(inner) if inner.is::<Self>())
    }
}

/// One fingerprint as stored.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fingerprint {
    /// 64 hex characters.
    pub value: String,
    /// Which key made it: 16 hex characters that do not reveal the key.
    pub key_id: String,
}

/// The keys of this process.
#[derive(Clone)]
pub struct Keyring {
    keys: Vec<(String, [u8; 32])>,
}

impl std::fmt::Debug for Keyring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Keyring")
            .field("keys", &format_args!("<{} redacted>", self.keys.len()))
            .finish()
    }
}

impl Keyring {
    /// Read the variable's value: one or more base64 keys of 32 bytes, separated by commas.
    pub fn parse(raw: Option<&str>) -> Result<Self, KeyUnavailable> {
        let mut keys = Vec::new();
        for part in raw.unwrap_or_default().split(',') {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(part.trim())
                .map_err(|_| KeyUnavailable)?;
            let key: [u8; 32] = bytes.try_into().map_err(|_| KeyUnavailable)?;
            let mut id = [0u8; 8];
            Hkdf::<Sha256>::new(None, &key)
                .expand(b"conveyor-erasure-key-id", &mut id)
                .map_err(|_| KeyUnavailable)?;
            keys.push((hex(&id), key));
        }
        Ok(Self { keys })
    }

    /// The fingerprint a new erasure stores.
    pub fn current(&self, tenant: TenantId, address: &str) -> Result<Fingerprint, KeyUnavailable> {
        let (id, _) = self.keys.first().ok_or(KeyUnavailable)?;
        self.with_key(id, tenant, address)
    }

    /// The fingerprint made with one named key.
    fn with_key(
        &self,
        key_id: &str,
        tenant: TenantId,
        address: &str,
    ) -> Result<Fingerprint, KeyUnavailable> {
        let (_, key) = self
            .keys
            .iter()
            .find(|(id, _)| id == key_id)
            .ok_or(KeyUnavailable)?;
        let mut info = b"conveyor-erasure-v1:".to_vec();
        info.extend_from_slice(normalised(address).as_bytes());
        let mut out = [0u8; 32];
        Hkdf::<Sha256>::new(Some(tenant.as_uuid().as_bytes()), key)
            .expand(&info, &mut out)
            .map_err(|_| KeyUnavailable)?;
        Ok(Fingerprint {
            value: hex(&out),
            key_id: key_id.to_owned(),
        })
    }
}

/// The keys of this process, read from the environment once and cached.
static KEYRING: Mutex<Option<Keyring>> = Mutex::new(None);

pub fn keyring() -> Result<Keyring, KeyUnavailable> {
    let mut guard = KEYRING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if guard.is_none() {
        *guard = Keyring::parse(std::env::var(FINGERPRINT_KEY_ENV).ok().as_deref()).ok();
    }
    guard.clone().ok_or(KeyUnavailable)
}

/// Reset the cached keyring so a test can change the environment mid-process. Compiled only in
/// debug (test) builds; the release binary has no way to change the key after it first reads it.
#[cfg(debug_assertions)]
pub fn reset_keyring_for_tests() {
    let mut guard = KEYRING
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = None;
}

/// An address as the whole service compares it: trimmed and in lower case.
pub fn normalised(address: &str) -> String {
    address.trim().to_lowercase()
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn lock_name(tenant: TenantId, address: &str) -> String {
    format!("contact:{}:{}", tenant.as_uuid(), normalised(address))
}

/// Take the address for an erasure; `false` when a message to it is under way.
///
/// It never waits: a sender holds its shared lock until its mail is out and recorded.
pub async fn try_lock_address_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    address: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar("SELECT pg_try_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(lock_name(tenant, address))
        .fetch_one(&mut *conn)
        .await
}

/// Why an address may not be contacted; `None` when it may.
///
/// It holds a shared lock on the address until the caller's transaction ends, so an erasure never
/// runs between this answer and the message that follows from it. A missing key is
/// `sqlx::Error::Configuration` around [`KeyUnavailable`].
pub async fn reason_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    address: &str,
) -> Result<Option<String>, sqlx::Error> {
    sqlx::query("SELECT pg_advisory_xact_lock_shared(hashtextextended($1, 0))")
        .bind(lock_name(tenant, address))
        .execute(&mut *conn)
        .await?;
    let listed: Option<String> = sqlx::query_scalar(
        "SELECT reason FROM email_suppression WHERE tenant_id = $1 AND address = $2",
    )
    .bind(tenant.as_uuid())
    .bind(address)
    .fetch_optional(&mut *conn)
    .await?;
    if listed.is_some() {
        return Ok(listed);
    }
    let key_ids: Vec<String> = sqlx::query_scalar(
        "SELECT DISTINCT key_id FROM erased_address_fingerprint WHERE tenant_id = $1",
    )
    .bind(tenant.as_uuid())
    .fetch_all(&mut *conn)
    .await?;
    if key_ids.is_empty() {
        return Ok(None);
    }
    let unavailable = |error: KeyUnavailable| sqlx::Error::Configuration(Box::new(error));
    let keys = keyring().map_err(unavailable)?;
    let mut candidates = Vec::with_capacity(key_ids.len());
    for key_id in &key_ids {
        candidates.push(
            keys.with_key(key_id, tenant, address)
                .map_err(unavailable)?
                .value,
        );
    }
    let erased: bool = sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM erased_address_fingerprint
              WHERE tenant_id = $1 AND fingerprint = ANY($2))",
    )
    .bind(tenant.as_uuid())
    .bind(&candidates)
    .fetch_one(&mut *conn)
    .await?;
    Ok(erased.then(|| ERASED_REASON.to_owned()))
}

/// Remember that an erased person is not contacted again.
pub async fn remember_tx(
    conn: &mut PgConnection,
    tenant: TenantId,
    erasure_id: Uuid,
    fingerprint: &Fingerprint,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO erased_address_fingerprint (tenant_id, fingerprint, key_id, erasure_id)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (tenant_id, fingerprint) DO NOTHING",
    )
    .bind(tenant.as_uuid())
    .bind(&fingerprint.value)
    .bind(&fingerprint.key_id)
    .bind(erasure_id)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(byte: u8) -> String {
        base64::engine::general_purpose::STANDARD.encode([byte; 32])
    }

    fn tenant(byte: u8) -> TenantId {
        TenantId::from_uuid(Uuid::from_bytes([byte; 16])).expect("a tenant id")
    }

    #[test]
    fn a_missing_or_malformed_key_is_refused() {
        let short = base64::engine::general_purpose::STANDARD.encode([1u8; 16]);
        let second_bad = format!("{},nonsense", key(1));
        for raw in [
            None,
            Some(""),
            Some("not base64!"),
            Some(short.as_str()),
            Some(second_bad.as_str()),
        ] {
            assert!(Keyring::parse(raw).is_err(), "{raw:?}");
        }
    }

    #[test]
    fn a_fingerprint_depends_on_the_key_the_tenant_and_the_address_only() {
        let first = Keyring::parse(Some(&key(1))).expect("a key");
        let print = first.current(tenant(7), "A@Example.com ").expect("a print");
        assert_eq!(
            print,
            first.current(tenant(7), "a@example.com").expect("same")
        );
        assert_ne!(
            print.value,
            first.current(tenant(8), "a@example.com").expect("x").value
        );
        assert_ne!(
            print.value,
            first.current(tenant(7), "b@example.com").expect("x").value
        );
        let second = Keyring::parse(Some(&key(2))).expect("a key");
        let other = second.current(tenant(7), "a@example.com").expect("x");
        assert_ne!(print.value, other.value);
        assert_ne!(print.key_id, other.key_id);
    }

    #[test]
    fn an_older_key_still_recognises_its_fingerprints() {
        let old = Keyring::parse(Some(&key(1))).expect("a key");
        let print = old.current(tenant(7), "a@example.com").expect("a print");
        let both = Keyring::parse(Some(&format!("{}, {}", key(2), key(1)))).expect("two keys");
        assert_eq!(
            both.with_key(&print.key_id, tenant(7), "a@example.com")
                .expect("the older key"),
            print
        );
        let only_new = Keyring::parse(Some(&key(2))).expect("a key");
        assert!(
            only_new
                .with_key(&print.key_id, tenant(7), "a@example.com")
                .is_err()
        );
    }

    #[test]
    fn the_debug_text_shows_no_key() {
        let text = format!("{:?}", Keyring::parse(Some(&key(1))).expect("a key"));
        assert!(
            !text.contains(&key(1)) && text.contains("redacted"),
            "{text}"
        );
    }
}
