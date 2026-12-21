use std::io;
use std::path::{Path, PathBuf};

use phi_engine::asset::{read_folder_asset, AssetError, AssetPath, AssetPathError};
use phi_engine::scene::inspect_gltf_with_reader;
use thiserror::Error;

use crate::asset_report_text::report_text;
use crate::flags::{Flags, Word};

#[derive(Debug, Error)]
pub enum AssetInspectError {
    #[error("Use phi asset inspect <file.glb|file.gltf> [--json].")]
    Arguments,
    #[error("cannot read {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error(transparent)]
    Path(#[from] AssetPathError),
    #[error(transparent)]
    Asset(#[from] AssetError),
    #[error("cannot write model report: {0}")]
    Json(#[from] serde_json::Error),
}

/// The flags of `phi asset inspect`.
pub const FLAGS: Flags = Flags {
    values: &[],
    switches: &["--json"],
};

pub fn run(args: &[Word]) -> Result<(), AssetInspectError> {
    let (file, json) = match *args {
        [Word::Value("inspect"), Word::Value(file)] => (file, false),
        [Word::Value("inspect"), Word::Value(file), Word::Flag("--json")] => (file, true),
        _ => return Err(AssetInspectError::Arguments),
    };
    let (folder, path) = model_source(file)?;
    let bytes = read_folder_asset(&folder, &path)?;
    let mut report = inspect_gltf_with_reader(&bytes, &path, |dependency| {
        read_folder_asset(&folder, dependency)
    })?;
    file.clone_into(&mut report.path);
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        print!("{}", report_text(&report));
    }
    Ok(())
}

fn model_source(file: &str) -> Result<(PathBuf, AssetPath), AssetInspectError> {
    if let Ok(path) = AssetPath::new(file) {
        return Ok((PathBuf::from("assets"), path));
    }
    let input = Path::new(file);
    let absolute = input
        .canonicalize()
        .map_err(|source| AssetInspectError::Io {
            path: input.to_owned(),
            source,
        })?;
    let folder = absolute
        .ancestors()
        .skip(1)
        .find(|path| path.file_name().is_some_and(|name| name == "assets"))
        .or_else(|| absolute.parent())
        .ok_or(AssetInspectError::Arguments)?;
    let relative = absolute
        .strip_prefix(folder)
        .expect("the folder is an ancestor");
    let parts = relative
        .iter()
        .map(|part| part.to_str().ok_or(AssetInspectError::Arguments))
        .collect::<Result<Vec<_>, _>>()?;
    let path = AssetPath::new(&format!("assets/{}", parts.join("/")))?;
    Ok((folder.to_owned(), path))
}
