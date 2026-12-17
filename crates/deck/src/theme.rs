//! The deck theme model: palette roles, font family and corner radius.
//!
//! A [`Theme`] is the optional look of a [`crate::Deck`]. Its JSON shape is the theme profile
//! `analyse.design_tokens` stores as a `design-theme` document and the token object the deck
//! actions accept inline:
//!
//! ```json
//! {
//!   "name": "OpenPlanner",
//!   "palette": {
//!     "background": "#F5F6F8",
//!     "surface": "#FFFFFF",
//!     "border": "#DDE1E6",
//!     "text": "#1B1F24",
//!     "muted": "#545D68",
//!     "accent": "#01689B",
//!     "accent_strong": "#004F78",
//!     "accent_soft": "#E5F0F6",
//!     "brand": "#EE7F01",
//!     "success": "#26703A",
//!     "danger": "#B42318",
//!     "warning": "#8A5300"
//!   },
//!   "font_family": "Segoe UI",
//!   "radius": 10
//! }
//! ```
//!
//! `background`, `surface`, `border`, `text`, `muted`, `accent`, `accent_strong`,
//! `accent_soft` and `font_family` are required — a profile missing one is refused with the
//! role's field name. `brand`, `success`, `danger`, `warning` and `radius` are optional; an
//! absent optional colour falls back deterministically (`brand` → `accent`, and the existing
//! conveyor success/danger/warning colours), and an absent radius is `0`.
//!
//! Colours are `#RRGGBB` hex strings. Writers normalise them to uppercase six-digit hex, so
//! `#f5f6f8` and `#F5F6F8` produce the same bytes.

use crate::DeckError;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const XML_DECL: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const NS_CT: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const NS_REL: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const REL_OFFICE_DOCUMENT: &str =
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument";
const CT_THEME: &str = "application/vnd.openxmlformats-officedocument.theme+xml";

/// A deck theme profile.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Theme {
    /// The theme's display name. Omitted when the caller did not name one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The colour roles the deck writer maps into `clrScheme` and the SVG/PDF/PNG layouts.
    #[serde(default)]
    pub palette: Palette,
    /// The font family applied to presentation runs and SVG text.
    #[serde(default)]
    pub font_family: String,
    /// The corner radius in pixels used for themed shapes.
    #[serde(default)]
    pub radius: u32,
}

/// The theme's palette roles.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Palette {
    /// The slide background.
    #[serde(default)]
    pub background: String,
    /// The card/surface fill.
    #[serde(default)]
    pub surface: String,
    /// The card/outline border.
    #[serde(default)]
    pub border: String,
    /// Primary text.
    #[serde(default)]
    pub text: String,
    /// Secondary text (subtitles, captions, speaker notes).
    #[serde(default)]
    pub muted: String,
    /// The primary accent (bullet markers, links).
    #[serde(default)]
    pub accent: String,
    /// The stronger accent (dk2, folHlink).
    #[serde(default)]
    pub accent_strong: String,
    /// The soft accent wash (hlink slot, soft surfaces).
    #[serde(default)]
    pub accent_soft: String,
    /// The brand colour; falls back to `accent` when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    /// The success colour; falls back to the conveyor success green when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub success: Option<String>,
    /// The danger colour; falls back to the conveyor danger red when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub danger: Option<String>,
    /// The warning colour; falls back to the conveyor warning amber when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warning: Option<String>,
}

/// One incomplete or malformed theme field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ThemeIssue {
    /// The offending field path inside the theme profile, e.g. `palette.text`.
    pub field: String,
    /// What is wrong with it.
    pub reason: String,
}

impl ThemeIssue {
    fn new(field: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            reason: reason.into(),
        }
    }
}

/// A theme with every role validated and normalised: uppercase six-digit hex without `#`.
#[derive(Debug, Clone)]
pub(crate) struct ResolvedTheme {
    pub(crate) name: String,
    pub(crate) background: String,
    pub(crate) surface: String,
    pub(crate) border: String,
    pub(crate) text: String,
    pub(crate) muted: String,
    pub(crate) accent: String,
    pub(crate) accent_strong: String,
    pub(crate) accent_soft: String,
    pub(crate) brand: String,
    pub(crate) success: String,
    pub(crate) danger: String,
    pub(crate) warning: String,
    pub(crate) font_family: String,
    pub(crate) radius: u32,
}

impl Theme {
    /// Validate the profile, naming the offending theme field on refusal.
    pub fn validate(&self) -> Result<(), ThemeIssue> {
        self.resolved().map(|_| ())
    }

