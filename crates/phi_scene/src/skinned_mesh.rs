use std::{cell::Cell, sync::Arc};

use phi_asset::Handle;
use phi_core::{Entity, World};

use crate::{ModelInstance, Skin};

/// As in Bevy's SkinnedMesh, each joint is an entity of this model instance.
#[derive(Debug, Clone)]
pub struct SkinnedMesh3D {
    pub skin: Handle<Skin>,
    /// The model placement root determines the winding of the skinned instance.
    pub model_root: Entity,
    pub joints: Vec<Entity>,
    binding: Arc<Skin>,
    // Captures read the world without changing the scene; only the warning state can change.
    warned_binding: Cell<bool>,
}

impl SkinnedMesh3D {
    pub(crate) fn new(
        skin: Handle<Skin>,
        model_root: Entity,
        joints: Vec<Entity>,
        binding: Arc<Skin>,
    ) -> Self {
        Self {
            skin,
            model_root,
            joints,
            binding,
            warned_binding: Cell::new(false),
        }
    }

    /// Tests whether the current asset still binds to the placed skeleton.
    /// Gives one warning before the renderer skips an incompatible skin.
    pub fn binding_matches(&self, world: &World, skin: &Skin) -> bool {
        let matches =
            self.binding.same_binding(skin) && self.joints.len() == skin.inverse_binds.len();
        if !matches && !self.warned_binding.replace(true) {
            let model = world.get_component::<ModelInstance>(self.model_root);
            tracing::warn!(
                path = model.map(|model| model.path.to_string()).unwrap_or_default(),
                skin = ?self.skin,
                placed_joints = self.joints.len(),
                loaded_joints = skin.joints.len(),
                "Skip skin. Bone bindings update on the next scene load."
            );
        }
        matches
    }
}

impl PartialEq for SkinnedMesh3D {
    fn eq(&self, other: &Self) -> bool {
        self.skin == other.skin
            && self.model_root == other.model_root
            && self.joints == other.joints
            && self.binding.joints == other.binding.joints
            && self.binding.joint_paths == other.binding.joint_paths
            && self.binding.joint_paths_are_unique == other.binding.joint_paths_are_unique
    }
}
