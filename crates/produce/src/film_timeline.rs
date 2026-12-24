//! `produce.film_timeline` — the ordered chapter timeline from a storyboard, slides, takes and
//! stills.
//!
//! The caller authors the chapter order. This module resolves every chapter against the inputs it
//! names: slide keys against the slide set, clip ranges (`start`/`end` in seconds, `mark:<key>` or
//! `end`) against the named take's marks document, and still keys against the still documents.
//! Resolved clip chapters carry both the authored reference (`start`/`end`) and the numeric
//! `start_seconds`/`end_seconds`. Duplicate chapter keys, unknown slide keys, unknown mark keys and
//! empty or reversed ranges are refused with a field-scoped error naming the chapter and key.
//!
//! Transport-free: the action above this module fetches the documents, stores the timeline
//! document and maps [`TimelineError`] onto the wire's field-scoped refusal.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

/// The document schema written to the stored timeline document.
pub const SCHEMA: &str = "film.timeline/1";

/// The schema identifier a voice-over timing manifest carries (`produce.vo_pack`).
pub const VOICE_OVER_SCHEMA: &str = crate::vo_pack::TIMING_SCHEMA;

/// What a chapter is: an animated slide, a recorded clip or a held still.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChapterKind {
    Slide,
    Clip,
    Still,
}

/// A chapter position: a number of seconds, or a reference (`mark:<key>` or `end`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Point {
    Seconds(f64),
    Text(String),
}

/// One recorded mark: its key and offset in seconds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub at_seconds: f64,
}

/// One narration timing manifest: the stored `produce.vo_pack` timing document
/// (`conveyor.vo_timing/1`), carrying each scene's key and measured WAV document id.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct VoiceOverDocument {
    #[serde(default)]
    pub schema: Option<String>,
    #[serde(default)]
    pub scenes: Vec<VoiceOverScene>,
}

/// One scene of a voice-over timing manifest.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct VoiceOverScene {
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub wav_document_id: String,
}

/// One take's marks document: `{marks: [{key, at_seconds}], end_seconds?}`.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct MarksDocument {
    #[serde(default)]
    pub marks: Vec<Mark>,
    #[serde(default)]
    pub end_seconds: Option<f64>,
}

/// One chapter as the caller authored it.
#[derive(Debug, Clone, PartialEq)]
pub struct ChapterInput {
    pub key: String,
    pub kind: ChapterKind,
    pub slide: Option<String>,
    pub source: Option<String>,
    pub start: Option<Point>,
    pub end: Option<Point>,
    pub image: Option<String>,
    pub narration_key: Option<String>,
    /// The caller-supplied duration for a slide or still chapter (clip chapters derive theirs
    /// from their resolved range). Must be positive and finite when present.
    pub seconds: Option<f64>,
    /// The chapter-local marks carried onto the resolved timeline row.
    pub marks: Vec<Mark>,
    /// The chapter's caption text, carried onto the resolved timeline row when present.
    pub captions: Option<String>,
}

/// One named take and its marks document.
#[derive(Debug, Clone, PartialEq)]
pub struct TakeInput {
    pub name: String,
    pub marks: MarksDocument,
    /// The stored clip document this take refers to, when the caller named one.
    pub document: Option<String>,
}

/// One still key and the stored image document it names.
#[derive(Debug, Clone, PartialEq)]
pub struct StillInput {
    pub key: String,
    pub document: String,
}

/// One resolved chapter, in the shape the timeline document stores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResolvedChapter {
    pub kind: ChapterKind,
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slide: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end: Option<Point>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_seconds: Option<f64>,
    /// The chapter's duration in seconds: the resolved clip range for a clip chapter, or the
    /// caller-supplied duration for a slide or still chapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seconds: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration_key: Option<String>,
    /// The stored narration WAV document resolved from `narration_key` against the voice-over
    /// timing manifest, when one was supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub narration_document: Option<String>,
    /// The chapter-local marks carried from the authored chapter.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub marks: Vec<Mark>,
    /// The chapter's caption text, when authored.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub captions: Option<String>,
    /// The stored clip document id named by the take of a clip chapter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clip_document: Option<String>,
}