    /// Validate and normalise the theme into the hex values the writers emit.
    pub(crate) fn resolved(&self) -> Result<ResolvedTheme, ThemeIssue> {
        let palette = &self.palette;
        let background = required_role("background", &palette.background)?;
        let surface = required_role("surface", &palette.surface)?;
        let border = required_role("border", &palette.border)?;
        let text = required_role("text", &palette.text)?;
        let muted = required_role("muted", &palette.muted)?;
        let accent = required_role("accent", &palette.accent)?;
        let accent_strong = required_role("accent_strong", &palette.accent_strong)?;
        let accent_soft = required_role("accent_soft", &palette.accent_soft)?;
        let brand = optional_role(
            "brand",
            palette.brand.as_deref(),
            Some(accent.as_str()),
            None,
        )?;
        let success = optional_role("success", palette.success.as_deref(), None, Some("188038"))?;
        let danger = optional_role("danger", palette.danger.as_deref(), None, Some("D93025"))?;
        let warning = optional_role("warning", palette.warning.as_deref(), None, Some("F9AB00"))?;
        let font_family = self.font_family.trim();
        if font_family.is_empty() {
            return Err(ThemeIssue::new(
                "font_family",
                "a theme must name a font family",
            ));
        }
        let name = self
            .name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or("Custom")
            .to_owned();
        Ok(ResolvedTheme {
            name,
            background,
            surface,
            border,
            text,
            muted,
            accent,
            accent_strong,
            accent_soft,
            brand,
            success,
            danger,
            warning,
            font_family: font_family.to_owned(),
            radius: self.radius,
        })
    }
}

fn required_role(role: &str, value: &str) -> Result<String, ThemeIssue> {
    let field = format!("palette.{role}");
    if value.trim().is_empty() {
        return Err(ThemeIssue::new(
            field,
            format!("required colour role `{role}` is missing"),
        ));
    }
    parse_hex(&field, value)
}

fn optional_role(
    role: &str,
    value: Option<&str>,
    borrowed_fallback: Option<&str>,
    constant_fallback: Option<&str>,
) -> Result<String, ThemeIssue> {
    let field = format!("palette.{role}");
    match value {
        Some(value) => parse_hex(&field, value),
        None => match (borrowed_fallback, constant_fallback) {
            (Some(fallback), _) => Ok(fallback.to_owned()),
            (None, Some(fallback)) => Ok(fallback.to_owned()),
            (None, None) => Err(ThemeIssue::new(
                field,
                format!("required colour role `{role}` is missing"),
            )),
        },
    }
}

/// Validate `#RRGGBB` and return its uppercase six-digit hex (without `#`).
fn parse_hex(field: &str, value: &str) -> Result<String, ThemeIssue> {
    let trimmed = value.trim();
    let Some(hex) = trimmed.strip_prefix('#') else {
        return Err(ThemeIssue::new(
            field,
            format!("must be a `#RRGGBB` colour, got {trimmed:?}"),
        ));
    };
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ThemeIssue::new(
            field,
            format!("must be a `#RRGGBB` colour, got {trimmed:?}"),
        ));
    }
    Ok(hex.to_ascii_uppercase())
}

impl ResolvedTheme {
    /// The deck's theme part: `clrScheme`, `fontScheme` and the required `fmtScheme`.
    ///
    /// Every palette role appears in `clrScheme`: dk1=text, lt1=background, dk2=accent_strong,
    /// lt2=surface, accent1=accent, accent2=brand, accent3=success, accent4=danger,
    /// accent5=warning, accent6=muted, hlink=accent_soft and folHlink=border.
    pub(crate) fn xml(&self) -> String {
        let name = escape_xml(&self.name);
        let font = escape_xml(&self.font_family);
        let mut xml = String::from(XML_DECL);
        xml.push_str(&format!(
            "<a:theme xmlns:a=\"{NS_A}\" name=\"{name}\"><a:themeElements>\
             <a:clrScheme name=\"{name}\">\
             <a:dk1><a:srgbClr val=\"{text}\"/></a:dk1>\
             <a:lt1><a:srgbClr val=\"{background}\"/></a:lt1>\
             <a:dk2><a:srgbClr val=\"{accent_strong}\"/></a:dk2>\
             <a:lt2><a:srgbClr val=\"{surface}\"/></a:lt2>\
             <a:accent1><a:srgbClr val=\"{accent}\"/></a:accent1>\
             <a:accent2><a:srgbClr val=\"{brand}\"/></a:accent2>\
             <a:accent3><a:srgbClr val=\"{success}\"/></a:accent3>\
             <a:accent4><a:srgbClr val=\"{danger}\"/></a:accent4>\
             <a:accent5><a:srgbClr val=\"{warning}\"/></a:accent5>\
             <a:accent6><a:srgbClr val=\"{muted}\"/></a:accent6>\
             <a:hlink><a:srgbClr val=\"{accent_soft}\"/></a:hlink>\
             <a:folHlink><a:srgbClr val=\"{border}\"/></a:folHlink>\
             </a:clrScheme>\
             <a:fontScheme name=\"{name}\">\
             <a:majorFont><a:latin typeface=\"{font}\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:majorFont>\
             <a:minorFont><a:latin typeface=\"{font}\"/><a:ea typeface=\"\"/><a:cs typeface=\"\"/></a:minorFont>\
             </a:fontScheme>\
             <a:fmtScheme name=\"{name}\">\
             <a:fillStyleLst>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             </a:fillStyleLst>\
             <a:lnStyleLst>\
             <a:ln w=\"9525\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
             <a:ln w=\"25400\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
             <a:ln w=\"38100\" cap=\"flat\" cmpd=\"sng\" algn=\"ctr\"><a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill><a:prstDash val=\"solid\"/></a:ln>\
             </a:lnStyleLst>\
             <a:effectStyleLst>\
             <a:effectStyle><a:effectLst/></a:effectStyle>\
             <a:effectStyle><a:effectLst/></a:effectStyle>\
             <a:effectStyle><a:effectLst/></a:effectStyle>\
             </a:effectStyleLst>\
             <a:bgFillStyleLst>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             <a:solidFill><a:schemeClr val=\"phClr\"/></a:solidFill>\
             </a:bgFillStyleLst>\
             </a:fmtScheme></a:themeElements>\
             <a:objectDefaults/><a:extraClrSchemeLst/></a:theme>",
            text = self.text,
            background = self.background,
            accent_strong = self.accent_strong,
            surface = self.surface,
            accent = self.accent,
            brand = self.brand,
            success = self.success,
            danger = self.danger,
            warning = self.warning,
            muted = self.muted,
            accent_soft = self.accent_soft,
            border = self.border,
        ));
        xml
    }
}

