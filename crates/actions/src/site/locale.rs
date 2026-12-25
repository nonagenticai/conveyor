#![forbid(unsafe_code)]
//! Wave E.5 — the closed locale set shared by `site.plan`, `site.publish` and the i18n
//! catalogue family.
//!
//! The estate supports the eight merqi.nl locales: `ar`, `de`, `en`, `es`, `fr`, `he`, `nl`
//! and `pl` (English first at the root — D12 ruling 10). `ar` and `he` are right-to-left;
//! `site.publish` emits `dir="rtl"` on their `<html>` element. The deterministic output target
//! for a route in a locale is `<locale>/<route>/index.html`, or `<locale>/index.html` for
//! the root route.

/// The closed set of supported locale codes (the eight merqi.nl locales).
pub const SUPPORTED_LOCALES: [&str; 8] = ["ar", "de", "en", "es", "fr", "he", "nl", "pl"];

/// The right-to-left locales; `site.publish` emits `dir="rtl"` for these.
pub const RTL_LOCALES: [&str; 2] = ["ar", "he"];

/// The default display name for each supported locale code.
pub fn locale_name(code: &str) -> &'static str {
    match code {
        "ar" => "العربية",
        "de" => "Deutsch",
        "en" => "English",
        "es" => "Español",
        "fr" => "Français",
        "he" => "עברית",
        "nl" => "Nederlands",
        "pl" => "Polski",
        _ => "Unknown",
    }
}

/// Whether `locale` has the lower-case language-tag shape: letters, digits and `-`, not
/// starting or ending with `-`, at most 35 characters.
pub fn valid_locale_tag(locale: &str) -> bool {
    !locale.is_empty()
        && locale.len() <= 35
        && !locale.starts_with('-')
        && !locale.ends_with('-')
        && locale
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

/// Whether `locale` is one of the eight supported locales.
pub fn is_supported_locale(locale: &str) -> bool {
    SUPPORTED_LOCALES.contains(&locale)
}

/// Whether `locale` is a valid locale: lower-case language tag in the closed supported set.
pub fn valid_locale(locale: &str) -> bool {
    valid_locale_tag(locale) && is_supported_locale(locale)
}

/// Whether `locale` is right-to-left (`ar` or `he`).
pub fn is_rtl(locale: &str) -> bool {
    RTL_LOCALES.contains(&locale)
}

/// The `dir` attribute value for a supported locale (`rtl` for `ar`/`he`, else `ltr`).
pub fn direction(locale: &str) -> &'static str {
    if is_rtl(locale) { "rtl" } else { "ltr" }
}

/// The deterministic target path for a route in a locale: `<locale>/<route>/index.html`, or
/// `<locale>/index.html` for the root route.
pub fn target_path(route: &str, locale: &str) -> String {
    let route = route.trim_start_matches('/');
    if route.is_empty() {
        format!("{locale}/index.html")
    } else {
        format!("{locale}/{route}/index.html")
    }
}

/// The human-readable supported set for error details.
pub fn supported_list() -> String {
    SUPPORTED_LOCALES.join(", ")
}
