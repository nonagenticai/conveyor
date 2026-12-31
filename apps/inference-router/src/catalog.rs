//! The provider catalog — the live deployment's `providers.yaml` shape.
//!
//! The loader's refusals are part of the contract, not decoration: an alias declared by more than
//! one enabled provider cannot auto-pin, so the request would silently fall through the chain and
//! be answered by whichever provider came first (that is how asking for `deepseek-v4-pro` once
//! returned local Gemma while billing charged DeepSeek rates). A config bug is a boot failure.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Deserialize;

/// The wire protocol a provider speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Openai,
    Anthropic,
}

/// How a caller's boolean `enable_reasoning` is spelled for this provider's chat template.
///
/// A model's template reads exactly ONE of these vocabularies. A key it does not read is an
/// undefined Jinja variable, which vLLM passes through and the template silently drops — so the
/// request falls back to the model's own default. That is how "no reasoning" reached
/// Inkling-2-Mini as effort 0.9: its template keys on `reasoning_effort` (default 0.9) and has no
/// `enable_thinking` variable at all. Choosing the spelling per provider is the fix; guessing at
/// the model name is not.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReasoningDialect {
    /// `chat_template_kwargs.enable_thinking = <bool>` — Qwen/Nanbeige-style templates.
    #[default]
    EnableThinking,
    /// `chat_template_kwargs.reasoning_effort = "off" | "low" | "high" | "xhigh"` — Qwen/Inkling-style templates.
    ReasoningEffort,
    /// Top-level `thinking` plus `reasoning_effort` — the DeepSeek API.
    Deepseek,
    /// Top-level `reasoning_effort` and `max_completion_tokens` — the OpenAI API.
    Openai,
    /// No reasoning field at all, for an API whose spelling is not known.
    None,
}

fn default_timeout() -> f64 {
    600.0
}

/// A modality a provider can accept or produce.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Modality {
    Text,
    Image,
    Audio,
    Video,
}

/// A provider's declared quality band, used as a scheduling preference.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum QualityTier {
    Small,
    Medium,
    #[serde(alias = "high")]
    Large,
    ExtraLarge,
}

/// Optional capability metadata for one provider. Every field is unknown when absent, which
/// makes the provider eligible for every request (the pre-capability catalog behaviour).
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct Capabilities {
    #[serde(default)]
    pub context_window: Option<u32>,
    #[serde(default)]
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub input_modalities: Option<Vec<Modality>>,
    #[serde(default)]
    pub output_modalities: Option<Vec<Modality>>,
    #[serde(default)]
    pub supports_tools: Option<bool>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub quality_tier: Option<QualityTier>,
    #[serde(default)]
    pub speed_tps: Option<f64>,
    #[serde(default)]
    pub quantization: Option<String>,
    #[serde(default)]
    pub accelerator: Option<String>,
    #[serde(default)]
    pub vram_gb: Option<f64>,
    #[serde(default)]
    pub loaded_adapters: Option<Vec<String>>,
}

impl Capabilities {
    pub fn accepts_input(&self, modality: Modality) -> bool {
        self.input_modalities
            .as_ref()
            .is_none_or(|modalities| modalities.contains(&modality))
    }

    pub fn produces_output(&self, modality: Modality) -> bool {
        self.output_modalities
            .as_ref()
            .is_none_or(|modalities| modalities.contains(&modality))
    }

