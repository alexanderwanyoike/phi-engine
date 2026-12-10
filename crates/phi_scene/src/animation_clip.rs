use std::collections::BTreeMap;

use crate::{BonePathId, BoneTrack};

/// One glTF animation. As in Bevy 0.20.0, tracks bind by target ID instead of entity index.
#[derive(Debug, Clone, PartialEq)]
pub struct AnimationClip {
    pub name: String,
    pub length: f32,
    pub tracks: BTreeMap<BonePathId, BoneTrack>,
}

impl AnimationClip {
    /// Snapshot of the available clips, including the last ready value during reload.
    pub fn assets(world: &phi_core::World) -> phi_asset::Assets<Self> {
        world
            .get_resource::<phi_asset::AssetServer>()
            .map_or_else(Default::default, |server| server.assets())
    }
}
