//! The ZIP container. See section 2 of the specification.

use std::io::{Read, Seek, SeekFrom, Write};

use zip::{CompressionMethod, DateTime, ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::{MAX_BYTES, PackError, Package};

/// Media type of a `.narra` file.
pub const MIMETYPE: &str = "application/vnd.narra+zip";

/// Files that readers want first, so that they come first.
const LEADING: [&str; 2] = ["manifest.json", "story.json"];

impl Package {
    /// Reads a `.narra` file.
    pub fn read_from(mut reader: impl Read + Seek) -> Result<Self, PackError> {
        check_signature(&mut reader)?;
        let mut archive = ZipArchive::new(reader)?;
        if archive.has_duplicate_names() {
            return Err(PackError::DuplicateEntries);
        }

        let mut package = Self::default();
        let mut identified = false;
        for index in 0..archive.len() {
            let entry = archive.by_index(index)?;
            if entry.is_dir() {
                continue;
            }
            let path = entry.name()?.into_owned();
            let is_first = entry.header_start() == 0;
            // Sizes in the headers may lie, so limit what is actually read.
            let remaining = MAX_BYTES - package.bytes;
            let mut content = Vec::new();
            entry.take(remaining + 1).read_to_end(&mut content)?;
            if path == "mimetype" {
                identified = is_first && content == MIMETYPE.as_bytes();
            } else {
                package.insert(path, content)?;
            }
        }
        identified.then_some(package).ok_or(PackError::NotNarra)
    }

    /// Writes a `.narra` file. The same package always gives the same bytes.
    ///
    /// Call [`Package::check`] first: this does not refuse an invalid package.
    pub fn write_to(&self, writer: impl Write + Seek) -> Result<(), PackError> {
        let mut zip = ZipWriter::new(writer);
        let stored = SimpleFileOptions::default()
            .compression_method(CompressionMethod::Stored)
            .last_modified_time(DateTime::default());
        let deflated = stored.compression_method(CompressionMethod::Deflated);

        zip.start_file("mimetype", stored)?;
        zip.write_all(MIMETYPE.as_bytes())?;

        let leading = LEADING
            .iter()
            .filter_map(|path| self.files.get_key_value(*path));
        let others = self
            .files
            .iter()
            .filter(|(path, _)| !LEADING.contains(&path.as_str()));
        for (path, content) in leading.chain(others) {
            let is_text = path.ends_with(".json") || path.ends_with(".html");
            zip.start_file(path.as_str(), if is_text { deflated } else { stored })?;
            zip.write_all(content)?;
        }
        zip.finish()?;
        Ok(())
    }
}

/// Checks the local header of the first entry, which the ZIP reader ignores in
/// favour of the central directory.
fn check_signature(reader: &mut (impl Read + Seek)) -> Result<(), PackError> {
    const NAME: &[u8] = b"mimetype";
    let mut header = Vec::new();
    let length = 30 + NAME.len() + MIMETYPE.len();
    reader.seek(SeekFrom::Start(0))?;
    reader
        .by_ref()
        .take(length as u64)
        .read_to_end(&mut header)?;
    reader.seek(SeekFrom::Start(0))?;

    let valid = header.len() == length
        && header.starts_with(b"PK\x03\x04")
        && header[8..10] == [0, 0] // Stored.
        && header[26..30] == [NAME.len() as u8, 0, 0, 0] // Name length, no extra field.
        && &header[30..38] == NAME
        && &header[38..] == MIMETYPE.as_bytes();
    valid.then_some(()).ok_or(PackError::NotNarra)
}
