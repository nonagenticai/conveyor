//! Capability-aware ordering for implicit-chain requests.
//!
//! Selection is deliberately narrow: explicit `X-Provider` pins, provider-alias auto-pins and
//! tenant-policy hops never pass through here. Each candidate is checked against the capabilities
//! it *declares* (an undeclared capability is unknown and never excludes), then ordered by
//! breaker state, free capacity, the routing alias's quality preference and declared speed, with
//! `default_chain` index as the deterministic final tiebreak.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::catalog::{Catalog, Modality, QualityTier, RoutingAlias};
use crate::contract::schemas::ChatCompletionRequest;
use crate::provider::Provider;

/// Breaker thresholds for the scheduler and the budget gate.
#[derive(Debug, Clone)]
pub struct SchedulerConfig {
    pub failure_threshold: u32,
    pub cooldown: Duration,
}

impl Default for SchedulerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 3,
            cooldown: Duration::from_secs(30),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Health {
    Closed,
    HalfOpen,
    Open,
}

#[derive(Debug, Clone, Default)]
struct Breaker {
    consecutive_failures: u32,
    open_until: Option<Instant>,
}

impl Breaker {
    fn health(&mut self, now: Instant, threshold: u32) -> Health {
        if threshold == 0 {
            return Health::Closed;
        }
        match self.open_until {
            None => Health::Closed,
            Some(until) if now < until => Health::Open,
            Some(_) => {
                self.open_until = None;
                Health::HalfOpen
            }
        }
    }
}

/// What a selection did, including the hard-filter reasons for observability.
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub chain: Vec<String>,
    pub excluded: Vec<(String, &'static str)>,
}

/// Request requirements derived from the body and an optional routing alias.
#[derive(Debug, Clone, Default)]
struct Requirements {
    tokens: u32,
    max_output: u32,
    needs_tools: bool,
    inputs: BTreeSet<Modality>,
    outputs: BTreeSet<Modality>,
    quality: Option<QualityTier>,
    min_context: u32,
}

pub struct Scheduler {
    config: SchedulerConfig,
    breakers: Mutex<BTreeMap<String, Breaker>>,
}

impl Scheduler {
    pub fn new(config: SchedulerConfig) -> Self {
        Self {
            config,
            breakers: Mutex::new(BTreeMap::new()),
        }
    }

    pub fn config(&self) -> &SchedulerConfig {
        &self.config
    }

