//! Sanitized static-insert capture (#2740, `media.capture_static_insert`).
//!
//! A captured email or HTML response is untrusted data. This module is the pure half of the
//! static-insert contract: it strips `<script>` blocks, inline `on*` event handlers and remote
//! `<img>` tracking pixels (keeping same-origin brand images), redacts `/b/{token}` and
//! `/b/m/{ref}` links, refuses an empty or oversized capture, and reports what it removed so the
//! action can record the provenance and stripped counts beside the stored document.
//!
//! There is no regex dependency and no parser here on purpose: the rules are small, deterministic
//! and total over arbitrary UTF-8, so they are proved without a network or a database (see
//! `crates/produce/tests/static_insert.rs`) and reused as-is by later slices.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// The largest captured body accepted, in bytes (500 KiB).
pub const MAX_CAPTURE_BYTES: usize = 500 * 1024;

/// Where a captured static insert came from, recorded in the stored document's metadata.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Provenance {
    /// The source message id (e.g. the Mailpit message id).
    pub source_message_id: String,
    /// The capture time, UTC (ISO-8601 as the caller captured it).
    pub captured_at: String,
    /// The run's recipient address or run identifier the capture belongs to.
    pub run_address: String,
    /// The deployed revision SHA the capture was taken from.
    pub deployed_sha: String,
}

impl Provenance {
    /// Insert each provenance value into a document metadata map under its own key.
    pub fn insert_into(&self, meta: &mut Map<String, Value>) {
        meta.insert(
            "source_message_id".to_owned(),
            json!(self.source_message_id),
        );
        meta.insert("captured_at".to_owned(), json!(self.captured_at));
        meta.insert("run_address".to_owned(), json!(self.run_address));
        meta.insert("deployed_sha".to_owned(), json!(self.deployed_sha));
    }
}

/// The sanitized HTML and the counts of what was removed while producing it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sanitized {
    /// The cleaned HTML.
    pub html: String,
    /// The byte length of [`Self::html`] (the bytes that get stored).
    pub byte_size: usize,
    /// The number of `<script>` blocks removed.
    pub stripped_scripts: u32,
    /// The number of remote `<img>` pixels removed.
    pub stripped_pixels: u32,
    /// The number of inline `on*` event handlers removed.
    pub stripped_handlers: u32,
    /// The number of `/b/{token}` and `/b/m/{ref}` links redacted.
    pub redacted_links: u32,
}

impl Sanitized {
    /// Insert the stripped/redaction counts into a document metadata map.
    pub fn insert_counts(&self, meta: &mut Map<String, Value>) {
        meta.insert("stripped_scripts".to_owned(), json!(self.stripped_scripts));
        meta.insert("stripped_pixels".to_owned(), json!(self.stripped_pixels));
        meta.insert(
            "stripped_handlers".to_owned(),
            json!(self.stripped_handlers),
        );
        meta.insert("redacted_links".to_owned(), json!(self.redacted_links));
    }
}

/// Why a captured body was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SanitizeError {
    /// The body is empty or whitespace only.
    Empty,
    /// The body exceeds [`MAX_CAPTURE_BYTES`].
    TooLarge { bytes: usize, cap: usize },
}

impl std::fmt::Display for SanitizeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => write!(formatter, "the captured HTML is empty"),
            Self::TooLarge { bytes, cap } => {
                write!(
                    formatter,
                    "the captured HTML is {bytes} bytes; the cap is {cap} bytes"
                )
            }
        }
    }
}

impl std::error::Error for SanitizeError {}

/// Sanitize one captured HTML body.
///
/// `allowed_origin` names the app origin whose absolute image URLs are same-origin (a bare host
/// such as `app.example` or a full origin such as `https://app.example` is accepted). Relative
/// root-relative image paths and the `/static/brand/` convention are always kept; every other
/// `<img>` is a remote tracking pixel and is removed.
pub fn sanitize(input: &str, allowed_origin: Option<&str>) -> Result<Sanitized, SanitizeError> {
    if input.trim().is_empty() {
        return Err(SanitizeError::Empty);
    }
    if input.len() > MAX_CAPTURE_BYTES {
        return Err(SanitizeError::TooLarge {
            bytes: input.len(),
            cap: MAX_CAPTURE_BYTES,
        });
    }
    let (without_scripts, stripped_scripts) = strip_scripts(input);
    let (without_handlers, stripped_handlers) = strip_handlers(&without_scripts);
    let (without_pixels, stripped_pixels) = strip_remote_images(&without_handlers, allowed_origin);
    let (html, redacted_links) = redact_links(&without_pixels);
    Ok(Sanitized {
        byte_size: html.len(),
        html,
        stripped_scripts,
        stripped_pixels,
        stripped_handlers,
        redacted_links,
    })
}

