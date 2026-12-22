//! Static SVG safety validation shared by the Mermaid executor and `content.figure_check`
//! (CONTENT WP2, conveyor#2943).
//!
//! A figure render is a static document: it carries no script, no event handler, no foreign
//! object and no external reference. The namespace declarations (`xmlns="http://www.w3.org/
//! 2000/svg"` and `xmlns:xlink="http://www.w3.org/1999/xlink"`) are identifiers, not egress,
//! and are the only HTTP URLs the validator admits.
//!
//! The scanner is a strict, fail-closed XML-subset tokenizer: namespaced element and attribute
//! names are compared on their lower-case local names, markup declarations (`DOCTYPE`,
//! `ENTITY`, `ATTLIST`, `ELEMENT` and any other `<!...>` declaration) are refused, processing
//! instructions are refused except a leading `<?xml ...?>` declaration, entity references are
//! decoded and unknown/external entities are refused, text and `<style>` content are scanned
//! for active constructs, and unbalanced/malformed markup is refused.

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

    let bytes = trimmed.as_bytes();
    let mut index = 0_usize;
    let mut stack: Vec<String> = Vec::new();
    let mut root_seen = false;

    while index < bytes.len() {
        let Some(relative) = trimmed[index..].find('<') else {
            let text = &trimmed[index..];
            if !stack.is_empty() {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG ends inside an open element",
                ));
            }
            if !text.trim().is_empty() {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG carries text outside its root element",
                ));
            }
            index = bytes.len();
            break;
        };
        let start = index + relative;
        let text = &trimmed[index..start];
        if !text.trim().is_empty() && stack.is_empty() {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                "the SVG carries text outside its root element",
            ));
        }
        scan_text_content(text)?;

        let rest = &trimmed[start..];
        if rest.starts_with("<!--") {
            let Some(end) = rest[4..].find("-->") else {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG contains an unterminated comment",
                ));
            };
            let comment = &rest[4..4 + end];
            if comment.contains('<') || comment.contains('>') {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG contains markup characters inside a comment",
                ));
            }
            index = start + 4 + end + 3;
            continue;
        }
        if rest.starts_with("<![CDATA[") {
            let Some(end) = rest[9..].find("]]>") else {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG contains an unterminated CDATA section",
                ));
            };
            let cdata = &rest[9..9 + end];
            scan_text_content(cdata)?;
            index = start + 9 + end + 3;
            continue;
        }
        if rest.starts_with("<!") {
            let name = rest[2..]
                .split(|ch: char| ch.is_ascii_whitespace() || ch == '>' || ch == '[')
                .next()
                .unwrap_or_default();
            return Err(SvgSafetyError::new(
                "svg_external_reference",
                format!(
                    "the SVG carries a forbidden markup declaration <!{}>; DOCTYPE, ENTITY, ATTLIST, ELEMENT and other declarations are refused",
                    name.to_ascii_uppercase()
                ),
            ));
        }
        if rest.starts_with("<?") {
            let Some(end) = rest[2..].find("?>") else {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    "the SVG contains an unterminated processing instruction",
                ));
            };
            let pi = &rest[2..2 + end];
            validate_processing_instruction(pi, start == 0)?;
            index = start + 2 + end + 2;
            continue;
        }
        let Some(end_offset) = find_tag_end(trimmed, start + 1) else {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                "the SVG contains an unterminated element or malformed quoting",
            ));
        };
        let inner = &trimmed[start + 1..end_offset];
        match parse_tag(inner)? {
            Tag::Close(name) => {
                let local = local_name(&name).to_owned();
                let Some(open) = stack.pop() else {
                    return Err(SvgSafetyError::new(
                        "svg_not_svg",
                        format!("the SVG closes </{name}> with no matching open element"),
                    ));
                };
                if open != local {
                    return Err(SvgSafetyError::new(
                        "svg_not_svg",
                        format!("the SVG closes </{name}> inside <{open}>; markup is unbalanced"),
                    ));
                }
            }
            Tag::Open { name, self_closing } => {
                let local = local_name(&name).to_owned();
                if !root_seen {
                    if local != "svg" {
                        return Err(SvgSafetyError::new(
                            "svg_not_svg",
                            format!(
                                "the render document is not an SVG document (root element is <{name}>, not <svg>)"
                            ),
                        ));
                    }
                    root_seen = true;
                } else if stack.is_empty() {
                    return Err(SvgSafetyError::new(
                        "svg_not_svg",
                        format!("the SVG carries a second root element <{name}>"),
                    ));
                }
                if !self_closing {
                    stack.push(local);
                }
            }
        }
        index = end_offset + 1;
    }

    if !root_seen {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            "the render document is not an SVG document (no <svg> element)",
        ));
    }
    if !stack.is_empty() {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            format!(
                "the SVG ends with unclosed element(s): {}",
                stack.join(", ")
            ),
        ));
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

