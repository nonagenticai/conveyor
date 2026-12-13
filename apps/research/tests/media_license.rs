// Acceptance tags: MEDIA-LICENCE-1 (the PR contract binds this @verify id to this file).
//! The licence classifier's contract, exercised through the public `media::license` API.

use conveyor_research::media::license::{LicenseClass, classify};

fn class(raw: &str) -> &'static str {
    classify(Some(raw)).as_str()
}

// @verify=MEDIA-LICENCE-1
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

// @verify=MEDIA-LICENCE-1
#[test]
fn commercial_and_derivative_permission_are_separate() {
    // ND is usable unchanged on a commercial page; it may not be transformed.
    assert!(LicenseClass::ByNd.commercial_ok());
    assert!(!LicenseClass::ByNd.derivative_ok());
    // NC is neither commercial nor derivative on our pages.
    assert!(!LicenseClass::ByNc.commercial_ok());
    assert!(!LicenseClass::ByNc.derivative_ok());
    assert!(LicenseClass::BySa.derivative_ok());
    // An unknown licence is not permission.
    assert!(!LicenseClass::Unknown.commercial_ok());
    assert!(!LicenseClass::Unknown.derivative_ok());
}
