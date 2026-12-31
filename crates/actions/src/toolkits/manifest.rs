#![forbid(unsafe_code)]
//! The estate import wave's manifests (SPEC_V2 §11.2, §11.8; T14, #83).
//!
//! One JSON file per toolkit under `seed/toolkits/`, embedded at build time — the same rule the
//! capability and catalogue seeds follow: the set of published toolkits is a reviewable file in
//! the repository, never a row somebody typed into a production database.
//!
//! A manifest names the toolkit's **destination service** and, per tool, the **registry action**
//! the broker dispatches. It never carries an input schema: the schema is copied from the live
//! `ActionSpec` at publish time, so a tool cannot drift from the action it dispatches. What the
//! manifest does carry is the one thing the registry cannot know — the destination's health path,
//! which is the probe's subject, and the owner a zero-use report asks about the toolkit.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::spec::{Effect, HandlerRef};

/// Every embedded manifest, in call order (the toolkits a job may use first).
const RAW: &[(&str, &str)] = &[
    (
        "coding",
        include_str!("../../../../seed/toolkits/coding.json"),
    ),
    (
        "speech",
        include_str!("../../../../seed/toolkits/speech.json"),
    ),
    (
        "transcription",
        include_str!("../../../../seed/toolkits/transcription.json"),
    ),
    (
        "image_gen",
        include_str!("../../../../seed/toolkits/image_gen.json"),
    ),
    (
        "retrieval",
        include_str!("../../../../seed/toolkits/retrieval.json"),
    ),
    // T14 (#560): the scientific processor's read surface, published as a draft until the
    // service's deployment is scaled up and its probe is green.
    (
        "scientific",
        include_str!("../../../../seed/toolkits/scientific.json"),
    ),
    // T14 (#561): the webscraper and the Lean prover, each a draft until its probe is green.
    (
        "webscraper",
        include_str!("../../../../seed/toolkits/webscraper.json"),
    ),
    (
        "lean4",
        include_str!("../../../../seed/toolkits/lean4.json"),
    ),
    // T14 (#1673): media-discovery's static-path surface. Until 2026-11-24 this toolkit was not
    // here at all — its `/api/*` routes were said to need an `X-Tenant-Id` header the external
    // engine could not send. #688 (2026-11-25) made the service accept the licence bearer in that
    // header and in `Authorization`, which is what the engine already sends
    // (`crates/actions/src/invoke.rs:2483-2501`), so the objection is superseded. The by-id
    // operations and the score write stay unbound: the first needs path templating the engine
    // does not have, and the second has no read-back tool a write must declare.
    (
        "media_discovery",
        include_str!("../../../../seed/toolkits/media_discovery.json"),
    ),
    // T14 (#1743): the scholarly discovery service's five read tools. Draft until the
    // deployment answers and a dated probe and call receipt exist (#1767).
    (
        "discovery",
        include_str!("../../../../seed/toolkits/discovery.json"),
    ),
    // #2679: the coding service's typed GitHub gateway as role-agent tools. Draft until the
    // gateway deploys and a dated live probe/call receipt exists (the T14 publication gate).
    (
        "github",
        include_str!("../../../../seed/toolkits/github.json"),
    ),
    // T7 (#958): the cluster operations toolkit. Its tools are the engine's own `ops.*` actions,
    // so the manifest declares `destination: internal`: the broker dispatches them in-process,
    // with the namespace taken from the tenant's binding rather than from the caller.
    ("ops", include_str!("../../../../seed/toolkits/ops.json")),
    // #2935 P1: the media/production toolkit. Its tools are the engine's own in-process
    // `media.*`, `decks.*`, `produce.*`, `analyse.*` and `studio.*` actions (plus the read-back
    // tools writes verify through), so it declares `destination: internal` too. Published with
    // its dated serve-route receipt (#3286): docs/evidence/t14/live/2026-12-21/14-call-media_production.json.
    (
        "media_production",
        include_str!("../../../../seed/toolkits/media_production.json"),
    ),
    // #3059 P4: the tenant's YouTube channel surface (`youtube.*`) plus the named publish verb.
    // Draft until deployment records a dated live serve-route receipt, like media_production.
    (
        "youtube",
        include_str!("../../../../seed/toolkits/youtube.json"),
    ),
    // #1746: the SVG host's one action, published beside the image host's.
    (
        "unlimited_svg",
        include_str!("../../../../seed/toolkits/unlimited_svg.json"),
    ),
    // Jeveration's text-to-image capability: published by #3439 with its dated T14 live probe
    // and one recorded live call.
    (
        "jeveration",
        include_str!("../../../../seed/toolkits/jeveration.json"),
    ),
    // R8 (#3423): the research capability's own actions (source resolve/capture, citation
    // verification, search strategy, extraction and appraisal drafts, plus the screening score,
    // dedupe cluster, manifest build and snapshot verify from R4/R5). Internal destination:
    // every tool is an engine action dispatched in-process. Draft until deployment records a
    // dated live probe and one recorded live call (the T14 publication gate).
    (
        "research",
        include_str!("../../../../seed/toolkits/research.json"),
    ),
    // #3355: the governance ERP register (parties, contracts, commitments, invoices, payments,
    // deliveries). Its tools are the engine's own compiled `erp.*` actions, so it declares
    // `destination: internal` and the broker dispatches them in-process.
    ("erp", include_str!("../../../../seed/toolkits/erp.json")),
    // The `artifacts`, `billing` and `worker_management` manifests were removed by #450: their
    // actions are internal now, and a toolkit binds External handlers only (SPEC_V2 §11.2,
    // §11.3, D57; #46) — the exceptions are the explicitly declared internal toolkits (`ops`,
    // whose cluster destination the broker dispatches itself, #958, and `media_production`,
    // whose compiled handlers the broker calls in-process, #2935).
];

