use std::collections::BTreeSet;
use std::io::{self, ErrorKind, Write};
use std::path::Path;

use phi_script::is_typescript;
use tempfile::Builder;

use crate::asset_files::read_asset_bytes;
use crate::game_names::GameNames;
use crate::names_file_state::NamesFileState;
use crate::prefab_files::prefab_paths;
use crate::project::{ProjectError, ProjectManifest};
use crate::project_sources::ProjectSources;
use crate::scene_files::scene_paths;

/// The file name of the names file in a project root.
pub const NAMES_FILE: &str = "phi-names.d.ts";

/// Writes `phi-names.d.ts` when its text is different from the names of the project. Gives
/// the state of the file before the write.
/// # Errors
/// Gives an error if project sources, model clip or bone names, or effect emitter names cannot be
/// read, or if the names file cannot be read or written.
pub fn write_names_file(project_dir: &Path) -> Result<NamesFileState, ProjectError> {
    ProjectSources::read_without_prefabs(project_dir)?.write_names_file(project_dir)
}

/// Compares the names file with the project on disk.
/// # Errors
/// Gives an error if project sources, model clip or bone names, effect emitter names or the names
/// file cannot be read.
pub fn check_names_file(project_dir: &Path) -> Result<NamesFileState, ProjectError> {
    ProjectSources::read_without_prefabs(project_dir)?.check_names_file(project_dir)
}

impl ProjectSources {
    /// Checks the names file against these sources. Does not write the file.
    ///
    /// # Errors
    ///
    /// Gives an error if prefab paths, model clip or bone names, effect emitter names or the names
    /// file cannot be read.
    pub fn check_names_file(&self, project_dir: &Path) -> Result<NamesFileState, ProjectError> {
        match self.names_text(project_dir)? {
            Some(text) => file_state(&project_dir.join(NAMES_FILE), &text),
            None => Ok(NamesFileState::NotTypeScript),
        }
    }

    pub(crate) fn write_names_file(
        &self,
        project_dir: &Path,
    ) -> Result<NamesFileState, ProjectError> {
        let Some(text) = self.names_text(project_dir)? else {
            return Ok(NamesFileState::NotTypeScript);
        };
        write_names_text(project_dir, &text)
    }

    /// Gives the declaration text for a TypeScript project, including model clip and bone names
    /// and effect emitter names.
    /// # Errors
    /// Gives an error if prefab paths, model clip or bone names, or effect emitter names cannot be
    /// read.
    pub fn names_text(&self, project_dir: &Path) -> Result<Option<String>, ProjectError> {
        if !is_typescript(Path::new(&self.manifest.project.scripts_entry)) {
            return Ok(None);
        }
        Ok(Some(
            GameNames::from_sources(self, prefab_paths(project_dir)?, project_dir)?.to_typescript(),
        ))
    }
}

pub(crate) fn write_watched_names(
    project_dir: &Path,
    manifest: &ProjectManifest,
    assets: BTreeSet<String>,
) -> Result<NamesFileState, ProjectError> {
    let scripts_entry = Path::new(&manifest.project.scripts_entry);
    if !is_typescript(scripts_entry) {
        return Ok(NamesFileState::NotTypeScript);
    }

    let paths = scene_paths(project_dir, &manifest.project.entry_scene)?;
    let mut scenes = Vec::with_capacity(paths.len());
    for (name, path) in paths {
        match path.metadata() {
            Ok(metadata) if metadata.is_file() => scenes.push(name),
            Ok(_) => {}
            Err(source) if source.kind() == ErrorKind::NotFound => {}
            Err(source) => return Err(ProjectError::Io { path, source }),
        }
    }
    let text = GameNames::from_paths(
        manifest,
        scenes,
        prefab_paths(project_dir)?,
        assets,
        |path| read_asset_bytes(project_dir, path),
    )?
    .to_typescript();
    write_names_text(project_dir, &text)
}

fn write_names_text(project_dir: &Path, text: &str) -> Result<NamesFileState, ProjectError> {
    let path = project_dir.join(NAMES_FILE);
    let state = file_state(&path, text)?;
    if state != NamesFileState::Current {
        replace_names_file(project_dir, &path, text, state)
            .map_err(|source| ProjectError::Io { path, source })?;
    }
    Ok(state)
}

fn replace_names_file(
    project_dir: &Path,
    path: &Path,
    text: &str,
    state: NamesFileState,
) -> io::Result<()> {
    let mut builder = Builder::new();
    builder.prefix(".phi-names-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;

        builder.permissions(std::fs::Permissions::from_mode(0o666));
    }
    let mut file = builder.tempfile_in(project_dir)?;
    file.write_all(text.as_bytes())?;
    if state == NamesFileState::Stale {
        file.as_file()
            .set_permissions(path.metadata()?.permissions())?;
    }
    // Keep the last full file if writing the replacement fails.
    file.persist(path).map_err(|failure| failure.error)?;
    Ok(())
}