    /// Pick and order the candidates for this request.
    pub fn select(
        &self,
        catalog: &Catalog,
        providers: &BTreeMap<String, Arc<dyn Provider>>,
        request: &ChatCompletionRequest,
        candidates: &[String],
        alias: Option<&RoutingAlias>,
    ) -> Selection {
        let requirements = requirements(request, alias);
        // Reordering a saturated default-chain head is only done for an explicit routing alias;
        // the default chain keeps its operator order and the router's existing fast-shed path
        // (`queue_rejected` then failover, IRM-2.3).
        let prefer_capacity = alias.is_some();
        let now = Instant::now();
        let mut breakers = self.breakers.lock().expect("scheduler breaker lock");
        let mut eligible: Vec<(usize, String, Health)> = Vec::new();
        let mut excluded: Vec<(String, &'static str)> = Vec::new();

        for (index, name) in candidates.iter().enumerate() {
            let Some(provider) = providers.get(name) else {
                continue;
            };
            let Some(entry) = catalog.provider(name) else {
                continue;
            };
            if let Some(capabilities) = &entry.capabilities
                && let Some(reason) = hard_filter(capabilities, &requirements)
            {
                excluded.push((name.clone(), reason));
                continue;
            }
            let health = breakers
                .entry(provider.name().to_owned())
                .or_default()
                .health(now, self.config.failure_threshold);
            eligible.push((index, name.clone(), health));
        }

        let has_available = eligible
            .iter()
            .any(|(_, _, health)| *health != Health::Open);
        if has_available {
            eligible.retain(|(_, _, health)| *health != Health::Open);
        }

        eligible.sort_by_key(|(index, name, health)| {
            let provider = providers.get(name).expect("eligible provider");
            let entry = catalog.provider(name).expect("eligible entry");
            let health_rank = match health {
                Health::Closed => 0u8,
                Health::HalfOpen => 1,
                Health::Open => 2,
            };
            let capacity_rank = u8::from(
                prefer_capacity && provider.available_slots().is_some_and(|slots| slots == 0),
            );
            let (quality_rank, quality_distance) = match (
                requirements.quality,
                entry.capabilities.as_ref().and_then(|cap| cap.quality_tier),
            ) {
                (None, _) => (0u8, 0u8),
                (Some(wanted), Some(actual)) if wanted == actual => (0, 0),
                (Some(_), None) => (1, 0),
                (Some(wanted), Some(actual)) => (2, rank(actual).abs_diff(rank(wanted))),
            };
            let speed = entry
                .capabilities
                .as_ref()
                .and_then(|cap| cap.speed_tps)
                .unwrap_or(0.0);
            // Ascending key: speed is negated via an ordered integer of milli-tokens/s.
            let speed_key = -(speed * 1000.0).round() as i64;
            (
                health_rank,
                capacity_rank,
                quality_rank,
                quality_distance,
                speed_key,
                *index,
            )
        });

        Selection {
            chain: eligible.into_iter().map(|(_, name, _)| name).collect(),
            excluded,
        }
    }

    pub fn record_success(&self, name: &str) {
        let mut breakers = self.breakers.lock().expect("scheduler breaker lock");
        let state = breakers.entry(name.to_owned()).or_default();
        state.consecutive_failures = 0;
        state.open_until = None;
    }

    pub fn record_failure(&self, name: &str) {
        if self.config.failure_threshold == 0 {
            return;
        }
        let now = Instant::now();
        let mut breakers = self.breakers.lock().expect("scheduler breaker lock");
        let state = breakers.entry(name.to_owned()).or_default();
        state.consecutive_failures = state.consecutive_failures.saturating_add(1);
        if state.consecutive_failures >= self.config.failure_threshold {
            state.open_until = Some(now + self.config.cooldown);
            crate::metrics::record_scheduler_breaker("open");
        }
    }

    /// True only while the passive breaker for `name` is OPEN: consecutive failures reached the
    /// threshold and the cooldown has not elapsed. A half-open breaker still admits a probe, and
    /// an unknown provider reads closed, exactly like [`Scheduler::status`].
    pub fn is_open(&self, name: &str) -> bool {
        if self.config.failure_threshold == 0 {
            return false;
        }
        let now = Instant::now();
        let breakers = self.breakers.lock().expect("scheduler breaker lock");
        breakers
            .get(name)
            .and_then(|state| state.open_until)
            .is_some_and(|until| now < until)
    }

    /// Bounded observability view: provider → `closed` / `open` / `half_open`.
    pub fn status(&self) -> BTreeMap<String, String> {
        let now = Instant::now();
        let breakers = self.breakers.lock().expect("scheduler breaker lock");
        breakers
            .iter()
            .map(|(name, state)| {
                let label = if self.config.failure_threshold == 0 {
                    "closed"
                } else {
                    match state.open_until {
                        Some(until) if now < until => "open",
                        Some(_) => "half_open",
                        None => "closed",
                    }
                };
                (name.clone(), label.to_owned())
            })
            .collect()
    }
}

fn rank(tier: QualityTier) -> u8 {
    match tier {
        QualityTier::Small => 0,
        QualityTier::Medium => 1,
        QualityTier::Large => 2,
        QualityTier::ExtraLarge => 3,
    }
}

fn requirements(request: &ChatCompletionRequest, alias: Option<&RoutingAlias>) -> Requirements {
    let mut requirements = Requirements::default();
    let mut chars = 0usize;
    for message in &request.messages {
        match &message.content {
            serde_json::Value::String(text) => {
                chars += text.chars().count();
                requirements.inputs.insert(Modality::Text);
            }
            serde_json::Value::Array(parts) => {
                for part in parts {
                    let kind = part.get("type").and_then(|value| value.as_str());
                    match kind {
                        Some("text" | "input_text") => {
                            chars += part
                                .get("text")
                                .and_then(|value| value.as_str())
                                .map_or(0, |text| text.chars().count());
                            requirements.inputs.insert(Modality::Text);
                        }
                        Some("image_url" | "image") => {
                            requirements.inputs.insert(Modality::Image);
                        }
                        Some("input_audio" | "audio") => {
                            requirements.inputs.insert(Modality::Audio);
                        }
                        Some("video" | "video_url") => {
                            requirements.inputs.insert(Modality::Video);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(tools) = &request.tools
        && !tools.is_empty()
    {
        requirements.needs_tools = true;
        chars += serde_json::to_string(tools).map_or(0, |text| text.len());
    }
    if let Some(alias) = alias {
        if alias.requires_tools == Some(true) {
            requirements.needs_tools = true;
        }
        if let Some(modalities) = &alias.input_modalities {
            requirements.inputs.extend(modalities.iter().copied());
        }
        if let Some(modalities) = &alias.output_modalities {
            requirements.outputs.extend(modalities.iter().copied());
        }
        requirements.quality = alias.quality_tier;
        if let Some(min_context) = alias.min_context {
            requirements.min_context = min_context;
        }
    }
    if requirements.inputs.is_empty() {
        requirements.inputs.insert(Modality::Text);
    }
    if requirements.outputs.is_empty() {
        requirements.outputs.insert(Modality::Text);
    }
    requirements.tokens = requirements.tokens.saturating_add((chars / 4 + 1) as u32);
    requirements.max_output = request.max_tokens.unwrap_or(0);
    requirements
}

/// Why a provider with these capabilities cannot serve `request`, or `None` when it can.
///
/// The prompt is counted at three characters per token instead of the scheduler's four: this
/// answers for one small window, where an estimate that is too low means a truncated or refused
/// prompt and one that is too high only means the larger free model answers.
pub(crate) fn unfit_reason(
    capabilities: &crate::catalog::Capabilities,
    request: &ChatCompletionRequest,
) -> Option<&'static str> {
    let mut needed = requirements(request, None);
    let tokens = crate::router::messages::estimate_prompt_tokens(request);
    needed.tokens = u32::try_from(tokens).unwrap_or(u32::MAX);
    hard_filter(capabilities, &needed)
}

fn hard_filter(
    capabilities: &crate::catalog::Capabilities,
    requirements: &Requirements,
) -> Option<&'static str> {
    if requirements.needs_tools && capabilities.supports_tools == Some(false) {
        return Some("tools");
    }
    let needed = requirements
        .tokens
        .saturating_add(requirements.max_output)
        .max(requirements.min_context);
    if let Some(context) = capabilities.context_window
        && needed > context
    {
        return Some("context_window");
    }
    if let Some(max_output) = capabilities.max_output_tokens
        && requirements.max_output > max_output
    {
        return Some("max_output_tokens");
    }
    if requirements
        .inputs
        .iter()
        .any(|modality| !capabilities.accepts_input(*modality))
    {
        return Some("input_modality");
    }
    if requirements
        .outputs
        .iter()
        .any(|modality| !capabilities.produces_output(*modality))
    {
        return Some("output_modality");
    }
    None
}
