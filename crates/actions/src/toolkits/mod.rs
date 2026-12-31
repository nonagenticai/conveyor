#![forbid(unsafe_code)]
//! T14 — the estate import wave and its health (SPEC_V2 §11.2, §11.8, §11.9; issue #83).
//!
//! T13 shipped the platform: the four tables, the broker and `tools.call`. This module is the
//! half that makes a broker call possible at all — a **published** toolkit version and its tool
//! rows — plus the two surfaces §11.9 promises over it: a probe, and a zero-use report.
//!
//! * [`publish`] — `toolkits.publish`, the import wave. Content-addressed, immutable versions,
//!   input schemas copied from the registry.
//! * [`probe`] — `tools.probe`, read-only health per destination; a failure disables the
//!   toolkit's bindings so the broker refuses new runs `409 tool_not_ready` before any call.
//! * [`usage`] — `tools.usage`, every published tool version with its calls in a window and the
//!   zero-use subset named.
//! * [`credential_kinds`] — the kind of secret each enabled binding names, for `conveyor admin
//!   binding-credentials`; never a value.
//! * [`manifest`] — the embedded `seed/toolkits/*.json` declarations these three read.
//!
//! Most toolkits are **external estate services** the conveyor reaches over HTTP, which is
//! exactly what `HandlerRef::External` marks (#450 removed the manifests whose actions became
//! internal). Two explicitly declared internal toolkits are the exceptions: `ops` (#958), whose
//! cluster actions the broker dispatches in-process with the binding's namespace, and
//! `media_production` (#2935), whose compiled `media.*`/`decks.*`/`produce.*`/`analyse.*`/
//! `studio.*` handlers the broker calls in-process with no second dispatcher
//! (`manifest::INTERNAL_TOOLKITS`).

pub mod bindings;
pub mod catalogue;
pub mod contract;
pub mod credential_kinds;
pub mod manifest;
pub mod probe;
pub mod publish;
pub mod retirement;
pub mod usage;

pub use contract::{CONTRACT_THRESHOLD, ContractCheckIn, ContractCheckOut};
pub use manifest::{ManifestError, ToolManifest, ToolkitManifest, content_hash, manifests};
pub use probe::{ToolkitProbe, ToolsProbeIn, ToolsProbeOut};
pub use publish::{PublishedToolkit, ToolkitsPublishOut};
pub use retirement::{
    AbsenceProbeIn, CallerMatrixOut, CallerMatrixRow, DropEntry, DropRegisterIn, DropRegisterOut,
    DropSignIn,
};
pub use usage::{ToolUsage, ToolsUsageIn, ToolsUsageOut};