/// Whether `byte` is a tag-name continuation character.
fn is_tag_name_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'-'
}

/// Whether `byte` is part of a `/b/` token or reference.
fn is_token_char(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-'
}

/// Remove every `<script ...>...</script>` block (including self-closing or unterminated ones).
fn strip_scripts(input: &str) -> (String, u32) {
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut removed = 0u32;
    while i < bytes.len() {
        let Some(relative) = lower[i..].find("<script") else {
            out.push_str(&input[i..]);
            break;
        };
        let start = i + relative;
        let after_name = start + "<script".len();
        if after_name < bytes.len() {
            let next = bytes[after_name];
            if is_tag_name_char(next) {
                // Not a script tag (e.g. `<scriptx>`): copy the matched prefix and keep going.
                out.push_str(&input[i..after_name]);
                i = after_name;
                continue;
            }
        }
        let end = match lower[after_name..].find("</script") {
            Some(relative_close) => {
                let close = after_name + relative_close;
                lower[close..]
                    .find('>')
                    .map(|relative_gt| close + relative_gt + 1)
                    .unwrap_or(bytes.len())
            }
            None => {
                // An unattached script tag: strip the tag itself when it is self-closing,
                // otherwise everything to the end of the document.
                match lower[after_name..].find('>') {
                    Some(relative_gt) => {
                        let tag_end = after_name + relative_gt + 1;
                        if lower[start..tag_end].trim_end().ends_with("/>") {
                            tag_end
                        } else {
                            bytes.len()
                        }
                    }
                    None => bytes.len(),
                }
            }
        };
        out.push_str(&input[i..start]);
        removed += 1;
        i = end.max(after_name);
    }
    (out, removed)
}

/// Remove every inline event handler attribute (` on[a-z]+ = "..."` and its unquoted forms).
fn strip_handlers(input: &str) -> (String, u32) {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut copy_from = 0;
    let mut removed = 0u32;
    while i < bytes.len() {
        if !bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let mut cursor = i + 1;
        let is_on = cursor + 1 < bytes.len()
            && bytes[cursor].eq_ignore_ascii_case(&b'o')
            && bytes[cursor + 1].eq_ignore_ascii_case(&b'n');
        if !is_on {
            i += 1;
            continue;
        }
        cursor += 2;
        let letters_start = cursor;
        while cursor < bytes.len() && bytes[cursor].is_ascii_alphabetic() {
            cursor += 1;
        }
        if cursor == letters_start {
            i += 1;
            continue;
        }
        let mut after_name = cursor;
        while after_name < bytes.len() && bytes[after_name].is_ascii_whitespace() {
            after_name += 1;
        }
        if after_name >= bytes.len() || bytes[after_name] != b'=' {
            i += 1;
            continue;
        }
        after_name += 1;
        while after_name < bytes.len() && bytes[after_name].is_ascii_whitespace() {
            after_name += 1;
        }
        if after_name >= bytes.len() {
            out.push_str(&input[copy_from..i]);
            copy_from = bytes.len();
            i = bytes.len();
            removed += 1;
            break;
        }
        let end = match bytes[after_name] {
            quote @ (b'"' | b'\'') => bytes[after_name + 1..]
                .iter()
                .position(|&byte| byte == quote)
                .map(|offset| after_name + 1 + offset + 1)
                .unwrap_or(bytes.len()),
            _ => {
                let mut end = after_name;
                while end < bytes.len() && !bytes[end].is_ascii_whitespace() && bytes[end] != b'>' {
                    end += 1;
                }
                end
            }
        };
        out.push_str(&input[copy_from..i]);
        copy_from = end;
        i = end;
        removed += 1;
    }
    out.push_str(&input[copy_from..]);
    (out, removed)
}

/// Find the byte index just past the `>` ending the tag that starts at `start`.
fn tag_end(input: &str, start: usize) -> Option<usize> {
    let bytes = input.as_bytes();
    let mut quote: Option<u8> = None;
    let mut i = start + 1;
    while i < bytes.len() {
        let byte = bytes[i];
        match quote {
            Some(active) if byte == active => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'>' => return Some(i + 1),
            None => {}
        }
        i += 1;
    }
    None
}