/// The toolkit keys explicitly declared to dispatch in-process (destination `"internal"`).
///
/// `ops` is the cluster family (#958): its tools take their namespace from the binding and are
/// restricted to [`crate::ops::is_cluster_destination`]. `media_production` is the compiled
/// production family (#2935): its tools must be in-process handlers ([`HandlerRef::Internal`] or
/// [`HandlerRef::Detached`]) the broker calls directly. Every other manifest is an external
/// estate service reached over HTTP.
pub const INTERNAL_TOOLKITS: &[&str] = &[
    crate::ops::SERVICE,
    "media_production",
    "youtube",
    "erp",
    "research",
];

/// True when `key` is one of the explicitly declared internal toolkits.
pub fn is_internal_toolkit(key: &str) -> bool {
    INTERNAL_TOOLKITS.contains(&key)
}

/// One toolkit's published declaration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolkitManifest {
    /// The callable prefix (`coding`); `toolkit.key`'s shape constraint applies.
    pub key: String,
    /// The destination service alias; its base URL is `CONVEYOR_EXTERNAL_<SERVICE>_URL`.
    pub service: String,
    /// Where the broker dispatches the toolkit's tools (T7, #958).
    ///
    /// `external` (the default, and the shape every pre-#958 manifest has) is a declared external
    /// action reached over HTTP; `internal` is one of the engine's own cluster actions, dispatched
    /// by the broker as an internal destination with the namespace taken from the binding. Absent
    /// serialises to nothing, so a manifest that never declares it hashes exactly as it did before
    /// the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// The human title.
    pub title: String,
    /// Who is asked about a zero-use tool.
    pub owner: String,
    /// `bearer | none | sealed-profile`.
    pub auth_adapter: String,
    /// The licence application, when the toolkit is licence-gated.
    pub licence_app: Option<String>,
    /// `published` (bindable and callable) or `draft` (unbound and uncallable).
    pub status: String,
    /// The destination's read-only health path, relative to the service base URL.
    pub health_path: String,
    /// The operations this toolkit publishes, in declaration order.
    pub tools: Vec<ToolManifest>,
}

/// One operation inside a toolkit.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToolManifest {
    /// The operation key inside the toolkit (`jobs_create`).
    pub key: String,
    /// The registry action the broker dispatches (`coding_jobs.create`).
    pub action: String,
    /// The idempotency rule the published tool carries (`required | optional | forbidden`).
    /// Absent is `optional`; a write or destructive tool must declare `required`.
    #[serde(default)]
    pub idempotency: Option<String>,
    /// Response fields the broker replaces with `[redacted]` (SPEC_V2 §11.3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub redact: Vec<String>,
    /// The sibling tool key that reads the written object back. Required for a write or
    /// destructive tool; the named sibling must be a `read` action.
    #[serde(default)]
    pub verification: Option<String>,
    /// How the broker proves the write happened; absent only on non-writing tools (§11.3).
    /// The richer declaration (verdict + checks, or read_back); `verification` above is the
    /// sibling-key form. A write tool declares at least one of the two.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verify: Option<VerifyManifest>,
    /// The timeout class the tool declares: `fast | standard | slow` (P5, #2359).
    ///
    /// The class resolves into the published `timeout_secs` column — fast = 30 s,
    /// standard = 300 s, slow = 1,200 s — at publish time. Absent falls back to the action's own
    /// `timeout_ms`, clamped to the column's 1..=1,500 bound, so a manifest that never declares a
    /// class hashes and publishes exactly as it did before the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_class: Option<String>,
    /// The scope the destination must echo back (P7, #2359). Absent on every tool that does not
    /// declare one — such a tool is unchecked, so a manifest that never names an echo hashes and
    /// publishes exactly as it did before the field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope_echo: Option<ScopeEchoManifest>,
}

