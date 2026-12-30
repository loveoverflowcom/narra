//! Playback state. See section 6 of the specification.

use alloc::vec::Vec;

use serde::Serialize;

use crate::story::{Fx, Motion, Scene, Story, TextEntry, Transition};

/// Everything needed to draw one frame.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct State<'a> {
    /// The requested time, clamped to the length of the story.
    pub time_ms: u32,
    /// The active scene.
    pub scene: SceneState<'a>,
    /// The transition into the active scene, while it runs.
    pub transition: Option<TransitionState<'a>>,
    /// Tracks that have started, in document order.
    pub audio: Vec<AudioState<'a>>,
}

/// One scene at one moment.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SceneState<'a> {
    /// The scene's `id`.
    pub id: &'a str,
    /// The picture.
    pub image: Option<ImageState<'a>>,
    /// Effects in the order they apply.
    pub fx: &'a [Fx],
    /// The words.
    pub text: Option<TextState<'a>>,
}

/// A picture at one moment.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageState<'a> {
    /// Package path of the image.
    pub src: &'a str,
    /// `id` of the description in the text document.
    pub alt_ref: Option<&'a str>,
    /// Scale about the centre of the canvas.
    pub scale: f64,
}

/// Words at one moment.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TextState<'a> {
    /// `id` of the words in the text document.
    #[serde(rename = "ref")]
    pub reference: &'a str,
    /// The entry effect while it runs. The words are fully visible otherwise.
    #[serde(rename = "in")]
    pub entry: Option<TextEntryState>,
}

/// A running text entry effect.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TextEntryState {
    /// The effect's `type`.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// From 0 up to but not including 1.
    pub progress: f64,
}

/// A running transition.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TransitionState<'a> {
    /// The transition's `type`.
    #[serde(rename = "type")]
    pub kind: &'static str,
    /// From 0 up to but not including 1.
    pub progress: f64,
    /// The previous scene as it ended, or `None` for an empty canvas.
    pub from: Option<SceneState<'a>>,
}

/// An audio track at one moment.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioState<'a> {
    /// Package path of the audio file.
    pub src: &'a str,
    /// Position in the file. Silent when past its end.
    pub position_ms: u32,
    /// Attenuation in decibels.
    pub gain_db: f64,
}

impl Story {
    /// The playback state at `time_ms`. The same time always gives the same state.
    pub fn state_at(&self, time_ms: u32) -> State<'_> {
        let time_ms = time_ms.min(self.duration_ms());
        let scenes = self.scenes();
        // The first scene starts at 0, so at least one has always started.
        let index = scenes.partition_point(|scene| scene.start_ms <= time_ms) - 1;
        let scene = &scenes[index];
        let local_ms = time_ms - scene.start_ms;

        let transition = match scene.transition {
            Some(Transition::Dissolve { duration_ms }) => {
                progress(local_ms, duration_ms).map(|progress| TransitionState {
                    kind: "dissolve",
                    progress,
                    from: index.checked_sub(1).map(|previous| {
                        let previous = &scenes[previous];
                        scene_state(previous, previous.end_ms - previous.start_ms)
                    }),
                })
            }
            Some(Transition::Unknown) | None => None,
        };
        let audio = self
            .audio()
            .iter()
            .filter(|track| track.start_ms <= time_ms)
            .map(|track| AudioState {
                src: &track.src,
                position_ms: time_ms - track.start_ms,
                gain_db: track.gain_db,
            })
            .collect();

        State {
            time_ms,
            scene: scene_state(scene, local_ms),
            transition,
            audio,
        }
    }
}

fn scene_state(scene: &Scene, local_ms: u32) -> SceneState<'_> {
    let scale = match scene.motion {
        Some(Motion::Zoom { from, to }) => {
            let p = f64::from(local_ms) / f64::from(scene.end_ms - scene.start_ms);
            from * (1.0 - p) + to * p
        }
        Some(Motion::Unknown) | None => 1.0,
    };
    SceneState {
        id: &scene.id,
        image: scene.image.as_ref().map(|image| ImageState {
            src: &image.src,
            alt_ref: image.alt_ref.as_deref(),
            scale,
        }),
        fx: &scene.fx,
        text: scene.text.as_ref().map(|text| TextState {
            reference: &text.reference,
            entry: match text.entry {
                Some(TextEntry::Blur { duration_ms }) => {
                    progress(local_ms, duration_ms).map(|progress| TextEntryState {
                        kind: "blur",
                        progress,
                    })
                }
                Some(TextEntry::Unknown) | None => None,
            },
        }),
    }
}

/// Progress of an effect that starts with its scene, or `None` once it is over.
fn progress(local_ms: u32, duration_ms: u32) -> Option<f64> {
    (local_ms < duration_ms).then(|| f64::from(local_ms) / f64::from(duration_ms))
}