    fn validate(&self, name: &str) -> Result<(), CatalogError> {
        let bad = |reason: String| CatalogError::InvalidCapability {
            name: name.to_owned(),
            reason,
        };
        if self.context_window == Some(0) {
            return Err(bad("context_window must be positive".to_owned()));
        }
        if let (Some(context), Some(output)) = (self.context_window, self.max_output_tokens)
            && output > context
        {
            return Err(bad(format!(
                "max_output_tokens {output} exceeds context_window {context}"
            )));
        }
        if self.max_output_tokens == Some(0) {
            return Err(bad("max_output_tokens must be positive".to_owned()));
        }
        for (label, modalities) in [
            ("input_modalities", &self.input_modalities),
            ("output_modalities", &self.output_modalities),
        ] {
            if let Some(modalities) = modalities
                && modalities.is_empty()
            {
                return Err(bad(format!("{label} must not be empty")));
            }
        }
        if let Some(speed) = self.speed_tps
            && (!speed.is_finite() || speed <= 0.0)
        {
            return Err(bad("speed_tps must be positive and finite".to_owned()));
        }
        if let Some(vram) = self.vram_gb
            && (!vram.is_finite() || vram <= 0.0)
        {
            return Err(bad("vram_gb must be positive and finite".to_owned()));
        }
        if let Some(adapters) = &self.loaded_adapters
            && adapters.iter().any(|adapter| adapter.trim().is_empty())
        {
            return Err(bad("loaded_adapters entries must not be blank".to_owned()));
        }
        Ok(())
    }
}

/// A logical model name resolved by the capability scheduler instead of auto-pinning.
#[derive(Debug, Clone, PartialEq, Default, Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoutingAlias {
    #[serde(default)]
    pub quality_tier: Option<QualityTier>,
    #[serde(default)]
    pub requires_tools: Option<bool>,
    #[serde(default)]
    pub input_modalities: Option<Vec<Modality>>,
    #[serde(default)]
    pub output_modalities: Option<Vec<Modality>>,
    #[serde(default)]
    pub min_context: Option<u32>,
}

/// The marker and credential of an entry that comes from the platform-model table instead of the
/// YAML catalog. Part of the compared entry, so a rotated key rebuilds the provider.
#[derive(Clone, PartialEq, Eq)]
pub struct PlatformOverlay {
    /// The opened key; `None` keeps the credential named by `api_key_env`.
    pub api_key: Option<String>,
}

impl std::fmt::Debug for PlatformOverlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("PlatformOverlay { api_key: <redacted> }")
    }
}

/// One provider entry.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ProviderEntry {
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    /// Customer tenants may be routed here (free, owner-hosted).
    #[serde(default)]
    pub customer_eligible: bool,
    /// Owner-designated ground truth: a blank completion from this provider is the answer, so the
    /// pinned path serves it instead of retrying it once and refusing a second blank.
    #[serde(default, rename = "is_ground_truth")]
    pub ground_truth: bool,
    pub protocol: Protocol,
    #[serde(default)]
    pub endpoint: Option<String>,
    /// The upstream model id used when the request names no alias.
    pub model: String,
    /// An optional explicit model list; empty means "the default model".
    #[serde(default)]
    pub models: Vec<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    /// The owner-hardware credential (e.g. the vLLM licence token).
    #[serde(default)]
    pub upstream_auth_env: Option<String>,
    #[serde(default = "default_timeout")]
    pub timeout: f64,
    #[serde(default)]
    pub max_concurrent: Option<usize>,
    #[serde(default)]
    pub cost_input_per_1m: f64,
    /// The price of an input token the provider served from its prompt cache; absent means the
    /// full input price.
    #[serde(default)]
    pub cost_cached_input_per_1m: Option<f64>,
    #[serde(default)]
    pub cost_output_per_1m: f64,
    /// `json_object` downgrades a `json_schema` request (an upstream that cannot do guided JSON).
    #[serde(default)]
    pub response_format_mode: Option<String>,
    #[serde(default)]
    pub failover_on_validation_failure: bool,
    #[serde(default)]
    pub force_chat_template_kwargs: bool,
    /// How `enable_reasoning` is spelled for this upstream; see [`ReasoningDialect`]. Absent means
    /// the historical `enable_thinking` spelling, so a catalog that does not name it is unchanged.
    #[serde(default)]
    pub reasoning_dialect: ReasoningDialect,
    /// Raise a caller's `max_tokens` to this floor. Raise-only: a cap cannot force generation, it
    /// only stops a model that spends its budget on reasoning from returning empty content.
    /// Honoured by the OpenAI-compatible provider — the only one that builds a `max_tokens`.
    #[serde(default)]
    pub min_completion_tokens: Option<u32>,
    #[serde(default)]
    pub model_aliases: BTreeMap<String, String>,
    /// Optional capability metadata for capability-aware scheduling.
    #[serde(default)]
    pub capabilities: Option<Capabilities>,
    /// Set only on an entry built from the platform-model table; never read from YAML.
    #[serde(skip)]
    pub overlay: Option<PlatformOverlay>,
}