fn validate_processing_instruction(pi: &str, at_start: bool) -> Result<(), SvgSafetyError> {
    let lower = pi.to_ascii_lowercase();
    // Only a leading XML declaration is admitted. `xml-stylesheet` and every other processing
    // instruction are refused because they can carry external references or transformation
    // instructions; an XML declaration itself may not carry a URL or stylesheet reference.
    let is_xml_declaration = lower == "xml"
        || lower
            .strip_prefix("xml")
            .and_then(|tail| tail.chars().next())
            .is_some_and(char::is_whitespace);
    let has_external = [
        "href",
        "src",
        "url",
        "http",
        "stylesheet",
        "entity",
        "javascript",
        "data:",
        "import",
    ]
    .iter()
    .any(|needle| lower.contains(needle));
    if !at_start || !is_xml_declaration || has_external {
        let code = if has_external || lower.starts_with("xml-stylesheet") {
            "svg_external_reference"
        } else {
            "svg_not_svg"
        };
        return Err(SvgSafetyError::new(
            code,
            format!("the SVG carries a forbidden processing instruction <?{pi}?>"),
        ));
    }
    Ok(())
}

enum Tag {
    Close(String),
    Open { name: String, self_closing: bool },
}

fn local_name(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn valid_name_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b':' | b'-' | b'_' | b'.')
}

fn parse_tag(inner: &str) -> Result<Tag, SvgSafetyError> {
    let inner = inner.trim_start();
    if let Some(after) = inner.strip_prefix('/') {
        let after = after.trim();
        let name = after.to_ascii_lowercase();
        if name.is_empty() || !name.as_bytes().iter().copied().all(valid_name_char) {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                "the SVG contains a malformed closing tag",
            ));
        }
        return Ok(Tag::Close(name));
    }
    if inner.is_empty() {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            "the SVG contains an empty tag",
        ));
    }

    let bytes = inner.as_bytes();
    let mut index = 0_usize;
    let name_start = index;
    while index < bytes.len() && valid_name_char(bytes[index]) {
        index += 1;
    }
    if index == name_start {
        return Err(SvgSafetyError::new(
            "svg_not_svg",
            "the SVG contains a tag with an invalid name",
        ));
    }
    let name = inner[name_start..index].to_ascii_lowercase();
    let local = local_name(&name);
    if matches!(
        local,
        "script" | "foreignobject" | "iframe" | "object" | "embed"
    ) {
        let code = match local {
            "script" => "svg_script",
            "foreignobject" => "svg_foreign_object",
            _ => "svg_embedded_content",
        };
        return Err(SvgSafetyError::new(
            code,
            format!("the SVG contains a forbidden <{name}> element"),
        ));
    }

    let mut self_closing = false;
    while index < bytes.len() {
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        if bytes[index] == b'/' {
            if inner[index + 1..].trim().is_empty() {
                self_closing = true;
                index = bytes.len();
                break;
            }
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG carries malformed content after '/' in <{name}>"),
            ));
        }
        if bytes[index] == b'>' {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                "the SVG contains an unexpected '>' inside a tag",
            ));
        }
        let attr_start = index;
        while index < bytes.len() && valid_name_char(bytes[index]) {
            index += 1;
        }
        if index == attr_start {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG contains a malformed attribute in <{name}>"),
            ));
        }
        let attribute = inner[attr_start..index].to_ascii_lowercase();
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || bytes[index] != b'=' {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG attribute {attribute:?} on <{name}> has no '=' value"),
            ));
        }
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        if index >= bytes.len() || (bytes[index] != b'"' && bytes[index] != b'\'') {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG attribute {attribute:?} on <{name}> is not quoted"),
            ));
        }
        let quote = bytes[index];
        index += 1;
        let value_start = index;
        while index < bytes.len() && bytes[index] != quote {
            if bytes[index] == b'<' {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    format!("the SVG attribute {attribute:?} on <{name}> contains a raw '<'"),
                ));
            }
            index += 1;
        }
        if index >= bytes.len() {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG attribute {attribute:?} on <{name}> is unterminated"),
            ));
        }
        let raw_value = &inner[value_start..index];
        index += 1;
        validate_attribute(&attribute, raw_value)?;
    }

    Ok(Tag::Open { name, self_closing })
}

