//! The object store: MinIO behind one bucket, one key scheme (S09 §5.2).
//!
//! **No presigned URLs, ever.** A presigned URL is a time-bombed authorization decision taken by a service
//! that cannot see the caller — the conveyor is the sole authorizer of every byte it serves, so bytes leave
//! through `GET /api/documents/{id}/content` (and the `documents.download` action) after the same tenant check
//! as every other read. The store credential never reaches a client.
//!
//! The key is `tenant/<tenant>/<document>/<content-hash-prefix>`: tenant-scoped so a bucket listing is not a
//! data leak, and content-addressed enough that two identical uploads in one tenant share a key only if they
//! share every byte (the row still gets its own id and its own key suffix when the hash repeats — see
//! `key_for`). The prefix is the same one the job-storage adapter uses (§11.10); a key outside it is refused
//! before it reaches the store.
//!
//! The documents adapter reads its endpoint from the environment, in the same spirit as
//! `service_url`:
//!
//! | variable | meaning |
//! |---|---|
//! | `CONVEYOR_S3_ENDPOINT` | e.g. `http://minio.example.com:8389`; absent ⇒ object storage is unavailable |
//! | `CONVEYOR_S3_ACCESS_KEY` / `CONVEYOR_S3_SECRET_KEY` | service credentials |
//! | `CONVEYOR_S3_BUCKET` | default `conveyor-documents` |
//! | `CONVEYOR_S3_REGION` | default `us-east-1` (MinIO ignores it; the S3 signer does not) |
//!
//! The **job storage** adapter (§11.10) does not read process-environment credentials: it opens
//! the tenant's sealed MinIO credential profile ([`MINIO_PROFILE_SECRET`]) and every sealed write
//! requests SSE-S3 (`AES256`). There is no encryption-disabling escape: an unreadable profile is
//! [`ObjectError::Unavailable`] → `503 storage_unavailable`, never a silent fallback.
//!
//! A missing configuration is [`ObjectError::Unavailable`] — a document action answers 503, never a silent
//! write to somewhere else. There is no local-disk fallback: bytes that live on a pod die with the pod.

use bytes::Bytes;
use object_store::ObjectStore;
use serde::Deserialize;
// object_store 0.14 moved the high-level put/get/head/delete methods onto
// `ObjectStoreExt` (the `ObjectStore` trait keeps the low-level transport methods
// and is what the dyn store is typed as). Both must be in scope.
use object_store::ObjectStoreExt;
use object_store::aws::{AmazonS3Builder, AmazonS3ConfigKey};
use object_store::path::Path as ObjectPath;
use std::sync::Arc;
use std::sync::OnceLock;
use uuid::Uuid;

/// The default bucket.
pub const DEFAULT_BUCKET: &str = "conveyor-documents";

/// The SSE-S3 algorithm the sealed adapter asks for (§11.10).
pub const SSE_AES256: &str = "AES256";

/// The tenant secret that stores the sealed MinIO credential profile (§11.10).
///
/// The value is a JSON [`MinioProfile`]; it is sealed through the platform's secret store and is
/// opened only inside the process that talks to MinIO. A job never sees it.
pub const MINIO_PROFILE_SECRET: &str = "minio.profile";

/// The `object_store` configuration key for the SSE algorithm (its `FromStr` accepts this
/// spelling; parsed rather than matched on a private enum variant).
const SSE_CONFIG_KEY: &str = "server_side_encryption";

/// Why an object operation failed.
#[derive(Debug, thiserror::Error)]
pub enum ObjectError {
    /// No readable object-store configuration (no endpoint, or no readable sealed profile).
    #[error("object storage is not configured")]
    Unavailable,
    /// No object at that key.
    #[error("the object does not exist")]
    NotFound,
    /// The store refused or failed the call.
    #[error("object storage: {0}")]
    Store(String),
}

/// A handle to the one bucket this service uses.
#[derive(Clone)]
pub struct Objects {
    store: Arc<dyn ObjectStore>,
    bucket: String,
}

impl std::fmt::Debug for Objects {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Objects")
            .field("bucket", &self.bucket)
            .finish()
    }
}

