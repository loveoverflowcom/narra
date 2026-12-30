//! The part of the Readium Web Publication Manifest that Narra uses. See section
//! 3 of the specification.

use std::collections::BTreeSet;

use narra_core::{Diagnostic, is_package_path};
use serde::Deserialize;
use serde_json::Value;

/// `manifest.json`.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// About the story.
    pub metadata: Metadata,
    /// The primary text document.
    pub reading_order: Vec<Link>,
    /// Images, audio and fonts.
    #[serde(default)]
    pub resources: Vec<Link>,
}

/// About the story.
#[derive(Debug, Clone, Deserialize)]
pub struct Metadata {
    /// A string, or an object from language to string.
    pub title: Value,
}

/// A link to a file in the package.
#[derive(Debug, Clone, Deserialize)]
pub struct Link {
    /// Package path of the file.
    pub href: String,
    /// Media type.
    #[serde(rename = "type")]
    pub media_type: Option<String>,
    /// A BCP 47 tag. Readium also allows a list, which Narra does not for text.
    pub language: Option<Value>,
    /// Other versions of the same content, such as translations.
    #[serde(default)]
    pub alternate: Vec<Link>,
}

impl Manifest {
    /// The primary text document and its translations, each with its location.
    pub fn text_links(&self) -> impl Iterator<Item = (String, &Link)> {
        with_alternates("readingOrder", &self.reading_order)
    }

    /// Every link to a file in the package, each with its location.
    pub(crate) fn links(&self) -> impl Iterator<Item = (String, &Link)> {
        self.text_links()
            .chain(with_alternates("resources", &self.resources))
    }

    pub(crate) fn check(&self, diagnostics: &mut Vec<Diagnostic>) {
        let mut invalid = |location: String, message: &str| {
            diagnostics.push(Diagnostic::error("invalid-manifest", location, message));
        };
        if !(self.metadata.title.is_string() || self.metadata.title.is_object()) {
            let message = "expected a string, or an object from language to string";
            invalid("manifest.json#/metadata/title".into(), message);
        }
        if self.reading_order.len() != 1 {
            let message =
                "expected exactly one text document, with translations as its `alternate`";
            invalid("manifest.json#/readingOrder".into(), message);
        }
        let mut languages = BTreeSet::new();
        for (at, link) in self.text_links() {
            if link.media_type.as_deref() != Some("text/html") {
                invalid(
                    format!("{at}/type"),
                    "a text document must have the type text/html",
                );
            }
            match link.language.as_ref().and_then(Value::as_str) {
                None => invalid(
                    format!("{at}/language"),
                    "a text document needs one language",
                ),
                Some(language) => {
                    if !languages.insert(language.to_ascii_lowercase()) {
                        let message = "another text document already has this language";
                        invalid(format!("{at}/language"), message);
                    }
                }
            }
        }
        for (at, link) in with_alternates("resources", &self.resources) {
            if link.media_type.is_none() {
                invalid(format!("{at}/type"), "a resource needs a media type");
            }
        }
        for (at, link) in self.links() {
            if !is_package_path(&link.href) {
                let message = format!("{:?} is not a package path", link.href);
                diagnostics.push(Diagnostic::error("invalid-path", at + "/href", message));
            }
        }
    }
}

fn with_alternates<'a>(
    member: &'static str,
    links: &'a [Link],
) -> impl Iterator<Item = (String, &'a Link)> {
    links.iter().enumerate().flat_map(move |(index, link)| {
        let at = format!("manifest.json#/{member}/{index}");
        let alternates = link
            .alternate
            .iter()
            .enumerate()
            .map(|(index, link)| (format!("{at}/alternate/{index}"), link))
            .collect::<Vec<_>>();
        std::iter::once((at, link)).chain(alternates)
    })
}
