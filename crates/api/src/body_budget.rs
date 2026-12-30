#![forbid(unsafe_code)]
//! How much memory a JSON body takes once it is parsed, estimated from its bytes before it is
//! parsed.
//!
//! The transport limit bounds the bytes of a body, but a parsed `serde_json::Value` can take many
//! times those bytes: every object, however small, allocates a whole tree node. This pass walks
//! the bytes once, keeps nothing but the open containers, and refuses a body whose values would
//! take more than [`MAX_PARSED_BYTES`].
//!
//! The text inside strings is not counted: it takes about the bytes it has in the body, which the
//! transport limit already bounds.
//!
//! The estimate is for a 64-bit target and leans high. A `Value` is 32 bytes and a `String` 24.
//! The pass does not check the JSON: a parser stops at the first fault, and everything it built
//! up to there has been counted here. A body that is both malformed and past a limit is therefore
//! refused for the limit.

/// The most memory the parsed values of one body may take, text aside.
///
/// The largest realistic input is a workbook of 250,000 cells (`conveyor_sheets::MAX_CELLS`) in up
/// to 100,000 rows. With a value, a formula and a format in every cell it is estimated at 240 MB.
/// A workbook that adds several hundred thousand empty cells to that is refused.
pub(crate) const MAX_PARSED_BYTES: usize = 256 * 1024 * 1024;

/// The most levels of nesting in a body: the 64 levels an action's input may have, and the
/// envelope around it.
const MAX_DEPTH: usize = 72;

/// An object of up to [`NODE_MEMBERS`] members: one tree node.
const OBJECT_BYTES: usize = 640;
/// How many members one tree node holds.
const NODE_MEMBERS: usize = 11;
/// What the first member past [`NODE_MEMBERS`] adds: a second node and one above both.
const SPLIT_BYTES: usize = 640 + 736;
/// Each member after that. Nodes filled in order are a little over half full.
const MEMBER_BYTES: usize = 128;
/// A list with its first items.
const LIST_BYTES: usize = 160;
/// Each further item. A list doubles as it grows, so up to half of its slots are empty.
const ITEM_BYTES: usize = 64;
/// What a string that is not empty takes beyond its text.
const STRING_BYTES: usize = 32;

/// The estimated memory of the values in `body`, or why it may not be parsed: they would take more
/// than `limit`, or are nested past [`MAX_DEPTH`].
pub(crate) fn measure(body: &[u8], limit: usize) -> Result<usize, &'static str> {
    let (bytes, deep) = parsed_bytes(body, limit);
    if deep {
        return Err("the body is nested too deeply");
    }
    if bytes > limit {
        return Err("the body holds too many values");
    }
    Ok(bytes)
}

/// The estimated memory of the values in `body`, and whether it is nested past [`MAX_DEPTH`].
/// Stops as soon as either limit is passed.
fn parsed_bytes(body: &[u8], limit: usize) -> (usize, bool) {
    // The open containers: how many members an object has so far, or `None` for a list.
    let mut open: Vec<Option<usize>> = Vec::with_capacity(MAX_DEPTH + 1);
    let mut bytes = 0usize;
    let mut at = 0usize;
    while let Some(&byte) = body.get(at) {
        at += 1;
        match byte {
            b'"' => {
                let end = string_end(body, at);
                if end > at {
                    bytes += STRING_BYTES;
                }
                at = end + 1;
            }
            b'{' => {
                open.push(Some(1));
                bytes += OBJECT_BYTES;
            }
            b'[' => {
                open.push(None);
                bytes += LIST_BYTES;
            }
            b'}' | b']' => {
                open.pop();
            }
            b',' => match open.last_mut() {
                Some(Some(members)) => {
                    *members += 1;
                    if *members > NODE_MEMBERS + 1 {
                        bytes += MEMBER_BYTES;
                    } else if *members > NODE_MEMBERS {
                        bytes += SPLIT_BYTES;
                    }
                }
                Some(None) => bytes += ITEM_BYTES,
                None => {}
            },
            _ => {}
        }
        if open.len() > MAX_DEPTH {
            return (bytes, true);
        }
        if bytes > limit {
            break;
        }
    }
    (bytes, false)
}