impl ProviderEntry {
    /// Whether a call to this provider costs money: it is priced, keyed, or operator-selected.
    pub fn is_paid(&self) -> bool {
        self.cost_input_per_1m > 0.0
            || self.cost_output_per_1m > 0.0
            || self.api_key_env.is_some()
            || self.overlay.is_some()
    }

    /// Whether the catalog puts a price on this provider's tokens. A key alone does not: a local
    /// host can want one too.
    pub fn is_priced(&self) -> bool {
        self.cost_input_per_1m > 0.0
            || self.cost_output_per_1m > 0.0
            || self.cost_cached_input_per_1m.is_some_and(|cost| cost > 0.0)
    }

    /// Every model id this provider advertises: the default (or explicit list) plus alias keys.
    pub fn model_ids(&self) -> Vec<String> {
        let mut ids = if self.models.is_empty() {
            vec![self.model.clone()]
        } else {
            self.models.clone()
        };
        for alias in self.model_aliases.keys() {
            if !ids.contains(alias) {
                ids.push(alias.clone());
            }
        }
        ids
    }
}

/// The whole catalog.
#[derive(Debug, Clone, Deserialize)]
pub struct Catalog {
    pub providers: Vec<ProviderEntry>,
    pub default_chain: Vec<String>,
    /// Aliases a failover chain legitimately shares (they ride `default_chain`, not a pin).
    #[serde(default)]
    pub shared_aliases: Vec<String>,
    /// Aliases that must never fail over (one owner, never shared).
    #[serde(default)]
    pub no_failover_aliases: Vec<String>,
    /// Logical names resolved through the capability scheduler (never auto-pinned).
    #[serde(default)]
    pub routing_aliases: BTreeMap<String, RoutingAlias>,
}

#[derive(Debug, thiserror::Error)]
pub enum CatalogError {
    #[error("cannot read {path}: {source}")]
    Read {
        path: String,
        source: std::io::Error,
    },
    #[error("cannot parse {path}: {source}")]
    Parse {
        path: String,
        source: Box<serde_saphyr::Error>,
    },
    #[error(
        "alias '{alias}' is declared by more than one enabled provider ({owners}) and is not in shared_aliases"
    )]
    AmbiguousAlias { alias: String, owners: String },
    #[error("shared_aliases entry '{alias}' is not declared by two or more enabled providers")]
    StaleSharedAlias { alias: String },
    #[error(
        "no_failover_aliases entry '{alias}' has {count} declaring provider(s); it must have exactly one"
    )]
    NoFailoverOwner { alias: String, count: usize },
    #[error(
        "no_failover_aliases entry '{alias}' is in shared_aliases: it would ride the default chain"
    )]
    NoFailoverShared { alias: String },
    #[error(
        "provider '{name}' is customer_eligible but priced or keyed; only a free owner-hosted provider may be customer-eligible"
    )]
    CommercialProviderEligible { name: String },
    #[error("provider '{name}' has invalid capabilities: {reason}")]
    InvalidCapability { name: String, reason: String },
    #[error(
        "routing_aliases entry '{alias}' collides with an alias or model id a provider declares"
    )]
    RoutingAliasCollision { alias: String },
    #[error("routing_aliases entry '{alias}' has an empty name or empty modalities")]
    InvalidRoutingAlias { alias: String },
}

