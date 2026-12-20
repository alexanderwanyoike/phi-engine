use std::path::Path;

use phi_engine::ui::BUNDLED_FONT_LICENSE;
use phi_engine::{ProjectSources, MANIFEST_FILE};

use super::output_folder::OutputFolder;
use super::web_build_error::WebBuildError;
use super::GAME_FOLDER;

/// Writes phi.toml, the scenes, prefabs, fonts and assets of the project, and the font licences.
pub fn write_project_files(
    out: &OutputFolder,
    project: &ProjectSources,
    project_dir: &Path,
) -> Result<(), WebBuildError> {
    out.write(
        &format!("{GAME_FOLDER}/{MANIFEST_FILE}"),
        &project.manifest_text,
    )?;
    for (path, text) in &project.scenes {
        out.write(&format!("{GAME_FOLDER}/{path}"), text)?;
    }
    for (path, text) in &project.prefabs {
        out.write(&format!("{GAME_FOLDER}/{path}"), text)?;
    }
    for (path, bytes) in &project.fonts {
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    for path in &project.assets {
        let bytes = project.read_asset(project_dir, path)?;
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    out.write(
        &format!("{GAME_FOLDER}/fonts/OFL.txt"),
        BUNDLED_FONT_LICENSE,
    )
}
