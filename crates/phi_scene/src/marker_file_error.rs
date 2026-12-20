use thiserror::Error;

/// A bad value in the `animator` field of a model placement, at its JSON path.
#[derive(Debug, Clone, PartialEq, Error)]
#[error("{path}: {problem}")]
pub struct MarkerFileError {
    pub path: String,
    pub problem: MarkerProblem,
}

#[derive(Debug, Clone, PartialEq, Error)]
pub enum MarkerProblem {
    #[error("{file} has no clip {clip}. It has {available}.")]
    UnknownClip {
        file: String,
        clip: String,
        available: String,
    },
    #[error("needs a time from 0 to {length} seconds, such as {example}. It is {time}.")]
    OutOfRange {
        length: f32,
        example: f32,
        time: f32,
    },
    #[error("needs a finite time in seconds, such as {example}. It is {time}.")]
    NotFinite { example: f32, time: f32 },
    #[error("has the time {0} two times.")]
    SameTime(f32),
    #[error("a marker needs a name, such as contact.")]
    EmptyName,
    #[error("put the clips of the placed model in animator.markers.")]
    PlacedModelInClipFiles,
    #[error("{0} has no clips, so it has no animator.")]
    NoAnimator(String),
}
