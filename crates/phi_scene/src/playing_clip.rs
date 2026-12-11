use phi_asset::Handle;
use phi_core::Entity;

use crate::{AnimationClip, ModelPath};

/// Clock and playback parameters of the active clip.
#[derive(Debug, Clone, PartialEq)]
pub struct PlayingClip {
    pub clip: Handle<AnimationClip>,
    pub name: String,
    pub file: ModelPath,
    pub time: f32,
    pub speed: f32,
    pub looped: bool,
    pub last_step: f32,
    pub(crate) bound_version: u32,
    pub(crate) bound_targets: Vec<Entity>,
}
