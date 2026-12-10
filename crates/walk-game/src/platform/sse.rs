//! The SSE frame parser (CONTRACT §7): frames are separated by a blank line, `data:` lines
//! are joined with a newline, comments (`:`) are ignored, and a frame without a `data:` line
//! (axum's 15 s keepalive comment) never becomes a frame. The control frame `stream.live`
//! carries data but no `id`, so it never moves the resume cursor.
//!
//! The bridge hands the parser raw decoded chunks, so a frame split across two reads is
//! carried in the returned tail and joined on the next call — the parser owns the buffer, the
//! transport never guesses. All three SSE line endings (LF, CRLF, CR) are accepted.

/// One parsed frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Frame {
    /// The SSE `id` (the event's `seq`), `""` when the frame carried none.
    pub id: String,
    /// The SSE `event` type, `"message"` when the frame named none.
    pub event: String,
    /// The joined `data` lines.
    pub data: String,
}

/// Parses every complete frame out of `buffer`, returning the frames and the unconsumed tail.
/// A trailing incomplete frame is never emitted early.
pub fn parse_buffer(buffer: &str) -> (Vec<Frame>, String) {
    let mut frames = Vec::new();
    let mut rest = buffer;
    while let Some((boundary, len)) = find_boundary(rest) {
        let block = &rest[..boundary];
        rest = &rest[boundary + len..];
        if let Some(frame) = parse_block(block) {
            frames.push(frame);
        }
    }
    (frames, rest.to_string())
}

/// The first blank-line boundary: `(byte offset, length)` for LF, CRLF or CR endings.
fn find_boundary(text: &str) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        match bytes[index] {
            b'\n' => {
                if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                    return Some((index, 2));
                }
                index += 1;
            }
            b'\r' => {
                if index + 3 < bytes.len() && &bytes[index + 1..index + 4] == b"\n\r\n" {
                    return Some((index, 4));
                }
                if index + 1 < bytes.len() && bytes[index + 1] == b'\r' {
                    return Some((index, 2));
                }
                index += if index + 1 < bytes.len() && bytes[index + 1] == b'\n' {
                    2
                } else {
                    1
                };
            }
            _ => index += 1,
        }
    }
    None
}

fn parse_block(block: &str) -> Option<Frame> {
    let normalized = block.replace("\r\n", "\n");
    let mut id = String::new();
    let mut event = "message".to_string();
    let mut data: Vec<&str> = Vec::new();
    for line in normalized.split(['\n', '\r']) {
        if line.is_empty() || line.starts_with(':') {
            continue;
        }
        let (field, value) = match line.find(':') {
            Some(colon) => (&line[..colon], &line[colon + 1..]),
            None => (line, ""),
        };
        let value = value.strip_prefix(' ').unwrap_or(value);
        match field {
            "id" => id = value.to_string(),
            "event" => event = value.to_string(),
            "data" => data.push(value),
            // `retry` is the transport's business; the bridge's reconnection is a new request.
            _ => {}
        }
    }
    if data.is_empty() {
        return None;
    }
    Some(Frame {
        id,
        event,
        data: data.join("\n"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_live_governed_asset_frame() {
        let body = "id: 2\nevent: governed_asset.updated\ndata: {\"seq\":2,\"type\":\"governed_asset.updated\"}\n\n";
        let (frames, rest) = parse_buffer(body);
        assert_eq!(rest, "");
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].id, "2");
        assert_eq!(frames[0].event, "governed_asset.updated");
        assert_eq!(
            frames[0].data,
            r#"{"seq":2,"type":"governed_asset.updated"}"#
        );
    }

    #[test]
    fn joins_multi_line_data_and_skips_comments_and_the_keepalive() {
        let body = ": keepalive\n\ndata: line one\ndata: line two\n\nevent: stream.live\ndata: {\"last_event_id\":1}\n\n";
        let (frames, rest) = parse_buffer(body);
        assert_eq!(rest, "");
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].data, "line one\nline two");
        assert_eq!(frames[0].event, "message");
        // The control frame has data but no id: it must never move the resume cursor.
        assert_eq!(frames[1].event, "stream.live");
        assert_eq!(frames[1].id, "");
    }

    #[test]
    fn holds_an_incomplete_frame_in_the_tail() {
        let chunk = "id: 3\nevent: card.created\ndata: {\"a\":1}";
        let (frames, rest) = parse_buffer(chunk);
        assert!(frames.is_empty());
        assert_eq!(rest, chunk);
        let (frames, rest) = parse_buffer(&format!("{rest}\n\nid: 4\nevent: x\ndata: {{}}\n\n"));
        assert_eq!(rest, "");
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].id, "3");
        assert_eq!(frames[1].id, "4");
    }

    #[test]
    fn accepts_crlf_and_a_frame_without_data() {
        let body = "id: 1\r\nevent: ping\r\n\r\ndata: ok\r\n\r\n";
        let (frames, rest) = parse_buffer(body);
        assert_eq!(rest, "");
        assert_eq!(frames.len(), 1);
        assert_eq!(frames[0].data, "ok");
        assert_eq!(frames[0].event, "message");
    }

    #[test]
    fn a_tail_ending_mid_line_stays_buffered() {
        let (frames, rest) = parse_buffer("id: 9\ndata: partial");
        assert!(frames.is_empty());
        assert_eq!(rest, "id: 9\ndata: partial");
    }
}
