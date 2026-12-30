use phi_core::{Entity, World};
use phi_scene::RigCloth;

use crate::rest_shape::RestShape;

/// The rest shape of each piece of a model, in the order of its `RigCloth`, and the build number
/// of its entries. It is calculated one time for each `RigCloth`, in the first `FixedUpdate` after
/// the placement or a new rig.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ClothRest {
    pub shapes: Vec<RestShape>,
    /// A new rig keeps the same model and piece names, so the physics sees a new soft body only
    /// from a new number.
    pub build: u64,
}

impl ClothRest {
    /// `None` if a script despawned a bone of the cloth.
    pub(crate) fn of(world: &World, model: Entity, build: u64) -> Option<Self> {
        let cloth = world.get_component::<RigCloth>(model)?;
        let shapes = cloth
            .pieces
            .iter()
            .map(|piece| RestShape::of(world, piece))
            .collect::<Option<_>>()?;
        Some(Self { shapes, build })
    }
}
