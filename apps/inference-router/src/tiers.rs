//! Model tiers: the four names a caller chooses from, and the vendor names that mean the same.
//!
//! `small`, `medium`, `large` and `extra-large` are the router's own vocabulary. A client built
//! for another vendor names that vendor's families instead (`claude-opus-…`, `gpt-…-luna`), so a
//! family maps onto a tier here and new versions of a family need no change.
//!
//! The mapping is a last resort: a name the catalog itself declares or serves keeps its own
//! meaning, and a name that belongs to no chat family (an image, audio or embedding model) maps
//! to nothing and stays an unknown model.

use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer};

use crate::catalog::Catalog;

pub const SMALL_MODEL: &str = "small";
pub const MEDIUM_MODEL: &str = "medium";
pub const LARGE_MODEL: &str = "large";
pub const EXTRA_LARGE_MODEL: &str = "extra-large";

/// The plan entitlement required for model `large`.
pub const LARGE_ENTITLEMENT: &str = "inference-router:large";
/// The plan entitlement required for model `extra-large`. `large` does not imply it.
pub const EXTRA_LARGE_ENTITLEMENT: &str = "inference-router:extra-large";

/// A tier served by a paid provider. Each one needs its own verified plan entitlement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PaidTier {
    Large,
    ExtraLarge,
}

impl PaidTier {
    pub const ALL: [PaidTier; 2] = [PaidTier::Large, PaidTier::ExtraLarge];

    /// The paid tier a canonical model identifier names.
    pub fn from_model(model: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tier| tier.model() == model)
    }

    pub fn model(self) -> &'static str {
        match self {
            Self::Large => LARGE_MODEL,
            Self::ExtraLarge => EXTRA_LARGE_MODEL,
        }
    }

    pub fn entitlement(self) -> &'static str {
        match self {
            Self::Large => LARGE_ENTITLEMENT,
            Self::ExtraLarge => EXTRA_LARGE_ENTITLEMENT,
        }
    }

    /// The refusal classification when the entitlement is missing.
    pub fn refusal(self) -> &'static str {
        match self {
            Self::Large => "large_requires_entitlement",
            Self::ExtraLarge => "extra_large_requires_entitlement",
        }
    }
}

/// Name parts that mark a model as something other than a general chat model.
const NOT_CHAT: [&str; 12] = [
    "audio",
    "image",
    "realtime",
    "transcribe",
    "tts",
    "embedding",
    "embeddings",
    "moderation",
    "search",
    "oss",
    "cyber",
    "live",
];

/// Name parts a plain numbered GPT model may carry without being a different family.
const PLAIN_GPT: [&str; 6] = ["codex", "chat", "latest", "turbo", "preview", "max"];

/// The tier a name spells out, in the router's own vocabulary or in the `tier-*` one it replaced.
/// `tier-flash` was always answered by the medium host.
pub fn named(name: &str) -> Option<&'static str> {
    match name {
        "small" | "tier-low" => Some(SMALL_MODEL),
        "medium" | "tier-medium" | "tier-flash" => Some(MEDIUM_MODEL),
        "large" | "tier-high" => Some(LARGE_MODEL),
        "extra-large" | "extra_large" | "x-large" | "x_large" | "xlarge" | "xl" => {
            Some(EXTRA_LARGE_MODEL)
        }
        _ => None,
    }
}

/// Every tier, smallest first.
pub const TIERS: [&str; 4] = [SMALL_MODEL, MEDIUM_MODEL, LARGE_MODEL, EXTRA_LARGE_MODEL];

/// The tier a policy document's key means. Documents written before the four tiers call the
/// large one `high`.
pub fn policy_key(key: &str) -> Option<&'static str> {
    if key == "high" {
        return Some(LARGE_MODEL);
    }
    TIERS.into_iter().find(|tier| *tier == key)
}

/// Read a policy's tiers under their current names. A key this version does not know is kept, so
/// validation can still name it.
pub fn policy_tiers<'de, D, H>(deserializer: D) -> Result<BTreeMap<String, H>, D::Error>
where
    D: Deserializer<'de>,
    H: Deserialize<'de>,
{
    let stored = BTreeMap::<String, H>::deserialize(deserializer)?;
    let mut tiers = BTreeMap::new();
    for (key, hops) in stored {
        let name = policy_key(&key).map_or_else(|| key.clone(), str::to_owned);
        if tiers.insert(name, hops).is_some() {
            return Err(serde::de::Error::custom("`high` and `large` are one tier"));
        }
    }
    Ok(tiers)
}