/// Why a chapter list cannot be compiled into a timeline.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum TimelineError {
    #[error("a timeline needs at least one chapter")]
    EmptyChapters,
    #[error("chapter {index} has no key")]
    EmptyKey { index: usize },
    #[error("chapter {index} repeats the key {key:?}")]
    DuplicateKey { index: usize, key: String },
    #[error("chapter {key:?} requires a slide key")]
    MissingSlide { index: usize, key: String },
    #[error("chapter {key:?} names slide {slide:?}, which is not in the slide set")]
    UnknownSlide {
        index: usize,
        key: String,
        slide: String,
    },
    #[error("chapter {key:?} requires a source take")]
    MissingSource { index: usize, key: String },
    #[error("chapter {key:?} names take {take:?}, which is not defined")]
    UnknownTake {
        index: usize,
        key: String,
        take: String,
    },
    #[error("chapter {key:?} requires an image")]
    MissingImage { index: usize, key: String },
    #[error("chapter {key:?} names still {image:?}, which is not defined")]
    UnknownStill {
        index: usize,
        key: String,
        image: String,
    },
    #[error("chapter {key:?} requires a start position")]
    MissingStart { index: usize, key: String },
    #[error("chapter {key:?} requires an end position")]
    MissingEndPoint { index: usize, key: String },
    #[error("chapter {key:?} {position} {mark:?} is not a mark of take {take:?}")]
    UnknownMark {
        index: usize,
        key: String,
        take: String,
        mark: String,
        position: &'static str,
    },
    #[error("chapter {key:?} end names the take's end, but take {take:?} has no end_seconds")]
    MissingTakeEnd {
        index: usize,
        key: String,
        take: String,
    },
    #[error("chapter {key:?} {position} {text:?} is not a number, \"mark:<key>\" or \"end\"")]
    BadPoint {
        index: usize,
        key: String,
        position: &'static str,
        text: String,
    },
    #[error("chapter {key:?} {position} has an invalid position ({value}s)")]
    InvalidPoint {
        index: usize,
        key: String,
        position: &'static str,
        value: f64,
    },
    #[error("chapter {key:?} start and end both resolve to {label:?} ({at}s)")]
    EmptyRange {
        index: usize,
        key: String,
        label: String,
        at: f64,
    },
    #[error(
        "chapter {key:?} end {end_label:?} ({end_seconds}s) precedes its start \
         {start_label:?} ({start_seconds}s)"
    )]
    ReversedRange {
        index: usize,
        key: String,
        start_label: String,
        end_label: String,
        start_seconds: f64,
        end_seconds: f64,
    },
    #[error("slide key {index} has no value")]
    EmptySlide { index: usize },
    #[error("slide key {index} repeats {slide:?}")]
    DuplicateSlide { index: usize, slide: String },
    #[error("take {index} has no name")]
    EmptyTakeName { index: usize },
    #[error("take {index} repeats the name {name:?}")]
    DuplicateTake { index: usize, name: String },
    #[error("still {index} has no key")]
    EmptyStillKey { index: usize },
    #[error("still {index} repeats the key {key:?}")]
    DuplicateStill { index: usize, key: String },
    #[error("still {key:?} has no document")]
    EmptyStillDocument { index: usize, key: String },
    #[error("take {take:?} has a mark with no key")]
    EmptyMark { take_index: usize, take: String },
    #[error("take {take:?} repeats the mark {mark:?}")]
    DuplicateMark {
        take_index: usize,
        take: String,
        mark: String,
    },
    #[error("take {take:?} mark {mark:?} has an invalid position ({at_seconds}s)")]
    InvalidMark {
        take_index: usize,
        take: String,
        mark: String,
        at_seconds: f64,
    },
    #[error("take {take:?} has an invalid end_seconds ({end_seconds})")]
    InvalidTakeEnd {
        take_index: usize,
        take: String,
        end_seconds: f64,
    },
    #[error("chapter {key:?} has an invalid seconds value ({value}s)")]
    InvalidSeconds {
        index: usize,
        key: String,
        value: f64,
    },
    #[error(
        "chapter {key:?} names narration key {narration_key:?}, which is not in the voice-over document"
    )]
    UnknownNarrationKey {
        index: usize,
        key: String,
        narration_key: String,
    },
    #[error("the voice-over timing document carries schema {schema:?}, not {expected:?}")]
    InvalidVoiceOverSchema { schema: String, expected: String },
    #[error("voice-over scene {index} has no key")]
    EmptyVoiceOverKey { index: usize },
    #[error("voice-over scene {index} repeats the key {key:?}")]
    DuplicateVoiceOverKey { index: usize, key: String },
    #[error("voice-over scene {key:?} has no wav_document_id")]
    EmptyVoiceOverDocument { index: usize, key: String },
    #[error("chapter {key:?} mark {mark_index} has no key")]
    EmptyChapterMark {
        index: usize,
        key: String,
        mark_index: usize,
    },
    #[error("chapter {key:?} mark {mark:?} has an invalid position ({at_seconds}s)")]
    InvalidChapterMark {
        index: usize,
        key: String,
        mark_index: usize,
        mark: String,
        at_seconds: f64,
    },
}

