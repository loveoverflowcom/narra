//! Rules of section 5 of the specification that the types do not express.

use alloc::{collections::BTreeSet, format, string::String, vec::Vec};
use core::{fmt::Display, ops::RangeInclusive};

use crate::{
    Diagnostic,
    story::{Document, Fx, Image, Motion, Scene, Text, TextEntry, Transition},
};

/// Whether `path` is a package path as defined in section 2.1 of the specification.
pub fn is_package_path(path: &str) -> bool {
    path.len() <= 255
        && path.split('/').all(|segment| {
            !segment.is_empty()
                && !segment.starts_with('.')
                && segment
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        })
}

fn is_id(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_alphabetic())
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
}

pub(crate) fn validate(document: &Document, diagnostics: &mut Vec<Diagnostic>) {
    let mut check = Checker { diagnostics };

    check.range("/canvas/w", document.canvas.w, 1..=8192);
    check.range("/canvas/h", document.canvas.h, 1..=8192);
    check.range("/durationMs", document.duration_ms, 1..=u32::MAX);

    if document.scenes.is_empty() {
        check.error(
            "out-of-range",
            "/scenes",
            "a story needs at least one scene",
        );
    }
    let mut ids = BTreeSet::new();
    let mut cursor = 0;
    for (index, scene) in document.scenes.iter().enumerate() {
        let at = format!("/scenes/{index}");
        check.id(format!("{at}/id"), &scene.id);
        if !ids.insert(scene.id.as_str()) {
            let message = format!("another scene already has the id {:?}", scene.id);
            check.error("duplicate-id", format!("{at}/id"), message);
        }
        if scene.start_ms != cursor {
            let message = format!("expected {cursor}, where the previous scene ends");
            check.error("invalid-timeline", format!("{at}/startMs"), message);
        }
        if scene.end_ms <= scene.start_ms {
            let message = "a scene must end after it starts";
            check.error("invalid-timeline", format!("{at}/endMs"), message);
        }
        cursor = scene.end_ms;
        check.scene(&at, scene);
    }
    if !document.scenes.is_empty() && cursor != document.duration_ms {
        let message = format!("expected {cursor}, where the last scene ends");
        check.error("invalid-timeline", "/durationMs", message);
    }

    for (index, track) in document.audio.iter().enumerate() {
        let at = format!("/audio/{index}");
        check.path(format!("{at}/src"), &track.src);
        check.range(format!("{at}/gainDb"), track.gain_db, -60.0..=0.0);
        if track.start_ms >= document.duration_ms {
            let message = "a track must start before the story ends";
            check.error("out-of-range", format!("{at}/startMs"), message);
        }
    }
}

struct Checker<'a> {
    diagnostics: &'a mut Vec<Diagnostic>,
}

impl Checker<'_> {
    fn error(&mut self, code: &'static str, at: impl Into<String>, message: impl Into<String>) {
        self.diagnostics.push(Diagnostic::error(code, at, message));
    }

    fn range<T: PartialOrd + Display>(
        &mut self,
        at: impl Into<String>,
        value: T,
        range: RangeInclusive<T>,
    ) {
        if !range.contains(&value) {
            let message = format!("{value} is not from {} to {}", range.start(), range.end());
            self.error("out-of-range", at, message);
        }
    }

    fn id(&mut self, at: String, id: &str) {
        if !is_id(id) {
            let message = format!("{id:?} is not a letter followed by letters, digits, `_` or `-`");
            self.error("invalid-id", at, message);
        }
    }

    fn path(&mut self, at: String, path: &str) {
        if !is_package_path(path) {
            self.error(
                "invalid-path",
                at,
                format!("{path:?} is not a package path"),
            );
        }
    }

    fn unknown_type(&mut self, at: String) {
        self.diagnostics.push(Diagnostic::warning(
            "unknown-type",
            at,
            "unknown effect type, ignored",
        ));
    }

    fn scene(&mut self, at: &str, scene: &Scene) {
        if let Some(Image { src, alt_ref }) = &scene.image {
            self.path(format!("{at}/image/src"), src);
            match alt_ref {
                Some(id) => self.id(format!("{at}/image/altRef"), id),
                None => self.diagnostics.push(Diagnostic::warning(
                    "alt-missing",
                    format!("{at}/image"),
                    "the image has no description for people who cannot see it",
                )),
            }
        }
        match scene.motion {
            Some(Motion::Zoom { from, to }) => {
                self.range(format!("{at}/motion/from"), from, 1.0..=4.0);
                self.range(format!("{at}/motion/to"), to, 1.0..=4.0);
            }
            Some(Motion::Unknown) => self.unknown_type(format!("{at}/motion")),
            None => {}
        }
        for (index, fx) in scene.fx.iter().enumerate() {
            match *fx {
                Fx::Grain { amount } => {
                    self.range(format!("{at}/fx/{index}/amount"), amount, 0.0..=1.0);
                }
                Fx::Unknown => self.unknown_type(format!("{at}/fx/{index}")),
            }
        }
        if let Some(Text { reference, entry }) = &scene.text {
            self.id(format!("{at}/text/ref"), reference);
            match *entry {
                Some(TextEntry::Blur { duration_ms }) => {
                    self.effect_length(format!("{at}/text/in/durationMs"), duration_ms, scene);
                }
                Some(TextEntry::Unknown) => self.unknown_type(format!("{at}/text/in")),
                None => {}
            }
        }
        match scene.transition {
            Some(Transition::Dissolve { duration_ms }) => {
                self.effect_length(format!("{at}/transition/durationMs"), duration_ms, scene);
            }
            Some(Transition::Unknown) => self.unknown_type(format!("{at}/transition")),
            None => {}
        }
    }

    fn effect_length(&mut self, at: String, duration_ms: u32, scene: &Scene) {
        let limit = scene.end_ms.saturating_sub(scene.start_ms);
        if duration_ms == 0 {
            self.error("out-of-range", at, "an effect must last at least 1 ms");
        } else if duration_ms > limit {
            let message = format!("{duration_ms} ms is longer than the scene ({limit} ms)");
            self.error("effect-too-long", at, message);
        }
    }
}
