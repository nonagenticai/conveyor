#![forbid(unsafe_code)]
//! `site.plan` — deterministically plan a site snapshot before anything is published.
//!
//! A snapshot is a site id and its pages. A page is a canonical route, an ordered list of
//! sections (each a kind plus typed props) and one locale row per rendered language. This
//! action is pure: it reads no row, writes no row and touches no clock.
//!
//! The plan fixes three things a later `site.publish` needs and must not re-derive:
//! - the page order, sorted by canonical route so the artifact set is stable;
//! - each page's section order, the authored order, which is semantic;
//! - the output file target for every page and locale row.
//!
//! `plan_sha` is the SHA-256 of the key-sorted canonical JSON of the normalised snapshot.
//! The same snapshot always yields the same plan and hash; a changed route, section, prop
//! or locale row changes it.
//!
//! The model is deliberately minimal: props are text, integer or boolean; locales are
//! lower-case BCP-47-ish tags with a title. Richer content is a later card.

use std::collections::{BTreeMap, BTreeSet};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};
use sqlx::PgConnection;

use crate::invoke::{ActionError, HandlerCtx};
use crate::spec::{FieldError, HandlerOutput};

pub(crate) fn invalid(field: &str, code: &str, detail: impl Into<String>) -> ActionError {
    ActionError::invalid_input(vec![FieldError {
        field: field.to_owned(),
        code: code.to_owned(),
        detail: detail.into(),
    }])
}

fn hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// A typed section property value.
///
/// Internally tagged (`{"type": "text", "value": "..."}`) so the canonical JSON has one
/// stable shape and a prop's type is part of the hash.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum PropValue {
    /// A string value.
    Text {
        /// The text.
        value: String,
    },
    /// A signed integer value.
    Integer {
        /// The integer.
        value: i64,
    },
    /// A boolean value.
    Bool {
        /// The boolean.
        value: bool,
    },
}

/// One section of a page.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectionIn {
    /// The section kind (e.g. `hero`, `faq`). Lower_snake_case.
    pub kind: String,
    /// Typed properties. The canonical form sorts the keys, so authored order does not matter.
    #[serde(default)]
    pub props: BTreeMap<String, PropValue>,
}

/// One rendered language for a page.
#[derive(Clone, Debug, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LocaleRowIn {
    /// A lower-case language tag (`en`, `nl-be`): letters, digits and `-`.
    pub locale: String,
    /// The page title for this locale.
    pub title: String,
}

/// One page of the snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PageIn {
    /// The canonical route: always starts with `/`, no empty, `.` or `..` segment and no
    /// trailing `/` except the root.
    pub path: String,
    /// The sections in authored order; the plan preserves it.
    pub sections: Vec<SectionIn>,
    /// The locale rows this page is rendered for.
    pub locales: Vec<LocaleRowIn>,
}

/// `site.plan` input: the canonical snapshot.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SitePlanIn {
    /// The site id (a path segment: letters, digits, `-` and `_`).
    pub site: String,
    /// The pages. Order is not semantic: the plan sorts them by route.
    pub pages: Vec<PageIn>,
}

/// One output target a later publish writes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PlannedTarget {
    /// The locale row the target renders.
    pub locale: String,
    /// The deterministic output path: `<locale>/<route>/index.html`, or
    /// `<locale>/index.html` for the root route.
    pub path: String,
}

/// One planned page.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PlannedPage {
    /// The canonical route.
    pub path: String,
    /// The section kinds in plan order (authored order).
    pub section_order: Vec<String>,
    /// The file target per locale row, sorted by locale.
    pub targets: Vec<PlannedTarget>,
}

/// `site.plan` output: the deterministic plan.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SitePlanOut {
    /// The site id the plan was built for.
    pub site: String,
    /// SHA-256 over the key-sorted canonical JSON of the normalised snapshot.
    pub plan_sha: String,
    /// The planned pages, sorted by route.
    pub pages: Vec<PlannedPage>,
}

/// The canonical page form that is hashed: pages sorted by route, locales sorted by tag,
/// sections in authored order.
#[derive(Serialize)]
struct CanonicalPage<'a> {
    path: &'a str,
    sections: &'a [SectionIn],
    locales: Vec<LocaleRowIn>,
}

/// The canonical snapshot form that is hashed.
#[derive(Serialize)]
struct CanonicalPlan<'a> {
    site: &'a str,
    pages: Vec<CanonicalPage<'a>>,
}

pub(crate) fn valid_segment(value: &str) -> bool {
    !value.is_empty()
        && value
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphanumeric())
        && value
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_'))
}

fn valid_route(route: &str) -> bool {
    if route == "/" {
        return true;
    }
    if !route.starts_with('/') || route.ends_with('/') {
        return false;
    }
    route[1..].split('/').all(|segment| {
        !segment.is_empty()
            && segment != "."
            && segment != ".."
            && segment
                .chars()
                .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.'))
    })
}

