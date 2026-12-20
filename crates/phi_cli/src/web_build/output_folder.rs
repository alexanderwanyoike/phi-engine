use std::cell::RefCell;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use serde_json::{json, Value};

use super::web_build_error::WebBuildError;

/// The file that lists the files of a web build.
pub const FILE_LIST: &str = "files.json";
/// The key in the file list that marks a folder as a web build. Other programs also write a
/// files.json, and a build must not remove their folders.
const MARKER: &str = "phi_web_build";

/// The folder that a web build writes to.
pub struct OutputFolder {
    root: PathBuf,
    /// The paths that the build wrote, so that no file replaces another.
    written: RefCell<BTreeSet<String>>,
}

impl OutputFolder {
    /// Removes an earlier web build in the folder, and makes the folder. It does not use a
    /// folder with other files, because a wrong --out must not remove the files of a developer.
    pub fn prepare(root: &Path) -> Result<Self, WebBuildError> {
        if is_web_build(root)? {
            fs::remove_dir_all(root).map_err(WebBuildError::io(root))?;
        } else if root.exists() {
            let mut entries = fs::read_dir(root).map_err(WebBuildError::io(root))?;
            if entries.next().is_some() {
                return Err(WebBuildError::OutNotEmpty(root.to_path_buf()));
            }
        }
        fs::create_dir_all(root).map_err(WebBuildError::io(root))?;
        let folder = Self {
            root: root.to_path_buf(),
            written: RefCell::default(),
        };
        // An empty list marks the folder at once, so that a build that fails later does not
        // stop the next build.
        folder.write_file_list(Vec::new())?;
        Ok(folder)
    }

    /// Writes the file list. The build writes it at the start and again at the end.
    pub fn write_file_list(&self, files: Vec<Value>) -> Result<(), WebBuildError> {
        self.write_at(FILE_LIST, json!({ MARKER: 1, "files": files }).to_string())
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Writes a file at a relative path with `/` between the parts, and makes its folders. Each
    /// path takes one write.
    pub fn write(&self, path: &str, contents: impl AsRef<[u8]>) -> Result<(), WebBuildError> {
        let relative = inside(path)?;
        if !self.written.borrow_mut().insert(path.to_owned()) {
            return Err(WebBuildError::SameOutputPath(path.to_owned()));
        }
        self.write_inside(relative, contents)
    }

    fn write_at(&self, path: &str, contents: impl AsRef<[u8]>) -> Result<(), WebBuildError> {
        self.write_inside(inside(path)?, contents)
    }

    fn write_inside(
        &self,
        relative: &Path,
        contents: impl AsRef<[u8]>,
    ) -> Result<(), WebBuildError> {
        let file = self.root.join(relative);
        if let Some(folder) = file.parent() {
            fs::create_dir_all(folder).map_err(WebBuildError::io(folder))?;
        }
        fs::write(&file, contents).map_err(WebBuildError::io(file))
    }

    /// The relative paths of all the files, with `/` between the parts, in order.
    pub fn files(&self) -> Result<Vec<String>, WebBuildError> {
        let mut files = Vec::new();
        let mut folders = vec![(self.root.clone(), String::new())];
        while let Some((folder, prefix)) = folders.pop() {
            for entry in fs::read_dir(&folder).map_err(WebBuildError::io(&folder))? {
                let entry = entry.map_err(WebBuildError::io(&folder))?;
                let name = entry
                    .file_name()
                    .into_string()
                    .map_err(|name| WebBuildError::NameNotUtf8(folder.join(name)))?;
                let relative = if prefix.is_empty() {
                    name
                } else {
                    format!("{prefix}/{name}")
                };
                if entry.path().is_dir() {
                    folders.push((entry.path(), relative));
                } else {
                    files.push(relative);
                }
            }
        }
        files.sort();
        Ok(files)
    }
}

/// A path with only normal parts, so the file stays in the folder.
fn inside(path: &str) -> Result<&Path, WebBuildError> {
    let relative = Path::new(path);
    if relative
        .components()
        .all(|part| matches!(part, Component::Normal(_)))
    {
        Ok(relative)
    } else {
        Err(WebBuildError::PathOutsideOutput(relative.to_path_buf()))
    }
}

/// A file list that is missing or that another program wrote does not mark a web build.
/// Other errors, such as no permission to read, stop the build.
fn is_web_build(root: &Path) -> Result<bool, WebBuildError> {
    let path = root.join(FILE_LIST);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(serde_json::from_str::<Value>(&text).is_ok_and(|list| list[MARKER] == 1)),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(WebBuildError::Io { path, source: err }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_cannot_go_outside_the_folder() {
        let root = std::env::temp_dir().join(format!("phi-output-folder-{}", std::process::id()));
        let folder = OutputFolder::prepare(&root).unwrap();
        for path in ["../escape.txt", "/escape.txt", "game/../../escape.txt"] {
            assert!(
                matches!(
                    folder.write(path, "x"),
                    Err(WebBuildError::PathOutsideOutput(_))
                ),
                "{path} was written"
            );
        }
        folder.write("game/inside.txt", "x").unwrap();
        assert_eq!(folder.files().unwrap(), [FILE_LIST, "game/inside.txt"]);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_second_write_to_one_path_is_an_error_and_keeps_the_first_file() {
        let root = std::env::temp_dir().join(format!("phi-output-twice-{}", std::process::id()));
        let folder = OutputFolder::prepare(&root).unwrap();
        folder.write("game/fonts/Exo2-OFL.txt", "first").unwrap();

        let error = folder
            .write("game/fonts/Exo2-OFL.txt", "second")
            .expect_err("the second write is refused");
        assert_eq!(
            error.to_string(),
            "the web build writes game/fonts/Exo2-OFL.txt two times. Each output file needs its \
             own path."
        );
        assert_eq!(
            fs::read_to_string(root.join("game/fonts/Exo2-OFL.txt")).unwrap(),
            "first"
        );
        // The file list is written at the start and again at the end, by design.
        folder.write_file_list(Vec::new()).unwrap();
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_refused_path_outside_the_folder_is_refused_again_for_the_same_reason() {
        let root = std::env::temp_dir().join(format!("phi-output-refused-{}", std::process::id()));
        let folder = OutputFolder::prepare(&root).unwrap();
        for _ in 0..2 {
            assert!(matches!(
                folder.write("../escape.txt", "x"),
                Err(WebBuildError::PathOutsideOutput(_))
            ));
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
