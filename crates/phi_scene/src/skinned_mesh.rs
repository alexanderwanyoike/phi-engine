use phi_asset::Handle;
use phi_core::Entity;

use crate::Skin;

/// As in Bevy's SkinnedMesh, each joint is an entity of this model instance.
#[derive(Debug, Clone, PartialEq)]
pub struct SkinnedMesh3D {
    pub skin: Handle<Skin>,
    /// The model placement root determines the winding of the skinned instance.
    pub model_root: Entity,
    pub joints: Vec<Entity>,
}
