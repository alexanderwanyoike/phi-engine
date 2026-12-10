use crate::{ModelPath, PlayingClip};

/// Identifies the model and its active animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Animator {
    pub model: ModelPath,
    pub main: Option<PlayingClip>,
}