fn validate_attribute(attribute: &str, raw_value: &str) -> Result<(), SvgSafetyError> {
    let value = decode_xml_entities(raw_value)?;
    let local = local_name(attribute);
    if local.starts_with("on") && local.len() > 2 {
        return Err(SvgSafetyError::new(
            "svg_event_handler",
            format!("the SVG carries the event handler attribute {attribute:?}"),
        ));
    }
    if attribute == "xmlns" || attribute.starts_with("xmlns:") {
        // Namespace identifiers are not fetched; the SVG/XLink namespaces are allowed.
        return Ok(());
    }
    if matches!(local, "href" | "src") || matches!(attribute, "href" | "xlink:href" | "src") {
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
    check_dangerous_content(attribute, &value)
}

fn decode_xml_entities(raw: &str) -> Result<String, SvgSafetyError> {
    let mut decoded = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(position) = rest.find('&') {
        decoded.push_str(&rest[..position]);
        let after = &rest[position + 1..];
        let Some(semicolon) = after.find(';') else {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!(
                    "the SVG carries a malformed entity reference near {:?}",
                    &rest[position..]
                ),
            ));
        };
        let entity = &after[..semicolon];
        if entity.is_empty()
            || entity.len() > 64
            || entity.contains(|ch: char| matches!(ch, '&' | '<' | ' '))
        {
            return Err(SvgSafetyError::new(
                "svg_not_svg",
                format!("the SVG carries a malformed entity reference '&{entity};'"),
            ));
        }
        if let Some(number) = entity.strip_prefix('#') {
            let parsed = if let Some(hex) = number
                .strip_prefix('x')
                .or_else(|| number.strip_prefix('X'))
            {
                u32::from_str_radix(hex, 16)
            } else {
                number.parse::<u32>()
            };
            let Some(ch) = parsed.ok().and_then(char::from_u32) else {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    format!("the SVG carries an invalid numeric character reference '&{entity};'"),
                ));
            };
            if ch.is_control() && !matches!(ch, '\t' | '\n' | '\r') {
                return Err(SvgSafetyError::new(
                    "svg_not_svg",
                    format!("the SVG carries a control character reference '&{entity};'"),
                ));
            }
            decoded.push(ch);
        } else {
            let replacement = match entity {
                "amp" => '&',
                "lt" => '<',
                "gt" => '>',
                "quot" => '"',
                "apos" => '\'',
                other => {
                    return Err(SvgSafetyError::new(
                        "svg_external_reference",
                        format!(
                            "the SVG carries the unknown or external entity reference '&{other};'"
                        ),
                    ));
                }
            };
            decoded.push(replacement);
        }
        rest = &after[semicolon + 1..];
    }
    decoded.push_str(rest);
    Ok(decoded)
}