impl Catalog {
    pub fn load(path: &Path) -> Result<Self, CatalogError> {
        let text = std::fs::read_to_string(path).map_err(|source| CatalogError::Read {
            path: path.display().to_string(),
            source,
        })?;
        Self::from_yaml(&text).map_err(|error| match error {
            CatalogError::Parse { source, .. } => CatalogError::Parse {
                path: path.display().to_string(),
                source,
            },
            other => other,
        })
    }

    pub fn from_yaml(yaml: &str) -> Result<Self, CatalogError> {
        let catalog: Catalog =
            serde_saphyr::from_str(yaml).map_err(|source| CatalogError::Parse {
                path: "providers.yaml".to_owned(),
                source: Box::new(source),
            })?;
        catalog.validate()?;
        Ok(catalog)
    }

    /// The boot-time refusals, in the order the live loader applies them.
    pub fn validate(&self) -> Result<(), CatalogError> {
        let mut owners: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
        for provider in self.providers.iter().filter(|provider| provider.enabled) {
            for alias in provider.model_aliases.keys() {
                owners
                    .entry(alias.as_str())
                    .or_default()
                    .insert(provider.name.as_str());
            }
        }

        let shared: BTreeSet<&str> = self.shared_aliases.iter().map(String::as_str).collect();
        for (alias, owner_names) in &owners {
            if owner_names.len() > 1 && !shared.contains(alias) {
                return Err(CatalogError::AmbiguousAlias {
                    alias: (*alias).to_owned(),
                    owners: owner_names.iter().copied().collect::<Vec<_>>().join(", "),
                });
            }
        }
        for alias in &self.shared_aliases {
            let count = owners.get(alias.as_str()).map_or(0, BTreeSet::len);
            if count < 2 {
                return Err(CatalogError::StaleSharedAlias {
                    alias: alias.clone(),
                });
            }
        }

        for alias in &self.no_failover_aliases {
            if shared.contains(alias.as_str()) {
                return Err(CatalogError::NoFailoverShared {
                    alias: alias.clone(),
                });
            }
            let count = self
                .providers
                .iter()
                .filter(|provider| provider.model_aliases.contains_key(alias))
                .count();
            if count != 1 {
                return Err(CatalogError::NoFailoverOwner {
                    alias: alias.clone(),
                    count,
                });
            }
        }

        for provider in self.providers.iter().filter(|provider| provider.enabled) {
            if let Some(capabilities) = &provider.capabilities {
                capabilities.validate(&provider.name)?;
            }
            if provider.customer_eligible
                && (provider.cost_input_per_1m != 0.0
                    || provider.cost_output_per_1m != 0.0
                    || provider.api_key_env.is_some())
            {
                return Err(CatalogError::CommercialProviderEligible {
                    name: provider.name.clone(),
                });
            }
        }

        for (alias, routing) in &self.routing_aliases {
            if alias.trim().is_empty()
                || routing.input_modalities.as_ref().is_some_and(Vec::is_empty)
                || routing
                    .output_modalities
                    .as_ref()
                    .is_some_and(Vec::is_empty)
            {
                return Err(CatalogError::InvalidRoutingAlias {
                    alias: alias.clone(),
                });
            }
            if owners.contains_key(alias.as_str())
                || self.providers.iter().any(|provider| {
                    serves_model_id(provider, alias) || provider.model_aliases.contains_key(alias)
                })
            {
                return Err(CatalogError::RoutingAliasCollision {
                    alias: alias.clone(),
                });
            }
        }
        Ok(())
    }

    pub fn enabled(&self) -> impl Iterator<Item = &ProviderEntry> {
        self.providers.iter().filter(|provider| provider.enabled)
    }

    pub fn provider(&self, name: &str) -> Option<&ProviderEntry> {
        self.enabled().find(|provider| provider.name == name)
    }

    /// The single enabled provider that declares `alias`, or `None` (unknown or ambiguous).
    pub fn alias_owner(&self, alias: &str) -> Option<&str> {
        let mut owner = None;
        for provider in self.enabled() {
            if provider.model_aliases.contains_key(alias) {
                if owner.is_some() {
                    return None;
                }
                owner = Some(provider.name.as_str());
            }
        }
        owner
    }