/// The sealed MinIO credential profile the job storage adapter resolves (§11.10).
///
/// The profile lives encrypted in the tenant's `secret` table under [`MINIO_PROFILE_SECRET`]. It
/// is the only source of the endpoint and keys for the job storage adapter: there is no
/// process-environment credential fallback. `backend: "memory"` is the isolated test harness's
/// in-memory backend (no wire, no credentials); any other value (default `"s3"`) requires an
/// `endpoint`, an `access_key` and a `secret_key`.
#[derive(Clone, Debug, Deserialize)]
pub struct MinioProfile {
    /// `"s3"` (default) or `"memory"` (the isolated test harness).
    #[serde(default)]
    pub backend: Option<String>,
    /// The S3-compatible endpoint, e.g. `http://minio.example.com:8389`.
    #[serde(default)]
    pub endpoint: Option<String>,
    /// The S3 access key id.
    #[serde(default, alias = "access_key_id")]
    pub access_key: Option<String>,
    /// The S3 secret access key.
    #[serde(default, alias = "secret_access_key")]
    pub secret_key: Option<String>,
    /// The bucket; defaults to [`DEFAULT_BUCKET`].
    #[serde(default)]
    pub bucket: Option<String>,
    /// The signing region; defaults to `us-east-1`.
    #[serde(default)]
    pub region: Option<String>,
}

impl MinioProfile {
    /// The isolated test harness's in-memory profile (no wire, no credentials).
    pub fn memory() -> Self {
        Self {
            backend: Some("memory".to_owned()),
            endpoint: None,
            access_key: None,
            secret_key: None,
            bucket: None,
            region: None,
        }
    }
}

/// The one in-memory store per process: `from_env` is called per action, and a fresh in-memory
/// store each time would make an upload invisible to the download that follows it.
fn shared_memory_store() -> Arc<dyn ObjectStore> {
    static MEMORY: OnceLock<Arc<dyn ObjectStore>> = OnceLock::new();
    MEMORY
        .get_or_init(|| Arc::new(object_store::memory::InMemory::new()))
        .clone()
}

impl Objects {
    /// Build from the environment; `None` when the endpoint is absent.
    ///
    /// ⚠️ `CONVEYOR_S3_BACKEND=memory` selects `object_store`'s own in-memory backend. It exists for the test
    /// suite: the MinIO image cannot be pulled on every dev box (`minio/minio` is not reachable from this
    /// one), and a hand-written fake would prove nothing about the crate's semantics. It is the same
    /// `ObjectStore` trait behind the same key scheme, so put/get/delete/head — the contract this module
    /// owns — are real. What it does NOT prove is the S3 wire: endpoint, path-style addressing and SigV4.
    /// That leg is proved against a real S3-compatible server by `scripts/prove-s3.sh` and the
    /// un-ignored `crates/actions/tests/s3_wire.rs` / `tool_job_storage.rs`.
    pub fn from_env() -> Option<Self> {
        if non_empty("CONVEYOR_S3_BACKEND").as_deref() == Some("memory") {
            return Some(Self {
                store: shared_memory_store(),
                bucket: non_empty("CONVEYOR_S3_BUCKET")
                    .unwrap_or_else(|| DEFAULT_BUCKET.to_owned()),
            });
        }
        let endpoint = non_empty("CONVEYOR_S3_ENDPOINT")?;
        let access = non_empty("CONVEYOR_S3_ACCESS_KEY")?;
        let secret = non_empty("CONVEYOR_S3_SECRET_KEY")?;
        let bucket = non_empty("CONVEYOR_S3_BUCKET").unwrap_or_else(|| DEFAULT_BUCKET.to_owned());
        let region = non_empty("CONVEYOR_S3_REGION").unwrap_or_else(|| "us-east-1".to_owned());
        Self::build_s3(&endpoint, &access, &secret, &bucket, &region, false).ok()
    }

    /// Build the **job storage** adapter's sealed instance from a tenant's sealed MinIO profile
    /// (§11.10).
    ///
    /// Every write requests SSE-S3 (`AES256`). No process-environment switch disables the
    /// encryption header. The profile's endpoint and keys are the only endpoint and credentials
    /// the sealed adapter uses.
    pub fn from_profile(profile: &MinioProfile) -> Result<Self, ObjectError> {
        let backend = profile
            .backend
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("s3");
        let bucket = profile
            .bucket
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(DEFAULT_BUCKET)
            .to_owned();
        if backend.eq_ignore_ascii_case("memory") {
            return Ok(Self {
                store: shared_memory_store(),
                bucket,
            });
        }
        if !backend.eq_ignore_ascii_case("s3") {
            return Err(ObjectError::Unavailable);
        }
        let endpoint = profile
            .endpoint
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(ObjectError::Unavailable)?;
        let access = profile
            .access_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(ObjectError::Unavailable)?;
        let secret = profile
            .secret_key
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or(ObjectError::Unavailable)?;
        let region = profile
            .region
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or("us-east-1");
        Self::build_s3(endpoint, access, secret, &bucket, region, true)
    }

    /// Parse a sealed profile document and build the sealed instance.
    pub fn from_profile_json(bytes: &[u8]) -> Result<Self, ObjectError> {
        let profile: MinioProfile =
            serde_json::from_slice(bytes).map_err(|_| ObjectError::Unavailable)?;
        Self::from_profile(&profile)
    }

