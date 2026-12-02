use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum NewProjectError {
    #[error("{} is not empty. Choose a new folder", .0.display())]
    TargetNotEmpty(PathBuf),
    #[error("give the folder of the new project a name, for example: phi new my-game")]
    MissingName,
    #[error("there is no template \"{name}\". The templates are: {}", available.join(", "))]
    UnknownTemplate {
        name: String,
        available: Vec<String>,
    },
    #[error("\"{name}\" cannot be the project name: {reason}")]
    InvalidName { name: String, reason: String },
    #[error("the {template} template is not valid: {reason}")]
    InvalidTemplate { template: String, reason: String },
    #[error("could not write {}: {source}", path.display())]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}