/// The tier a model name means, or `None` when it names no tier and no known chat family.
pub fn tier_of(model: &str) -> Option<&'static str> {
    let lower = model.trim().to_ascii_lowercase();
    let name = lower.strip_suffix("[1m]").unwrap_or(&lower).trim();
    let name = ["anthropic/", "openai/"]
        .iter()
        .find_map(|prefix| name.strip_prefix(prefix))
        .unwrap_or(name);
    if let Some(tier) = named(name) {
        return Some(tier);
    }
    let parts: Vec<&str> = name
        .split(['-', '.', '_', ':', '@'])
        .filter(|part| !part.is_empty())
        .collect();
    if parts.iter().any(|part| NOT_CHAT.contains(part)) {
        return None;
    }
    let has = |word: &str| parts.contains(&word);
    match parts.as_slice() {
        // A bare family name, as the Claude Code model aliases and agent files spell it.
        [family] if *family != "claude" && *family != "gpt" => {
            claude_family(&has).or_else(|| gpt_family(&has))
        }
        ["claude", ..] => claude_family(&has),
        ["gpt", rest @ ..] => gpt_family(&has).or_else(|| {
            let numbered = rest
                .first()
                .is_some_and(|part| part.starts_with(|c: char| c.is_ascii_digit()));
            let plain = rest.iter().all(|part| {
                part.starts_with(|c: char| c.is_ascii_digit()) || PLAIN_GPT.contains(part)
            });
            (numbered && plain).then_some(MEDIUM_MODEL)
        }),
        _ => None,
    }
}

fn claude_family(has: &impl Fn(&str) -> bool) -> Option<&'static str> {
    if has("haiku") {
        Some(SMALL_MODEL)
    } else if has("sonnet") {
        Some(MEDIUM_MODEL)
    } else if has("opus") {
        Some(LARGE_MODEL)
    } else if has("fable") {
        Some(EXTRA_LARGE_MODEL)
    } else {
        None
    }
}

/// The smallest family named wins, so a combined name never buys more than it says.
fn gpt_family(has: &impl Fn(&str) -> bool) -> Option<&'static str> {
    if has("luna") || has("mini") || has("nano") {
        Some(SMALL_MODEL)
    } else if has("terra") {
        Some(MEDIUM_MODEL)
    } else if has("sol") {
        Some(LARGE_MODEL)
    } else if has("astra") || has("pro") {
        Some(EXTRA_LARGE_MODEL)
    } else {
        None
    }
}

/// The tier to dispatch `model` as, or `None` when the name must be left alone: it is already
/// canonical, the catalog gives it a meaning of its own, or it names no tier.
pub fn canonical(model: &str, catalog: &Catalog) -> Option<&'static str> {
    let declared = catalog.routing_aliases.contains_key(model)
        || catalog.any_provider_serves_model(model)
        || catalog
            .enabled()
            .any(|provider| provider.model_aliases.contains_key(model));
    if declared {
        return None;
    }
    tier_of(model).filter(|tier| *tier != model)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_has_one_tier_whatever_its_version() {
        for (name, tier) in [
            ("haiku", SMALL_MODEL),
            ("claude-haiku-5-5", SMALL_MODEL),
            ("claude-3-5-haiku-20241022", SMALL_MODEL),
            ("gpt-6-luna", SMALL_MODEL),
            ("gpt-5.4-mini", SMALL_MODEL),
            ("gpt-5-nano", SMALL_MODEL),
            ("sonnet", MEDIUM_MODEL),
            ("anthropic/claude-sonnet-5-6", MEDIUM_MODEL),
            ("claude-sonnet-5-6[1m]", MEDIUM_MODEL),
            ("gpt-6-terra", MEDIUM_MODEL),
            ("openai/gpt-5.5", MEDIUM_MODEL),
            ("gpt-5.1-codex", MEDIUM_MODEL),
            ("Claude-Opus-5-6", LARGE_MODEL),
            ("gpt-6-sol", LARGE_MODEL),
            ("claude-fable-5-2", EXTRA_LARGE_MODEL),
            ("gpt-6-astra", EXTRA_LARGE_MODEL),
            ("gpt-5.5-pro", EXTRA_LARGE_MODEL),
            ("Extra_Large", EXTRA_LARGE_MODEL),
            ("xl", EXTRA_LARGE_MODEL),
            ("tier-low", SMALL_MODEL),
            ("tier-flash", MEDIUM_MODEL),
            ("tier-high", LARGE_MODEL),
        ] {
            assert_eq!(tier_of(name), Some(tier), "{name}");
        }
    }

    #[test]
    fn a_name_outside_the_chat_families_has_no_tier() {
        for name in [
            "",
            "gemma",
            "default",
            "local-llm",
            "claude",
            "claude-instant",
            "gpt",
            "gpt-oss-20b",
            "gpt-image-2",
            "gpt-realtime-mini",
            "gpt-4o-mini-transcribe",
            "text-embedding-3-large",
            "whisper-large",
            "deepseek-v4-pro",
            "llama-4-mini",
        ] {
            assert_eq!(tier_of(name), None, "{name}");
        }
    }
}