pub(crate) fn report_names_file_update(
    project_dir: &Path,
    result: Result<NamesFileState, ProjectError>,
    last_error: &mut Option<String>,
) {
    let error = result.as_ref().err().map(|error| match error {
        ProjectError::Io { path, source } => {
            // The loader and the file watcher can use different paths to the same project.
            let path = path.strip_prefix(project_dir).unwrap_or(path);
            format!("{}: {source}", path.display())
        }
        error => error.to_string(),
    });
    if error.is_some() && error == *last_error {
        return;
    }
    *last_error = error;
    match result {
        Ok(NamesFileState::Stale | NamesFileState::Missing) => {
            tracing::info!(folder = %project_dir.display(), "Wrote {NAMES_FILE}");
        }
        Ok(NamesFileState::Current | NamesFileState::NotTypeScript) => {}
        Err(error) => {
            tracing::warn!(folder = %project_dir.display(), %error, "Could not write {NAMES_FILE}")
        }
    }
}

fn file_state(path: &Path, text: &str) -> Result<NamesFileState, ProjectError> {
    match std::fs::read(path) {
        Ok(old) if old == text.as_bytes() => Ok(NamesFileState::Current),
        Ok(_) => Ok(NamesFileState::Stale),
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(NamesFileState::Missing),
        Err(source) => Err(ProjectError::Io {
            path: path.to_path_buf(),
            source,
        }),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use super::*;
    const SCENE_SUFFIX: &str = ".scn";

    /// A new project folder with a phi.toml and empty scene files at the given paths.
    fn project(test: &str, manifest: &str, scenes: &[&str]) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("phi-names-file-{test}-{}", std::process::id()));
        match fs::remove_dir_all(&folder) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => {
                panic!("cannot clear {}: {err}", folder.display())
            }
            _ => {}
        }
        fs::create_dir_all(&folder).expect("a project folder");
        fs::write(folder.join(crate::MANIFEST_FILE), manifest).expect("phi.toml");
        for scene in scenes {
            let path = folder.join(scene);
            fs::create_dir_all(path.parent().expect("a scene folder")).expect("a scene folder");
            fs::write(path, "{}").expect("a scene file");
        }
        folder
    }

    fn typescript_project(test: &str) -> PathBuf {
        let main = format!("scenes/main{SCENE_SUFFIX}");
        let manifest = format!(
            "[project]\nname = 'Game'\nentry_scene = '{main}'\nscripts_entry = 'scripts/index.ts'\n"
        );
        project(test, &manifest, &[&main])
    }

    fn modified(path: &Path) -> SystemTime {
        fs::metadata(path)
            .and_then(|metadata| metadata.modified())
            .expect("a modified time")
    }

    #[test]
    fn the_scene_names_are_the_scenes_in_the_folder_of_the_entry_scene() {
        let entry = format!("levels/one{SCENE_SUFFIX}");
        let second = format!("levels/two{SCENE_SUFFIX}");
        let other = format!("other/three{SCENE_SUFFIX}");
        let manifest = format!("[project]\nname = 'Game'\nentry_scene = '{entry}'\n");
        let dir = project("scenes", &manifest, &[&entry, &second, &other]);

        write_names_file(&dir).expect("the names file");

        let text = fs::read_to_string(dir.join(NAMES_FILE)).expect("the names file");
        assert!(text.contains(&format!("| \"{entry}\"")), "{text}");
        assert!(text.contains(&format!("| \"{second}\"")), "{text}");
        assert!(!text.contains("other/"), "{text}");
    }

    #[test]
    fn a_write_changes_the_file_only_when_the_text_is_different() {
        let dir = typescript_project("write");
        let file = dir.join(NAMES_FILE);

        assert_eq!(write_names_file(&dir).unwrap(), NamesFileState::Missing);
        let text = fs::read_to_string(&file).expect("the names file");

        let old_time = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
        fs::File::options()
            .write(true)
            .open(&file)
            .and_then(|handle| handle.set_modified(old_time))
            .expect("an old modified time");
        assert_eq!(write_names_file(&dir).unwrap(), NamesFileState::Current);
        assert_eq!(modified(&file), old_time, "phi wrote the same text again");

        fs::write(&file, "// old names\n").expect("a changed file");
        assert_eq!(write_names_file(&dir).unwrap(), NamesFileState::Stale);
        assert_eq!(fs::read_to_string(&file).expect("the names file"), text);
    }

    #[test]
    fn a_check_finds_a_current_stale_or_missing_file_and_writes_nothing() {
        let dir = typescript_project("check");
        let file = dir.join(NAMES_FILE);

        assert_eq!(check_names_file(&dir).unwrap(), NamesFileState::Missing);
        assert!(!file.exists(), "the check wrote the file");

        write_names_file(&dir).expect("the names file");
        assert_eq!(check_names_file(&dir).unwrap(), NamesFileState::Current);

        fs::write(&file, "// old names\n").expect("a changed file");
        assert_eq!(check_names_file(&dir).unwrap(), NamesFileState::Stale);
        assert_eq!(
            fs::read_to_string(&file).expect("the names file"),
            "// old names\n"
        );
    }

    #[test]
    fn a_javascript_project_gets_no_names_file() {
        let main = format!("scenes/main{SCENE_SUFFIX}");
        let manifest = format!(
            "[project]\nname = 'Game'\nentry_scene = '{main}'\nscripts_entry = 'scripts/index.js'\n"
        );
        let dir = project("javascript", &manifest, &[&main]);

        assert_eq!(
            write_names_file(&dir).unwrap(),
            NamesFileState::NotTypeScript
        );
        assert_eq!(
            check_names_file(&dir).unwrap(),
            NamesFileState::NotTypeScript
        );
        assert!(!dir.join(NAMES_FILE).exists());
    }
}
