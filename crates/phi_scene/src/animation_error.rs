use thiserror::Error;

#[derive(Debug, Error)]
pub enum AnimationError {
    #[error("entity {0} has no Animator")]
    NoAnimator(u64),
    #[error("Animator.play needs {0} to be loaded first. Call Assets.preload(['{0}']).")]
    SourceNotReady(String),
    #[error(
        "Animator.play cannot find a ready clip while {0} loads. Wait for the load to finish."
    )]
    SourceLoading(String),
    #[error("Animator.play cannot use {file}. {source}")]
    SourceLoadFailed {
        file: String,
        #[source]
        source: Box<phi_asset::AssetError>,
    },
    #[error("Animator.play found no clip {clip} in {file}. The file has no clips. Load a clip file and use from, such as {{ from: 'assets/models/moves.glb' }}.")]
    NoClips { clip: String, file: String },
    #[error("Animator.play found no clip {clip} in {file}. It has {available}.")]
    UnknownClip {
        clip: String,
        file: String,
        available: String,
    },
    #[error("Animator.play found no track of {clip} in {file} that matches {model}.")]
    NoMatchingTrack {
        clip: String,
        file: String,
        model: String,
    },
    #[error("Animator.play found ambiguous path {path} for clip {clip} in {model}.")]
    AmbiguousPath {
        clip: String,
        path: String,
        model: String,
    },
    #[error("Animator.play needs a speed of 0 or more, such as 1.2. It got {0}.")]
    InvalidSpeed(f32),
    #[error("Animator.play needs a crossfade of 0 seconds or more, such as 0.1. It got {0}.")]
    InvalidCrossfade(f32),
    #[error("Animator.play needs a time from 0 to {length} seconds for {clip}, such as 0. It got {time}.")]
    InvalidTime {
        clip: String,
        length: f32,
        time: f32,
    },
    #[error("A layer needs a name, such as upperBody.")]
    NoLayerName,
    #[error("The layer {0} needs one bone or more, such as ['Spine01'].")]
    NoLayerBones(String),
    #[error("The layer {layer} found no bone {bone} in {model}.")]
    UnknownBone {
        layer: String,
        bone: String,
        model: String,
    },
    #[error("The layer {layer} needs a weight from 0 to 1, such as 0.5. It got {weight}.")]
    InvalidLayerWeight { layer: String, weight: f32 },
    #[error("The Animator has no layer {layer}. {available}")]
    UnknownLayer { layer: String, available: String },
    #[error("Animator.play found no track of {clip} that moves a bone of the layer {layer}.")]
    NoLayerTrack { clip: String, layer: String },
    #[error("Animator.stop needs a crossfade of 0 seconds or more for the layer {layer}, such as 0.15. It got {crossfade}.")]
    InvalidStopCrossfade { layer: String, crossfade: f32 },
    #[error("animation clip {0} is not ready")]
    ClipNotReady(String),
}
