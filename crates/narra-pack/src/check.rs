use std::collections::{BTreeMap, BTreeSet};

use narra_core::{Diagnostic, Story, is_package_path};

use crate::{Manifest, Package, text};

/// What [`Package::check`] found.
#[derive(Debug)]
pub struct Checked {
    /// The manifest, if it could be read.
    pub manifest: Option<Manifest>,
    /// The story, if `story.json` is valid.
    pub story: Option<Story>,
    /// Every problem, in the order found.
    pub diagnostics: Vec<Diagnostic>,
}

impl Checked {
    /// Whether the package conforms to the specification.
    pub fn is_valid(&self) -> bool {
        !self.diagnostics.iter().any(Diagnostic::is_error)
    }
}

impl Package {
    /// Checks the package against the specification.
    pub fn check(&self) -> Checked {
        let mut diagnostics = Vec::new();
        let manifest = self.manifest(&mut diagnostics);
        let story = self.story(&mut diagnostics);

        if let Some(manifest) = &manifest {
            manifest.check(&mut diagnostics);
            self.check_files(manifest, &mut diagnostics);
            if let Some(story) = &story {
                check_media(manifest, story, &mut diagnostics);
            }
            let references = story.as_ref().map(text_references).unwrap_or_default();
            for (_, link) in manifest.text_links() {
                // A missing file has already been reported.
                if self.files.contains_key(&link.href) {
                    self.check_text(&link.href, &references, &mut diagnostics);
                }
            }
        }
        Checked {
            manifest,
            story,
            diagnostics,
        }
    }

    fn read(&self, path: &str, diagnostics: &mut Vec<Diagnostic>) -> Option<&str> {
        let Some(content) = self.files.get(path) else {
            diagnostics.push(Diagnostic::error(
                "file-missing",
                path,
                "the file does not exist",
            ));
            return None;
        };
        str::from_utf8(content)
            .map_err(|e| diagnostics.push(Diagnostic::error("malformed", path, e.to_string())))
            .ok()
    }

    fn manifest(&self, diagnostics: &mut Vec<Diagnostic>) -> Option<Manifest> {
        let path = "manifest.json";
        serde_json::from_str(self.read(path, diagnostics)?)
            .map_err(|e| diagnostics.push(Diagnostic::error("malformed", path, e.to_string())))
            .ok()
    }

    fn story(&self, diagnostics: &mut Vec<Diagnostic>) -> Option<Story> {
        let (story, found) = match Story::parse(self.read("story.json", diagnostics)?) {
            Ok((story, warnings)) => (Some(story), warnings),
            Err(errors) => (None, errors),
        };
        diagnostics.extend(found.into_iter().map(|d| Diagnostic {
            location: format!("story.json#{}", d.location),
            ..d
        }));
        story
    }

    /// Compares the files in the package with those the manifest lists.
    fn check_files(&self, manifest: &Manifest, diagnostics: &mut Vec<Diagnostic>) {
        let mut listed = BTreeSet::from(["manifest.json", "story.json"]);
        for (location, link) in manifest.links() {
            listed.insert(&link.href);
            // An invalid path has already been reported.
            if is_package_path(&link.href) && !self.files.contains_key(&link.href) {
                let message = format!("{:?} does not exist", link.href);
                diagnostics.push(Diagnostic::error(
                    "file-missing",
                    location + "/href",
                    message,
                ));
            }
        }
        for path in self
            .files
            .keys()
            .filter(|path| !listed.contains(path.as_str()))
        {
            let message = "the manifest does not list this file";
            diagnostics.push(Diagnostic::warning("file-unlisted", path, message));
        }
    }

    fn check_text(
        &self,
        path: &str,
        references: &BTreeMap<(&str, RefKind), String>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let Some(html) = self.read(path, diagnostics) else {
            return;
        };
        let targets = match text::targets(html) {
            Ok(targets) => targets,
            Err(message) => {
                diagnostics.push(Diagnostic::error("invalid-text", path, message));
                return;
            }
        };
        for (&(id, kind), location) in references {
            let Some(target) = targets.get(id) else {
                let message = format!("{path} has no element with the id {id:?}");
                diagnostics.push(Diagnostic::error("text-ref-missing", location, message));
                continue;
            };
            if !target.in_body {
                let message = format!("{path}: element {id:?} is outside <body>");
                diagnostics.push(Diagnostic::error("text-hidden", location, message));
            } else if kind == RefKind::Text && target.hidden {
                let message = format!("{path}: element {id:?} or an ancestor is hidden");
                diagnostics.push(Diagnostic::error("text-hidden", location, message));
            } else if !target.has_text {
                let message = format!("{path}: element {id:?} has no text");
                diagnostics.push(Diagnostic::warning("text-empty", location, message));
            }
        }
    }
}

/// Checks that every media file the story uses is declared with a type that all
/// players support.
fn check_media(manifest: &Manifest, story: &Story, diagnostics: &mut Vec<Diagnostic>) {
    let images = story
        .scenes()
        .iter()
        .enumerate()
        .filter_map(|(index, scene)| {
            let src = &scene.image.as_ref()?.src;
            Some((src, "image/webp", format!("scenes/{index}/image/src")))
        });
    let audio = story
        .audio()
        .iter()
        .enumerate()
        .map(|(index, track)| (&track.src, "audio/mp4", format!("audio/{index}/src")));

    let types: BTreeMap<_, _> = manifest
        .resources
        .iter()
        .map(|link| (&link.href, link.media_type.as_deref()))
        .collect();
    for (src, baseline, at) in images.chain(audio) {
        let at = format!("story.json#/{at}");
        match types.get(src) {
            None => {
                let message = format!("the manifest's resources do not list {src:?}");
                diagnostics.push(Diagnostic::error("resource-undeclared", at, message));
            }
            Some(Some(media_type)) if *media_type != baseline => {
                let message = format!("players must support {baseline}, but not {media_type}");
                diagnostics.push(Diagnostic::warning("non-baseline-media", at, message));
            }
            Some(_) => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum RefKind {
    Alt,
    Text,
}

/// Every text document `id` the story refers to, with one place that does for
/// each role (`text.ref` or `image.altRef`).
fn text_references(story: &Story) -> BTreeMap<(&str, RefKind), String> {
    let mut references = BTreeMap::new();
    for (index, scene) in story.scenes().iter().enumerate() {
        let at = format!("story.json#/scenes/{index}");
        if let Some(id) = scene
            .image
            .as_ref()
            .and_then(|image| image.alt_ref.as_deref())
        {
            references
                .entry((id, RefKind::Alt))
                .or_insert_with(|| format!("{at}/image/altRef"));
        }
        if let Some(text) = &scene.text {
            references
                .entry((&text.reference, RefKind::Text))
                .or_insert_with(|| format!("{at}/text/ref"));
        }
    }
    references
}
