//! The content delivery and publish handoffs (conveyor#2483).
//!
//! Pure: `produce.deliver` owns the manifest document and `youtube.upload` owns the upload job;
//! this module binds the manifest to the project's deliverable record and decides whether a
//! publishable deliverable hands off to `youtube.upload`. No IO, no transport and no store.

use serde::{Deserialize, Serialize};

use crate::deliver::Manifest;

/// The deliverable kind when a delivery phase names none.
pub const DEFAULT_DELIVERABLE_KIND: &str = "deliverable";

/// The one action a publishable deliverable hands off to.
pub const PUBLISH_ACTION: &str = "youtube.upload";

/// The delivery phase's input: the owning project and the manifest `produce.deliver` composed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DeliveryPhase {
    /// The owning project.
    pub project_id: String,
    /// The deliverable's display name.
    pub name: String,
    /// The deliverable kind; empty defaults to [`DEFAULT_DELIVERABLE_KIND`].
    #[serde(default)]
    pub kind: String,
    /// Free-text description.
    #[serde(default)]
    pub description: String,
    /// Whether the deliverable is publishable; a non-publishable deliverable is never uploaded.
    #[serde(default)]
    pub publishable: bool,
    /// The manifest document `produce.deliver` stored.
    #[serde(default)]
    pub manifest_document_id: Option<String>,
    /// The manifest `produce.deliver` composed for the run.
    #[serde(default)]
    pub manifest: Option<Manifest>,
}

/// The manifest reference recorded on the project's deliverable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestReference {
    /// The `export` document `produce.deliver` stored.
    pub document_id: String,
    /// The manifest schema (`conveyor.delivery/1`).
    pub schema: String,
    /// The manifest's source hash.
    pub source_hash: String,
    /// How many entries the manifest carries.
    pub entry_count: usize,
    /// The deliverable artefact document named by the manifest's last entry.
    pub artefact_document_id: String,
}

/// The project deliverable record the delivery phase registers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeliverableRecord {
    /// The owning project.
    pub project_id: String,
    /// The deliverable's display name.
    pub name: String,
    /// The deliverable kind.
    pub kind: String,
    /// Free-text description.
    pub description: String,
    /// Whether the deliverable is publishable.
    pub publishable: bool,
    /// The manifest reference the deliverable carries.
    pub meta: ManifestReference,
}

/// The publish phase's metadata — `youtube.upload`'s own fields.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishPhase {
    /// The video title.
    pub title: String,
    /// The optional description.
    #[serde(default)]
    pub description: Option<String>,
    /// `public`, `unlisted` or `private`; defaults to `private`.
    #[serde(default = "default_privacy")]
    pub privacy: String,
}

fn default_privacy() -> String {
    "private".to_owned()
}

/// One `youtube.upload` invocation: the action and its input document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishInvocation {
    /// Always [`PUBLISH_ACTION`].
    pub action: String,
    /// The upload's input: the artefact document and its metadata.
    pub input: PublishInput,
}

/// The `youtube.upload` input a publishable deliverable hands off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublishInput {
    /// The artefact document to upload.
    pub document_id: String,
    /// The video title.
    pub title: String,
    /// The optional description.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// `public`, `unlisted` or `private`.
    pub privacy: String,
}

/// Why a delivery or publish handoff was refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum HandoffError {
    /// The delivery phase has no deliverable artefact.
    #[error("missing deliverable `{deliverable}`: the delivery phase has no artefact ({detail})")]
    MissingDeliverable {
        /// The deliverable name, or `deliverable` when unnamed.
        deliverable: String,
        /// What is missing.
        detail: String,
    },
    /// The delivery phase carries no manifest document reference.
    #[error(
        "missing manifest for deliverable `{deliverable}`: the delivery phase carries no manifest reference"
    )]
    MissingManifest {
        /// The deliverable name, or `deliverable` when unnamed.
        deliverable: String,
    },
    /// The deliverable is not publishable; no upload is invoked.
    #[error(
        "deliverable `{deliverable}` is not publishable: {action} is never invoked for a non-publishable deliverable"
    )]
    NotPublishable {
        /// The deliverable name.
        deliverable: String,
        /// The action that is not invoked.
        action: &'static str,
    },
    /// The publish metadata is invalid.
    #[error("publish metadata is invalid: {detail}")]
    InvalidPublish {
        /// What is wrong with the metadata.
        detail: String,
    },
}