/// Where the string whose text starts at `at` ends: the place of its closing quote, or the end of
/// the body.
fn string_end(body: &[u8], mut at: usize) -> usize {
    while let Some(rest) = body.get(at..) {
        match rest.iter().position(|byte| matches!(byte, b'"' | b'\\')) {
            Some(offset) if rest[offset] == b'"' => return at + offset,
            // The byte after a backslash belongs to the escape, a quote included.
            Some(offset) => at += offset + 2,
            None => break,
        }
    }
    body.len()
}

/// The largest workbook known: 250,000 cells in 100,000 rows, with a value, a formula and a format
/// in every cell.
#[cfg(test)]
pub(crate) fn largest_workbook() -> Vec<u8> {
    let cell = r#"{"v":"1","f":"A1","fmt":"decimal"}"#;
    let row = |cells: usize| format!("[{}]", vec![cell; cells].join(","));
    let (long, short) = (row(3), row(2));
    let mut rows = vec![long.as_str(); 50_000];
    rows.extend(vec![short.as_str(); 50_000]);
    format!(
        r#"{{"input":{{"workbook":{{"sheets":[{{"name":"S","rows":[{}]}}]}}}}}}"#,
        rows.join(",")
    )
    .into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refusal(body: &[u8]) -> Option<&'static str> {
        measure(body, MAX_PARSED_BYTES).err()
    }

    fn cost(body: &str) -> usize {
        parsed_bytes(body.as_bytes(), usize::MAX).0
    }

    #[test]
    fn the_estimate_counts_containers_members_items_and_strings() {
        assert_eq!(cost("1"), 0);
        assert_eq!(cost(r#""""#), 0);
        assert_eq!(cost(r#""text""#), STRING_BYTES);
        assert_eq!(cost("[1, 2, 3]"), LIST_BYTES + 2 * ITEM_BYTES);
        assert_eq!(
            cost(r#"{"a": 1, "b": "x"}"#),
            OBJECT_BYTES + 3 * STRING_BYTES
        );
        let members = |count: usize| {
            let members: Vec<String> = (0..count).map(|_| r#""":0"#.to_owned()).collect();
            cost(&format!("{{{}}}", members.join(",")))
        };
        assert_eq!(members(11), OBJECT_BYTES);
        assert_eq!(members(12), OBJECT_BYTES + SPLIT_BYTES);
        assert_eq!(members(14), OBJECT_BYTES + SPLIT_BYTES + 2 * MEMBER_BYTES);
    }

    #[test]
    fn text_is_not_read_as_structure() {
        assert_eq!(cost(r#""[{,\"[{,\\""#), STRING_BYTES);
        assert_eq!(
            cost(r#"["\\", [1]]"#),
            2 * LIST_BYTES + ITEM_BYTES + STRING_BYTES
        );
        // A body that ends inside a string or an escape is the parser's to refuse.
        assert_eq!(cost(r#""open"#), STRING_BYTES);
        assert_eq!(cost(r#""open\"#), STRING_BYTES);
    }

    #[test]
    fn a_body_of_many_small_values_is_refused() {
        let objects = format!("[{}]", vec![r#"{"":0}"#; 400_000].join(","));
        assert_eq!(
            refusal(objects.as_bytes()),
            Some("the body holds too many values")
        );
        let lists = format!("[{}]", vec!["[0]"; 1_300_000].join(","));
        assert_eq!(
            refusal(lists.as_bytes()),
            Some("the body holds too many values")
        );
    }

    #[test]
    fn a_deeply_nested_body_is_refused() {
        let nested = |levels: usize| format!("{}{}", "[".repeat(levels), "]".repeat(levels));
        assert_eq!(refusal(nested(MAX_DEPTH).as_bytes()), None);
        assert_eq!(
            refusal(nested(MAX_DEPTH + 1).as_bytes()),
            Some("the body is nested too deeply")
        );
    }

    /// 250,000 cells in 100,000 rows, each with a value, a formula and a format.
    #[test]
    fn the_largest_workbook_is_within_the_budget() {
        let body = largest_workbook();
        assert!(body.len() < 16 * 1024 * 1024, "{} bytes", body.len());
        assert_eq!(refusal(&body), None);
        let cost = parsed_bytes(&body, usize::MAX).0;
        assert!(cost > 230_000_000, "{cost} bytes");
    }

    /// Text is bounded by the transport limit, so one long string costs nothing extra.
    #[test]
    fn a_long_text_is_within_the_budget() {
        let body = format!(r#"{{"input":{{"content":"{}"}}}}"#, "A".repeat(20_000_000));
        assert_eq!(refusal(body.as_bytes()), None);
    }
}
