//! The story document model. See section 5 of the specification.

use alloc::{format, string::String, string::ToString, vec, vec::Vec};

use serde::{Deserialize, Serialize};
use serde_ignored::Path;

use crate::{Diagnostic, FORMAT_VERSION, validate::validate};

/// A valid story document.
///
/// The only way to get one is [`Story::parse`], so code that holds a `Story` can
/// rely on every rule in the specification.
#[derive(Debug, Clone, PartialEq)]
pub struct Story(Document);

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Document {
    pub version: String,
    pub canvas: Canvas,
    pub duration_ms: u32,
    pub scenes: Vec<Scene>,
    #[serde(default)]
    pub audio: Vec<AudioTrack>,
}

/// The logical size of the picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Canvas {
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
}

/// One scene, active over `start_ms..end_ms`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scene {
    /// Unique among the story's scenes.
    pub id: String,
    /// When the scene starts.
    pub start_ms: u32,
    /// When the scene ends, exclusive.
    pub end_ms: u32,
    /// The scene's picture.
    pub image: Option<Image>,
    /// How the picture moves.
    pub motion: Option<Motion>,
    /// Visual effects, in the order they apply.
    #[serde(default)]
    pub fx: Vec<Fx>,
    /// The scene's words.
    pub text: Option<Text>,
    /// How the previous scene turns into this one.
    pub transition: Option<Transition>,
}

/// A reference to an image and its description.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Image {
    /// Package path of the image.
    pub src: String,
    /// `id` of the description in the text document.
    pub alt_ref: Option<String>,
}

/// A reference to a scene's words.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Text {
    /// `id` of the words in the text document.
    #[serde(rename = "ref")]
    pub reference: String,
    /// How the words appear.
    #[serde(rename = "in")]
    pub entry: Option<TextEntry>,
}

// Effects are tagged enums so that a type from a later version, whatever its
// members, reads as `Unknown` and not as an error. The cost: serde buffers these
// objects, so an unknown member inside a known effect is ignored without a warning.

/// Motion of a scene's picture.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Motion {
    /// Linear zoom about the centre of the canvas.
    Zoom {
        /// Scale when the scene starts.
        from: f64,
        /// Scale when the scene ends.
        to: f64,
    },
    /// A type this version does not know. Has no effect.
    #[serde(other)]
    Unknown,
}

/// A visual effect over the whole scene.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Fx {
    /// Film grain.
    Grain {
        /// Strength from 0 to 1.
        amount: f64,
    },
    /// A type this version does not know. Never present in a [`Story`].
    #[serde(other)]
    Unknown,
}

/// How a scene's words appear.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TextEntry {
    /// From blurred to sharp.
    Blur {
        /// Length of the effect.
        duration_ms: u32,
    },
    /// A type this version does not know. Has no effect.
    #[serde(other)]
    Unknown,
}

/// How the previous scene turns into this one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(
    tag = "type",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Transition {
    /// Cross-fade.
    Dissolve {
        /// Length of the transition.
        duration_ms: u32,
    },
    /// A type this version does not know. Has no effect.
    #[serde(other)]
    Unknown,
}

/// An audio track.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioTrack {
    /// Package path of the audio file.
    pub src: String,
    /// When the track starts.
    pub start_ms: u32,
    /// Attenuation in decibels, at most 0.
    #[serde(default)]
    pub gain_db: f64,
}

impl Story {
    /// Parses and validates `story.json`.
    ///
    /// Returns the story and any warnings, or every problem found if there is at
    /// least one error.
    pub fn parse(json: &str) -> Result<(Self, Vec<Diagnostic>), Vec<Diagnostic>> {
        // Checked first: the rest of another version's document may not parse at all.
        #[derive(Deserialize)]
        struct Header {
            version: String,
        }
        let header: Header = serde_json::from_str(json).map_err(malformed)?;
        if header.version != FORMAT_VERSION {
            let message = format!(
                "version {:?} is not supported, expected {FORMAT_VERSION:?}",
                header.version
            );
            return Err(vec![Diagnostic::error(
                "unsupported-version",
                "/version",
                message,
            )]);
        }

        let mut diagnostics = Vec::new();
        let mut document: Document =
            serde_ignored::deserialize(&mut serde_json::Deserializer::from_str(json), |path| {
                diagnostics.push(Diagnostic::warning(
                    "unknown-field",
                    json_pointer(&path),
                    "unknown member, ignored",
                ));
            })
            .map_err(malformed)?;

        validate(&document, &mut diagnostics);
        if diagnostics.iter().any(Diagnostic::is_error) {
            return Err(diagnostics);
        }
        for scene in &mut document.scenes {
            scene.fx.retain(|fx| *fx != Fx::Unknown);
        }
        Ok((Self(document), diagnostics))
    }

    /// Format version of the document.
    pub fn version(&self) -> &str {
        &self.0.version
    }

    /// Logical size of the picture.
    pub fn canvas(&self) -> Canvas {
        self.0.canvas
    }

    /// Length of the story.
    pub fn duration_ms(&self) -> u32 {
        self.0.duration_ms
    }

    /// Scenes in time order. There is always at least one.
    pub fn scenes(&self) -> &[Scene] {
        &self.0.scenes
    }

    /// Audio tracks in document order.
    pub fn audio(&self) -> &[AudioTrack] {
        &self.0.audio
    }
}

fn malformed(error: serde_json::Error) -> Vec<Diagnostic> {
    vec![Diagnostic::error("malformed", "", error.to_string())]
}

fn json_pointer(path: &Path<'_>) -> String {
    match path {
        Path::Root => String::new(),
        Path::Seq { parent, index } => format!("{}/{index}", json_pointer(parent)),
        Path::Map { parent, key } => {
            let key = key.replace('~', "~0").replace('/', "~1");
            format!("{}/{key}", json_pointer(parent))
        }
        Path::Some { parent }
        | Path::NewtypeStruct { parent }
        | Path::NewtypeVariant { parent } => json_pointer(parent),
    }
}
