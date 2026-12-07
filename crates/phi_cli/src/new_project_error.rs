use std::path::PathBuf;

use phi_engine::{ProjectError, NAMES_FILE};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum NewProjectError {
    #[error("{} already exists and is not empty. Choose a new folder", .0.display())]
    TargetNotEmpty(PathBuf),
    #[error("{} has no folder name. Give a folder such as my-game", .0.display())]
    MissingName(PathBuf),
    #[error("there is no template \"{name}\". The templates are: {}", available.join(", "))]
    UnknownTemplate {
        name: String,
        available: Vec<String>,
    },
    #[error("\"{name}\" cannot be the project name: {reason}")]
    InvalidName { name: String, reason: String },
    #[error("the {template} template is not valid: {reason}")]
    InvalidTemplate { template: String, reason: String },
    #[error("could not write {NAMES_FILE}: {0}")]
    NamesFile(#[source] ProjectError),
    #[error("could not write {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
