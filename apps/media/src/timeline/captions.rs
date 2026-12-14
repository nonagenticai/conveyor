//! Caption burn-in cue sheets and sidecar export (SRT / WebVTT).
//!
//! Burn-in happens in the segment graph (§6.3): the executor writes an SRT filtered to the
//! segment's window and the segment encoder burns it with the `subtitles` filter. The burn-in
//! follows the plan's `caption_mode`: `cue` (the default) writes one subtitle per caption cue and
//! wraps its phrase to at most two lines, `word` writes one subtitle per word in its spoken
//! window, and `karaoke` is refused by name until #2437 delivers it. The sidecar export keeps
//! whole cues in every mode, because SRT and VTT carry no word timing of their own.

use std::path::{Path, PathBuf};

use super::plan::{CaptionMode, Cue, TICKS_PER_SECOND};

/// The most characters one burned-in caption line carries (§4's `max_chars_per_line`).
const CAPTION_MAX_LINE_CHARS: usize = 42;
/// The most lines one burned-in caption cue may occupy.
const CAPTION_MAX_LINES: usize = 2;

/// The timestamp form one caption format writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Srt,
    Vtt,
}

impl Format {
    /// Parse the `format` field (`srt` or `vtt`).
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "srt" => Some(Self::Srt),
            "vtt" => Some(Self::Vtt),
            _ => None,
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Self::Srt => "srt",
            Self::Vtt => "vtt",
        }
    }
}

/// `HH:MM:SS,mmm` (SRT) or `HH:MM:SS.mmm` (VTT) for a tick offset.
fn stamp(ticks: u64, format: Format) -> String {
    let total_ms = ticks.saturating_mul(1000) / TICKS_PER_SECOND;
    let millis = total_ms % 1000;
    let seconds = (total_ms / 1000) % 60;
    let minutes = (total_ms / 60_000) % 60;
    let hours = total_ms / 3_600_000;
    let separator = match format {
        Format::Srt => ',',
        Format::Vtt => '.',
    };
    format!("{hours:02}:{minutes:02}:{seconds:02}{separator}{millis:03}")
}

/// One cue's `[start, end)` clipped to the window, in window-relative ticks. `None` when the cue
/// does not intersect the window at all.
fn clipped(cue: &Cue, window_start: u64, window_end: u64) -> Option<(u64, u64)> {
    let start = cue.start_ticks.max(window_start);
    let end = cue.end_ticks.min(window_end);
    if end <= start {
        return None;
    }
    Some((start - window_start, end - window_start))
}

/// The whole cue list rendered in `format`, on the timeline's own clock.
pub fn export(cues: &[Cue], format: Format) -> String {
    let mut out = String::new();
    if format == Format::Vtt {
        out.push_str("WEBVTT\n\n");
    }
    for (index, cue) in cues.iter().enumerate() {
        out.push_str(&format!(
            "{}\n{} --> {}\n{}\n\n",
            index + 1,
            stamp(cue.start_ticks, format),
            stamp(cue.end_ticks, format),
            cue.text
        ));
    }
    out
}

/// Wrap one phrase at word boundaries to at most [`CAPTION_MAX_LINES`] lines of
/// [`CAPTION_MAX_LINE_CHARS`] characters. `None` when the phrase cannot fit (a word longer than
/// one line, or a phrase that needs a third line).
fn wrap_phrase(text: &str) -> Option<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        if word.chars().count() > CAPTION_MAX_LINE_CHARS {
            return None;
        }
        let fits_last = lines.last().is_some_and(|line| {
            line.chars().count() + 1 + word.chars().count() <= CAPTION_MAX_LINE_CHARS
        });
        if fits_last {
            let line = lines.last_mut().expect("the fit check saw a line");
            line.push(' ');
            line.push_str(word);
        } else if lines.len() < CAPTION_MAX_LINES {
            lines.push(word.to_string());
        } else {
            return None;
        }
    }
    if lines.is_empty() {
        return None;
    }
    Some(lines.join("\n"))
}

/// How a refusal names its cue: the cue's id when it has one, else its text.
fn cue_label(cue: &Cue) -> String {
    match &cue.id {
        Some(id) => format!("{id:?}"),
        None => format!("{:?}", cue.text),
    }
}

/// The SRT burned into one segment: cues clipped to `[window_start, window_end)` and re-timed to
/// the segment's start.
///
/// `cue` writes one subtitle per caption cue — its whole phrase, wrapped to at most two lines of
/// 42 characters — and ignores the word timings. `word` writes one subtitle per word in its
/// spoken window (a cue without word timing still burns whole). `karaoke` is refused by name.
pub fn burn_in_srt(
    cues: &[Cue],
    window_start: u64,
    window_end: u64,
    mode: CaptionMode,
) -> Result<String, crate::common::CapabilityError> {
    if mode == CaptionMode::Karaoke {
        return Err(crate::common::CapabilityError::refused(
            "captions_karaoke_unsupported",
            "caption_mode=karaoke is not implemented; #2437 owns the karaoke burn-in",
        ));
    }
    let mut out = String::new();
    let mut serial = 0;
    for cue in cues {
        let Some((start, end)) = clipped(cue, window_start, window_end) else {
            continue;
        };
        if mode == CaptionMode::Word && !cue.words.is_empty() {
            for word in &cue.words {
                let word_start = word.start_ticks.max(window_start);
                let word_end = word.end_ticks.min(window_end);
                if word_end <= word_start {
                    continue;
                }
                serial += 1;
                out.push_str(&format!(
                    "{serial}\n{} --> {}\n{}\n\n",
                    stamp(word_start - window_start, Format::Srt),
                    stamp(word_end - window_start, Format::Srt),
                    word.text
                ));
            }
            continue;
        }
        let text = wrap_phrase(&cue.text).ok_or_else(|| {
            crate::common::CapabilityError::refused(
                "caption_cue_too_long",
                format!(
                    "caption cue {} needs more than {CAPTION_MAX_LINES} lines of \
                     {CAPTION_MAX_LINE_CHARS} characters",
                    cue_label(cue)
                ),
            )
        })?;
        serial += 1;
        out.push_str(&format!(
            "{serial}\n{} --> {}\n{}\n\n",
            stamp(start, Format::Srt),
            stamp(end, Format::Srt),
            text
        ));
    }
    Ok(out)
}