/// Read the value of an HTML attribute (`name="value"`, `name='value'` or `name=value`).
fn attribute_value(tag: &str, name: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut i = 1; // skip `<`
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/'
    {
        i += 1;
    }
    while i < bytes.len() {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] == b'>' || bytes[i] == b'/' {
            break;
        }
        let attr_start = i;
        while i < bytes.len()
            && !bytes[i].is_ascii_whitespace()
            && bytes[i] != b'='
            && bytes[i] != b'>'
            && bytes[i] != b'/'
        {
            i += 1;
        }
        let attr_name = &tag[attr_start..i];
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            if attr_name.eq_ignore_ascii_case(name) {
                return Some(String::new());
            }
            return None;
        }
        let value = match bytes[i] {
            quote @ (b'"' | b'\'') => {
                let start = i + 1;
                let close = tag[start..]
                    .find(quote as char)
                    .map(|offset| start + offset);
                let end = close.unwrap_or(bytes.len());
                i = close.map(|position| position + 1).unwrap_or(bytes.len());
                &tag[start..end]
            }
            _ => {
                let start = i;
                while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                    i += 1;
                }
                &tag[start..i]
            }
        };
        if attr_name.eq_ignore_ascii_case(name) {
            return Some(value.to_owned());
        }
    }
    None
}

/// Remove every `<img>` whose `src` is not same-origin (or a brand image).
fn strip_remote_images(input: &str, allowed_origin: Option<&str>) -> (String, u32) {
    let lower = input.to_ascii_lowercase();
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut copy_from = 0;
    let mut search = 0;
    let mut removed = 0u32;
    while let Some(relative) = lower[search..].find("<img") {
        let start = search + relative;
        let after_name = start + 4;
        if after_name < bytes.len() && is_tag_name_char(bytes[after_name]) {
            search = after_name;
            continue;
        }
        let Some(end) = tag_end(input, start) else {
            break;
        };
        let tag = &input[start..end];
        let keep = attribute_value(tag, "src")
            .is_some_and(|src| image_is_same_origin(&src, allowed_origin));
        if !keep {
            out.push_str(&input[copy_from..start]);
            copy_from = end;
            removed += 1;
        }
        search = end;
    }
    out.push_str(&input[copy_from..]);
    (out, removed)
}

/// Whether an image `src` is same-origin brand imagery rather than a remote tracking pixel.
fn image_is_same_origin(src: &str, allowed_origin: Option<&str>) -> bool {
    let src = src.trim();
    if src.is_empty() {
        return false;
    }
    let lower = src.to_ascii_lowercase();
    if lower.starts_with("data:image/") {
        return true;
    }
    if lower.starts_with("//") {
        return false;
    }
    if lower.starts_with('/') {
        return true;
    }
    if lower.starts_with("http://") || lower.starts_with("https://") {
        if let (Some(origin), Some(host)) = (allowed_origin, host_of(&lower))
            && normalize_host(origin).is_some_and(|allowed| allowed == host)
        {
            return true;
        }
        return lower.contains("/static/brand/");
    }
    if let Some((scheme, _)) = lower.split_once(':')
        && !scheme.is_empty()
        && scheme.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '+' | '-' | '.')
        })
    {
        return false;
    }
    lower.starts_with("static/") || lower.contains("/static/brand/")
}

/// The host (including any port) of an absolute URL.
fn host_of(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, rest)| rest)?;
    let authority = rest.split(['/', '?', '#']).next()?;
    let host = authority.rsplit('@').next()?;
    Some(host.to_ascii_lowercase())
}

/// Normalize a caller-supplied origin (bare host or full origin) to its host.
fn normalize_host(origin: &str) -> Option<String> {
    let origin = origin.trim();
    if origin.is_empty() {
        return None;
    }
    if origin.contains("://") {
        host_of(&origin.to_ascii_lowercase())
    } else {
        let host = origin
            .split(['/', '?', '#'])
            .next()
            .unwrap_or("")
            .rsplit('@')
            .next()
            .unwrap_or("");
        (!host.is_empty()).then(|| host.to_ascii_lowercase())
    }
}

/// Redact `/b/{token}` and `/b/m/{ref}` link paths to their placeholders.
fn redact_links(input: &str) -> (String, u32) {
    let bytes = input.as_bytes();
    let mut out = String::with_capacity(input.len());
    let mut i = 0;
    let mut copy_from = 0;
    let mut redacted = 0u32;
    while i + 3 <= bytes.len() {
        if &bytes[i..i + 3] != b"/b/".as_slice() {
            i += 1;
            continue;
        }
        if bytes.get(i + 3) == Some(&b'm') && bytes.get(i + 4) == Some(&b'/') {
            let mut end = i + 5;
            while end < bytes.len() && is_token_char(bytes[end]) {
                end += 1;
            }
            if end > i + 5 {
                out.push_str(&input[copy_from..i]);
                out.push_str("/b/m/{ref}");
                copy_from = end;
                i = end;
                redacted += 1;
                continue;
            }
        }
        let mut end = i + 3;
        while end < bytes.len() && is_token_char(bytes[end]) {
            end += 1;
        }
        if end - (i + 3) >= 8 {
            out.push_str(&input[copy_from..i]);
            out.push_str("/b/{token}");
            copy_from = end;
            i = end;
            redacted += 1;
            continue;
        }
        i += 1;
    }
    out.push_str(&input[copy_from..]);
    (out, redacted)
}
