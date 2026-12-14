//! Studio — the content tool bench (conveyor#<N>).
//!
//! One route family over the actions the content estate already registers: speech, transcription,
//! captions, browser recording, site redesign, deck rendering and the media executor kinds. The
//! panes add no action and no fixture row; a pane whose action is not in the caller's manifest
//! renders its planned state and names the action, and every server refusal is shown verbatim.

pub mod artifact;
pub mod blueprints;
pub mod captions;
pub mod decks;
pub mod design;
pub mod editor;
pub mod music;
pub mod record;
pub mod reviews;
pub mod shell;
pub mod transcribe;
pub mod video;
pub mod voice;

pub use artifact::{Artifact, RunArtifact};
pub use editor::StudioEditorScreen;
pub use shell::StudioScreen;
