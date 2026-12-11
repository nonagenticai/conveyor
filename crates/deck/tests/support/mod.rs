//! Shared helpers for the deck integration tests: the stored-ZIP reader and the tag-level XML
//! reader.
//!
//! `tests/support/mod.rs` is a module, not its own test target: each test file declares
//! `mod support;`, so every assertion runs against the bytes the writer emitted rather than
//! against the writer's own helpers. Not every test target uses every helper.

#![allow(dead_code)]

use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
const CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0201_4b50;
const END_OF_CENTRAL_DIRECTORY_SIGNATURE: u32 = 0x0605_4b50;

/// One stored ZIP entry and its DOS timestamp fields.
pub struct Entry {
    pub data: Vec<u8>,
    pub date: u16,
    pub time: u16,
}

fn u16_at(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap())
}

fn u32_at(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap())
}

/// Walk the stored entries from the local headers. Every one of this writer's entries is
/// stored, so the local size fields are the data's real bounds and no data descriptor follows.
pub fn entries(bytes: &[u8]) -> BTreeMap<String, Entry> {
    let mut out = BTreeMap::new();
    let mut at = 0;
    while at + 30 <= bytes.len() && u32_at(bytes, at) == LOCAL_FILE_HEADER_SIGNATURE {
        assert_eq!(u16_at(bytes, at + 8), 0, "entries must be stored");
        let time = u16_at(bytes, at + 10);
        let date = u16_at(bytes, at + 12);
        let compressed = u32_at(bytes, at + 18) as usize;
        let uncompressed = u32_at(bytes, at + 22) as usize;
        let name_len = u16_at(bytes, at + 26) as usize;
        let extra_len = u16_at(bytes, at + 28) as usize;
        let name_start = at + 30;
        let data_start = name_start + name_len + extra_len;
        let data_end = data_start + compressed;
        assert!(data_end <= bytes.len(), "truncated entry");
        assert_eq!(compressed, uncompressed, "stored entries are not shrunk");
        let name = String::from_utf8(bytes[name_start..name_start + name_len].to_vec())
            .expect("entry names are UTF-8");
        out.insert(
            name,
            Entry {
                data: bytes[data_start..data_end].to_vec(),
                date,
                time,
            },
        );
        at = data_end;
    }
    let mut central = at;
    while central + 46 <= bytes.len() && u32_at(bytes, central) == CENTRAL_DIRECTORY_SIGNATURE {
        let name_len = u16_at(bytes, central + 28) as usize;
        let extra_len = u16_at(bytes, central + 30) as usize;
        let comment_len = u16_at(bytes, central + 32) as usize;
        central += 46 + name_len + extra_len + comment_len;
    }
    assert_eq!(
        u32_at(bytes, central),
        END_OF_CENTRAL_DIRECTORY_SIGNATURE,
        "the central directory must end the entries"
    );
    assert_eq!(
        u16_at(bytes, central + 10) as usize,
        out.len(),
        "the EOCD must count every entry"
    );
    assert_eq!(central + 22, bytes.len(), "no archive comment is written");
    out
}

/// Assert that `xml` is well-formed enough for this package: one root, balanced tags, quoted
/// attributes and only known entities. Comments and CDATA are deliberately not accepted — the
/// writer emits neither, and a test that tolerated them would be testing a different format.
pub fn assert_well_formed(xml: &str) {
    assert!(
        xml.starts_with("<?xml"),
        "no XML declaration: {:?}",
        &xml[..xml.len().min(80)]
    );
    let mut stack: Vec<String> = Vec::new();
    let mut rest = xml;
    while let Some(position) = rest.find('<') {
        check_text(&rest[..position]);
        rest = &rest[position..];
        let end = tag_end(rest);
        let raw = &rest[1..end];
        rest = &rest[end + 1..];
        if raw.starts_with('?') {
            assert!(raw.ends_with('?'), "malformed processing instruction");
        } else if let Some(name) = raw.strip_prefix('/') {
            let name = name.trim();
            let open = stack.pop().expect("a closing tag without an open tag");
            assert_eq!(open, name, "mismatched closing tag");
        } else {
            assert!(
                !raw.starts_with('!'),
                "comments and declarations other than <?xml?> are not emitted"
            );
            let self_closing = raw.ends_with('/');
            let body = if self_closing {
                raw[..raw.len() - 1].trim_end()
            } else {
                raw
            };
            let name = body
                .split_whitespace()
                .next()
                .expect("every tag has a name");
            assert!(
                name.chars()
                    .all(|character| character.is_ascii_alphanumeric()
                        || matches!(character, ':' | '_' | '-')),
                "invalid element name {name:?}"
            );
            if !self_closing {
                stack.push(name.to_string());
            }
        }
    }
    check_text(rest);
    assert!(stack.is_empty(), "unclosed elements: {stack:?}");
}

fn tag_end(xml: &str) -> usize {
    let mut quote: Option<char> = None;
    for (index, character) in xml.char_indices().skip(1) {
        match quote {
            Some(open) => {
                if character == open {
                    quote = None;
                }
            }
            None => match character {
                '"' | '\'' => quote = Some(character),
                '>' => return index,
                _ => {}
            },
        }
    }
    panic!("unterminated tag in {:?}", &xml[..xml.len().min(80)]);
}

fn check_text(text: &str) {
    let mut rest = text;
    while let Some(position) = rest.find('&') {
        rest = &rest[position + 1..];
        let end = rest
            .find(';')
            .unwrap_or_else(|| panic!("unterminated entity in {text:?}"));
        let entity = &rest[..end];
        assert!(
            ["amp", "lt", "gt", "quot", "apos"].contains(&entity) || entity.starts_with('#'),
            "unknown entity &{entity};"
        );
        rest = &rest[end + 1..];
    }
}

/// The text nodes of `xml`, with entities decoded.
pub fn texts(xml: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(position) = rest.find('<') {
        if position > 0 {
            out.push(unescape(&rest[..position]));
        }
        rest = &rest[position..];
        let end = tag_end(rest);
        rest = &rest[end + 1..];
    }
    if !rest.is_empty() {
        out.push(unescape(rest));
    }
    out
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

pub fn assert_contains(archive: &BTreeMap<String, Entry>, part: &str, expected: &str) {
    let xml =
        std::str::from_utf8(&archive[part].data).unwrap_or_else(|_| panic!("{part} is not UTF-8"));
    let found = texts(xml);
    assert!(
        found.iter().any(|text| text == expected),
        "{part} does not carry {expected:?}; its text nodes are {found:?}"
    );
}

/// The current UTC year, from the Unix clock, so the test does not hard-code a year that goes
/// stale. This is Howard Hinnant's `civil_from_days`.
pub fn current_year() -> i64 {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let month = if month_part < 10 {
        month_part + 3
    } else {
        month_part - 9
    };
    if month <= 2 { year + 1 } else { year }
}

/// Whether a 36-byte window has the shape `8-4-4-4-12` hex of a UUID.
pub fn looks_like_uuid(window: &[u8]) -> bool {
    window.iter().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => *byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}