impl TimelineError {
    /// The stable field-scoped code the action puts on its refusal.
    pub fn code(&self) -> &'static str {
        match self {
            Self::EmptyChapters => "empty",
            Self::EmptyKey { .. } => "empty_key",
            Self::DuplicateKey { .. } => "duplicate_key",
            Self::MissingSlide { .. } => "missing_slide",
            Self::UnknownSlide { .. } => "unknown_slide",
            Self::MissingSource { .. } => "missing_source",
            Self::UnknownTake { .. } => "unknown_take",
            Self::MissingImage { .. } => "missing_image",
            Self::UnknownStill { .. } => "unknown_still",
            Self::MissingStart { .. } => "missing_start",
            Self::MissingEndPoint { .. } => "missing_end",
            Self::UnknownMark { .. } => "unknown_mark",
            Self::MissingTakeEnd { .. } => "missing_end",
            Self::BadPoint { .. } => "invalid_reference",
            Self::InvalidPoint { .. } => "invalid_seconds",
            Self::EmptyRange { .. } => "empty_range",
            Self::ReversedRange { .. } => "reversed_range",
            Self::EmptySlide { .. } => "empty_slide",
            Self::DuplicateSlide { .. } => "duplicate_slide",
            Self::EmptyTakeName { .. } => "empty_take_name",
            Self::DuplicateTake { .. } => "duplicate_take",
            Self::EmptyStillKey { .. } => "empty_still_key",
            Self::DuplicateStill { .. } => "duplicate_still",
            Self::EmptyStillDocument { .. } => "empty_still_document",
            Self::EmptyMark { .. } => "empty_mark",
            Self::DuplicateMark { .. } => "duplicate_mark",
            Self::InvalidMark { .. } => "invalid_mark",
            Self::InvalidTakeEnd { .. } => "invalid_take_end",
            Self::InvalidSeconds { .. } => "invalid_seconds",
            Self::UnknownNarrationKey { .. } => "unknown_narration_key",
            Self::InvalidVoiceOverSchema { .. } => "not_a_voice_over",
            Self::EmptyVoiceOverKey { .. } => "empty_key",
            Self::DuplicateVoiceOverKey { .. } => "duplicate_key",
            Self::EmptyVoiceOverDocument { .. } => "empty_document",
            Self::EmptyChapterMark { .. } => "empty_mark",
            Self::InvalidChapterMark { .. } => "invalid_mark",
        }
    }

    /// The input field the refusal names.
    pub fn field(&self) -> String {
        match self {
            Self::EmptyChapters => "chapters".to_owned(),
            Self::EmptyKey { index } | Self::DuplicateKey { index, .. } => {
                format!("chapters[{index}].key")
            }
            Self::MissingSlide { index, .. } | Self::UnknownSlide { index, .. } => {
                format!("chapters[{index}].slide")
            }
            Self::MissingSource { index, .. } | Self::UnknownTake { index, .. } => {
                format!("chapters[{index}].source")
            }
            Self::MissingImage { index, .. } | Self::UnknownStill { index, .. } => {
                format!("chapters[{index}].image")
            }
            Self::InvalidSeconds { index, .. } => format!("chapters[{index}].seconds"),
            Self::UnknownNarrationKey { index, .. } => {
                format!("chapters[{index}].narration_key")
            }
            Self::InvalidVoiceOverSchema { .. }
            | Self::EmptyVoiceOverKey { .. }
            | Self::DuplicateVoiceOverKey { .. }
            | Self::EmptyVoiceOverDocument { .. } => "voice_over_document".to_owned(),
            Self::EmptyChapterMark {
                index, mark_index, ..
            } => format!("chapters[{index}].marks[{mark_index}].key"),
            Self::InvalidChapterMark {
                index, mark_index, ..
            } => format!("chapters[{index}].marks[{mark_index}].at_seconds"),
            Self::MissingStart { index, .. } => format!("chapters[{index}].start"),
            Self::MissingEndPoint { index, .. }
            | Self::MissingTakeEnd { index, .. }
            | Self::EmptyRange { index, .. }
            | Self::ReversedRange { index, .. } => format!("chapters[{index}].end"),
            Self::UnknownMark {
                index, position, ..
            }
            | Self::BadPoint {
                index, position, ..
            }
            | Self::InvalidPoint {
                index, position, ..
            } => format!("chapters[{index}].{position}"),
            Self::EmptySlide { index } | Self::DuplicateSlide { index, .. } => {
                format!("slides[{index}]")
            }
            Self::EmptyTakeName { index } | Self::DuplicateTake { index, .. } => {
                format!("takes[{index}].name")
            }
            Self::EmptyStillKey { index } | Self::DuplicateStill { index, .. } => {
                format!("stills[{index}].key")
            }
            Self::EmptyStillDocument { index, .. } => format!("stills[{index}].document"),
            Self::EmptyMark { take_index, .. }
            | Self::DuplicateMark { take_index, .. }
            | Self::InvalidMark { take_index, .. }
            | Self::InvalidTakeEnd { take_index, .. } => {
                format!("takes[{take_index}].marks_document")
            }
        }
    }
}