impl DeliveryPhase {
    /// The deliverable's name, or `deliverable` when the phase names none.
    pub fn deliverable_name(&self) -> String {
        let name = self.name.trim();
        if name.is_empty() {
            "deliverable".to_owned()
        } else {
            name.to_owned()
        }
    }

    /// Refuse a delivery phase with no project, no artefact or no manifest, naming the missing
    /// deliverable.
    pub fn validate(&self) -> Result<(), HandoffError> {
        let deliverable = self.deliverable_name();
        if self.project_id.trim().is_empty() {
            return Err(HandoffError::MissingDeliverable {
                deliverable,
                detail: "project_id is empty".to_owned(),
            });
        }
        let Some(manifest) = &self.manifest else {
            return Err(HandoffError::MissingDeliverable {
                deliverable,
                detail: "the manifest is absent".to_owned(),
            });
        };
        if manifest.entries.is_empty() {
            return Err(HandoffError::MissingDeliverable {
                deliverable,
                detail: "the manifest names no document".to_owned(),
            });
        }
        let document_id = self
            .manifest_document_id
            .as_deref()
            .map(str::trim)
            .unwrap_or_default();
        if document_id.is_empty() {
            return Err(HandoffError::MissingManifest { deliverable });
        }
        Ok(())
    }

    /// Record the run's manifest as the project's deliverable with its manifest reference.
    pub fn register(&self) -> Result<DeliverableRecord, HandoffError> {
        self.validate()?;
        let deliverable = self.deliverable_name();
        let Some(manifest) = &self.manifest else {
            return Err(HandoffError::MissingDeliverable {
                deliverable,
                detail: "the manifest is absent".to_owned(),
            });
        };
        let Some(manifest_document_id) = self
            .manifest_document_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            return Err(HandoffError::MissingManifest { deliverable });
        };
        let Some(entry) = manifest.entries.last() else {
            return Err(HandoffError::MissingDeliverable {
                deliverable,
                detail: "the manifest names no document".to_owned(),
            });
        };
        let kind = self.kind.trim();
        let kind = if kind.is_empty() {
            DEFAULT_DELIVERABLE_KIND
        } else {
            kind
        };
        Ok(DeliverableRecord {
            project_id: self.project_id.trim().to_owned(),
            name: deliverable,
            kind: kind.to_owned(),
            description: self.description.clone(),
            publishable: self.publishable,
            meta: ManifestReference {
                document_id: manifest_document_id.to_owned(),
                schema: manifest.schema.clone(),
                source_hash: manifest.source_hash.clone(),
                entry_count: manifest.entries.len(),
                artefact_document_id: entry.document_id.clone(),
            },
        })
    }
}

impl DeliverableRecord {
    /// Hand this deliverable to `youtube.upload` when it is publishable. A non-publishable
    /// deliverable is refused by name and never uploaded; the upload action receives the
    /// deliverable's artefact and metadata.
    pub fn publish_handoff(
        &self,
        metadata: &PublishPhase,
    ) -> Result<PublishInvocation, HandoffError> {
        if !self.publishable {
            return Err(HandoffError::NotPublishable {
                deliverable: self.name.clone(),
                action: PUBLISH_ACTION,
            });
        }
        if self.meta.artefact_document_id.trim().is_empty() {
            return Err(HandoffError::MissingDeliverable {
                deliverable: self.name.clone(),
                detail: "the artefact document id is empty".to_owned(),
            });
        }
        let title = metadata.title.trim();
        if title.is_empty() {
            return Err(HandoffError::InvalidPublish {
                detail: "title must not be empty".to_owned(),
            });
        }
        let privacy = metadata.privacy.trim();
        if !matches!(privacy, "public" | "unlisted" | "private") {
            return Err(HandoffError::InvalidPublish {
                detail: format!("privacy {privacy:?} must be public, unlisted or private"),
            });
        }
        Ok(PublishInvocation {
            action: PUBLISH_ACTION.to_owned(),
            input: PublishInput {
                document_id: self.meta.artefact_document_id.clone(),
                title: title.to_owned(),
                description: metadata.description.clone(),
                privacy: privacy.to_owned(),
            },
        })
    }
}
