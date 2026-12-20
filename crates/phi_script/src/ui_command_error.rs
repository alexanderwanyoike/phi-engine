use phi_ui::{ElementId, ElementKind, TextScaleError, UiTreeError, UnknownFont};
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
    #[error("the scripts cannot set the image of element {id}: {source}")]
    Image {
        id: ElementId,
        #[source]
        source: Box<phi_scene::SceneError>,
    },
    #[error("{kind} {id}: {source}")]
    UnknownFont {
        id: ElementId,
        kind: ElementKind,
        #[source]
        source: UnknownFont,
    },
    #[error(transparent)]
    Tree(#[from] UiTreeError),
    #[error(transparent)]
    TextScale(#[from] TextScaleError),
}
