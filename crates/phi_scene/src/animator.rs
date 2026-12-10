use crate::ModelPath;

/// Identifies the model whose nodes can be animated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Animator {
    pub model: ModelPath,
}
