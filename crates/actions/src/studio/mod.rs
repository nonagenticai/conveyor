#![forbid(unsafe_code)]
//! M5V — the video-editing studio (`docs/plans/merqi/M5V/video-editor-design.md`).
//!
//! W1 is the project and timeline foundation: a `video_project` card is the project identity
//! (§3.1), one revisioned `document` row with `category = 'timeline'` and body
//! `studio.timeline/1` is the edit (§3.2), and the four actions below are declared with their
//! full mirror set (§5.4). The project settings live once, in the card type definition
//! (`seed/catalogue.json`) and `card.meta.studio`; the timeline schema lives once, in
//! [`timeline`].
//!
//! Nothing here duplicates a store: the card is `store::card`, the timeline is
//! `store::document` and its revision writer. W2 adds the operation patches, history,
//! undo/redo and named versions; media is W3 (the bin and its tenant-service transports);
//! the editor UI is W4; W8 adds presence, the comments reuse of the card thread and the
//! collaboration enforcement; W7 adds [`proposal`] — an AI job binding proposes a typed
//! patch as a `proposal` document and a person accepts or rejects it. [`captions`] is the
//! CaptionEditor's two actions (§5.2 rows 16–17): the ASR transcription and the caption
//! track's ordinary revision. `metering` is the ledger row and the price check behind every
//! generation and transcription the studio buys.
pub mod captions;
pub mod clip_ops;
pub mod media;
pub(crate) mod metering;
pub mod presence;
pub mod project;
pub mod proposal;
pub mod providers;
pub mod render;
pub mod timeline;
