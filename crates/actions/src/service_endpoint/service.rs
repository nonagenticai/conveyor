#![forbid(unsafe_code)]
//! The content service vocabulary (conveyor#1725 P6, M5T tool-estate spec §2).
//!
//! One static table is the authority for every stage before a destination is resolved: the
//! registry's `service` key, the deployment environment variable and whether a tenant may
//! register the service at all. The engine resolves **tenant row → env → `unconfigured`**; a
//! platform hint is advertised only where one is verified, and the destination URL is ordinary
//! configuration while the `<service>.token` credential stays write-only.
//!
//! The legacy alias `llm` normalises to `inference` at every boundary, so it is never stored.

/// The canonical inference key; the destination of the `llm` alias.
pub const INFERENCE: &str = "inference";

/// The alias the pre-registry settings page used.
const LEGACY_INFERENCE_ALIAS: &str = "llm";

/// A verified platform default a `get` may advertise for a registrable service.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlatformHint {
    /// A verified public URL a tenant may use as its default destination.
    Url(&'static str),
    /// The deployment's own environment default; no public URL is advertised.
    DeploymentDefault,
}

/// One service key and the facts every boundary needs about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Service {
    /// The vocabulary key: the toolkit `service` value and the registry's `service` column.
    pub key: &'static str,
    /// The human label a console shows.
    pub label: &'static str,
    /// The deployment environment variable that names a default destination.
    pub env_var: &'static str,
    /// Whether a tenant may register this service in `tenant_service_endpoint`.
    pub tenant_registrable: bool,
    /// The platform default a `get` may advertise, when one is verified.
    pub platform_hint: Option<PlatformHint>,
    /// The closed set of provider settings a registration may carry (conveyor#2030,
    /// CR-M5T-008). A key outside this set is refused by name; an empty set refuses every key.
    pub settings: &'static [&'static str],
}

