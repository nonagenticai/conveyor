//! Static SVG safety validation shared by the Mermaid executor and `content.figure_check`
//! (CONTENT WP2, conveyor#2943).
//!
//! A figure render is a static document: it carries no script, no event handler, no foreign
//! object and no external reference. The namespace declarations (`xmlns="http://www.w3.org/
//! 2000/svg"` and `xmlns:xlink="http://www.w3.org/1999/xlink"`) are identifiers, not egress,
//! and are the only HTTP URLs the validator admits.

use std::fmt;

/// The largest SVG document accepted, in bytes.
pub const MAX_SVG_BYTES: usize = 8 * 1024 * 1024;
/// The largest Mermaid source accepted, in bytes.
pub const MAX_MERMAID_SOURCE_BYTES: usize = 256 * 1024;

/// A stable SVG safety refusal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SvgSafetyError {
    /// The stable code (`svg_script`, `svg_external_reference`, `svg_event_handler`,
    /// `svg_foreign_object`, `svg_embedded_content`, `svg_javascript_uri`, `svg_not_svg`,
    /// `svg_too_large`, `unsafe_mermaid_source`).
    pub code: &'static str,
    /// A human-readable detail naming what was found.
    pub detail: String,
}

impl SvgSafetyError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for SvgSafetyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}: {}", self.code, self.detail)
    }
}

impl std::error::Error for SvgSafetyError {}

/// Validate that `svg` is a static SVG document with no script, event handler, embedded content
/// or external reference.
pub fn validate_static_svg(svg: &str) -> Result<(), SvgSafetyError> {
    validate_svg_with_cap(svg, MAX_SVG_BYTES)
}

/// Validate one SVG with an explicit byte cap (the executor and the content check share the
/// same parser, and tests can pin the cap).
pub fn validate_svg_with_cap(svg: &str, max_bytes: usize) -> Result<(), SvgSafetyError> {
    if svg.len() > max_bytes {
        return Err(SvgSafetyError::new(
            "svg_too_large",
            format!(
                "the SVG is {} bytes, over the {max_bytes}-byte cap",
                svg.len()
            ),
        ));
    }
    let trimmed = svg.trim_start_matches('\u{feff}').trim();
    if trimmed.is_empty() {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            "the render document is empty",
        ));
    }
    let lower = trimmed.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            "the render document is not an SVG document (no <svg> element)",
        ));
    }
    if lower.contains("javascript:") {
        return Err(SvgSafetyError::new(
            "svg_javascript_uri",
            "the SVG carries a javascript: URI",
        ));
    }
    if lower.contains("data:text/html") {
        return Err(SvgSafetyError::new(
            "svg_unsafe_data_uri",
            "the SVG carries an HTML data URI",
        ));
    }

    let bytes = trimmed.as_bytes();
    let mut index = 0_usize;
    while index < bytes.len() {
        let Some(relative) = trimmed[index..].find('<') else {
            break;
        };
        let start = index + relative;
        if trimmed[start..].starts_with("<!--") {
            if let Some(end) = trimmed[start + 4..].find("-->") {
                index = start + 4 + end + 3;
                continue;
            }
            break;
        }
        if trimmed[start..].starts_with("<![CDATA[") {
            if let Some(end) = trimmed[start + 9..].find("]]>") {
                index = start + 9 + end + 3;
                continue;
            }
            break;
        }
        if trimmed[start..].starts_with("<?") || trimmed[start..].starts_with("<!") {
            if let Some(end) = trimmed[start..].find('>') {
                index = start + end + 1;
                continue;
            }
            break;
        }
        let Some(end_offset) = find_tag_end(trimmed, start + 1) else {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                "the SVG contains an unterminated element",
            ));
        };
        let inner = &trimmed[start + 1..end_offset];
        validate_tag(inner)?;
        index = end_offset + 1;
    }
    Ok(())
}

/// Index of the `>` closing a tag, skipping quoted attribute values.
fn find_tag_end(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut index = from;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        let byte = bytes[index];
        if let Some(expected) = quote {
            if byte == expected {
                quote = None;
            }
        } else if byte == b'"' || byte == b'\'' {
            quote = Some(byte);
        } else if byte == b'>' {
            return Some(index);
        }
        index += 1;
    }
    None
}