/// Write `text` to `path`.
pub fn write(path: &Path, text: &str) -> Result<(), crate::common::CapabilityError> {
    std::fs::write(path, text).map_err(|error| {
        crate::common::CapabilityError::Failed(format!("cannot write {path:?}: {error}"))
    })
}

/// A work-dir path for one segment's burn-in sheet.
pub fn burn_path(work_dir: &Path, index: u32) -> PathBuf {
    work_dir.join(format!("segment-{index}-captions.srt"))
}

/// Escape a path for use as an ffmpeg filter argument (`subtitles=filename=...`).
///
/// The filtergraph splits on `,`, `;`, `[` and `]` and the option parser splits on `:` and `\`;
/// each must be backslash-escaped, and the backslash itself doubled.
pub fn filter_path(path: &Path) -> String {
    let raw = path.display().to_string();
    let mut out = String::with_capacity(raw.len());
    for character in raw.chars() {
        match character {
            '\\' | ':' | ',' | ';' | '[' | ']' | '\'' => {
                out.push('\\');
                out.push(character);
            }
            other => out.push(other),
        }
    }
    out
}

/// Extract the cues from a caption document: either a bare cue array or a `studio.timeline/1`
/// body whose caption tracks carry `captions` lists.
pub fn cues_from_document(
    value: &serde_json::Value,
) -> Result<Vec<Cue>, crate::common::CapabilityError> {
    if let Some(array) = value.as_array() {
        return serde_json::from_value(serde_json::Value::Array(array.clone()))
            .map_err(|error| crate::common::CapabilityError::Invalid(format!("cues: {error}")));
    }
    let mut cues: Vec<Cue> = Vec::new();
    let tracks = value
        .get("tracks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| {
            crate::common::CapabilityError::Invalid(
                "a caption document must be a cue array or a timeline body with tracks".to_string(),
            )
        })?;
    for track in tracks {
        if track.get("kind").and_then(serde_json::Value::as_str) != Some("caption") {
            continue;
        }
        if let Some(list) = track.get("captions").and_then(serde_json::Value::as_array) {
            for cue in list {
                cues.push(serde_json::from_value(cue.clone()).map_err(|error| {
                    crate::common::CapabilityError::Invalid(format!("caption cue: {error}"))
                })?);
            }
        }
    }
    if cues.is_empty() {
        return Err(crate::common::CapabilityError::Invalid(
            "the caption document carries no caption track cues".to_string(),
        ));
    }
    cues.sort_by_key(|cue| cue.start_ticks);
    Ok(cues)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cue(start: u64, end: u64, text: &str) -> Cue {
        Cue {
            id: None,
            start_ticks: start,
            end_ticks: end,
            text: text.to_string(),
            words: vec![],
        }
    }

    #[test]
    fn srt_and_vtt_stamp_their_own_separator() {
        let cues = vec![cue(90_000, 180_000, "hello")];
        let srt = export(&cues, Format::Srt);
        assert!(srt.contains("00:00:01,000 --> 00:00:02,000"), "{srt}");
        let vtt = export(&cues, Format::Vtt);
        assert!(vtt.starts_with("WEBVTT\n\n"), "{vtt}");
        assert!(vtt.contains("00:00:01.000 --> 00:00:02.000"), "{vtt}");
    }

    #[test]
    fn burn_in_clips_to_the_segment_window() {
        let cues = vec![cue(45_000, 135_000, "across")];
        let srt = burn_in_srt(&cues, 90_000, 180_000, CaptionMode::Cue).expect("the burn-in sheet");
        assert!(srt.contains("00:00:00,000 --> 00:00:00,500"), "{srt}");
        assert!(
            burn_in_srt(&cues, 180_000, 270_000, CaptionMode::Cue)
                .expect("an empty sheet")
                .is_empty()
        );
    }

    #[test]
    fn words_replace_the_whole_cue_in_word_mode() {
        let mut cue = cue(0, 90_000, "one two");
        cue.words = vec![
            super::super::plan::Word {
                text: "one".to_string(),
                start_ticks: 0,
                end_ticks: 45_000,
            },
            super::super::plan::Word {
                text: "two".to_string(),
                start_ticks: 45_000,
                end_ticks: 90_000,
            },
        ];
        let srt =
            burn_in_srt(&[cue.clone()], 0, 90_000, CaptionMode::Word).expect("the word burn-in");
        assert!(srt.contains("one") && srt.contains("two"), "{srt}");
        assert!(
            !srt.contains("one two"),
            "words replace the whole cue: {srt}"
        );
        // The sidecar keeps the whole cue text.
        assert!(export(&[cue], Format::Srt).contains("one two"));
    }
}
