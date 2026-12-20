use std::collections::BTreeSet;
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
    // A font in the assets folder is also an asset, and the font loop wrote it.
    for path in project
        .assets
        .iter()
        .filter(|path| !project.fonts.contains_key(*path))
    {
        let bytes = project.read_asset(project_dir, path)?;
        out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?;
    }
    // A licence in the assets folder is also an asset, and the asset loop wrote it.
    for path in licence_paths(project.fonts.keys())
        .into_iter()
        .filter(|path| !project.assets.contains(path))
    {
        match std::fs::read(project_dir.join(&path)) {
            Ok(bytes) => out.write(&format!("{GAME_FOLDER}/{path}"), bytes)?,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(source) => {
                return Err(WebBuildError::Io {
                    path: project_dir.join(path),
                    source,
                })
            }
        }
    }
    // The engine folder, so the licence of the engine fonts cannot have the path of a game file.
    out.write("engine/fonts/HankenGrotesk-OFL.txt", BUNDLED_FONT_LICENSE)
}

/// The licence files that can be next to the fonts: `<family>-OFL.txt` and
/// `<family>-LICENSE.txt`, where the family is the file name up to the first `-`. The faces of
/// one family share the files, and two families in one folder each have their own.
fn licence_paths<'a>(fonts: impl Iterator<Item = &'a String>) -> BTreeSet<String> {
    fonts
        .flat_map(|font| {
            let (folder, file) = font.rsplit_once('/').unwrap_or(("", font));
            let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
            let family = stem.split_once('-').map_or(stem, |(family, _)| family);
            let prefix = if folder.is_empty() {
                String::new()
            } else {
                format!("{folder}/")
            };
            ["OFL", "LICENSE"].map(|kind| format!("{prefix}{family}-{kind}.txt"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;

    use super::*;

    /// A new empty folder for one test.
    fn folder(test: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("phi-project-files-{test}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// A project with one scene, and each file of `files` (a path and its text).
    fn project(folder: &Path, fonts: &[&str], files: &[(&str, &str)]) -> ProjectSources {
        let list: Vec<String> = fonts.iter().map(|font| format!("'{font}'")).collect();
        fs::create_dir_all(folder.join("scenes")).unwrap();
        fs::write(
            folder.join("phi.toml"),
            format!(
                "[project]\nname = 'Fonts'\nentry_scene = 'scenes/main.scn'\n[ui]\nfonts = [{}]\n",
                list.join(", ")
            ),
        )
        .unwrap();
        fs::write(folder.join("scenes/main.scn"), "{}").unwrap();
        for (path, text) in files {
            let file = folder.join(path);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, text).unwrap();
        }
        ProjectSources::read(folder).unwrap()
    }

    #[test]
    fn a_font_and_its_licence_in_the_assets_folder_are_written_once() {
        let work = folder("font_in_assets");
        let dir = work.join("project");
        let font = "assets/fonts/Title.ttf";
        let sources = project(
            &dir,
            &[font],
            &[
                (font, "font bytes"),
                ("assets/fonts/Title-OFL.txt", "licence"),
            ],
        );
        let out = OutputFolder::prepare(&work.join("web")).unwrap();

        write_project_files(&out, &sources, &dir).unwrap();

        assert_eq!(
            fs::read_to_string(out.root().join("game").join(font)).unwrap(),
            "font bytes"
        );
        assert_eq!(
            fs::read_to_string(out.root().join("game/assets/fonts/Title-OFL.txt")).unwrap(),
            "licence"
        );
        fs::remove_dir_all(&work).unwrap();
    }

    #[test]
    fn each_font_family_brings_its_licence_files_and_the_engine_licence_has_its_own_folder() {
        let work = folder("licences");
        let dir = work.join("project");
        let fonts = [
            "fonts/Exo2-Regular.ttf",
            "fonts/Exo2-SemiBold.ttf",
            "fonts/Bangers-Regular.ttf",
        ];
        let sources = project(
            &dir,
            &fonts,
            &[
                (fonts[0], "regular"),
                (fonts[1], "semi-bold"),
                (fonts[2], "bangers"),
                ("fonts/Exo2-OFL.txt", "Exo 2 licence"),
                ("fonts/Bangers-OFL.txt", "Bangers licence"),
                ("fonts/Bangers-LICENSE.txt", "Bangers terms"),
                ("fonts/OFL.txt", "a licence of no family"),
            ],
        );
        let out = OutputFolder::prepare(&work.join("web")).unwrap();

        write_project_files(&out, &sources, &dir).unwrap();

        let files = out.files().unwrap();
        let licences: Vec<&str> = files
            .iter()
            .map(String::as_str)
            .filter(|path| path.ends_with(".txt"))
            .collect();
        assert_eq!(
            licences,
            [
                "engine/fonts/HankenGrotesk-OFL.txt",
                "game/fonts/Bangers-LICENSE.txt",
                "game/fonts/Bangers-OFL.txt",
                "game/fonts/Exo2-OFL.txt",
            ]
        );
        assert_eq!(
            fs::read_to_string(out.root().join("engine/fonts/HankenGrotesk-OFL.txt")).unwrap(),
            BUNDLED_FONT_LICENSE
        );
        assert_eq!(
            fs::read_to_string(out.root().join("game/fonts/Exo2-OFL.txt")).unwrap(),
            "Exo 2 licence"
        );
        fs::remove_dir_all(&work).unwrap();
    }
}