fn validate_tag(inner: &str) -> Result<(), SvgSafetyError> {
    let inner = inner.trim_start();
    if inner.starts_with('/') || inner.starts_with('!') || inner.starts_with('?') {
        return Ok(());
    }
    let bytes = inner.as_bytes();
    let mut index = 0_usize;
    while index < bytes.len() && !bytes[index].is_ascii_whitespace() && bytes[index] != b'/' {
        index += 1;
    }
    let name = inner[..index].to_ascii_lowercase();
    if matches!(
        name.as_str(),
        "script" | "foreignobject" | "iframe" | "object" | "embed"
    ) {
        let code = match name.as_str() {
            "script" => "svg_script",
            "foreignobject" => "svg_foreign_object",
            _ => "svg_embedded_content",
        };
        return Err(SvgSafetyError::new(
            code,
            format!("the SVG contains a forbidden <{name}> element"),
        ));
    }
    while index < bytes.len() {
        while index < bytes.len() && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/') {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let name_start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && bytes[index] != b'='
            && bytes[index] != b'/'
            && bytes[index] != b'>'
        {
            index += 1;
        }
        let attribute = inner[name_start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let mut value = String::new();
        if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index < bytes.len() && (bytes[index] == b'"' || bytes[index] == b'\'') {
                let quote = bytes[index];
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                value = inner[value_start..index].to_owned();
                if index < bytes.len() {
                    index += 1;
                }
            } else {
                let value_start = index;
                while index < bytes.len()
                    && !bytes[index].is_ascii_whitespace()
                    && bytes[index] != b'/'
                    && bytes[index] != b'>'
                {
                    index += 1;
                }
                value = inner[value_start..index].to_owned();
            }
        }
        if attribute.starts_with("on")
            && attribute.len() > 2
            && attribute[2..].chars().all(|ch| ch.is_ascii_alphanumeric())
        {
            return Err(SvgSafetyError::new(
                "svg_event_handler",
                format!("the SVG carries the event handler attribute {attribute:?}"),
            ));
        }
        if matches!(attribute.as_str(), "href" | "xlink:href" | "src") {
            let trimmed = value.trim();
            if !trimmed.is_empty()
                && !trimmed.starts_with('#')
                && !trimmed.eq_ignore_ascii_case("data:,")
            {
                return Err(SvgSafetyError::new(
                    "svg_external_reference",
                    format!(
                        "the SVG attribute {attribute:?} references {trimmed:?}; only local #fragment references are allowed"
                    ),
                ));
            }
        }
        if attribute == "xmlns" || attribute == "xmlns:xlink" {
            continue;
        }
        let lower_value = value.to_ascii_lowercase();
        let mut search = 0_usize;
        while let Some(found) = lower_value[search..].find("url(") {
            let open = search + found + 4;
            let tail = &value[open..];
            let end = tail.find(')').unwrap_or(tail.len());
            let target = tail[..end]
                .trim()
                .trim_matches(|ch| ch == '"' || ch == '\'')
                .trim();
            if !target.is_empty() && !target.starts_with('#') {
                return Err(SvgSafetyError::new(
                    "svg_external_reference",
                    format!("the SVG attribute {attribute:?} uses an external url({target:?})"),
                ));
            }
            search = open + end;
        }
    }
    Ok(())
}

/// Validate Mermaid source before it reaches the pinned renderer: no script, no embedded HTML
/// and no external URL (a media job has no egress).
pub fn validate_mermaid_source(source: &str) -> Result<(), SvgSafetyError> {
    if source.len() > MAX_MERMAID_SOURCE_BYTES {
        return Err(SvgSafetyError::new(
            "unsafe_mermaid_source",
            format!(
                "the Mermaid source is {} bytes, over the {MAX_MERMAID_SOURCE_BYTES}-byte cap",
                source.len()
            ),
        ));
    }
    let trimmed = source.trim();
    if trimmed.is_empty() {
        return Err(SvgSafetyError::new(
            "unsafe_mermaid_source",
            "the Mermaid source is empty",
        ));
    }
    let lower = trimmed.to_ascii_lowercase();
    for (needle, detail) in [
        ("<script", "a <script> element"),
        ("</script", "a closing </script> element"),
        ("javascript:", "a javascript: URI"),
        ("http://", "an http:// external reference"),
        ("https://", "an https:// external reference"),
        ("<iframe", "an <iframe> element"),
        ("<object", "an <object> element"),
        ("<embed", "an <embed> element"),
        ("<foreignobject", "a <foreignObject> element"),
        ("data:text/html", "an HTML data URI"),
    ] {
        if lower.contains(needle) {
            return Err(SvgSafetyError::new(
                "unsafe_mermaid_source",
                format!(
                    "the Mermaid source carries {detail}; static diagrams have no script or external references"
                ),
            ));
        }
    }
    if lower.contains("click ") && lower.contains("href") {
        return Err(SvgSafetyError::new(
            "unsafe_mermaid_source",
            "the Mermaid source carries a click href directive; static diagrams have no links",
        ));
    }
    Ok(())
}

/// Whether an SVG passes [`validate_static_svg`].
pub fn is_static_svg(svg: &str) -> bool {
    validate_static_svg(svg).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"10\" height=\"10\"><rect width=\"10\" height=\"10\" fill=\"#fff\"/><text x=\"1\" y=\"5\">hello</text></svg>";

    #[test]
    fn a_static_svg_is_accepted() {
        assert!(validate_static_svg(GOOD).is_ok());
    }

    #[test]
    fn script_and_external_references_are_refused() {
        assert_eq!(
            validate_static_svg("<svg><script>alert(1)</script></svg>")
                .expect_err("script")
                .code,
            "svg_script"
        );
        assert_eq!(
            validate_static_svg("<svg><image href=\"https://evil.example/x.png\"/></svg>")
                .expect_err("external")
                .code,
            "svg_external_reference"
        );
        assert_eq!(
            validate_static_svg("<svg><rect onclick=\"x()\"/></svg>")
                .expect_err("handler")
                .code,
            "svg_event_handler"
        );
        assert_eq!(
            validate_static_svg("<svg><rect style=\"fill: url(https://evil.example/a)\"/></svg>")
                .expect_err("style url")
                .code,
            "svg_external_reference"
        );
    }

    #[test]
    fn mermaid_source_cannot_carry_script_or_links() {
        assert!(validate_mermaid_source("graph TD\n  A --> B\n").is_ok());
        assert!(validate_mermaid_source("graph TD\n  A[\"<script>x</script>\"]\n").is_err());
        assert!(validate_mermaid_source("graph TD\n  click A \"https://evil.example\"\n").is_err());
    }
}