    /// Whether `alias`'s single enabled owner is declared `customer_eligible`.
    ///
    /// This is the catalog's own "may serve customers" rule (the flag the listing endpoints and
    /// policy authoring read), and the route hint's population gate reads the same value so the
    /// two cannot disagree. Anything that is not a single enabled eligible owner — an unknown
    /// alias, a shared/ambiguous one, a disabled owner, an ineligible one — answers `false`;
    /// selection then fails open to the caller's existing route.
    pub fn alias_owner_is_customer_eligible(&self, alias: &str) -> bool {
        self.alias_owner(alias)
            .and_then(|owner| self.provider(owner))
            .is_some_and(|provider| provider.customer_eligible)
    }

    /// Whether `alias` is chain-shared (declared by two or more enabled providers). Such an alias
    /// has no single owner, so `alias_owner` returns `None` and it rides `default_chain` by design.
    pub fn is_shared_alias(&self, alias: &str) -> bool {
        self.shared_aliases.iter().any(|entry| entry == alias)
    }

    /// The single enabled provider that advertises `id` as one of its own model ids (its `model`
    /// or its `models` list). Alias keys are [`Catalog::alias_owner`]'s. `None` when no provider
    /// serves it or when two do — an ambiguous id must not pin.
    pub fn model_id_owner(&self, id: &str) -> Option<&str> {
        let mut owner = None;
        for provider in self.declaring_model_ids() {
            if serves_model_id(provider, id) {
                if owner.is_some() {
                    return None;
                }
                owner = Some(provider.name.as_str());
            }
        }
        owner
    }

    /// Whether ANY enabled provider advertises `id` as one of its own model ids.
    pub fn any_provider_serves_model(&self, id: &str) -> bool {
        self.declaring_model_ids()
            .any(|provider| serves_model_id(provider, id))
    }

    /// The enabled providers whose upstream model ids are names a caller may use. An operator's
    /// paid selection is reached by its tier only: were its upstream id a name too, choosing
    /// `claude-opus-…` for a tier would take that name away from the tier it means.
    fn declaring_model_ids(&self) -> impl Iterator<Item = &ProviderEntry> {
        self.enabled().filter(|provider| provider.overlay.is_none())
    }

    /// Whether ANY provider (enabled or not) declares the alias — the distinction between
    /// "unknown name, use the chain" and "a catalog alias nothing can serve now".
    pub fn any_provider_declares(&self, alias: &str) -> bool {
        self.providers
            .iter()
            .any(|provider| provider.model_aliases.contains_key(alias))
    }
}