/// Normalise a value for active-content scanning: lower-case, strip CSS comments, decode CSS
/// backslash escapes, and remove ASCII whitespace/control characters so `java\nscript:` and
/// `url (` cannot hide a construct.
fn normalize_for_scan(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut unescaped = String::with_capacity(value.len());
    let mut index = 0_usize;
    while index < chars.len() {
        let ch = chars[index];
        if ch == '/' && index + 1 < chars.len() && chars[index + 1] == '*' {
            let mut skip = index + 2;
            let mut closed = false;
            while skip + 1 < chars.len() {
                if chars[skip] == '*' && chars[skip + 1] == '/' {
                    skip += 2;
                    closed = true;
                    break;
                }
                skip += 1;
            }
            if closed {
                index = skip;
                continue;
            }
        }
        if ch == '\\' && index + 1 < chars.len() {
            let mut next = index + 1;
            let mut hex = String::new();
            while next < chars.len() && hex.len() < 6 && chars[next].is_ascii_hexdigit() {
                hex.push(chars[next]);
                next += 1;
            }
            if !hex.is_empty() {
                if next < chars.len() && chars[next].is_whitespace() {
                    next += 1;
                }
                if let Ok(code) = u32::from_str_radix(&hex, 16)
                    && let Some(decoded) = char::from_u32(code)
                {
                    unescaped.push(decoded);
                }
                index = next;
                continue;
            }
            unescaped.push(chars[index + 1]);
            index += 2;
            continue;
        }
        unescaped.push(ch);
        index += 1;
    }
    unescaped
        .chars()
        .filter(|ch| !ch.is_ascii_whitespace() && !ch.is_control())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn check_dangerous_content(context: &str, decoded: &str) -> Result<(), SvgSafetyError> {
    let compact = normalize_for_scan(decoded);
    if compact.contains("javascript:") || compact.contains("vbscript:") {
        return Err(SvgSafetyError::new(
            "svg_javascript_uri",
            format!("the SVG {context} carries a script URI scheme"),
        ));
    }
    if compact.contains("data:text/html")
        || compact.contains("data:image/svg+xml")
        || compact.contains("data:application/xhtml")
        || compact.contains("data:text/xml")
        || compact.contains("data:application/xml")
    {
        return Err(SvgSafetyError::new(
            "svg_unsafe_data_uri",
            format!("the SVG {context} carries an HTML/XML data URI"),
        ));
    }
    if compact.contains("@import") {
        return Err(SvgSafetyError::new(
            "svg_external_reference",
            format!("the SVG {context} carries a CSS @import"),
        ));
    }
    if compact.contains("expression(") {
        return Err(SvgSafetyError::new(
            "svg_script",
            format!("the SVG {context} carries a CSS expression()"),
        ));
    }
    if compact.contains("-moz-binding") || compact.contains("behavior:") {
        return Err(SvgSafetyError::new(
            "svg_embedded_content",
            format!("the SVG {context} carries a CSS binding/behavior"),
        ));
    }
    let mut search = 0_usize;
    while let Some(found) = compact[search..].find("url(") {
        let open = search + found + 4;
        let tail = &compact[open..];
        let Some(end) = tail.find(')') else {
            return Err(SvgSafetyError::new(
                "svg_external_reference",
                format!("the SVG {context} carries an unterminated url(...)"),
            ));
        };
        let target = tail[..end]
            .trim()
            .trim_matches(|ch| ch == '"' || ch == '\'')
            .trim();
        if !target.is_empty() && !target.starts_with('#') {
            return Err(SvgSafetyError::new(
                "svg_external_reference",
                format!(
                    "the SVG {context} uses an external url({target:?}); only local #fragment references are allowed"
                ),
            ));
        }
        search = open + end + 1;
    }
    Ok(())
}

fn scan_text_content(text: &str) -> Result<(), SvgSafetyError> {
    if text.trim().is_empty() {
        return Ok(());
    }
    let decoded = decode_xml_entities(text)?;
    check_dangerous_content("text content", &decoded)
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

    const MERMAID_LIKE: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" width=\"320\" height=\"200\" viewBox=\"0 0 320 200\"><style>#ghost{fill:#ECECFF;stroke:#9370DB} .node text{font-family:Arial}</style><defs><linearGradient id=\"g1\"><stop offset=\"0%\" stop-color=\"#fff\"/></linearGradient></defs><g class=\"root\"><path d=\"M0 0L10 10\"/><rect width=\"320\" height=\"200\" fill=\"url(#g1)\"/><use xlink:href=\"#g1\"/><text x=\"16\" y=\"32\">A &amp; B</text></g></svg>";

    #[test]
    fn a_static_svg_is_accepted() {
        assert!(validate_static_svg(GOOD).is_ok());
    }

    #[test]
    fn legitimate_mermaid_svg_is_accepted() {
        assert!(
            validate_static_svg(MERMAID_LIKE).is_ok(),
            "{:?}",
            validate_static_svg(MERMAID_LIKE)
        );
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
    fn namespaced_forbidden_elements_are_refused() {
        assert_eq!(
            validate_static_svg("<s:svg xmlns:s=\"http://www.w3.org/2000/svg\"><s:script>alert(1)</s:script></s:svg>")
                .expect_err("namespaced script")
                .code,
            "svg_script"
        );
        assert_eq!(
            validate_static_svg("<svg xmlns:x=\"http://www.w3.org/2000/svg\"><x:foreignObject><div/></x:foreignObject></svg>")
                .expect_err("namespaced foreignObject")
                .code,
            "svg_foreign_object"
        );
    }

    #[test]
    fn declarations_and_processing_instructions_are_refused() {
        assert_eq!(
            validate_static_svg(
                "<!DOCTYPE svg [<!ENTITY xxe SYSTEM \"http://evil/x\">]><svg>&xxe;</svg>"
            )
            .expect_err("doctype")
            .code,
            "svg_external_reference"
        );
        assert_eq!(
            validate_static_svg(
                "<?xml-stylesheet href=\"https://evil.example/x.css\"?><svg></svg>"
            )
            .expect_err("xml-stylesheet")
            .code,
            "svg_external_reference"
        );
        assert!(validate_static_svg("<?xml version=\"1.0\"?><svg/>").is_ok());
        assert!(validate_static_svg("<svg><!ENTITY x SYSTEM \"http://evil/x\"></svg>").is_err());
    }

    #[test]
    fn style_text_and_any_text_are_scanned() {
        assert_eq!(
            validate_static_svg(
                "<svg><style>@import url(https://evil.example/x.css);</style></svg>"
            )
            .expect_err("style import")
            .code,
            "svg_external_reference"
        );
        assert!(
            validate_static_svg("<svg><style>rect{fill:url(https://evil.example/x)}</style></svg>")
                .is_err()
        );
        assert!(validate_static_svg("<svg><text>javascript:alert(1)</text></svg>").is_err());
        assert!(
            validate_static_svg("<svg><style>rect{width:expression(alert(1))}</style></svg>")
                .is_err()
        );
    }

    #[test]
    fn entity_obfuscation_and_unknown_entities_are_refused() {
        assert!(
            validate_static_svg(
                "<svg><a href=\"&#106;avascript:alert(1)\"><text>x</text></a></svg>"
            )
            .is_err()
        );
        assert!(
            validate_static_svg(
                "<svg><rect style=\"fill:url(&#104;ttps://evil.example/x)\"/></svg>"
            )
            .is_err()
        );
        assert!(validate_static_svg("<svg><text>&#106;avascript:alert(1)</text></svg>").is_err());
        assert!(validate_static_svg("<svg><text>&xxe;</text></svg>").is_err());
        assert!(validate_static_svg("<svg><text>&unknown;</text></svg>").is_err());
        assert!(
            validate_static_svg(
                "<svg><a xlink:href=\"https://evil.example/x\"><text>x</text></a></svg>"
            )
            .is_err()
        );
    }

    #[test]
    fn malformed_or_unbalanced_markup_is_refused() {
        assert!(validate_static_svg("<svg><g></svg>").is_err());
        assert!(validate_static_svg("<svg><rect></g></svg>").is_err());
        assert!(validate_static_svg("<svg><rect width=\"1").is_err());
        assert!(validate_static_svg("<svg><!-- unterminated").is_err());
        assert!(validate_static_svg("<svg><rect width=10/></svg>").is_err());
        assert!(validate_static_svg("<svg></svg><svg></svg>").is_err());
        assert!(validate_static_svg("<html><body/></html>").is_err());
        assert!(validate_static_svg("junk<svg/>").is_err());
        assert!(validate_static_svg("<svg><rect/></svg> trailing").is_err());
    }

    #[test]
    fn mermaid_source_cannot_carry_script_or_links() {
        assert!(validate_mermaid_source("graph TD\n  A --> B\n").is_ok());
        assert!(validate_mermaid_source("graph TD\n  A[\"<script>x</script>\"]\n").is_err());
        assert!(validate_mermaid_source("graph TD\n  click A \"https://evil.example\"\n").is_err());
    }
}
