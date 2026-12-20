use std::collections::BTreeMap;

use phi_asset::{AssetServer, LoadState};

use crate::{BonePathId, BoneTrack, Model, ModelPath};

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

    /// Whether the last ready load of `file` has no clip `name`. The asset store keeps the last
    /// ready value of a clip that a reload took away.
    pub fn left_its_file(world: &phi_core::World, file: &ModelPath, name: &str) -> bool {
        let Some(server) = world.get_resource::<AssetServer>() else {
            return false;
        };
        server.state(file.asset_path()) == Some(&LoadState::Ready)
            && server
                .get_at::<Model>(file.asset_path())
                .is_some_and(|model| model.clips.iter().all(|(clip, _)| clip != name))
    }
}