fn valid_locale(locale: &str) -> bool {
    !locale.is_empty()
        && locale.len() <= 35
        && !locale.starts_with('-')
        && !locale.ends_with('-')
        && locale
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
}

fn valid_prop_key(key: &str) -> bool {
    !key.is_empty() && !key.chars().any(char::is_control)
}

/// The deterministic target for a route in a locale.
pub(crate) fn target_path(route: &str, locale: &str) -> String {
    let route = route.trim_start_matches('/');
    if route.is_empty() {
        format!("{locale}/index.html")
    } else {
        format!("{locale}/{route}/index.html")
    }
}

/// Rebuild `value` with object keys sorted, so the serialised form is canonical
/// independently of the JSON map's insertion-order feature.
fn canonicalise(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Object(map) => {
            let mut entries: Vec<(&String, &serde_json::Value)> = map.iter().collect();
            entries.sort_by(|a, b| a.0.cmp(b.0));
            let mut out = serde_json::Map::new();
            for (key, child) in entries {
                out.insert(key.clone(), canonicalise(child));
            }
            serde_json::Value::Object(out)
        }
        serde_json::Value::Array(items) => {
            serde_json::Value::Array(items.iter().map(canonicalise).collect())
        }
        other => other.clone(),
    }
}

fn plan_sha(site: &str, pages: Vec<CanonicalPage<'_>>) -> Result<String, ActionError> {
    let value =
        serde_json::to_value(CanonicalPlan { site, pages }).map_err(|_| ActionError::internal())?;
    let bytes = serde_json::to_vec(&canonicalise(&value)).map_err(|_| ActionError::internal())?;
    let mut hasher = Sha256::new();
    hasher.update(b"conveyor-site-plan/v1\0");
    hasher.update(&bytes);
    Ok(hex(&hasher.finalize()))
}

/// Validate the snapshot and fold it into the deterministic plan.
pub(crate) fn plan(input: &SitePlanIn) -> Result<SitePlanOut, ActionError> {
    if !valid_segment(&input.site) {
        return Err(invalid(
            "site",
            "invalid_site",
            "the site id is a path segment: letters, digits, '-' and '_'",
        ));
    }
    if input.pages.is_empty() {
        return Err(invalid("pages", "required", "the snapshot has no pages"));
    }

    let mut routes: BTreeSet<&str> = BTreeSet::new();
    for (index, page) in input.pages.iter().enumerate() {
        if !valid_route(&page.path) {
            return Err(invalid(
                &format!("pages[{index}].path"),
                "invalid_path",
                "the route starts with '/', has no empty, '.' or '..' segment and no trailing '/' except the root",
            ));
        }
        if !routes.insert(page.path.as_str()) {
            return Err(invalid(
                &format!("pages[{index}].path"),
                "duplicate_path",
                format!("{} appears twice in the snapshot", page.path),
            ));
        }
        if page.sections.is_empty() {
            return Err(invalid(
                &format!("pages[{index}].sections"),
                "required",
                "a page has at least one section",
            ));
        }
        for (section_index, section) in page.sections.iter().enumerate() {
            if !valid_segment(&section.kind) {
                return Err(invalid(
                    &format!("pages[{index}].sections[{section_index}].kind"),
                    "invalid_kind",
                    "the section kind is a path segment: letters, digits, '-' and '_'",
                ));
            }
            for key in section.props.keys() {
                if !valid_prop_key(key) {
                    return Err(invalid(
                        &format!("pages[{index}].sections[{section_index}].props"),
                        "invalid_key",
                        format!("the prop key {key:?} is empty or contains a control character"),
                    ));
                }
            }
        }
        if page.locales.is_empty() {
            return Err(invalid(
                &format!("pages[{index}].locales"),
                "required",
                "a page has at least one locale row",
            ));
        }
        let mut locales: BTreeSet<&str> = BTreeSet::new();
        for (locale_index, row) in page.locales.iter().enumerate() {
            if !valid_locale(&row.locale) {
                return Err(invalid(
                    &format!("pages[{index}].locales[{locale_index}].locale"),
                    "invalid_locale",
                    "the locale is a lower-case language tag: letters, digits and '-'",
                ));
            }
            if row.title.trim().is_empty() {
                return Err(invalid(
                    &format!("pages[{index}].locales[{locale_index}].title"),
                    "required",
                    "the locale row needs a title",
                ));
            }
            if !locales.insert(row.locale.as_str()) {
                return Err(invalid(
                    &format!("pages[{index}].locales[{locale_index}].locale"),
                    "duplicate_locale",
                    format!("{} appears twice on this page", row.locale),
                ));
            }
        }
    }

    // Deterministic page order: by canonical route.
    let mut ordered: Vec<&PageIn> = input.pages.iter().collect();
    ordered.sort_by(|a, b| a.path.cmp(&b.path));

    let mut pages = Vec::with_capacity(ordered.len());
    let mut canonical = Vec::with_capacity(ordered.len());
    for page in ordered {
        let mut locales = page.locales.clone();
        locales.sort_by(|a, b| a.locale.cmp(&b.locale));
        let section_order: Vec<String> = page
            .sections
            .iter()
            .map(|section| section.kind.clone())
            .collect();
        let targets: Vec<PlannedTarget> = locales
            .iter()
            .map(|row| PlannedTarget {
                locale: row.locale.clone(),
                path: target_path(&page.path, &row.locale),
            })
            .collect();
        canonical.push(CanonicalPage {
            path: page.path.as_str(),
            sections: page.sections.as_slice(),
            locales,
        });
        pages.push(PlannedPage {
            path: page.path.clone(),
            section_order,
            targets,
        });
    }

    let plan_sha = plan_sha(&input.site, canonical)?;
    Ok(SitePlanOut {
        site: input.site.clone(),
        plan_sha,
        pages,
    })
}