/// The published `timeout_secs` ceiling (1..=1,500 s). It equals the broker's own limit
/// (`tools.call` / `tools.resume`) and the `tool.timeout_secs` CHECK, so a row above it could
/// never be reached: the narrower caller would give up first.
pub const TOOL_TIMEOUT_SECS_CAP: i32 = 1_500;

// Compile-time ordering guard (conveyor#3769 P6): the capability agent ceiling must strictly
// exceed a tool's own ceiling so a full-length tool call never shares the loop's deadline.
const _: () = assert!(
    TOOL_TIMEOUT_SECS_CAP < conveyor_domain::capability::MAX_TIMEOUT_SECS,
    "TOOL_TIMEOUT_SECS_CAP must be strictly below capability MAX_TIMEOUT_SECS"
);

/// The seconds a declared timeout class resolves to (P5, #2359).
pub const TIMEOUT_CLASS_FAST_SECS: i32 = 30;
/// See [`TIMEOUT_CLASS_FAST_SECS`].
pub const TIMEOUT_CLASS_STANDARD_SECS: i32 = 300;
/// See [`TIMEOUT_CLASS_FAST_SECS`].
pub const TIMEOUT_CLASS_SLOW_SECS: i32 = 1_500;

/// The timeout a class names, or `None` for a value that is not a class.
pub fn timeout_class_secs(class: &str) -> Option<i32> {
    match class {
        "fast" => Some(TIMEOUT_CLASS_FAST_SECS),
        "standard" => Some(TIMEOUT_CLASS_STANDARD_SECS),
        "slow" => Some(TIMEOUT_CLASS_SLOW_SECS),
        _ => None,
    }
}

impl ToolManifest {
    /// The published timeout in seconds (P5, #2359): a declared class wins; absent falls back to
    /// the action's own `timeout_ms`, clamped to 1..=1,500 so the row cannot exceed the budget the
    /// broker would honour. An unknown class cannot reach publish — [`validate`] refuses it — and
    /// conservatively resolves to the fallback here.
    pub fn resolved_timeout_secs(&self, action_timeout_ms: u32) -> i32 {
        match self.timeout_class.as_deref().and_then(timeout_class_secs) {
            Some(secs) => secs,
            None => i32::try_from(action_timeout_ms.div_ceil(1000))
                .unwrap_or(i32::MAX)
                .clamp(1, TOOL_TIMEOUT_SECS_CAP),
        }
    }
}

/// The verification path a write tool declares (SPEC_V2 §11.3).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerifyManifest {
    /// The response member carrying a pass/fail verdict (synchronous writes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub verdict: Option<String>,
    /// The response member carrying read-back `checks[]` (synchronous writes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checks: Option<String>,
    /// The tool key of a read-back tool in THIS toolkit (asynchronous writes).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_back: Option<String>,
    /// A synchronous write whose own 2xx response is the confirmation: there is no separate
    /// read-back tool to name (for example `coding_github.call` -> `POST /api/github`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub synchronous: Option<bool>,
}

/// The scope one tool sends and requires its destination to echo (P7, #2359).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScopeEchoManifest {
    /// The tool input member carrying the scope (for example `leaf_ids`).
    pub sent_field: String,
    /// Where the destination echoes it: a JSON pointer (`/leaf_ids`) or a dotted path
    /// (`result.leaf_ids`). The broker resolves it against the destination document, inside the
    /// invocation envelope's `output` member.
    pub echo_pointer: String,
    /// Whether a *missing* echo is refused. A present-but-different echo is always refused, so a
    /// scoped read cannot silently drop or widen its scope. Defaults to `false`.
    #[serde(default)]
    pub required: bool,
}

