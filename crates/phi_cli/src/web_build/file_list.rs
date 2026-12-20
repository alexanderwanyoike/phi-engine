use phi_engine::ProjectSources;
use serde_json::json;

use super::output_folder::{OutputFolder, FILE_LIST};
use super::web_build_error::WebBuildError;

/// The path and size in bytes of each file of a web build. A page uses the sizes to show the
/// download progress.
pub struct FileList {
    files: Vec<(String, u64)>,
}

impl FileList {
    /// Reads the files in the folder, without the file list itself.
    pub fn of(out: &OutputFolder) -> Result<Self, WebBuildError> {
        let files = out
            .files()?
            .into_iter()
            .filter(|path| path != FILE_LIST)
            .map(|path| {
                let file = out.root().join(&path);
                let size = std::fs::metadata(&file)
                    .map_err(WebBuildError::io(file))?
                    .len();
                Ok((path, size))
            })
            .collect::<Result<_, WebBuildError>>()?;
        Ok(Self { files })
    }

    pub fn write(&self, out: &OutputFolder, project: &ProjectSources) -> Result<(), WebBuildError> {
        let files: Vec<_> = self
            .files
            .iter()
            .map(|(path, size)| {
                let mut file = json!({ "path": path, "size": size });
                if let Some(project_path) = path
                    .strip_prefix(super::GAME_FOLDER)
                    .and_then(|path| path.strip_prefix('/'))
                {
                    if project.scenes.contains_key(project_path) {
                        file["kind"] = json!("scene");
                    } else if project.prefabs.contains_key(project_path) {
                        file["kind"] = json!("prefab");
                    } else if project.fonts.contains_key(project_path) {
                        file["kind"] = json!("font");
                    }
                }
                file
            })
            .collect();
        out.write_file_list(files)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::{Path, PathBuf};

    use serde_json::Value;

    use super::*;

    /// A new empty folder for one test.
    fn folder(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("phi-file-list-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A project with one scene and one font of `[ui] fonts`.
    fn project_with_a_font(folder: &Path) -> ProjectSources {
        fs::create_dir_all(folder.join("scenes")).unwrap();
        fs::create_dir_all(folder.join("fonts")).unwrap();
        fs::write(
            folder.join("phi.toml"),
            "[project]\nname = 'Fonts'\nentry_scene = 'scenes/main.scn'\n[ui]\nfonts = ['fonts/Title.ttf']\n",
        )
        .unwrap();
        fs::write(folder.join("scenes/main.scn"), "{}").unwrap();
        fs::write(folder.join("fonts/Title.ttf"), "font bytes").unwrap();
        ProjectSources::read(folder).unwrap()
    }

    #[test]
    fn a_font_of_phi_toml_has_the_font_kind() {
        let work = folder("font_kind");
        let project = project_with_a_font(&work.join("project"));
        let out = OutputFolder::prepare(&work.join("web")).unwrap();
        out.write("game/scenes/main.scn", "{}").unwrap();
        out.write("game/fonts/Title.ttf", "font bytes").unwrap();

        FileList::of(&out).unwrap().write(&out, &project).unwrap();

        let list: Value =
            serde_json::from_str(&fs::read_to_string(out.root().join(FILE_LIST)).unwrap()).unwrap();
        let kinds: Vec<(&str, Option<&str>)> = list["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|file| (file["path"].as_str().unwrap(), file["kind"].as_str()))
            .collect();
        assert_eq!(
            kinds,
            [
                ("game/fonts/Title.ttf", Some("font")),
                ("game/scenes/main.scn", Some("scene")),
            ]
        );
        fs::remove_dir_all(&work).unwrap();
    }
}