/// Parse a stored `design-theme` document's bytes into a [`Theme`].
///
/// Accepts either a bare theme profile or the `{"profile": <theme>, "provenance": …}` wrapper
/// the analysis unit stores, so a theme document keeps its provenance without the deck actions
/// having to know the wrapper's other members.
pub fn from_document_bytes(bytes: &[u8]) -> Result<Theme, String> {
    let value: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|error| format!("not JSON: {error}"))?;
    let profile = match value.get("profile") {
        Some(profile) => profile.clone(),
        None => value,
    };
    serde_json::from_value::<Theme>(profile)
        .map_err(|error| format!("not a theme profile: {error}"))
}

/// The `.thmx` package for `theme`, or the conveyor default theme when none is given.
pub(crate) fn thmx_package(theme: Option<&Theme>) -> Result<Vec<u8>, DeckError> {
    let theme_xml = match theme {
        Some(theme) => theme
            .resolved()
            .map(|resolved| resolved.xml())
            .map_err(|issue| DeckError::InvalidTheme {
                field: issue.field,
                reason: issue.reason,
            })?,
        None => crate::ooxml::default_theme_xml(),
    };
    let content_types = format!(
        "{XML_DECL}<Types xmlns=\"{NS_CT}\">\
         <Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
         <Default Extension=\"xml\" ContentType=\"application/xml\"/>\
         <Override PartName=\"/theme/theme1.xml\" ContentType=\"{CT_THEME}\"/>\
         </Types>"
    );
    let root_relationships = format!(
        "{XML_DECL}<Relationships xmlns=\"{NS_REL}\">\
         <Relationship Id=\"rId1\" Type=\"{REL_OFFICE_DOCUMENT}\" Target=\"theme/theme1.xml\"/>\
         </Relationships>"
    );
    let parts: [(&str, &[u8]); 3] = [
        ("[Content_Types].xml", content_types.as_bytes()),
        ("_rels/.rels", root_relationships.as_bytes()),
        ("theme/theme1.xml", theme_xml.as_bytes()),
    ];
    crate::zip_parts(&parts)
}

fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for character in text.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(character),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn complete() -> Theme {
        Theme {
            name: Some("OpenPlanner".to_owned()),
            palette: Palette {
                background: "#f5f6f8".to_owned(),
                surface: "#ffffff".to_owned(),
                border: "#dde1e6".to_owned(),
                text: "#1b1f24".to_owned(),
                muted: "#545d68".to_owned(),
                accent: "#01689b".to_owned(),
                accent_strong: "#004f78".to_owned(),
                accent_soft: "#e5f0f6".to_owned(),
                brand: Some("#ee7f01".to_owned()),
                success: Some("#26703a".to_owned()),
                danger: Some("#b42318".to_owned()),
                warning: Some("#8a5300".to_owned()),
            },
            font_family: "Segoe UI".to_owned(),
            radius: 10,
        }
    }

    #[test]
    fn a_complete_theme_resolves_to_uppercase_hex() {
        let resolved = complete().resolved().expect("a complete theme resolves");
        assert_eq!(resolved.background, "F5F6F8");
        assert_eq!(resolved.text, "1B1F24");
        assert!(resolved.xml().contains("val=\"F5F6F8\""));
    }

    #[test]
    fn a_missing_required_role_names_its_field() {
        let mut theme = complete();
        theme.palette.text.clear();
        let issue = theme.validate().expect_err("missing text is refused");
        assert_eq!(issue.field, "palette.text");
        assert!(issue.reason.contains("text"), "{}", issue.reason);
    }

    #[test]
    fn optional_roles_fall_back_deterministically() {
        let mut theme = complete();
        theme.palette.brand = None;
        theme.palette.success = None;
        let resolved = theme.resolved().expect("optional roles are optional");
        assert_eq!(resolved.brand, "01689B");
        assert_eq!(resolved.success, "188038");
    }
}
