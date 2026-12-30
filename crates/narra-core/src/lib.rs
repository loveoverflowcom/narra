//! The pure logic of the Narra format: parse and validate a story document, and
//! evaluate its playback state at any time.
//!
//! `no_std` is deliberate. It keeps the filesystem, network and clock out, and
//! also functions such as `sin` whose results differ between platforms, which
//! would break deterministic playback.
//!
//! ```
//! let json = r#"{
//!   "version": "0.1",
//!   "canvas": { "w": 1080, "h": 1920 },
//!   "durationMs": 1000,
//!   "scenes": [{ "id": "s1", "startMs": 0, "endMs": 1000 }]
//! }"#;
//! let (story, _warnings) = narra_core::Story::parse(json).unwrap();
//! assert_eq!(story.state_at(500).scene.id, "s1");
//! ```
#![no_std]

extern crate alloc;

mod diagnostic;
mod state;
mod story;
mod validate;

pub use diagnostic::{Diagnostic, Severity};
pub use state::{
    AudioState, ImageState, SceneState, State, TextEntryState, TextState, TransitionState,
};
pub use story::{AudioTrack, Canvas, Fx, Image, Motion, Scene, Story, Text, TextEntry, Transition};
pub use validate::is_package_path;

/// The format version this crate reads.
pub const FORMAT_VERSION: &str = "0.1";
