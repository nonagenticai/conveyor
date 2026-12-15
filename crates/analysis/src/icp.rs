#![forbid(unsafe_code)]
//! `analyse.icp` — a deterministic ideal-customer profile derived from one fetched page.
//!
//! The legacy `/api/brand/icp-from-url` scraped landing, pricing and about pages and asked a
//! model for the profile. This library derives the profile from the page's own declarations:
//! the audience segments are the `<meta name="keywords">` vocabulary (or, failing that, the
//! page's section headings, then its title), and the fit signals are the commercial cues its
//! visible text names (pricing, a demo, contact, a trial, and so on). No clock, no network and
//! no model: two calls over the same HTML return the same profile.

use regex::Regex;
use schemars::JsonSchema;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use crate::brand::meta_keywords;

/// The ideal-customer profile one page yields: the audience segments it names and the fit
/// signals its text carries.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct IcpProfile {
    /// The audience segments the page names.
    pub segments: Vec<String>,
    /// The commercial fit signals the page carries, as stable tokens.
    pub fit_signals: Vec<String>,
}

/// The fit signals a page can carry: the stable token, and the phrases its text may use.
const FIT_SIGNAL_TERMS: &[(&str, &[&str])] = &[
    ("pricing", &["pricing", "price plans"]),
    (
        "demo",
        &["book a demo", "request a demo", "schedule a demo", "demo"],
    ),
    ("contact", &["contact"]),
    ("free-trial", &["free trial", "start free", "try free"]),
    (
        "sign-up",
        &["sign up", "signup", "get started", "create account"],
    ),
    ("case-study", &["case study", "case studies"]),
    ("testimonial", &["testimonial", "testimonials"]),
    ("enterprise", &["enterprise"]),
    ("integration", &["integration", "integrations"]),
    ("security", &["security", "compliance"]),
];

/// Derive the ideal-customer profile from one page's HTML.
pub fn derive(html: &str) -> IcpProfile {
    let document = Html::parse_document(html);
    let segments = segments(&document, html);
    let text = visible_text(&document);
    let fit_signals = FIT_SIGNAL_TERMS
        .iter()
        .filter(|(_, needles)| {
            needles.iter().any(|needle| {
                Regex::new(&format!(r"(?i)\b{}\b", regex::escape(needle)))
                    .is_ok_and(|pattern| pattern.is_match(&text))
            })
        })
        .map(|(token, _)| (*token).to_owned())
        .collect();
    IcpProfile {
        segments,
        fit_signals,
    }
}

/// The audience segments the page names: its keyword vocabulary, then its section headings,
/// then its title.
fn segments(document: &Html, html: &str) -> Vec<String> {
    let keywords = meta_keywords(html);
    if !keywords.is_empty() {
        return keywords;
    }
    let headings = select_texts(document, "h2");
    let headings = if headings.is_empty() {
        select_texts(document, "h3")
    } else {
        let mut all = headings;
        for heading in select_texts(document, "h3") {
            push_unique_ci(&mut all, heading);
        }
        all
    };
    if !headings.is_empty() {
        return headings;
    }
    select_texts(document, "title")
}

fn select_texts(document: &Html, selector: &str) -> Vec<String> {
    let Ok(selector) = Selector::parse(selector) else {
        return Vec::new();
    };
    let mut out: Vec<String> = Vec::new();
    for element in document.select(&selector) {
        let text = collapse(&element.text().collect::<Vec<_>>().join(" "));
        if !text.is_empty() {
            push_unique_ci(&mut out, text);
        }
    }
    out
}

fn push_unique_ci(values: &mut Vec<String>, value: String) {
    if !values.iter().any(|seen| seen.eq_ignore_ascii_case(&value)) {
        values.push(value);
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn visible_text(document: &Html) -> String {
    collapse(&document.root_element().text().collect::<Vec<_>>().join(" ")).to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = r#"<html><head>
        <title>Acme Tools — Home</title>
        <meta name="keywords" content="emergency plumbers, property managers">
        <meta name="description" content="Acme Tools builds booking software for trades">
        </head><body>
        <h1>Booking software for trades</h1>
        <h2>Pricing</h2>
        <a href="/demo">Book a demo</a>
        <a href="/contact">Contact us</a>
        </body></html>"#;

    #[test]
    fn the_profile_is_a_pure_function_of_the_page() {
        let first = derive(PAGE);
        let second = derive(PAGE);
        assert_eq!(first, second);
        assert_eq!(
            first.segments,
            vec![
                "emergency plumbers".to_owned(),
                "property managers".to_owned()
            ]
        );
        assert_eq!(
            first.fit_signals,
            vec![
                "pricing".to_owned(),
                "demo".to_owned(),
                "contact".to_owned()
            ]
        );
    }

    #[test]
    fn headings_are_the_segments_when_no_keywords_are_declared() {
        let html = r#"<html><body><h2>Salons</h2><h2>Clinics</h2></body></html>"#;
        let profile = derive(html);
        assert_eq!(
            profile.segments,
            vec!["Salons".to_owned(), "Clinics".to_owned()]
        );
        assert!(profile.fit_signals.is_empty());
    }
}
