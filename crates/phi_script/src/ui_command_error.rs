use phi_ui::{ElementId, TextScaleError, UiTreeError};
use thiserror::Error;

/// An interface command of the scripts that Rust refuses. The other commands of the step still apply.
#[derive(Debug, Error)]
pub enum UiCommandError {
    #[error("the scripts cannot make element {id}: {source}")]
    Create {
        id: ElementId,
        #[source]
        source: serde_json::Error,
    },
    #[error("the scripts cannot change element {id}: {source}")]
    Change {
        id: ElementId,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Tree(#[from] UiTreeError),
    #[error(transparent)]
    TextScale(#[from] TextScaleError),
}
