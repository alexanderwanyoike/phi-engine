use std::collections::BTreeMap;
use std::path::Path;

use crate::project::ProjectError;

/// Reads the font files that `phi.toml` lists, by their paths in the project.
pub(crate) fn read_font_files(
    project_dir: &Path,
    fonts: &[String],
) -> Result<BTreeMap<String, Vec<u8>>, ProjectError> {
    fonts
        .iter()
        .map(|font| {
            let path = project_dir.join(font);
            match std::fs::read(&path) {
                Ok(data) => Ok((font.clone(), data)),
                Err(source) => Err(ProjectError::Io { path, source }),
            }
        })
        .collect()
}
