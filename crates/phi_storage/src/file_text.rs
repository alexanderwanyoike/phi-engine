//! Reads the files of the player.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use crate::save_data::SaveData;

/// The text of the file. A file that is too large gives only its first part, which is still too
/// large. This also holds for a file that grows during the read.
pub(crate) fn read_text(path: &Path) -> io::Result<Vec<u8>> {
    let mut text = Vec::new();
    let limit = SaveData::MAX_FILE_BYTES as u64 + 1;
    File::open(path)?.take(limit).read_to_end(&mut text)?;
    Ok(text)
}

/// True if the path, or a parent of it, is a link to a place that is not there, such as a drive
/// that is not connected.
pub(crate) fn is_broken_link(path: &Path) -> bool {
    let mut parts = path.ancestors();
    let last_part = parts.find(|part| part.symlink_metadata().is_ok());
    last_part.is_some_and(|part| !part.exists())
}