/// Why a manifest cannot be published.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ManifestError {
    /// The embedded JSON does not parse — a build defect, never a caller's.
    #[error("seed/toolkits/{file}.json does not parse: {detail}")]
    Unreadable {
        /// The file stem.
        file: String,
        /// The parser's message.
        detail: String,
    },
    /// The key is not the shape `toolkit.key` allows.
    #[error("toolkit key {key:?} must match ^[a-z][a-z0-9_]*$")]
    KeyShape {
        /// The offending key.
        key: String,
    },
    /// Two manifests declare the same key.
    #[error("toolkit {key:?} is declared more than once")]
    Duplicate {
        /// The duplicated key.
        key: String,
    },
    /// A toolkit with no operations would be a catalogue row that can never be called.
    #[error("toolkit {key:?} declares no tools")]
    Empty {
        /// The empty toolkit's key.
        key: String,
    },
    /// Two tools inside one toolkit share a key.
    #[error("toolkit {key:?} declares tool {tool:?} more than once")]
    DuplicateTool {
        /// The toolkit.
        key: String,
        /// The duplicated tool key.
        tool: String,
    },
    /// The named action is not in the registry.
    #[error("{action:?} is not a registered action")]
    UnknownAction {
        /// The action the manifest named.
        action: String,
    },
    /// The named action is internal or workflow-shaped; only an external dispatch is a tool.
    #[error("{action:?} is not an external action")]
    NotExternal {
        /// The action the manifest named.
        action: String,
    },
    /// The `destination` is not one of the two the broker implements.
    #[error("toolkit {toolkit:?} declares destination {value:?}, not external|internal")]
    InvalidDestination {
        /// The toolkit.
        toolkit: String,
        /// The rejected value.
        value: String,
    },
    /// Only an explicitly declared internal toolkit may declare an internal destination.
    #[error(
        "toolkit {key:?} may not declare destination \"internal\"; only an internal toolkit (\"ops\" or \"media_production\") may"
    )]
    InternalToolkit {
        /// The toolkit key that declared it.
        key: String,
    },
    /// An internal destination must name an internal cluster action the broker dispatches.
    #[error(
        "toolkit {toolkit:?} declares destination \"internal\" but {action:?} is not an internal cluster action"
    )]
    NotAClusterAction {
        /// The toolkit.
        toolkit: String,
        /// The action the manifest named.
        action: String,
    },
    /// A non-cluster internal toolkit must name a compiled in-process handler.
    #[error(
        "toolkit {toolkit:?} declares destination \"internal\" but {action:?} is not an in-process action"
    )]
    NotInternalAction {
        /// The toolkit.
        toolkit: String,
        /// The action the manifest named.
        action: String,
    },
    /// The action dispatches to a different service than the toolkit declares.
    #[error("{action:?} dispatches to {actual:?}, not the toolkit's service {declared:?}")]
    ServiceMismatch {
        /// The action.
        action: String,
        /// The service the action dispatches to.
        actual: String,
        /// The service the toolkit declares.
        declared: String,
    },
    /// A writing tool that declares no verification path would be publishable but unprovable.
    #[error(
        "toolkit {toolkit:?} tool {tool:?} is a {effect} tool with no verification path; declare verification, verify.verdict + verify.checks, or verify.read_back"
    )]
    UnverifiedWrite {
        /// The toolkit.
        toolkit: String,
        /// The tool key inside the toolkit.
        tool: String,
        /// The registry effect that made verification mandatory.
        effect: String,
    },
    /// A write's `read_back` points at a tool that is absent or does not read.
    #[error(
        "toolkit {toolkit:?} tool {tool:?} names read_back {read_back:?}, which is not a read tool in this toolkit"
    )]
    InvalidReadBack {
        /// The toolkit.
        toolkit: String,
        /// The tool key inside the toolkit.
        tool: String,
        /// The read-back tool key the manifest named.
        read_back: String,
    },
    /// The timeout class is not one of the three the platform resolves (P5, #2359).
    #[error("{tool:?} declares timeout_class {value:?}, not fast|standard|slow")]
    InvalidTimeoutClass {
        /// The tool.
        tool: String,
        /// The rejected value.
        value: String,
    },
    /// A scope echo declaration cannot be checked: it lacks the field to send or the pointer to
    /// read (P7, #2359).
    #[error("{tool:?} declares a scope_echo with an empty sent_field or echo_pointer")]
    EmptyScopeEcho {
        /// The tool.
        tool: String,
    },
    /// The idempotency rule is not one of the three the column accepts.
    #[error("{tool:?} has idempotency {value:?}, not required|optional|forbidden")]
    InvalidIdempotency {
        /// The tool.
        tool: String,
        /// The rejected value.
        value: String,
    },
    /// The verification names a tool the manifest does not declare.
    #[error("{tool:?} verifies through unknown tool {verification:?}")]
    UnknownVerification {
        /// The tool that declares the verification.
        tool: String,
        /// The missing sibling.
        verification: String,
    },
    /// The verification tool is not a read.
    #[error("{tool:?} verifies through {verification:?}, which is not a read")]
    VerificationNotRead {
        /// The tool that declares the verification.
        tool: String,
        /// The sibling that must read.
        verification: String,
    },
    /// A verification declaration mixes incompatible shapes (read_back, synchronous, or
    /// verdict + checks).
    #[error("toolkit {toolkit:?} tool {tool:?} declares conflicting verification shapes: {detail}")]
    ConflictingVerification {
        /// The toolkit.
        toolkit: String,
        /// The tool key inside the toolkit.
        tool: String,
        /// What conflicted.
        detail: String,
    },
}