/// One take's marks, indexed by mark key.
struct TakeLookup {
    marks: BTreeMap<String, f64>,
    end_seconds: Option<f64>,
    document: Option<String>,
}

/// Compile the authored chapters into their resolved timeline rows.
pub fn compile(
    slide_keys: &[String],
    takes: &[TakeInput],
    stills: &[StillInput],
    chapters: &[ChapterInput],
    voice_over: Option<&VoiceOverDocument>,
) -> Result<Vec<ResolvedChapter>, TimelineError> {
    if chapters.is_empty() {
        return Err(TimelineError::EmptyChapters);
    }

    // Index the voice-over timing manifest by scene key: each chapter's `narration_key`
    // resolves to that scene's stored WAV document id.
    let mut narration_docs: Option<BTreeMap<String, String>> = None;
    if let Some(document) = voice_over {
        if let Some(schema) = document.schema.as_deref()
            && schema.trim() != VOICE_OVER_SCHEMA
        {
            return Err(TimelineError::InvalidVoiceOverSchema {
                schema: schema.to_owned(),
                expected: VOICE_OVER_SCHEMA.to_owned(),
            });
        }
        let mut map = BTreeMap::new();
        for (index, scene) in document.scenes.iter().enumerate() {
            let key = scene.key.trim();
            if key.is_empty() {
                return Err(TimelineError::EmptyVoiceOverKey { index });
            }
            if map.contains_key(key) {
                return Err(TimelineError::DuplicateVoiceOverKey {
                    index,
                    key: key.to_owned(),
                });
            }
            let wav = scene.wav_document_id.trim();
            if wav.is_empty() {
                return Err(TimelineError::EmptyVoiceOverDocument {
                    index,
                    key: key.to_owned(),
                });
            }
            map.insert(key.to_owned(), wav.to_owned());
        }
        narration_docs = Some(map);
    }

    let mut slides = BTreeSet::new();
    for (index, slide) in slide_keys.iter().enumerate() {
        let slide = slide.trim();
        if slide.is_empty() {
            return Err(TimelineError::EmptySlide { index });
        }
        if !slides.insert(slide.to_owned()) {
            return Err(TimelineError::DuplicateSlide {
                index,
                slide: slide.to_owned(),
            });
        }
    }

    let mut take_lookup: BTreeMap<String, TakeLookup> = BTreeMap::new();
    let mut seen_takes = BTreeSet::new();
    for (index, take) in takes.iter().enumerate() {
        let name = take.name.trim();
        if name.is_empty() {
            return Err(TimelineError::EmptyTakeName { index });
        }
        if !seen_takes.insert(name.to_owned()) {
            return Err(TimelineError::DuplicateTake {
                index,
                name: name.to_owned(),
            });
        }
        if let Some(end) = take.marks.end_seconds
            && (!end.is_finite() || end < 0.0)
        {
            return Err(TimelineError::InvalidTakeEnd {
                take_index: index,
                take: name.to_owned(),
                end_seconds: end,
            });
        }
        let mut marks = BTreeMap::new();
        for mark in &take.marks.marks {
            let key = mark.key.trim();
            if key.is_empty() {
                return Err(TimelineError::EmptyMark {
                    take_index: index,
                    take: name.to_owned(),
                });
            }
            if !mark.at_seconds.is_finite() || mark.at_seconds < 0.0 {
                return Err(TimelineError::InvalidMark {
                    take_index: index,
                    take: name.to_owned(),
                    mark: key.to_owned(),
                    at_seconds: mark.at_seconds,
                });
            }
            if marks.insert(key.to_owned(), mark.at_seconds).is_some() {
                return Err(TimelineError::DuplicateMark {
                    take_index: index,
                    take: name.to_owned(),
                    mark: key.to_owned(),
                });
            }
        }
        take_lookup.insert(
            name.to_owned(),
            TakeLookup {
                marks,
                end_seconds: take.marks.end_seconds,
                document: take
                    .document
                    .as_deref()
                    .map(str::trim)
                    .filter(|document| !document.is_empty())
                    .map(str::to_owned),
            },
        );
    }

    let mut still_docs: BTreeMap<String, String> = BTreeMap::new();
    let mut still_documents = BTreeSet::new();
    let mut seen_stills = BTreeSet::new();
    for (index, still) in stills.iter().enumerate() {
        let key = still.key.trim();
        if key.is_empty() {
            return Err(TimelineError::EmptyStillKey { index });
        }
        if !seen_stills.insert(key.to_owned()) {
            return Err(TimelineError::DuplicateStill {
                index,
                key: key.to_owned(),
            });
        }
        let document = still.document.trim();
        if document.is_empty() {
            return Err(TimelineError::EmptyStillDocument {
                index,
                key: key.to_owned(),
            });
        }
        still_docs.insert(key.to_owned(), document.to_owned());
        still_documents.insert(document.to_owned());
    }

    let mut seen_chapters = BTreeSet::new();
    let mut out = Vec::with_capacity(chapters.len());
    for (index, chapter) in chapters.iter().enumerate() {
        let key = chapter.key.trim();
        if key.is_empty() {
            return Err(TimelineError::EmptyKey { index });
        }
        if !seen_chapters.insert(key.to_owned()) {
            return Err(TimelineError::DuplicateKey {
                index,
                key: key.to_owned(),
            });
        }
        if let Some(seconds) = chapter.seconds
            && (!seconds.is_finite() || seconds <= 0.0)
        {
            return Err(TimelineError::InvalidSeconds {
                index,
                key: key.to_owned(),
                value: seconds,
            });
        }
        let narration_key = chapter
            .narration_key
            .as_deref()
            .map(str::trim)
            .filter(|key| !key.is_empty())
            .map(str::to_owned);
        let narration_document = match (&narration_key, &narration_docs) {
            (Some(narration_key), Some(docs)) => {
                Some(docs.get(narration_key).cloned().ok_or_else(|| {
                    TimelineError::UnknownNarrationKey {
                        index,
                        key: key.to_owned(),
                        narration_key: narration_key.clone(),
                    }
                })?)
            }
            _ => None,
        };
        let mut chapter_marks = Vec::with_capacity(chapter.marks.len());
        for (mark_index, mark) in chapter.marks.iter().enumerate() {
            let mark_key = mark.key.trim();
            if mark_key.is_empty() {
                return Err(TimelineError::EmptyChapterMark {
                    index,
                    key: key.to_owned(),
                    mark_index,
                });
            }
            if !mark.at_seconds.is_finite() || mark.at_seconds < 0.0 {
                return Err(TimelineError::InvalidChapterMark {
                    index,
                    key: key.to_owned(),
                    mark_index,
                    mark: mark_key.to_owned(),
                    at_seconds: mark.at_seconds,
                });
            }
            chapter_marks.push(Mark {
                key: mark_key.to_owned(),
                at_seconds: mark.at_seconds,
            });
        }
        let resolved = match chapter.kind {
            ChapterKind::Slide => {
                let Some(slide) = chapter
                    .slide
                    .as_deref()
                    .map(str::trim)
                    .filter(|slide| !slide.is_empty())
                else {
                    return Err(TimelineError::MissingSlide {
                        index,
                        key: key.to_owned(),
                    });
                };
                if !slides.contains(slide) {
                    return Err(TimelineError::UnknownSlide {
                        index,
                        key: key.to_owned(),
                        slide: slide.to_owned(),
                    });
                }
                ResolvedChapter {
                    kind: ChapterKind::Slide,
                    key: key.to_owned(),
                    slide: Some(slide.to_owned()),
                    source: None,
                    start: None,
                    end: None,
                    start_seconds: None,
                    end_seconds: None,
                    seconds: chapter.seconds,
                    image: None,
                    narration_key,
                    narration_document,
                    marks: chapter_marks,
                    captions: chapter.captions.clone(),
                    clip_document: None,
                }
            }
            ChapterKind::Clip => {
                let Some(source) = chapter
                    .source
                    .as_deref()
                    .map(str::trim)
                    .filter(|source| !source.is_empty())
                else {
                    return Err(TimelineError::MissingSource {
                        index,
                        key: key.to_owned(),
                    });
                };
                let Some(take) = take_lookup.get(source) else {
                    return Err(TimelineError::UnknownTake {
                        index,
                        key: key.to_owned(),
                        take: source.to_owned(),
                    });
                };
                let Some(start) = chapter.start.as_ref() else {
                    return Err(TimelineError::MissingStart {
                        index,
                        key: key.to_owned(),
                    });
                };
                let Some(end) = chapter.end.as_ref() else {
                    return Err(TimelineError::MissingEndPoint {
                        index,
                        key: key.to_owned(),
                    });
                };
                let (start_seconds, start_label) =
                    resolve_point(start, source, take, index, key, "start")?;
                let (end_seconds, end_label) = resolve_point(end, source, take, index, key, "end")?;
                if end_seconds < start_seconds {
                    return Err(TimelineError::ReversedRange {
                        index,
                        key: key.to_owned(),
                        start_label,
                        end_label,
                        start_seconds,
                        end_seconds,
                    });
                }
                if end_seconds == start_seconds {
                    return Err(TimelineError::EmptyRange {
                        index,
                        key: key.to_owned(),
                        label: start_label,
                        at: start_seconds,
                    });
                }
                ResolvedChapter {
                    kind: ChapterKind::Clip,
                    key: key.to_owned(),
                    slide: None,
                    source: Some(source.to_owned()),
                    start: Some(start.clone()),
                    end: Some(end.clone()),
                    start_seconds: Some(start_seconds),
                    end_seconds: Some(end_seconds),
                    seconds: Some(end_seconds - start_seconds),
                    image: None,
                    narration_key,
                    narration_document,
                    marks: chapter_marks,
                    captions: chapter.captions.clone(),
                    clip_document: take.document.clone(),
                }
            }
            ChapterKind::Still => {
                let Some(image) = chapter
                    .image
                    .as_deref()
                    .map(str::trim)
                    .filter(|image| !image.is_empty())
                else {
                    return Err(TimelineError::MissingImage {
                        index,
                        key: key.to_owned(),
                    });
                };
                let document = if let Some(document) = still_docs.get(image) {
                    document.clone()
                } else if still_documents.contains(image) {
                    image.to_owned()
                } else {
                    return Err(TimelineError::UnknownStill {
                        index,
                        key: key.to_owned(),
                        image: image.to_owned(),
                    });
                };
                ResolvedChapter {
                    kind: ChapterKind::Still,
                    key: key.to_owned(),
                    slide: None,
                    source: None,
                    start: None,
                    end: None,
                    start_seconds: None,
                    end_seconds: None,
                    seconds: chapter.seconds,
                    image: Some(document),
                    narration_key,
                    narration_document,
                    marks: chapter_marks,
                    captions: chapter.captions.clone(),
                    clip_document: None,
                }
            }
        };
        out.push(resolved);
    }

    Ok(out)
}

