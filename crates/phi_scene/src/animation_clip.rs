use std::collections::BTreeMap;

use crate::{BonePathId, BoneTrack};

/// One glTF animation. As in Bevy 0.20.0, tracks bind by target ID instead of entity index.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationClip {
    pub name: String,
    pub length: f32,
    pub tracks: BTreeMap<BonePathId, BoneTrack>,
}