/// Plan a site snapshot. Pure and idempotent: same input, same plan and `plan_sha`.
#[crate::action(
    name = "site.plan",
    version = 1,
    kind = "internal",
    scopes = ["documents:read"],
    idempotent = true,
    timeout_ms = 30000,
    effect = "read",
    confirm = "none",
    tenancy = "tenant"
)]
async fn site_plan(
    _tx: &mut PgConnection,
    _ctx: HandlerCtx,
    input: SitePlanIn,
) -> Result<HandlerOutput<SitePlanOut>, ActionError> {
    Ok(HandlerOutput::ok(plan(&input)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot() -> SitePlanIn {
        SitePlanIn {
            site: "care-bus".to_owned(),
            pages: vec![
                PageIn {
                    path: "/".to_owned(),
                    sections: vec![
                        SectionIn {
                            kind: "hero".to_owned(),
                            props: BTreeMap::from([(
                                "headline".to_owned(),
                                PropValue::Text {
                                    value: "Care, connected.".to_owned(),
                                },
                            )]),
                        },
                        SectionIn {
                            kind: "faq".to_owned(),
                            props: BTreeMap::new(),
                        },
                    ],
                    locales: vec![
                        LocaleRowIn {
                            locale: "en".to_owned(),
                            title: "Home".to_owned(),
                        },
                        LocaleRowIn {
                            locale: "nl".to_owned(),
                            title: "Start".to_owned(),
                        },
                    ],
                },
                PageIn {
                    path: "/about".to_owned(),
                    sections: vec![SectionIn {
                        kind: "prose".to_owned(),
                        props: BTreeMap::new(),
                    }],
                    locales: vec![LocaleRowIn {
                        locale: "en".to_owned(),
                        title: "About".to_owned(),
                    }],
                },
            ],
        }
    }

    #[test]
    fn two_runs_of_the_same_snapshot_yield_the_same_plan_and_hash() {
        let input = snapshot();
        let first = plan(&input).expect("plan");
        let second = plan(&input).expect("plan");
        assert_eq!(first.plan_sha, second.plan_sha);
        assert_eq!(first.pages, second.pages);

        let routes: Vec<&str> = first.pages.iter().map(|page| page.path.as_str()).collect();
        assert_eq!(routes, vec!["/", "/about"]);
        let sections: Vec<&str> = first.pages[0]
            .section_order
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(sections, vec!["hero", "faq"]);
        let targets: Vec<&str> = first.pages[0]
            .targets
            .iter()
            .map(|target| target.path.as_str())
            .collect();
        assert_eq!(targets, vec!["en/index.html", "nl/index.html"]);
    }

    #[test]
    fn a_changed_prop_changes_the_hash() {
        let base = plan(&snapshot()).expect("plan");
        let mut changed = snapshot();
        changed.pages[0].sections[0].props.insert(
            "headline".to_owned(),
            PropValue::Text {
                value: "Care, reconnected.".to_owned(),
            },
        );
        let other = plan(&changed).expect("plan");
        assert_ne!(base.plan_sha, other.plan_sha);
    }

    #[test]
    fn a_changed_section_changes_the_hash() {
        let base = plan(&snapshot()).expect("plan");
        let mut changed = snapshot();
        changed.pages[0].sections.push(SectionIn {
            kind: "cta".to_owned(),
            props: BTreeMap::new(),
        });
        let other = plan(&changed).expect("plan");
        assert_ne!(base.plan_sha, other.plan_sha);
    }

    #[test]
    fn an_invalid_snapshot_is_refused_with_field_errors() {
        let mut input = snapshot();
        input.pages[1].path = "/".to_owned();
        let error = plan(&input).expect_err("a duplicate route is refused");
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "action-invalid-input");
        assert_eq!(error.errors.len(), 1);
        assert_eq!(error.errors[0].code, "duplicate_path");
        assert_eq!(error.errors[0].field, "pages[1].path");
    }
}
