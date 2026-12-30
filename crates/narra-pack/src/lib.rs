//! Read, write and check `.narra` packages.
//!
//! This crate works on readers, writers and bytes. Opening files is up to the
//! caller, so the same code serves the command line, WebAssembly and mobile.

mod check;
mod container;
mod manifest;
mod text;

use std::collections::BTreeMap;

use narra_core::is_package_path;

pub use check::Checked;
pub use container::MIMETYPE;
pub use manifest::{Link, Manifest, Metadata};

/// Most files a package may contain.
pub const MAX_FILES: usize = 4096;
/// Most bytes a package may contain, uncompressed.
pub const MAX_BYTES: u64 = 512 * 1024 * 1024;

/// Why a set of files or a container cannot be read as a package at all.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum PackError {
    /// The container does not start with the entry that identifies the format.
    #[error("not a .narra file: the first entry must be an uncompressed `mimetype` of {MIMETYPE}")]
    NotNarra,
    /// A file name is not a package path.
    #[error("{0:?} is not a package path")]
    InvalidPath(String),
    /// Two files have the same path, ignoring ASCII case.
    #[error("more than one file is named {0:?}, ignoring case")]
    DuplicatePath(String),
    /// The container has several entries with the same name.
    #[error("the container has more than one entry with the same name")]
    DuplicateEntries,
    /// The package exceeds [`MAX_FILES`] or [`MAX_BYTES`].
    #[error("the package has more than {MAX_FILES} files or {MAX_BYTES} bytes")]
    TooLarge,
    /// The container is damaged or uses an unsupported ZIP feature.
    #[error("cannot read the container: {0}")]
    Zip(#[from] zip::result::ZipError),
    /// Reading or writing failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// The files of one story, held in memory. The `mimetype` entry is not included.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Package {
    files: BTreeMap<String, Vec<u8>>,
    bytes: u64,
}

impl Package {
    /// Adds a file. Fails if the path is invalid or taken, or if the package would
    /// become too large.
    pub fn insert(&mut self, path: impl Into<String>, content: Vec<u8>) -> Result<(), PackError> {
        let path = path.into();
        if !is_package_path(&path) {
            return Err(PackError::InvalidPath(path));
        }
        // Writing a container always adds `mimetype`, so that name is taken too.
        let is_taken = |name: &str| name.eq_ignore_ascii_case(&path);
        if is_taken("mimetype") || self.files.keys().any(|name| is_taken(name)) {
            return Err(PackError::DuplicatePath(path));
        }
        let bytes = self.bytes + content.len() as u64;
        if self.files.len() == MAX_FILES || bytes > MAX_BYTES {
            return Err(PackError::TooLarge);
        }
        self.bytes = bytes;
        self.files.insert(path, content);
        Ok(())
    }

    /// Path and content of every file, sorted by path.
    pub fn files(&self) -> impl Iterator<Item = (&str, &[u8])> {
        self.files
            .iter()
            .map(|(path, content)| (path.as_str(), content.as_slice()))
    }
}