/// Whether `provider` advertises `id` as one of its own model ids (never an alias key — those
/// auto-pin through [`Catalog::alias_owner`]).
fn serves_model_id(provider: &ProviderEntry, id: &str) -> bool {
    if provider.models.is_empty() {
        provider.model == id
    } else {
        provider.models.iter().any(|model| model == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(yaml: &str) -> Result<Catalog, CatalogError> {
        Catalog::from_yaml(yaml)
    }

    const BASE: &str = r#"
providers:
  - name: pgx-local
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:8001/v1
    model: local-llm
    model_aliases:
      local-llm: local-llm
      tier-high: local-llm
  - name: deepseek
    enabled: false
    protocol: openai
    endpoint: https://api.example.com/v1
    model: deepseek-v4-flash
    api_key_env: DEEPSEEK_KEY
    model_aliases:
      local-llm: deepseek-v4-flash
default_chain: [pgx-local, deepseek]
"#;

    #[test]
    fn a_valid_catalog_loads_and_resolves_aliases() {
        let catalog = catalog(BASE).expect("valid");
        assert_eq!(catalog.alias_owner("local-llm"), Some("pgx-local"));
        assert_eq!(catalog.alias_owner("tier-high"), Some("pgx-local"));
        assert_eq!(catalog.alias_owner("nope"), None);
        // The disabled provider still declares local-llm, so the name is a catalog alias.
        assert!(catalog.any_provider_declares("local-llm"));
    }

    /// The router's catalogue fixture parses through the public seam (`Catalog::from_yaml`) into
    /// its typed value: names, protocol, aliases and the chain. The contract binding lives in
    /// `tests/catalogue.rs`, the file the PR contract scans.
    #[test]
    fn the_router_catalogue_fixture_parses_to_its_typed_shape() {
        let catalog = Catalog::from_yaml(BASE).expect("the fixture parses");
        assert_eq!(catalog.providers.len(), 2);
        assert_eq!(catalog.providers[0].name, "pgx-local");
        assert!(catalog.providers[0].enabled);
        assert!(catalog.providers[0].customer_eligible);
        assert_eq!(catalog.providers[0].model, "local-llm");
        assert_eq!(
            catalog.providers[0]
                .model_aliases
                .get("tier-high")
                .map(String::as_str),
            Some("local-llm")
        );
        assert!(!catalog.providers[1].enabled);
        assert_eq!(catalog.providers[1].model, "deepseek-v4-flash");
        assert_eq!(
            catalog.providers[1].api_key_env.as_deref(),
            Some("DEEPSEEK_KEY")
        );
        assert_eq!(catalog.default_chain, ["pgx-local", "deepseek"]);
        assert!(catalog.shared_aliases.is_empty());
        assert!(catalog.no_failover_aliases.is_empty());
    }

    /// A malformed catalogue fails as `CatalogError::Parse`, which names the path and carries the
    /// parser's source error.
    #[test]
    fn a_malformed_catalogue_names_the_path_and_the_parse_source() {
        let error = Catalog::from_yaml("providers: [unterminated\n").expect_err("invalid YAML");
        let CatalogError::Parse { path, source } = &error else {
            panic!("expected Parse, got {error:?}");
        };
        assert_eq!(path, "providers.yaml");
        assert!(
            !source.to_string().is_empty(),
            "the parser names the problem"
        );
        let rendered = error.to_string();
        assert!(rendered.contains("providers.yaml"), "{rendered}");
    }

    #[test]
    fn an_alias_owned_by_two_enabled_providers_is_a_boot_failure() {
        let yaml = BASE.replace("enabled: false", "enabled: true");
        let error = catalog(&yaml).expect_err("ambiguous alias");
        assert!(
            matches!(error, CatalogError::AmbiguousAlias { ref alias, .. } if alias == "local-llm"),
            "{error}"
        );
    }

    #[test]
    fn a_shared_alias_that_only_one_provider_declares_is_a_boot_failure() {
        let yaml = format!("{BASE}shared_aliases: [tier-high]\n");
        let error = catalog(&yaml).expect_err("stale shared alias");
        assert!(
            matches!(error, CatalogError::StaleSharedAlias { .. }),
            "{error}"
        );
    }

    #[test]
    fn a_shared_alias_is_allowed_when_two_enabled_providers_declare_it() {
        let yaml = format!(
            "{}{}",
            BASE.replace("enabled: false", "enabled: true"),
            "shared_aliases: [local-llm]\n"
        );
        let catalog = catalog(&yaml).expect("deliberate sharing");
        // Shared means it must NOT auto-pin.
        assert_eq!(catalog.alias_owner("local-llm"), None);
    }

    /// The hint's population gate reads the same flag the listings do, and anything that is not a
    /// single enabled eligible owner fails closed (selection then fails open to today's chain).
    #[test]
    fn the_hint_eligibility_lookup_reads_only_an_enabled_eligible_owner() {
        let base = catalog(BASE).expect("valid");
        assert!(base.alias_owner_is_customer_eligible("local-llm"));
        assert!(base.alias_owner_is_customer_eligible("tier-high"));
        assert!(!base.alias_owner_is_customer_eligible("unknown-alias"));

        let yaml = r#"
providers:
  - name: primary
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:8001/v1
    model: m
  - name: ineligible
    enabled: true
    protocol: openai
    endpoint: http://127.0.0.1:8002/v1
    model: m
    model_aliases:
      tier-low: m
  - name: off
    enabled: false
    protocol: openai
    endpoint: http://127.0.0.1:8003/v1
    model: m
    model_aliases:
      tier-off: m
default_chain: [primary]
"#;
        let ineligible = catalog(yaml).expect("valid");
        // Enabled but not customer-eligible.
        assert!(!ineligible.alias_owner_is_customer_eligible("tier-low"));
        // Declared only by a disabled provider.
        assert!(!ineligible.alias_owner_is_customer_eligible("tier-off"));

        let shared = r#"
providers:
  - name: a
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:8001/v1
    model: m
    model_aliases:
      tier-low: m
  - name: b
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: http://127.0.0.1:8002/v1
    model: m
    model_aliases:
      tier-low: m
default_chain: [a]
shared_aliases: [tier-low]
"#;
        let shared_catalog = catalog(shared).expect("deliberate sharing");
        // Shared aliases have no single owner, so they cannot carry a hint.
        assert!(!shared_catalog.alias_owner_is_customer_eligible("tier-low"));
    }

    #[test]
    fn a_no_failover_alias_must_have_exactly_one_owner() {
        let yaml = format!("{BASE}no_failover_aliases: [ghost]\n");
        let error = catalog(&yaml).expect_err("nobody declares it");
        assert!(
            matches!(error, CatalogError::NoFailoverOwner { count: 0, .. }),
            "{error}"
        );

        let yaml = format!("{BASE}no_failover_aliases: [local-llm]\n");
        let error = catalog(&yaml).expect_err("two providers declare it");
        assert!(
            matches!(error, CatalogError::NoFailoverOwner { count: 2, .. }),
            "{error}"
        );
    }

    #[test]
    fn a_priced_or_keyed_customer_eligible_provider_is_a_boot_failure() {
        let yaml = r#"
providers:
  - name: paid
    enabled: true
    customer_eligible: true
    protocol: openai
    endpoint: https://api.example.com/v1
    model: m
    api_key_env: PAID_KEY
default_chain: [paid]
"#;
        let error = catalog(yaml).expect_err("commercial provider marked eligible");
        assert!(
            matches!(error, CatalogError::CommercialProviderEligible { ref name } if name == "paid"),
            "{error}"
        );
    }

    #[test]
    fn model_ids_lists_the_default_and_the_aliases() {
        let catalog = catalog(BASE).expect("valid");
        let pgx = catalog.provider("pgx-local").expect("enabled");
        assert_eq!(pgx.model_ids(), vec!["local-llm", "tier-high"]);
    }

    #[test]
    fn an_absent_reasoning_dialect_defaults_to_enable_thinking() {
        let catalog = catalog(BASE).expect("valid");
        let pgx = catalog.provider("pgx-local").expect("enabled");
        assert_eq!(pgx.reasoning_dialect, ReasoningDialect::EnableThinking);
        assert_eq!(pgx.min_completion_tokens, None);
    }

    #[test]
    fn a_catalog_entry_can_select_the_reasoning_effort_dialect_and_a_floor() {
        let yaml = BASE.replace(
            "    model: local-llm\n",
            "    model: local-llm\n    reasoning_dialect: reasoning_effort\n    min_completion_tokens: 256\n",
        );
        let catalog = catalog(&yaml).expect("valid");
        let pgx = catalog.provider("pgx-local").expect("enabled");
        assert_eq!(pgx.reasoning_dialect, ReasoningDialect::ReasoningEffort);
        assert_eq!(pgx.min_completion_tokens, Some(256));
    }

    #[test]
    fn an_unknown_reasoning_dialect_is_a_load_error() {
        let yaml = BASE.replace(
            "    model: local-llm\n",
            "    model: local-llm\n    reasoning_dialect: mind_reading\n",
        );
        assert!(catalog(&yaml).is_err());
    }
}