/// The embedded manifests, validated once.
///
/// Validation is deliberately fatal at first use: an unreadable or inconsistent manifest is a
/// deployment defect, and publishing a partial catalogue would be worse than refusing to publish.
pub fn manifests() -> Result<&'static [ToolkitManifest], ManifestError> {
    static PARSED: OnceLock<Result<Vec<ToolkitManifest>, ManifestError>> = OnceLock::new();
    PARSED
        .get_or_init(parse_and_validate)
        .as_deref()
        .map_err(Clone::clone)
}

fn parse_and_validate() -> Result<Vec<ToolkitManifest>, ManifestError> {
    let mut out = Vec::with_capacity(RAW.len());
    let mut keys: BTreeSet<String> = BTreeSet::new();
    for (file, raw) in RAW {
        let manifest: ToolkitManifest =
            serde_json::from_str(raw).map_err(|error| ManifestError::Unreadable {
                file: (*file).to_owned(),
                detail: error.to_string(),
            })?;
        validate(&manifest)?;
        if !keys.insert(manifest.key.clone()) {
            return Err(ManifestError::Duplicate { key: manifest.key });
        }
        out.push(manifest);
    }
    Ok(out)
}

/// Validate one manifest against the registry and itself.
pub fn validate(manifest: &ToolkitManifest) -> Result<(), ManifestError> {
    if !key_shape(&manifest.key) {
        return Err(ManifestError::KeyShape {
            key: manifest.key.clone(),
        });
    }
    if manifest.tools.is_empty() {
        return Err(ManifestError::Empty {
            key: manifest.key.clone(),
        });
    }
    let mut tools: BTreeSet<&str> = BTreeSet::new();
    // Each tool's effect is needed twice — to decide whether it needs a verification path, and
    // to resolve another tool's `read_back` — so it is collected while the actions are checked.
    let mut effects: Vec<(&ToolManifest, Effect)> = Vec::with_capacity(manifest.tools.len());
    for tool in &manifest.tools {
        if !tools.insert(tool.key.as_str()) {
            return Err(ManifestError::DuplicateTool {
                key: manifest.key.clone(),
                tool: tool.key.clone(),
            });
        }
        if !key_shape(&tool.key) {
            return Err(ManifestError::KeyShape {
                key: tool.key.clone(),
            });
        }
        // A class that resolves to no seconds is a refused contract (P5, #2359): publishing it
        // would either silently ignore the declaration or guess a budget the author never named.
        if let Some(class) = tool.timeout_class.as_deref()
            && timeout_class_secs(class).is_none()
        {
            return Err(ManifestError::InvalidTimeoutClass {
                tool: tool.key.clone(),
                value: class.to_owned(),
            });
        }
        // A scope echo the broker cannot resolve is refused at publish (P7, #2359): it names the
        // input member to send and the pointer to read, and an empty half is a declaration that
        // can never confirm anything.
        if let Some(echo) = &tool.scope_echo
            && (echo.sent_field.is_empty() || echo.echo_pointer.is_empty())
        {
            return Err(ManifestError::EmptyScopeEcho {
                tool: tool.key.clone(),
            });
        }
        let spec = crate::registry::registry()
            .get(tool.action.as_str())
            .ok_or_else(|| ManifestError::UnknownAction {
                action: tool.action.clone(),
            })?;
        let destination = manifest.destination.as_deref().unwrap_or("external");
        match destination {
            "external" => {
                let HandlerRef::External { service, .. } = &spec.handler else {
                    return Err(ManifestError::NotExternal {
                        action: tool.action.clone(),
                    });
                };
                if service.as_ref() != manifest.service.as_str() {
                    return Err(ManifestError::ServiceMismatch {
                        action: tool.action.clone(),
                        actual: service.to_string(),
                        declared: manifest.service.clone(),
                    });
                }
            }
            // An internal toolkit is the engine's own family: the broker dispatches it
            // in-process. Only the explicitly declared internal toolkits are allowed, and each
            // has its own reach: `ops` is the cluster family (#958); `media_production` is the
            // compiled production family with direct in-process handlers (#2935).
            "internal" => {
                if !is_internal_toolkit(&manifest.key) {
                    return Err(ManifestError::InternalToolkit {
                        key: manifest.key.clone(),
                    });
                }
                if manifest.key == crate::ops::SERVICE {
                    if !matches!(spec.handler, HandlerRef::Internal(_))
                        || !crate::ops::is_cluster_destination(&tool.action)
                    {
                        return Err(ManifestError::NotAClusterAction {
                            toolkit: manifest.key.clone(),
                            action: tool.action.clone(),
                        });
                    }
                } else if !matches!(
                    spec.handler,
                    HandlerRef::Internal(_) | HandlerRef::Detached(_)
                ) {
                    return Err(ManifestError::NotInternalAction {
                        toolkit: manifest.key.clone(),
                        action: tool.action.clone(),
                    });
                }
            }
            other => {
                return Err(ManifestError::InvalidDestination {
                    toolkit: manifest.key.clone(),
                    value: other.to_owned(),
                });
            }
        }
        effects.push((tool, spec.effect));
        if let Some(idempotency) = tool.idempotency.as_deref()
            && !matches!(idempotency, "required" | "optional" | "forbidden")
        {
            return Err(ManifestError::InvalidIdempotency {
                tool: tool.key.clone(),
                value: idempotency.to_owned(),
            });
        }
    }
    // A write with no verification path cannot be published (§11.3). Two shapes are accepted:
    // the sibling read-tool key (`verification`) and the declared block (`verify`), whose
    // `read_back` names another tool in this same manifest. They are resolved only after every
    // action above is known good.
    for (tool, effect) in &effects {
        if !matches!(*effect, Effect::Write | Effect::Destructive) {
            continue;
        }
        if let Some(verification) = tool.verification.as_deref() {
            let sibling = manifest
                .tools
                .iter()
                .find(|candidate| candidate.key == verification)
                .ok_or_else(|| ManifestError::UnknownVerification {
                    tool: tool.key.clone(),
                    verification: verification.to_owned(),
                })?;
            let sibling_spec = crate::registry::registry()
                .get(sibling.action.as_str())
                .ok_or_else(|| ManifestError::UnknownAction {
                    action: sibling.action.clone(),
                })?;
            if sibling_spec.effect != crate::spec::Effect::Read {
                return Err(ManifestError::VerificationNotRead {
                    tool: tool.key.clone(),
                    verification: verification.to_owned(),
                });
            }
        }
        if let Some(verify) = &tool.verify {
            let synchronous = verify.synchronous == Some(true);
            let has_halves = verify.verdict.is_some() || verify.checks.is_some();
            let shapes = usize::from(synchronous)
                + usize::from(verify.read_back.is_some())
                + usize::from(has_halves);
            if shapes > 1 {
                return Err(ManifestError::ConflictingVerification {
                    toolkit: manifest.key.clone(),
                    tool: tool.key.clone(),
                    detail: "declare exactly one of read_back, synchronous, or verdict + checks"
                        .to_owned(),
                });
            }
            if let Some(read_back) = &verify.read_back {
                let resolves = effects.iter().any(|(candidate, candidate_effect)| {
                    candidate.key == *read_back && *candidate_effect == Effect::Read
                });
                if !resolves {
                    return Err(ManifestError::InvalidReadBack {
                        toolkit: manifest.key.clone(),
                        tool: tool.key.clone(),
                        read_back: read_back.clone(),
                    });
                }
            } else if synchronous {
                // A synchronous write's own 2xx response is the confirmation; there is no
                // sibling read-back tool for this service operation.
            } else if verify.verdict.is_none() || verify.checks.is_none() {
                // Synchronous verdict/checks writes need both halves: a verdict says pass/fail,
                // `checks[]` says what was read back. Either one alone is not a verification path.
                return Err(ManifestError::UnverifiedWrite {
                    toolkit: manifest.key.clone(),
                    tool: tool.key.clone(),
                    effect: effect.as_str().to_owned(),
                });
            }
        } else if tool.verification.is_none() {
            return Err(ManifestError::UnverifiedWrite {
                toolkit: manifest.key.clone(),
                tool: tool.key.clone(),
                effect: effect.as_str().to_owned(),
            });
        }
    }
    Ok(())
}