    fn build_s3(
        endpoint: &str,
        access: &str,
        secret: &str,
        bucket: &str,
        region: &str,
        sealed: bool,
    ) -> Result<Self, ObjectError> {
        let mut s3 = AmazonS3Builder::new()
            .with_endpoint(endpoint)
            .with_bucket_name(bucket)
            .with_access_key_id(access)
            .with_secret_access_key(secret)
            .with_region(region)
            // MinIO is plain HTTP inside the mesh, and path-style addressing is what it serves.
            .with_allow_http(true)
            .with_virtual_hosted_style_request(false);
        if sealed {
            let key = SSE_CONFIG_KEY
                .parse::<AmazonS3ConfigKey>()
                .map_err(|_| ObjectError::Unavailable)?;
            s3 = s3.with_config(key, SSE_AES256);
        }
        let s3 = s3
            .build()
            .map_err(|error| ObjectError::Store(error.to_string()))?;
        Ok(Self {
            store: Arc::new(s3),
            bucket: bucket.to_owned(),
        })
    }

    /// The bucket name (tests assert the key prefix against it).
    pub fn bucket(&self) -> &str {
        &self.bucket
    }

    /// Store `bytes` at `key`, replacing any object already there.
    pub async fn put(&self, key: &str, bytes: Bytes) -> Result<(), ObjectError> {
        validate_key(key)?;
        let path = ObjectPath::from(key);
        self.store
            .put(&path, bytes.into())
            .await
            .map(|_| ())
            .map_err(map_error)
    }

    /// Read the object at `key`.
    pub async fn get(&self, key: &str) -> Result<Bytes, ObjectError> {
        validate_key(key)?;
        let path = ObjectPath::from(key);
        let result = self.store.get(&path).await.map_err(map_error)?;
        result.bytes().await.map_err(map_error)
    }

    /// Delete the object at `key`. A missing object is success: the caller is deleting a tombstone.
    pub async fn delete(&self, key: &str) -> Result<(), ObjectError> {
        validate_key(key)?;
        let path = ObjectPath::from(key);
        match self.store.delete(&path).await {
            Ok(()) => Ok(()),
            Err(object_store::Error::NotFound { .. }) => Ok(()),
            Err(error) => Err(map_error(error)),
        }
    }

    /// True when an object exists at `key`.
    pub async fn head(&self, key: &str) -> Result<bool, ObjectError> {
        validate_key(key)?;
        let path = ObjectPath::from(key);
        match self.store.head(&path).await {
            Ok(_) => Ok(true),
            Err(object_store::Error::NotFound { .. }) => Ok(false),
            Err(error) => Err(map_error(error)),
        }
    }
}

/// The key for one document: `tenant/<tenant>/<document>/<hash-prefix>`.
///
/// The document id makes the key unique even when two uploads are byte-identical (a re-upload after a delete
/// must not resurrect the deleted object), and the hash prefix makes an operator's listing legible.
pub fn key_for(tenant: Uuid, document: Uuid, content_hash: &str) -> String {
    let prefix: String = content_hash.chars().take(16).collect();
    format!(
        "{}/{tenant}/{document}/{prefix}",
        crate::storage::TENANT_PREFIX
    )
}

/// Every key this adapter serves starts `tenant/` (§11.10). A key outside the scheme is refused
/// before it reaches the store, so the bucket cannot carry a second tenant convention.
fn validate_key(key: &str) -> Result<(), ObjectError> {
    let prefix = format!("{}/", crate::storage::TENANT_PREFIX);
    if key.starts_with(&prefix) {
        Ok(())
    } else {
        Err(ObjectError::Store(format!(
            "object key {key:?} lacks the {prefix:?} tenant prefix"
        )))
    }
}

fn map_error(error: object_store::Error) -> ObjectError {
    match error {
        object_store::Error::NotFound { .. } => ObjectError::NotFound,
        object_store::Error::NotSupported { .. } | object_store::Error::NotImplemented { .. } => {
            ObjectError::Unavailable
        }
        other => ObjectError::Store(other.to_string()),
    }
}

fn non_empty(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_key_uses_the_shared_tenant_prefix() {
        let tenant = Uuid::now_v7();
        let key = key_for(tenant, Uuid::now_v7(), &"a".repeat(64));
        let prefix = format!("{}/{tenant}/", crate::storage::TENANT_PREFIX);
        assert!(
            key.starts_with(&prefix),
            "document key {key:?} must start {prefix:?}"
        );
    }

    #[test]
    fn a_key_outside_the_tenant_prefix_is_refused() {
        let prefix = format!("{}/", crate::storage::TENANT_PREFIX);
        assert!(validate_key(&format!("{prefix}t1/doc/hash")).is_ok());
        assert!(validate_key("t/t1/doc/hash").is_err());
        assert!(validate_key("../t1/doc/hash").is_err());
    }
}