/// Every service, registrable services first (the spec's order).
pub static SERVICES: [Service; 12] = [
    Service {
        key: INFERENCE,
        label: "Inference",
        env_var: "CONVEYOR_EXTERNAL_INFERENCE_URL",
        tenant_registrable: true,
        platform_hint: Some(PlatformHint::DeploymentDefault),
        settings: &["model"],
    },
    Service {
        key: "tts",
        label: "Text to speech",
        env_var: "CONVEYOR_EXTERNAL_TTS_URL",
        tenant_registrable: true,
        platform_hint: Some(PlatformHint::Url("https://api.nonagentic.ai/tts/")),
        settings: &["model", "voice"],
    },
    Service {
        key: "asr",
        label: "Transcription",
        env_var: "CONVEYOR_EXTERNAL_ASR_URL",
        tenant_registrable: true,
        platform_hint: Some(PlatformHint::Url("https://api.nonagentic.ai/asr/")),
        settings: &["language", "model"],
    },
    Service {
        key: "image_gen",
        label: "Image generation",
        env_var: "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        tenant_registrable: true,
        platform_hint: Some(PlatformHint::Url("https://api.nonagentic.ai/image-gen/")),
        settings: &["model", "size"],
    },
    Service {
        key: "video_gen",
        label: "Video generation",
        env_var: "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
        tenant_registrable: true,
        // No local video service exists: the tenant registers an external provider.
        platform_hint: None,
        settings: &["model"],
    },
    Service {
        key: "laya",
        label: "Laya",
        env_var: "CONVEYOR_EXTERNAL_LAYA_URL",
        tenant_registrable: true,
        platform_hint: Some(PlatformHint::Url("https://api.nonagentic.ai/laya/")),
        settings: &[],
    },
    Service {
        key: "webscraper",
        label: "Web scraper",
        env_var: "CONVEYOR_EXTERNAL_WEBSCRAPER_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
    Service {
        key: "media_discovery",
        label: "Media discovery",
        env_var: "CONVEYOR_EXTERNAL_MEDIA_DISCOVERY_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
    Service {
        key: "lean4",
        label: "Lean 4",
        env_var: "CONVEYOR_EXTERNAL_LEAN4_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
    Service {
        key: "scientific",
        label: "Scientific",
        env_var: "CONVEYOR_EXTERNAL_SCIENTIFIC_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
    Service {
        key: "coding",
        label: "Coding",
        env_var: "CONVEYOR_EXTERNAL_CODING_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
    Service {
        key: "strata_rag",
        label: "Strata RAG",
        env_var: "CONVEYOR_EXTERNAL_STRATA_RAG_URL",
        tenant_registrable: false,
        platform_hint: None,
        settings: &[],
    },
];

/// Normalise an input key: surrounding whitespace goes, and the legacy `llm` alias (in any case)
/// becomes [`INFERENCE`]. Every other key is returned trimmed and otherwise untouched.
pub fn normalise(key: &str) -> &str {
    let trimmed = key.trim();
    if trimmed.eq_ignore_ascii_case(LEGACY_INFERENCE_ALIAS) {
        INFERENCE
    } else {
        trimmed
    }
}

/// The service row for `key`, after normalisation.
pub fn lookup(key: &str) -> Option<&'static Service> {
    let key = normalise(key);
    SERVICES.iter().find(|service| service.key == key)
}

/// Whether a tenant may register `key` in `tenant_service_endpoint`.
pub fn is_registrable(key: &str) -> bool {
    lookup(key).is_some_and(|service| service.tenant_registrable)
}

/// The tenant-registrable services, in table order.
pub fn registrable() -> impl Iterator<Item = &'static Service> {
    SERVICES.iter().filter(|service| service.tenant_registrable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_round_trips_every_key() {
        for service in &SERVICES {
            assert_eq!(
                lookup(service.key).map(|found| found.key),
                Some(service.key),
                "{} must resolve to itself",
                service.key
            );
        }
    }

    #[test]
    fn the_legacy_llm_alias_normalises_to_inference() {
        assert_eq!(normalise("llm"), INFERENCE);
        assert_eq!(normalise(" LLM "), INFERENCE);
        assert_eq!(normalise("inference"), INFERENCE);
        assert_eq!(lookup("llm").map(|service| service.key), Some(INFERENCE));
        assert!(lookup("gpt").is_none(), "an unknown key is not a service");
    }

    #[test]
    fn exactly_the_first_six_services_are_tenant_registrable() {
        let keys: Vec<&str> = registrable().map(|service| service.key).collect();
        assert_eq!(
            keys,
            vec!["inference", "tts", "asr", "image_gen", "video_gen", "laya"]
        );
        assert!(is_registrable("inference"));
        assert!(
            is_registrable("llm"),
            "the alias is registrable as inference"
        );
        for deployment_only in [
            "webscraper",
            "media_discovery",
            "lean4",
            "scientific",
            "coding",
            "strata_rag",
        ] {
            assert!(
                !is_registrable(deployment_only),
                "{deployment_only} is deployment-only"
            );
        }
        assert!(!is_registrable("ops"), "ops is not a destination");
    }

    #[test]
    fn every_env_var_is_the_uppercased_key() {
        for service in &SERVICES {
            assert_eq!(
                service.env_var,
                format!("CONVEYOR_EXTERNAL_{}_URL", service.key.to_uppercase()),
                "{} must read the standard environment variable",
                service.key
            );
        }
    }

    #[test]
    fn the_settings_sets_are_closed_and_named() {
        assert_eq!(
            lookup("tts").expect("tts is a service").settings,
            &["model", "voice"],
            "tts defines model and voice; the set is closed"
        );
        assert!(
            lookup("laya")
                .expect("laya is a service")
                .settings
                .is_empty(),
            "laya defines no settings, so every key is refused"
        );
        for service in &SERVICES {
            for key in service.settings {
                assert!(
                    key.chars()
                        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_'),
                    "{}'s setting {key:?} must be a snake_case key",
                    service.key
                );
            }
        }
    }

    #[test]
    fn only_verified_platform_hints_are_advertised() {
        for (key, hint) in [
            (
                "tts",
                Some(PlatformHint::Url("https://api.nonagentic.ai/tts/")),
            ),
            (
                "asr",
                Some(PlatformHint::Url("https://api.nonagentic.ai/asr/")),
            ),
            (
                "image_gen",
                Some(PlatformHint::Url("https://api.nonagentic.ai/image-gen/")),
            ),
            (
                "laya",
                Some(PlatformHint::Url("https://api.nonagentic.ai/laya/")),
            ),
        ] {
            assert_eq!(lookup(key).and_then(|service| service.platform_hint), hint);
        }
        assert_eq!(
            lookup("inference").and_then(|service| service.platform_hint),
            Some(PlatformHint::DeploymentDefault),
            "inference advertises the deployment default, not a fixed URL"
        );
        for no_hint in [
            "video_gen",
            "webscraper",
            "media_discovery",
            "lean4",
            "scientific",
            "coding",
            "strata_rag",
        ] {
            assert_eq!(
                lookup(no_hint).and_then(|service| service.platform_hint),
                None,
                "{no_hint} advertises no platform default"
            );
        }
    }
}