/// `^[a-z][a-z0-9_]*$` — the same shape `toolkit.key` and `tool.key` carry in the migration.
fn key_shape(key: &str) -> bool {
    let mut chars = key.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The content hash of one manifest, as published.
///
/// Covers everything a caller could observe changing: the identity fields, the destination, the
/// status, and per tool the action, its redaction rule, its verification declaration, its effect
/// class, its timeout and a digest of the input schema copied from the registry. Two publishes of
/// the same content therefore no-op; any change — including a schema change in the action itself
/// — inserts a new version.
pub fn content_hash(manifest: &ToolkitManifest) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"conveyor.toolkit.v2\0");
    for part in [
        manifest.key.as_str(),
        manifest.service.as_str(),
        manifest.title.as_str(),
        manifest.owner.as_str(),
        manifest.auth_adapter.as_str(),
        manifest.licence_app.as_deref().unwrap_or(""),
        manifest.status.as_str(),
        manifest.health_path.as_str(),
    ] {
        hasher.update(part.as_bytes());
        hasher.update([0u8]);
    }
    // Only a declared destination is content: every pre-#958 manifest leaves it absent and hashes
    // exactly as it did before the field existed.
    if let Some(destination) = &manifest.destination {
        hasher.update(destination.as_bytes());
        hasher.update([0u8]);
    }
    for tool in &manifest.tools {
        hasher.update(tool.key.as_bytes());
        hasher.update([0u8]);
        hasher.update(tool.action.as_bytes());
        hasher.update([0u8]);
        // Only a declared rule is content: a tool that never carried one hashes exactly as it did
        // before this field existed, so the first publish after the upgrade bumps only the tools
        // whose declarations changed.
        if !tool.redact.is_empty() {
            hasher.update(serde_json::to_vec(&tool.redact).unwrap_or_default());
            hasher.update([0u8]);
        }
        // Only a declared path is content: a tool that never carried one hashes exactly as it did
        // before this field existed, so the first publish after the upgrade bumps only the
        // toolkits whose tools gained a declaration.
        if let Some(verify) = &tool.verify {
            hasher.update(serde_json::to_vec(verify).unwrap_or_default());
            hasher.update([0u8]);
        }
        if let Some(spec) = crate::registry::registry().get(tool.action.as_str()) {
            hasher.update(spec.effect.as_str().as_bytes());
            hasher.update([0u8]);
            hasher.update(spec.timeout_ms.to_string().as_bytes());
            hasher.update([0u8]);
            let input = serde_json::to_vec(&spec.input_schema()).unwrap_or_default();
            hasher.update(Sha256::digest(&input));
            hasher.update([0u8]);
            // The output schema is copied from the action at publish time; hashing it here makes
            // a registry schema change a new version, exactly like the input schema.
            let output = serde_json::to_vec(&spec.output_schema()).unwrap_or_default();
            hasher.update(Sha256::digest(&output));
            hasher.update([0u8]);
        }
        // Only a declared class is content: a tool that never carried one hashes exactly as it did
        // before the field existed, so the first publish after the upgrade bumps only the tools
        // whose timeout declaration changed. A class change resolves a different `timeout_secs`,
        // so it must move the hash — otherwise a re-publish would (wrongly) answer `unchanged`.
        if let Some(class) = &tool.timeout_class {
            hasher.update(class.as_bytes());
            hasher.update([0u8]);
        }
        // Only a declared echo is content: a tool that never carried one hashes exactly as it did
        // before the field existed, so the first publish after the upgrade bumps only the tools
        // whose scope declaration changed (P7, #2359).
        if let Some(echo) = &tool.scope_echo {
            hasher.update(serde_json::to_vec(echo).unwrap_or_default());
            hasher.update([0u8]);
        }
        hasher.update(tool.idempotency.as_deref().unwrap_or("").as_bytes());
        hasher.update([0u8]);
        let redact = serde_json::to_vec(&tool.redact).unwrap_or_default();
        hasher.update(Sha256::digest(&redact));
        hasher.update([0u8]);
        hasher.update(tool.verification.as_deref().unwrap_or("").as_bytes());
        hasher.update([0u8]);
    }
    hex(&hasher.finalize())
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_embedded_manifest_is_valid() {
        let manifests = manifests().expect("the embedded manifests validate");
        assert_eq!(manifests.len(), RAW.len());
        for manifest in manifests {
            assert!(!manifest.tools.is_empty(), "{} has no tools", manifest.key);
            assert!(
                manifest.status == "published" || manifest.status == "draft",
                "{} has status {:?}",
                manifest.key,
                manifest.status
            );
        }
    }

    /// RQ-07 — a binding's alias is honoured by every tool of an external toolkit and by none of
    /// an internal one, drafts included. A toolkit that mixed the two would make the refusal at
    /// `tool_bindings.create` depend on which tool is called.
    // @verify=T13.RQ07.10
    #[test]
    fn a_toolkit_carries_a_bound_credential_exactly_when_it_is_external() {
        for ToolkitManifest { key, tools, .. } in
            manifests().expect("the embedded manifests validate")
        {
            for tool in tools {
                let action = &tool.action;
                let spec = crate::registry()
                    .get(action)
                    .unwrap_or_else(|| panic!("{key} names the unknown action {action}"));
                assert_eq!(
                    crate::bound_credential::carries_alias(&spec.handler),
                    !is_internal_toolkit(key),
                    "{key} dispatches {action}"
                );
            }
        }
    }

    #[test]
    fn a_key_outside_the_shape_is_refused() {
        assert!(key_shape("coding"));
        assert!(key_shape("image_gen"));
        assert!(!key_shape("Coding"));
        assert!(!key_shape("coding.x"));
        assert!(!key_shape(""));
    }

    /// A minimal toolkit whose one tool is the real external write `coding_jobs.create`, so the
    /// registry's effect — not the test — decides whether verification is mandatory.
    fn coding_manifest(verify: Option<VerifyManifest>) -> ToolkitManifest {
        ToolkitManifest {
            key: "coding".to_owned(),
            service: "coding".to_owned(),
            destination: None,
            title: "Coding fleet".to_owned(),
            owner: "platform".to_owned(),
            auth_adapter: "none".to_owned(),
            licence_app: None,
            status: "published".to_owned(),
            health_path: "/health".to_owned(),
            tools: vec![ToolManifest {
                key: "jobs_create".to_owned(),
                action: "coding_jobs.create".to_owned(),
                idempotency: None,
                redact: Vec::new(),
                verification: None,
                verify,
                timeout_class: None,
                scope_echo: None,
            }],
        }
    }

    #[test]
    fn an_unverified_write_tool_is_refused() {
        assert_eq!(
            validate(&coding_manifest(None)),
            Err(ManifestError::UnverifiedWrite {
                toolkit: "coding".to_owned(),
                tool: "jobs_create".to_owned(),
                effect: "write".to_owned(),
            })
        );
    }

    #[test]
    fn a_read_back_naming_a_missing_tool_is_refused() {
        let verify = VerifyManifest {
            verdict: None,
            checks: None,
            read_back: Some("jobs_absent".to_owned()),
            synchronous: None,
        };
        assert_eq!(
            validate(&coding_manifest(Some(verify))),
            Err(ManifestError::InvalidReadBack {
                toolkit: "coding".to_owned(),
                tool: "jobs_create".to_owned(),
                read_back: "jobs_absent".to_owned(),
            })
        );
    }

    #[test]
    fn a_synchronous_verdict_and_checks_declaration_is_accepted() {
        let verify = VerifyManifest {
            verdict: Some("verdict".to_owned()),
            checks: Some("checks".to_owned()),
            read_back: None,
            synchronous: None,
        };
        assert_eq!(validate(&coding_manifest(Some(verify))), Ok(()));
    }

    #[test]
    fn a_synchronous_response_write_is_accepted_without_a_read_back_tool() {
        let verify = VerifyManifest {
            verdict: None,
            checks: None,
            read_back: None,
            synchronous: Some(true),
        };
        assert_eq!(validate(&coding_manifest(Some(verify))), Ok(()));
    }

    #[test]
    fn a_conflicting_verification_declaration_is_refused() {
        let verify = VerifyManifest {
            verdict: Some("verdict".to_owned()),
            checks: Some("checks".to_owned()),
            read_back: None,
            synchronous: Some(true),
        };
        assert!(matches!(
            validate(&coding_manifest(Some(verify))),
            Err(ManifestError::ConflictingVerification { .. })
        ));
    }

    /// The verification declaration is part of what "the same manifest" means: a verify-only
    /// edit must insert the next version rather than answer `unchanged` (§11.3).
    #[test]
    fn a_verify_only_change_moves_the_content_hash() {
        let unverified = ToolkitManifest {
            tools: vec![
                ToolManifest {
                    key: "jobs_create".to_owned(),
                    action: "coding_jobs.create".to_owned(),
                    idempotency: None,
                    redact: Vec::new(),
                    verification: None,
                    verify: None,
                    timeout_class: None,
                    scope_echo: None,
                },
                ToolManifest {
                    key: "jobs_get".to_owned(),
                    action: "coding_jobs.get".to_owned(),
                    idempotency: None,
                    redact: Vec::new(),
                    verification: None,
                    verify: None,
                    timeout_class: None,
                    scope_echo: None,
                },
            ],
            ..coding_manifest(None)
        };
        let mut verified = unverified.clone();
        verified.tools[0].verify = Some(VerifyManifest {
            verdict: None,
            checks: None,
            read_back: Some("jobs_get".to_owned()),
            synchronous: None,
        });
        assert_ne!(content_hash(&unverified), content_hash(&verified));
    }

    /// Redaction is part of the tool declaration; changing it is a new manifest hash.
    #[test]
    fn a_redact_only_change_moves_the_content_hash() {
        let mut redacted = coding_manifest(None);
        redacted.tools[0].redact = vec!["token".to_owned()];
        assert_ne!(
            content_hash(&redacted),
            content_hash(&coding_manifest(None))
        );
    }

    #[test]
    fn a_changed_contract_is_a_new_version() {
        let base = manifests().expect("the embedded manifests validate")[0].clone();
        let original = content_hash(&base);

        let mut changed = base.clone();
        changed.tools[0].idempotency = Some("optional".to_owned());
        assert_ne!(content_hash(&changed), original, "idempotency must hash");

        let mut changed = base.clone();
        changed.tools[0].redact.push("secret".to_owned());
        assert_ne!(content_hash(&changed), original, "redact must hash");

        let mut changed = base.clone();
        changed.tools[0].verification = None;
        assert_ne!(content_hash(&changed), original, "verification must hash");
    }
}