/// Resolve one chapter position against a take's marks.
fn resolve_point(
    point: &Point,
    take_name: &str,
    take: &TakeLookup,
    index: usize,
    key: &str,
    position: &'static str,
) -> Result<(f64, String), TimelineError> {
    match point {
        Point::Seconds(value) => {
            if !value.is_finite() || *value < 0.0 {
                return Err(TimelineError::InvalidPoint {
                    index,
                    key: key.to_owned(),
                    position,
                    value: *value,
                });
            }
            Ok((*value, format_seconds(*value)))
        }
        Point::Text(text) => {
            if let Some(mark) = text.strip_prefix("mark:") {
                match take.marks.get(mark) {
                    Some(at) => Ok((*at, format!("mark:{mark}"))),
                    None => Err(TimelineError::UnknownMark {
                        index,
                        key: key.to_owned(),
                        take: take_name.to_owned(),
                        mark: text.clone(),
                        position,
                    }),
                }
            } else if text == "end" && position == "end" {
                match take.end_seconds {
                    Some(end) => Ok((end, "end".to_owned())),
                    None => Err(TimelineError::MissingTakeEnd {
                        index,
                        key: key.to_owned(),
                        take: take_name.to_owned(),
                    }),
                }
            } else {
                Err(TimelineError::BadPoint {
                    index,
                    key: key.to_owned(),
                    position,
                    text: text.clone(),
                })
            }
        }
    }
}

fn format_seconds(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}
