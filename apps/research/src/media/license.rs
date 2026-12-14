//! Licence classification for image providers.
//!
//! A licensed image is not automatically usable. Two independent questions decide:
//! may it appear on a commercial page, and may it be transformed (traced or recoloured)?
//! The providers spell licences their own way ("cc0", "by", "CC BY-SA 4.0", "Public
//! domain", "GFDL 1.2"), so one classifier is the only place that interprets them.
//!
//! These values ride the item's `tags` (never a new response field), so the served
//! OpenAPI schema and its lock do not move.

use serde_json::{Map, Value};

/// A licence normalised to the Creative Commons family plus the two public-domain forms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LicenseClass {
    Cc0,
    Pd,
    By,
    BySa,
    ByNd,
    ByNc,
    ByNcSa,
    ByNcNd,
    Unknown,
}

impl LicenseClass {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Cc0 => "cc0",
            Self::Pd => "pd",
            Self::By => "by",
            Self::BySa => "by-sa",
            Self::ByNd => "by-nd",
            Self::ByNc => "by-nc",
            Self::ByNcSa => "by-nc-sa",
            Self::ByNcNd => "by-nc-nd",
            Self::Unknown => "unknown",
        }
    }

    /// May the image appear on a page that sells something? NC says no; ND only forbids
    /// transformations, so a by-nd image may sit on a commercial page unchanged.
    pub fn commercial_ok(self) -> bool {
        matches!(
            self,
            Self::Cc0 | Self::Pd | Self::By | Self::BySa | Self::ByNd
        )
    }

    /// May the bridge trace or recolour it? ND forbids derivatives; NC forbids the
    /// commercial use our pages make of them; an unknown licence is not permission.
    pub fn derivative_ok(self) -> bool {
        matches!(self, Self::Cc0 | Self::Pd | Self::By | Self::BySa)
    }
}

/// Classify a provider's licence label. Deliberately tolerant of prefixes, versions and
/// deed wording, and deliberately not optimistic: anything unrecognised is `Unknown`.
pub fn classify(raw: Option<&str>) -> LicenseClass {
    let Some(raw) = raw else {
        return LicenseClass::Unknown;
    };
    let normalised: String = raw
        .to_ascii_lowercase()
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .collect();
    if normalised.is_empty() {
        return LicenseClass::Unknown;
    }
    if normalised.contains("cc0") || normalised.contains("publicdomain") {
        return LicenseClass::Cc0;
    }
    if normalised == "pd" || normalised == "pdm" {
        return LicenseClass::Pd;
    }
    let by = normalised.contains("by");
    let nc = normalised.contains("nc");
    let nd = normalised.contains("nd");
    let sa = normalised.contains("sa");
    // Combination labels first: "by-nc-nd" contains both "by" and "nd".
    if by && nc && nd {
        LicenseClass::ByNcNd
    } else if by && nc && sa {
        LicenseClass::ByNcSa
    } else if by && nc {
        LicenseClass::ByNc
    } else if by && nd {
        LicenseClass::ByNd
    } else if by && sa {
        LicenseClass::BySa
    } else if by {
        LicenseClass::By
    } else {
        LicenseClass::Unknown
    }
}

/// Insert the three classification tags for one licence label.
pub fn insert_tags(tags: &mut Map<String, Value>, raw: Option<&str>) {
    let class = classify(raw);
    tags.insert(
        "license_class".to_string(),
        Value::String(class.as_str().to_string()),
    );
    tags.insert(
        "commercial_ok".to_string(),
        Value::Bool(class.commercial_ok()),
    );
    tags.insert(
        "derivative_ok".to_string(),
        Value::Bool(class.derivative_ok()),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn class(raw: &str) -> &'static str {
        classify(Some(raw)).as_str()
    }

    #[test]
    fn the_provider_labels_both_services_emit_are_classified() {
        assert_eq!(class("cc0"), "cc0");
        assert_eq!(class("CC0 1.0"), "cc0");
        assert_eq!(class("Public domain"), "cc0");
        assert_eq!(class("pdm"), "pd");
        assert_eq!(class("by"), "by");
        assert_eq!(class("CC BY 4.0"), "by");
        assert_eq!(class("by-sa"), "by-sa");
        assert_eq!(class("CC BY-SA 4.0"), "by-sa");
        assert_eq!(class("by-nd"), "by-nd");
        assert_eq!(class("CC BY-ND 4.0"), "by-nd");
        assert_eq!(class("by-nc"), "by-nc");
        assert_eq!(class("CC BY-NC-SA 4.0"), "by-nc-sa");
        assert_eq!(class("CC BY-NC-ND 4.0"), "by-nc-nd");
        assert_eq!(class("GFDL 1.2"), "unknown");
        assert_eq!(class(""), "unknown");
        assert_eq!(LicenseClass::Unknown.as_str(), classify(None).as_str());
    }

    #[test]
    fn commercial_and_derivative_permissions_are_separate() {
        assert!(LicenseClass::ByNd.commercial_ok());
        assert!(!LicenseClass::ByNd.derivative_ok());
        assert!(!LicenseClass::ByNc.commercial_ok());
        assert!(!LicenseClass::ByNc.derivative_ok());
        assert!(LicenseClass::BySa.derivative_ok());
        assert!(!LicenseClass::Unknown.commercial_ok());
        assert!(!LicenseClass::Unknown.derivative_ok());
    }

    #[test]
    fn the_tags_carry_the_classification() {
        let mut tags = Map::new();
        insert_tags(&mut tags, Some("CC BY-ND 4.0"));
        assert_eq!(tags["license_class"], Value::String("by-nd".into()));
        assert_eq!(tags["commercial_ok"], Value::Bool(true));
        assert_eq!(tags["derivative_ok"], Value::Bool(false));
    }
}
