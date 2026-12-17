use std::io;
use std::path::{Path, PathBuf};

use notify_debouncer_mini::notify::RecursiveMode;

/// The folders to watch for the scripts of a project, and the events that change them.
pub(crate) struct ScriptWatch {
    project_dir: PathBuf,
    entry: PathBuf,
    folder: PathBuf,
    linked_target: Option<PathBuf>,
}

impl ScriptWatch {
    pub(crate) fn new(project_dir: &Path, scripts_entry: &str) -> Self {
        let entry = project_dir.join(scripts_entry);
        let folder = entry.parent().unwrap_or(project_dir).to_path_buf();
        Self {
            project_dir: project_dir.to_path_buf(),
            entry,
            folder,
            linked_target: None,
        }
    }

    /// Reads the link of the entry again, and gives the folders that show each change to the
    /// scripts.
    pub(crate) fn update_folders(&mut self) -> Vec<(PathBuf, RecursiveMode)> {
        let mut folders = Vec::new();
        match self.folder.try_exists() {
            // A folder watch survives an editor's replacement of a script by rename.
            Ok(true) => folders.push((self.folder.clone(), RecursiveMode::Recursive)),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(%error, folder = %self.folder.display(), "Could not read the scripts folder");
            }
        }
        // A project can start before its scripts folder exists, and an editor can replace it.
        if self.folder != self.project_dir {
            folders.extend(nearest_folder(&self.folder));
        }
        self.linked_target = match linked_target(&self.entry, &self.folder) {
            Ok(target) => target,
            Err(error) => {
                tracing::warn!(%error, path = %self.entry.display(), "Could not read the linked script entry");
                None
            }
        };
        if let Some(target) = &self.linked_target {
            if !target.starts_with(&self.folder) {
                folders.extend(nearest_folder(target));
            }
        }
        folders
    }

    /// True when the event can change which folders show the script changes.
    pub(crate) fn moves_folders(&self, path: &Path) -> bool {
        let is_parent = |file: &Path| file != path && file.starts_with(path);
        if path == self.entry {
            // A new link, or a replaced link, can point to another file.
            return self.linked_target.is_some() || path.is_symlink();
        }
        path != self.project_dir
            && (is_parent(&self.entry) || self.linked_target.as_deref().is_some_and(is_parent))
    }

    /// True when the event changes a file that the scripts can use. A declaration file, such as
    /// `phi-names.d.ts`, has no code for the bundle.
    pub(crate) fn changes_scripts(&self, path: &Path) -> bool {
        path == self.entry
            || self.linked_target.as_deref() == Some(path)
            || (path.starts_with(&self.folder) && is_module(path))
    }
}

fn is_module(path: &Path) -> bool {
    let has_extension = |path: &Path, wanted: &str| {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case(wanted))
    };
    let is_declaration = || {
        path.file_stem()
            .is_some_and(|stem| has_extension(Path::new(stem), "d"))
    };
    has_extension(path, "js") || (has_extension(path, "ts") && !is_declaration())
}

/// The nearest folder above a path that exists.
fn nearest_folder(path: &Path) -> Option<(PathBuf, RecursiveMode)> {
    for parent in path.ancestors().skip(1) {
        match parent.try_exists() {
            Ok(true) => return Some((parent.to_path_buf(), RecursiveMode::NonRecursive)),
            Ok(false) => {}
            Err(error) => {
                tracing::warn!(%error, folder = %parent.display(), "Could not read the folder");
                return None;
            }
        }
    }
    None
}

/// The file that a linked entry points to. The file can be missing.
fn linked_target(entry: &Path, folder: &Path) -> io::Result<Option<PathBuf>> {
    match entry.symlink_metadata() {
        Ok(info) if !info.is_symlink() => return Ok(None),
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error),
        Ok(_) => {}
    }
    match entry.canonicalize() {
        Ok(target) => Ok(Some(target)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            missing_target(&folder.join(entry.read_link()?)).map(Some)
        }
        Err(error) => Err(error),
    }
}

/// The canonical path of a missing file. A relative link can leave the scripts folder before
/// the missing part starts.
fn missing_target(path: &Path) -> io::Result<PathBuf> {
    for parent in path.ancestors().skip(1) {
        if parent.try_exists()? {
            let missing = path.strip_prefix(parent).expect("an ancestor is a prefix");
            return Ok(parent.canonicalize()?.join(missing));
        }
    }
    Err(io::ErrorKind::NotFound.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_declaration_file_does_not_change_the_scripts() {
        let project = Path::new("/game");
        let watch = ScriptWatch::new(project, "index.ts");
        assert!(watch.changes_scripts(&project.join("lib/value.ts")));
        assert!(!watch.changes_scripts(&project.join("phi-names.d.ts")));
        assert!(!watch.changes_scripts(&project.join("lib/types.D.TS")));
    }

    #[test]
    fn an_entry_in_the_project_folder_watches_no_folder_above_the_project() {
        let project = tempfile::tempdir().unwrap();
        let project = project.path().canonicalize().unwrap();
        let mut watch = ScriptWatch::new(&project, "index.ts");
        let folders: Vec<_> = watch
            .update_folders()
            .into_iter()
            .map(|(folder, _)| folder)
            .collect();
        assert_eq!(folders, [project]);
    }
}
